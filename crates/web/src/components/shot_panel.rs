//! Screenshots on an appointment: paste (Strg+V), drag & drop or pick a file.
//! A picture can be read for room, time and equipment ("Technik").

use checko_core::{parse_bookings, parse_day_plan, Booking};
use leptos::{ev, prelude::*};
use wasm_bindgen_futures::spawn_local;

use crate::shot::{read_pdf, read_text, shrink, MAX_IMAGES};
use crate::store::{NewTask, Store};

#[derive(Clone, PartialEq)]
enum Status {
    Idle,
    Busy(f64, String),
    Done(String),
    Failed(String),
}

fn is_pdf(f: &web_sys::File) -> bool {
    f.type_() == "application/pdf" || f.name().to_lowercase().ends_with(".pdf")
}

/// Pictures, and PDFs when `pdf` is allowed.
fn picked_files(list: Option<web_sys::FileList>, pdf: bool) -> Vec<web_sys::File> {
    let Some(list) = list else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.get(i))
        .filter(|f| f.type_().starts_with("image/") || (pdf && is_pdf(f)))
        .collect()
}

fn short(b: &Booking) -> String {
    let mut parts = Vec::new();
    if let Some(d) = b.date {
        parts.push(d.format("%d.%m.").to_string());
    }
    if let Some(t) = b.start {
        parts.push(t.format("%H:%M").to_string());
    }
    if let Some(r) = &b.room {
        parts.push(format!("Raum {r}"));
    }
    if !b.title.is_empty() {
        parts.push(b.title.clone());
    }
    if !b.tech.is_empty() {
        parts.push(format!("Technik: {}", b.tech.join(", ")));
    }
    parts.join(" · ")
}

/// `images` holds the pictures (data URLs). `on_read` gets what was recognised in
/// the newest picture; `on_change` runs after pictures were added or removed.
#[component]
pub fn ShotPanel(
    images: RwSignal<Vec<String>>,
    on_read: Callback<Booking>,
    #[prop(optional)] on_change: Option<Callback<()>>,
    /// Where new appointments go when a screenshot shows several (the add dialog only).
    #[prop(optional, into)]
    create_in: Option<Signal<Option<String>>>,
) -> impl IntoView {
    let store = Store::get();
    // several bookings in one picture: the user picks which ones to create
    let found = RwSignal::new(Vec::<(Booking, bool)>::new());
    let status = RwSignal::new(Status::Idle);
    let zoom = RwSignal::new(None::<String>);
    let over = RwSignal::new(false);
    let file_input = NodeRef::<leptos::html::Input>::new();

    let show_found = move |mut all: Vec<Booking>| {
        if all.is_empty() {
            status.set(Status::Failed(
                "Ich konnte keinen Termin erkennen. Trage die Werte von Hand ein.".into(),
            ));
        } else if all.len() > 1 && create_in.is_some() {
            status.set(Status::Done(format!(
                "{} Termine erkannt. Wähle aus, welche du anlegen willst.",
                all.len()
            )));
            found.set(all.into_iter().map(|b| (b, true)).collect());
        } else {
            found.set(Vec::new());
            status.set(Status::Done(
                "Gelesen. Bitte prüfe die Werte unten, bevor du speicherst.".into(),
            ));
            on_read.run(all.remove(0));
        }
    };

    let read = move |url: String| {
        status.set(Status::Busy(0.0, "Texterkennung wird geladen …".into()));
        spawn_local(async move {
            let res = read_text(&url, move |p, label| {
                status.set(Status::Busy(p, label.to_string()));
            })
            .await;
            match res {
                Err(e) => status.set(Status::Failed(e)),
                Ok(text) => show_found(parse_bookings(&text)),
            }
        });
    };

    let add_files = move |files: Vec<web_sys::File>| {
        if files.is_empty() {
            return;
        }
        spawn_local(async move {
            let mut newest = None;
            for f in files {
                if is_pdf(&f) {
                    status.set(Status::Busy(0.0, "PDF wird gelesen …".into()));
                    match read_pdf(&f).await {
                        Ok(items) => show_found(parse_day_plan(&items)),
                        Err(e) => status.set(Status::Failed(e)),
                    }
                    continue;
                }
                if images.with_untracked(|v| v.len()) >= MAX_IMAGES {
                    status.set(Status::Failed(format!(
                        "Mehr als {MAX_IMAGES} Bilder passen nicht an einen Termin."
                    )));
                    break;
                }
                match shrink(&f).await {
                    Ok(url) => {
                        images.update(|v| v.push(url.clone()));
                        newest = Some(url);
                    }
                    Err(e) => status.set(Status::Failed(e)),
                }
            }
            if let Some(cb) = on_change {
                cb.run(());
            }
            if let Some(url) = newest {
                read(url);
            }
        });
    };

    // Strg+V anywhere while this panel is on screen (text pasting stays untouched).
    let handle = window_event_listener(ev::paste, move |e: web_sys::ClipboardEvent| {
        let files = picked_files(
            e.clipboard_data().and_then(|d| d.files()),
            create_in.is_some(),
        );
        if !files.is_empty() {
            e.prevent_default();
            add_files(files);
        }
    });
    on_cleanup(move || handle.remove());

    let remove = move |i: usize| {
        images.update(|v| {
            if i < v.len() {
                v.remove(i);
            }
        });
        status.set(Status::Idle);
        if let Some(cb) = on_change {
            cb.run(());
        }
    };
    let busy = move || matches!(status.get(), Status::Busy(..));
    let create_all = move || {
        let area = create_in.and_then(|a| a.get_untracked());
        let imgs = images.get_untracked();
        let list = found.get_untracked();
        let mut n = 0;
        for (b, on) in list {
            if !on {
                continue;
            }
            let title = if b.title.is_empty() {
                "Termin".to_string()
            } else {
                b.title.clone()
            };
            store.add(NewTask {
                title,
                priority: checko_core::Priority::P4,
                area: area.clone(),
                due: b.date,
                time: b.start,
                tags: Vec::new(),
                recurrence: None,
                appointment: Some(true),
                remind: None,
                remind_more: Vec::new(),
                end: b.end,
                room: b.room,
                ready: b.ready,
                tech: b.tech,
                notes: String::new(),
                // only the first one carries the picture, so it is not stored several times
                images: if n == 0 { imgs.clone() } else { Vec::new() },
            });
            n += 1;
        }
        found.set(Vec::new());
        status.set(Status::Done(format!("{n} Termine angelegt.")));
    };

    view! {
        <div
            class="shot-panel"
            class:over=move || over.get()
            on:dragover=move |e| { e.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |e| {
                e.prevent_default();
                over.set(false);
                add_files(picked_files(e.data_transfer().and_then(|d| d.files()), create_in.is_some()));
            }
        >
            <div class="shot-head">
                <span class="shot-title">"Screenshot"</span>
                <button type="button" class="btn btn-outline btn-sm" on:click=move |_| {
                    if let Some(i) = file_input.get() { i.click(); }
                }>
                    "Bild wählen"
                </button>
                {move || {
                    let last = images.with(|v| v.last().cloned());
                    last.map(|url| view! {
                        <button type="button" class="btn btn-outline btn-sm" disabled=busy on:click=move |_| read(url.clone())>
                            "Erneut lesen"
                        </button>
                    })
                }}
                <input
                    node_ref=file_input
                    type="file"
                    accept=if create_in.is_some() { "image/*,application/pdf,.pdf" } else { "image/*" }
                    multiple
                    class="sr-only"
                    tabindex="-1"
                    aria-label="Screenshot auswählen"
                    on:change=move |e| {
                        let input = event_target::<web_sys::HtmlInputElement>(&e);
                        add_files(picked_files(input.files(), create_in.is_some()));
                        input.set_value("");
                    }
                />
            </div>
            <p class="shot-hint">
                {if create_in.is_some() {
                    "Füge ein Bild mit Strg+V ein, zieh ein Bild oder den Tagesplan (PDF) hierher oder wähle eine Datei. Raum, Uhrzeit und Technik werden daraus gelesen, die Datei bleibt auf deinem Gerät."
                } else {
                    "Füge ein Bild mit Strg+V ein, zieh es hierher oder wähle eine Datei. Raum, Uhrzeit und Technik werden daraus gelesen, das Bild bleibt auf deinem Gerät."
                }}
            </p>
            <div class="shot-thumbs">
                {move || images.get().into_iter().enumerate().map(|(i, url)| {
                    let big = url.clone();
                    view! {
                        <div class="shot-thumb">
                            <button type="button" class="shot-open" aria-label="Bild vergrößern" on:click=move |_| zoom.set(Some(big.clone()))>
                                <img src=url alt="Screenshot zum Termin" />
                            </button>
                            <button type="button" class="shot-remove" aria-label="Bild entfernen" on:click=move |_| remove(i)>"×"</button>
                        </div>
                    }
                }).collect_view()}
            </div>
            <div class="shot-status" role="status" aria-live="polite">
                {move || match status.get() {
                    Status::Idle => view! { <span></span> }.into_any(),
                    Status::Busy(p, label) => view! {
                        <span>{label} " " {format!("{}%", (p * 100.0).round() as u32)}</span>
                        <progress max="1" value=p></progress>
                    }.into_any(),
                    Status::Done(m) => view! { <span class="shot-ok">{m}</span> }.into_any(),
                    Status::Failed(m) => view! { <span class="shot-fail">{m}</span> }.into_any(),
                }}
            </div>
            <Show when=move || !found.with(|f| f.is_empty())>
                <ul class="shot-found">
                    {move || found.get().into_iter().enumerate().map(|(i, (b, on))| view! {
                        <li>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=on
                                    on:change=move |e| {
                                        let v = event_target_checked(&e);
                                        found.update(|f| if let Some(x) = f.get_mut(i) { x.1 = v });
                                    }
                                />
                                <span>{short(&b)}</span>
                            </label>
                        </li>
                    }).collect_view()}
                </ul>
                <button type="button" class="btn btn-primary btn-sm" on:click=move |_| create_all()>
                    "Ausgewählte anlegen"
                </button>
            </Show>
            <Show when=move || zoom.get().is_some()>
                <div
                    class="shot-zoom"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Screenshot"
                    on:click=move |_| zoom.set(None)
                    on:keydown=move |e| if e.key() == "Escape" { e.stop_propagation(); zoom.set(None) }
                >
                    <img src=move || zoom.get().unwrap_or_default() alt="Screenshot in voller Größe" />
                    <button type="button" class="btn btn-primary btn-sm shot-zoom-close" autofocus on:click=move |_| zoom.set(None)>"Schließen"</button>
                </div>
            </Show>
        </div>
    }
}
