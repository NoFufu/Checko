use checko_core::{Freq, Priority, Recurrence, Task, TaskStatus};
use chrono::{Datelike, Duration, NaiveDate, NaiveTime};
use leptos::{ev, prelude::*};

use super::icon::{Glyph, Icon};
use super::remind_picker::RemindPicker;
use super::repeat_picker::RepeatPicker;
use super::task_item::CategoryChip;
use super::ui::alert_dialog::AlertDialog;
use crate::store::Store;
use crate::time::{due_label, long_date, today};
use crate::ui::{priority_class, priority_name};

/// Repeat options shared by tasks and events ("" = none).
pub fn repeat_value(r: Option<Recurrence>) -> &'static str {
    match r.map(|r| (r.freq, r.interval)) {
        Some((Freq::Daily, _)) => "d",
        Some((Freq::Weekly, 2)) => "2w",
        Some((Freq::Weekly, _)) => "w",
        Some((Freq::Monthly, _)) => "m",
        Some((Freq::Yearly, _)) => "y",
        None => "",
    }
}

pub fn repeat_from(v: &str) -> Option<Recurrence> {
    match v {
        "d" => Some(Recurrence::every(Freq::Daily)),
        "w" => Some(Recurrence::every(Freq::Weekly)),
        "2w" => Some(Recurrence {
            freq: Freq::Weekly,
            interval: 2,
            until: None,
            weekdays: 0,
        }),
        "m" => Some(Recurrence::every(Freq::Monthly)),
        "y" => Some(Recurrence::every(Freq::Yearly)),
        _ => None,
    }
}

const PRIORITIES: [Priority; 5] = [
    Priority::P5,
    Priority::P4,
    Priority::P3,
    Priority::P2,
    Priority::P1,
];

/// Side panel with everything about one task (like Microsoft To Do):
/// title, urgency, due date + time with quick moves, categories, steps, notes.
#[component]
pub fn TaskDetail() -> impl IntoView {
    let store = Store::get();
    let task = move || {
        let id = store.detail.get()?;
        store.tasks.with(|ts| {
            ts.iter()
                .find(|t| t.meta.id == id && !t.is_deleted())
                .cloned()
        })
    };
    let close = move || store.detail.set(None);

    let handle = window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape" && store.detail.get_untracked().is_some() {
            store.detail.set(None);
        }
    });
    on_cleanup(move || handle.remove());

    view! {
        <Show when=move || task().is_some()>
            <div class="drawer-backdrop" on:click=move |_| close()></div>
            <aside class="drawer" role="complementary" aria-label="Aufgabe bearbeiten">
                {move || task().map(|t| view! { <DetailBody task=t /> })}
            </aside>
        </Show>
    }
}

#[component]
fn DetailBody(task: Task) -> impl IntoView {
    let confirm_delete = RwSignal::new(false);
    let store = Store::get();
    let id = task.meta.id;
    let done = task.status == TaskStatus::Done;
    let today = today();
    let new_cat = RwSignal::new(String::new());
    let new_step = RwSignal::new(String::new());

    let move_to = move |d: Option<NaiveDate>| {
        let time = store
            .tasks
            .with_untracked(|ts| ts.iter().find(|t| t.meta.id == id).and_then(|t| t.due_time));
        store.set_due(id, d, time);
    };
    let mut next_monday = today + Duration::days(7 - today.weekday().num_days_from_monday() as i64);
    if next_monday == today + Duration::days(1) {
        // on Sundays "next week" should not be the same as "tomorrow"
        next_monday += Duration::days(7);
    }
    let current_due = task.due;
    let current_time = task.due_time;
    let is_appt = task.is_appointment();
    let overdue = !done && current_due.is_some_and(|d| d < today);
    let (when_big, when_small) = match current_due {
        Some(d) => (due_label(d, today), long_date(d)),
        None => (
            "Kein Termin".to_string(),
            "Wähle unten einen Tag".to_string(),
        ),
    };
    let time_text = current_time.map(|t| t.format("%H:%M").to_string());
    let quick = [
        ("Heute", Some(today)),
        ("Morgen", Some(today + Duration::days(1))),
        ("Nächste Woche", Some(next_monday)),
    ];

    let has_extra = task.room.as_deref().is_some_and(|r| !r.is_empty())
        || !task.tech.is_empty()
        || task.ready.is_some()
        || task.end_time.is_some()
        || !task.images.is_empty();
    view! {
        <div class="drawer-head">
            <button
                type="button"
                class="check"
                class:checked=done
                aria-label=if done { "Wieder öffnen" } else { "Als erledigt markieren" }
                on:click=move |_| if done { store.reopen(id) } else { store.complete(id) }
            >
                <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
                    <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
            </button>
            <textarea
                class="drawer-title"
                class:done=done
                rows="1"
                aria-label="Titel"
                prop:value=task.title.clone()
                on:change=move |e| store.rename(id, event_target_value(&e))
                on:keydown=move |e| if e.key() == "Enter" {
                    e.prevent_default();
                    store.rename(id, event_target_value(&e));
                }
            ></textarea>
            <button type="button" class="drawer-close" aria-label="Schließen" title="Schließen (Esc)" on:click=move |_| store.detail.set(None)>
                "✕"
            </button>
        </div>

        // the one thing that matters most: when is it?
        <section class="when-card" class:overdue=overdue class:empty=current_due.is_none()>
            <div class="when-main">
                <span class="when-icon" aria-hidden="true"><Icon glyph=Glyph::Calendar size=20 /></span>
                <span class="min-w-0">
                    <span class="when-big">{when_big}</span>
                    <span class="when-small">{when_small}</span>
                </span>
                {time_text.map(|t| view! { <span class="when-time">{t}</span> })}
            </div>
            <div class="when-quick">
                {quick
                    .into_iter()
                    .map(|(label, d)| {
                        let active = current_due == d;
                        view! {
                            <button type="button" class="when-chip" class:active=active on:click=move |_| move_to(d)>{label}</button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="when-fields">
                <label class="when-field">
                    <span>"Datum"</span>
                    <input
                        type="date"
                        prop:value=current_due.map(|d| d.to_string()).unwrap_or_default()
                        on:change=move |e| store.set_due(id, event_target_value(&e).parse().ok(), current_time)
                    />
                </label>
                <label class="when-field">
                    <span>"Uhrzeit"</span>
                    <input
                        type="time"
                        prop:value=current_time.map(|t| t.format("%H:%M").to_string()).unwrap_or_default()
                        on:change=move |e| {
                            let t = NaiveTime::parse_from_str(&event_target_value(&e), "%H:%M").ok();
                            store.set_due(id, current_due.or(Some(today)), t);
                        }
                    />
                </label>
            </div>
            {current_due.is_some().then(|| view! {
                <button type="button" class="when-clear" on:click=move |_| move_to(None)>"Termin entfernen"</button>
            })}
        </section>

        // compact settings list
        <div class="detail-list">
            <div class="detail-row">
                <span class="detail-label">"Anzeigen als"</span>
                <div class="seg-mini" role="radiogroup" aria-label="Anzeigen als">
                    {[("To-do", false), ("Termin", true)]
                        .into_iter()
                        .map(|(label, value)| {
                            let active = is_appt == value;
                            view! {
                                <button
                                    type="button"
                                    role="radio"
                                    aria-checked=active.to_string()
                                    class:active=active
                                    on:click=move |_| store.edit(id, |t| {
                                        t.appointment = Some(value);
                                        if value && t.due.is_none() {
                                            t.due = Some(today);
                                        }
                                        t.meta.updated_at = crate::time::now();
                                    })
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="detail-row">
                <span class="detail-label">"Dringlichkeit"</span>
                <div class="urgency-dots" role="radiogroup" aria-label="Dringlichkeit">
                    {PRIORITIES
                        .iter()
                        .map(|p| {
                            let p = *p;
                            let active = task.priority == p;
                            view! {
                                <button
                                    type="button"
                                    role="radio"
                                    aria-checked=active.to_string()
                                    aria-label=priority_name(p)
                                    title=priority_name(p)
                                    class="urgency-dot"
                                    class:active=active
                                    on:click=move |_| store.set_priority(id, p)
                                >
                                    <span class=priority_class(p)></span>
                                </button>
                            }
                        })
                        .collect_view()}
                    <span class="urgency-name">{priority_name(task.priority)}</span>
                </div>
            </div>
            <div class="detail-row">
                <span class="detail-label">"Wiederholen"</span>
                {
                    let rec = RwSignal::new(task.recurrence);
                    view! {
                        <RepeatPicker
                            class="detail-select"
                            value=rec
                            on_change=Callback::new(move |r: Option<Recurrence>| {
                                rec.set(r);
                                store.edit(id, |t| {
                                    t.recurrence = r;
                                    if r.is_some() && t.due.is_none() {
                                        t.due = Some(today);
                                    }
                                    t.meta.updated_at = crate::time::now();
                                });
                            })
                        />
                    }
                }
            </div>
            <div class="detail-row detail-row-wrap">
                <span class="detail-label">"Erinnerung"</span>
                <RemindPicker
                    value=checko_core::all_reminds(task.remind, &task.remind_more)
                    on_change=Callback::new(move |list: Vec<u32>| store.edit(id, |t| {
                        (t.remind, t.remind_more) = checko_core::split_reminds(&list);
                        if t.remind.is_some() && t.due.is_none() {
                            t.due = Some(today);
                        }
                        t.meta.updated_at = crate::time::now();
                    }))
                />
            </div>
            <div class="detail-row detail-row-wrap">
                <span class="detail-label">"Kategorie"</span>
                <div class="cat-editor">
                    {task
                        .categories()
                        .into_iter()
                        .map(|c| {
                            let name = c.to_string();
                            let rm = name.clone();
                            view! {
                                <span class="cat-chip-edit">
                                    <CategoryChip name=name.clone() />
                                    <button type="button" class="cat-remove" aria-label=format!("{name} entfernen") on:click=move |_| store.remove_category(id, &rm)>
                                        "×"
                                    </button>
                                </span>
                            }
                        })
                        .collect_view()}
                    <form class="cat-add" on:submit=move |e| {
                        e.prevent_default();
                        store.add_category(id, &new_cat.get_untracked());
                        new_cat.set(String::new());
                    }>
                        <input list="checko-categories" placeholder="+ Neu" aria-label="Kategorie hinzufügen" bind:value=new_cat
                            on:blur=move |_| {
                                let v = new_cat.get_untracked();
                                if !v.trim().is_empty() {
                                    store.add_category(id, &v);
                                    new_cat.set(String::new());
                                }
                            } />
                        <datalist id="checko-categories">
                            {move || store.areas().into_iter().map(|a| view! { <option value=a></option> }).collect_view()}
                        </datalist>
                    </form>
                </div>
            </div>
        </div>

        <section class="drawer-section">
            <h3 class="drawer-label">
                "Schritte"
                {let (d, n) = task.step_progress(); (n > 0).then(|| format!(" · {d}/{n}"))}
            </h3>
            <ul class="steps">
                {task
                    .steps
                    .iter()
                    .map(|s| {
                        let sid = s.id;
                        view! {
                            <li class="step" class:done=s.done>
                                <input
                                    type="checkbox"
                                    prop:checked=s.done
                                    aria-label=format!("Schritt „{}“ erledigt", s.text)
                                    on:change=move |_| store.edit(id, |t| t.toggle_step(sid, crate::time::now()))
                                />
                                <span class="flex-1">{s.text.clone()}</span>
                                <button type="button" class="cat-remove" aria-label="Schritt löschen" on:click=move |_| store.edit(id, |t| t.remove_step(sid, crate::time::now()))>
                                    "×"
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <form class="step-add" on:submit=move |e| {
                e.prevent_default();
                let text = new_step.get_untracked();
                store.edit(id, |t| t.add_step(&text, crate::time::now()));
                new_step.set(String::new());
            }>
                <Icon glyph=Glyph::Add size=16 />
                <input placeholder="Schritt hinzufügen" aria-label="Schritt hinzufügen" bind:value=new_step
                    on:blur=move |_| {
                        let text = new_step.get_untracked();
                        if !text.trim().is_empty() {
                            store.edit(id, |t| t.add_step(&text, crate::time::now()));
                            new_step.set(String::new());
                        }
                    } />
            </form>
        </section>

        <details class="drawer-more" open=has_extra>
        <summary>"Raum, Technik, Screenshot"</summary>
        {(is_appt || task.room.is_some() || !task.tech.is_empty()).then(|| {
            let ready = task.ready.map(|t| t.format("%H:%M").to_string()).unwrap_or_default();
            let end = task.end_time.map(|t| t.format("%H:%M").to_string()).unwrap_or_default();
            view! {
                <section class="drawer-section">
                    <h3 class="drawer-label">"Raum und Technik"</h3>
                    <div class="tech-fields">
                        <label class="add-field">
                            <span>"Raum"</span>
                            <input
                                type="text"
                                placeholder="z. B. 144"
                                prop:value=task.room.clone().unwrap_or_default()
                                on:change=move |e| {
                                    let v = event_target_value(&e).trim().to_string();
                                    store.edit(id, |t| { t.room = Some(v).filter(|v| !v.is_empty()); t.meta.updated_at = crate::time::now(); });
                                }
                            />
                        </label>
                        <label class="add-field">
                            <span>"Ende"</span>
                            <input
                                type="time"
                                prop:value=end
                                on:change=move |e| {
                                    let v = chrono::NaiveTime::parse_from_str(&event_target_value(&e), "%H:%M").ok();
                                    store.edit(id, |t| { t.end_time = v.filter(|e| t.due_time.is_some_and(|s| *e > s)); t.meta.updated_at = crate::time::now(); });
                                }
                            />
                        </label>
                        <label class="add-field">
                            <span>"Technik bereit um"</span>
                            <input
                                type="time"
                                prop:value=ready
                                on:change=move |e| {
                                    let v = chrono::NaiveTime::parse_from_str(&event_target_value(&e), "%H:%M").ok();
                                    store.edit(id, |t| { t.ready = v; t.meta.updated_at = crate::time::now(); });
                                }
                            />
                        </label>
                        <label class="add-field add-wide">
                            <span>"Technik (eine pro Zeile)"</span>
                            <textarea
                                rows="3"
                                placeholder="z. B. Stiller Alarm"
                                prop:value=task.tech.join("\n")
                                on:change=move |e| {
                                    let v: Vec<String> = event_target_value(&e).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                                    store.edit(id, |t| { t.tech = v; t.meta.updated_at = crate::time::now(); });
                                }
                            ></textarea>
                        </label>
                    </div>
                    <Show when=move || store.in_work()>
                        <button
                            type="button"
                            class="btn btn-outline btn-sm"
                            on:click=move |_| {
                                let Some(t) = store.tasks.with_untracked(|ts| ts.iter().find(|t| t.meta.id == id).cloned()) else { return };
                                let Some(room) = t.room.clone().filter(|r| !r.trim().is_empty()) else {
                                    store.notify("Trag zuerst einen Raum ein.", None);
                                    return;
                                };
                                if t.tech.is_empty() {
                                    store.notify("Trag zuerst die Technik ein.", None);
                                    return;
                                }
                                let room = store.profile.with_untracked(|p| p.match_tech_room(&room));
                                let day = t.due.map(|d| format!("{}: ", d.format("%d.%m.%Y"))).unwrap_or_default();
                                store.add_tech(&room, &format!("{day}{}", t.tech.join(", ")));
                                store.notify(format!("Im Technik-Protokoll für Raum {room} eingetragen"), None);
                            }
                        >
                            "Ins Technik-Protokoll"
                        </button>
                    </Show>
                </section>
            }
        })}

        <section class="drawer-section">
            <ShotSection id=id images=task.images.clone() />
        </section>
        </details>

        <section class="drawer-section">
            <h3 class="drawer-label">"Notizen"</h3>
            <textarea
                class="note-body drawer-notes"
                placeholder="Details, Links, Telefonnummern …"
                aria-label="Notizen zur Aufgabe"
                prop:value=task.notes.clone()
                on:change=move |e| {
                    let v = event_target_value(&e);
                    store.edit(id, |t| { t.notes = v; t.meta.updated_at = crate::time::now(); });
                }
            ></textarea>
        </section>

        <div class="drawer-foot">
            <span class="text-sm text-muted">
                {format!("Erstellt am {}", task.meta.created_at.format("%d.%m.%Y"))}
            </span>
            <button
                type="button"
                class="btn btn-outline btn-sm"
                aria-pressed=move || store.tasks.with(|ts| ts.iter().any(|t| t.meta.id == id && t.in_my_day(crate::time::today()))).to_string()
                on:click=move |_| store.toggle_my_day(id)
            >
                <Icon glyph=Glyph::Sun size=14 />
                {move || if store.tasks.with(|ts| ts.iter().any(|t| t.meta.id == id && t.in_my_day(crate::time::today()))) { "Aus Heute entfernen" } else { "Zu Heute hinzufügen" }}
            </button>
            <button type="button" class="btn btn-outline btn-sm" on:click=move |_| store.task_to_event(id)>
                <Icon glyph=Glyph::Calendar size=14 />
                "In Termin umwandeln"
            </button>
            <button type="button" class="btn btn-outline btn-sm" on:click=move |_| confirm_delete.set(true)>
                <Icon glyph=Glyph::Trash size=14 />
                "Löschen"
            </button>
            <AlertDialog
                open=confirm_delete
                title="Aufgabe löschen?"
                description="Sie landet im Papierkorb. Dort kannst du sie wiederherstellen."
                confirm_label="In den Papierkorb"
                on_confirm=Callback::new(move |_| { store.trash(id); store.detail.set(None); })
            />
        </div>
    }
}

/// Detail panel for a calendar event (same look as the task panel).
#[component]
pub fn EventDetail() -> impl IntoView {
    let store = Store::get();
    let event = move || {
        let id = store.event_detail.get()?;
        store.events.with(|es| {
            es.iter()
                .find(|e| e.meta.id == id && e.meta.deleted_at.is_none())
                .cloned()
        })
    };
    let close = move || store.event_detail.set(None);
    let handle = window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape" && store.event_detail.get_untracked().is_some() {
            store.event_detail.set(None);
        }
    });
    on_cleanup(move || handle.remove());
    view! {
        <Show when=move || event().is_some()>
            <div class="drawer-backdrop" on:click=move |_| close()></div>
            <aside class="drawer" role="complementary" aria-label="Termin bearbeiten">
                {move || event().map(|e| view! { <EventBody event=e /> })}
            </aside>
        </Show>
    }
}

#[component]
fn EventBody(event: checko_core::Event) -> impl IntoView {
    let confirm_delete = RwSignal::new(false);
    let store = Store::get();
    let id = event.meta.id;
    let today = today();
    let date = event.date;
    let start = event.start;
    let end = event.end;
    let time_text = match (start, end) {
        (Some(s), Some(e)) => Some(format!("{}–{}", s.format("%H:%M"), e.format("%H:%M"))),
        (Some(s), None) => Some(s.format("%H:%M").to_string()),
        _ => None,
    };
    let parse_time = |v: String| NaiveTime::parse_from_str(&v, "%H:%M").ok();
    let category = event.category.clone().unwrap_or_default();
    let category_keep = category.clone();
    view! {
        <div class="drawer-head">
            <span class="event-mark" aria-hidden="true"><Icon glyph=Glyph::Calendar size=16 /></span>
            <textarea
                class="drawer-title"
                rows="1"
                aria-label="Titel"
                prop:value=event.title.clone()
                on:change=move |e| { let v = event_target_value(&e); store.edit_event(id, |ev| ev.title = v.trim().to_string()); }
                on:keydown=move |e| if e.key() == "Enter" { e.prevent_default(); let v = event_target_value(&e); store.edit_event(id, |ev| ev.title = v.trim().to_string()); }
            ></textarea>
            <button type="button" class="drawer-close" aria-label="Schließen" title="Schließen (Esc)" on:click=move |_| store.event_detail.set(None)>"✕"</button>
        </div>

        <section class="when-card">
            <div class="when-main">
                <span class="when-icon" aria-hidden="true"><Icon glyph=Glyph::Calendar size=20 /></span>
                <span class="min-w-0">
                    <span class="when-big">{due_label(date, today)}</span>
                    <span class="when-small">{long_date(date)}</span>
                </span>
                {time_text.map(|t| view! { <span class="when-time">{t}</span> })}
            </div>
            <div class="when-fields when-fields-3">
                <label class="when-field">
                    <span>"Datum"</span>
                    <input type="date" prop:value=date.to_string()
                        on:change=move |e| if let Ok(d) = event_target_value(&e).parse() { store.edit_event(id, |ev| ev.date = d) } />
                </label>
                <label class="when-field">
                    <span>"Von"</span>
                    <input type="time" prop:value=start.map(|t| t.format("%H:%M").to_string()).unwrap_or_default()
                        on:change=move |e| { let t = parse_time(event_target_value(&e)); store.edit_event(id, |ev| ev.start = t) } />
                </label>
                <label class="when-field">
                    <span>"Bis"</span>
                    <input type="time" prop:value=end.map(|t| t.format("%H:%M").to_string()).unwrap_or_default()
                        on:change=move |e| { let t = parse_time(event_target_value(&e)); store.edit_event(id, |ev| ev.end = t) } />
                </label>
            </div>
        </section>

        <div class="detail-list">
            <div class="detail-row">
                <span class="detail-label">"Wiederholen"</span>
                {
                    let rec = RwSignal::new(event.recurrence);
                    view! {
                        <RepeatPicker
                            class="detail-select"
                            value=rec
                            on_change=Callback::new(move |r: Option<Recurrence>| {
                                rec.set(r);
                                store.edit_event(id, |ev| ev.recurrence = r);
                            })
                        />
                    }
                }
            </div>
            <div class="detail-row detail-row-wrap">
                <span class="detail-label">"Erinnerung"</span>
                <RemindPicker
                    value=checko_core::all_reminds(event.remind, &event.remind_more)
                    on_change=Callback::new(move |list: Vec<u32>| store.edit_event(id, |ev| (ev.remind, ev.remind_more) = checko_core::split_reminds(&list)))
                />
            </div>
            <label class="detail-row">
                <span class="detail-label">"Kategorie"</span>
                <select class="detail-select" prop:value=category
                    on:change=move |e| { let v = event_target_value(&e); store.edit_event(id, |ev| ev.category = Some(v).filter(|v| !v.is_empty())) }>
                    <option value="">"Keine"</option>
                    {move || store.category_choices(&category_keep).into_iter().map(|(a, child)| {
                        let label = if child { format!("\u{a0}\u{a0}↳ {a}") } else { a.clone() };
                        view! { <option value=a>{label}</option> }
                    }).collect_view()}
                </select>
            </label>
        </div>

        <section class="drawer-section">
            <h3 class="drawer-label">"Notizen"</h3>
            <textarea
                class="note-body drawer-notes"
                placeholder="Ort, Link, Details …"
                aria-label="Notizen zum Termin"
                prop:value=event.notes.clone()
                on:change=move |e| { let v = event_target_value(&e); store.edit_event(id, |ev| ev.notes = v) }
            ></textarea>
        </section>

        <div class="drawer-foot">
            <span class="text-sm text-muted">
                {event.recurrence.is_some().then_some("Serie: Änderungen gelten für alle Termine.")}
            </span>
            <button type="button" class="btn btn-outline btn-sm" on:click=move |_| store.event_to_task(id)>
                <Icon glyph=Glyph::Tasks size=14 />
                "In Aufgabe umwandeln"
            </button>
            <button type="button" class="btn btn-outline btn-sm" on:click=move |_| confirm_delete.set(true)>
                <Icon glyph=Glyph::Trash size=14 />
                "Löschen"
            </button>
            <AlertDialog
                open=confirm_delete
                title="Termin löschen?"
                description="Du kannst das direkt danach noch rückgängig machen."
                confirm_label="Termin löschen"
                on_confirm=Callback::new(move |_| { store.delete_event(id); store.event_detail.set(None); })
            />
        </div>
    }
}

/// Screenshots of a task in the detail view. A picture that is read fills empty
/// fields (room, end, technik) and adds the technik lines it found; the title and
/// the date stay as they are.
#[component]
fn ShotSection(id: uuid::Uuid, images: Vec<String>) -> impl IntoView {
    let store = Store::get();
    let imgs = RwSignal::new(images);
    let on_change = Callback::new(move |_| {
        let v = imgs.get_untracked();
        store.edit(id, |t| {
            t.images = v;
            t.meta.updated_at = crate::time::now();
        });
    });
    let on_read = Callback::new(move |b: checko_core::Booking| {
        store.edit(id, |t| {
            if t.room.is_none() {
                t.room = b.room.clone();
            }
            if t.ready.is_none() {
                t.ready = b.ready;
            }
            if t.end_time.is_none() {
                t.end_time = b.end.filter(|e| t.due_time.is_some_and(|s| *e > s));
            }
            for line in &b.tech {
                if !t.tech.contains(line) {
                    t.tech.push(line.clone());
                }
            }
            t.meta.updated_at = crate::time::now();
        });
        store.notify(
            "Aus dem Bild übernommen. Bitte prüfe Raum und Technik.",
            None,
        );
    });
    view! { <crate::components::shot_panel::ShotPanel images=imgs on_read=on_read on_change=on_change /> }
}
