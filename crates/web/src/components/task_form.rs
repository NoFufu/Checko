use checko_core::{parse_quick_add, Freq, Priority, Recurrence, TokenKind};
use chrono::NaiveTime;

use crate::ui::{priority_class, priority_name};
use leptos::{html, prelude::*};

use super::icon::{Glyph, Icon};
use super::remind_picker::RemindPicker;
use super::repeat_picker::RepeatPicker;
use super::shot_panel::ShotPanel;
use super::time_quick::TimeQuick;
use crate::store::{NewTask, Store};
use crate::time::{due_label, today};

fn parse_priority(v: &str) -> Priority {
    match v {
        "1" => Priority::P1,
        "2" => Priority::P2,
        "3" => Priority::P3,
        "5" => Priority::P5,
        _ => Priority::P4,
    }
}

/// Add-task form. Typing "morgen 14:00 #arbeit !1" fills date, time, area and
/// priority automatically; the selects are a fallback for mouse users.
/// `due_today` pre-fills the date with today (used on the Today page).
#[component]
pub fn TaskForm(
    #[prop(optional)] due_today: bool,
    #[prop(optional)] autofocus: bool,
    #[prop(optional, into)] area: Signal<Option<String>>,
    /// Called after a task was added (e.g. to close a dialog).
    #[prop(optional)]
    on_added: Option<Callback<()>>,
    /// Share the typed text with the parent (the Strg+K dialog searches with it).
    #[prop(optional)]
    text: Option<RwSignal<String>>,
    /// Show every option (date, time, repeat, category, urgency, kind) right away.
    #[prop(optional)]
    full: bool,
) -> impl IntoView {
    let store = Store::get();
    let input = NodeRef::<html::Input>::new();
    let title = text.unwrap_or_else(|| RwSignal::new(String::new()));
    let priority = RwSignal::new("4".to_string());
    let area_sel = RwSignal::new(String::new());
    let default_due = move || {
        if due_today {
            today().to_string()
        } else {
            String::new()
        }
    };
    let due = RwSignal::new(default_due());
    let time = RwSignal::new(String::new());
    let repeat = RwSignal::new(None::<Recurrence>);
    let kind = RwSignal::new(None::<bool>);
    let remind = RwSignal::new(Vec::<u32>::new());
    let end = RwSignal::new(String::new());
    let room = RwSignal::new(String::new());
    let ready = RwSignal::new(String::new());
    let tech = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let images = RwSignal::new(Vec::<String>::new());
    // "Mehr": Screenshot, Ende, Raum, Technik, Notizen. Opens by itself once something is filled in.
    let more = RwSignal::new(false);
    Effect::new(move |_| {
        if !room.get().is_empty()
            || !tech.get().is_empty()
            || !ready.get().is_empty()
            || !end.get().is_empty()
            || !notes.get().is_empty()
            || !images.get().is_empty()
        {
            more.set(true);
        }
    });
    // Values read from a screenshot fill the fields; the user checks them before saving.
    let on_read = Callback::new(move |b: checko_core::Booking| {
        if title.get_untracked().trim().is_empty() && !b.title.is_empty() {
            title.set(b.title.clone());
        }
        if let Some(d) = b.date {
            due.set(d.to_string());
        }
        if let Some(t) = b.start {
            time.set(t.format("%H:%M").to_string());
        }
        if let Some(t) = b.end {
            end.set(t.format("%H:%M").to_string());
        }
        if let Some(r) = b.room {
            room.set(r);
        }
        if let Some(t) = b.ready {
            ready.set(t.format("%H:%M").to_string());
        }
        if !b.tech.is_empty() {
            tech.set(b.tech.join("\n"));
        }
        // a booking with a time is an appointment
        if b.start.is_some() {
            kind.set(Some(true));
        }
    });
    // A day picked in the calendar (double-click) pre-fills the date.
    if full {
        Effect::new(move |_| {
            if let Some(d) = store.quick_add_date.get() {
                due.set(d.to_string());
            }
            // a time slot picked in the week / day view
            if let Some(t) = store.quick_add_time.get() {
                time.set(t.format("%H:%M").to_string());
            }
            // several days picked: every day until the last one
            if store.quick_add_until.get().is_some() {
                repeat.set(Some(Recurrence::every(Freq::Daily)));
            }
        });
    }
    // Follow the page filter: adding while "Arbeit" is selected files it under Arbeit.
    Effect::new(move |_| area_sel.set(area.get().unwrap_or_default()));

    // `autofocus` alone is ignored by browsers once something else has focus
    // (e.g. the button that opened the dialog), so focus explicitly.
    if autofocus {
        Effect::new(move |_| {
            if let Some(el) = input.get() {
                let _ = el.focus();
            }
        });
    }

    let areas = Memo::new(move |_| store.areas());
    let parsed = Memo::new(move |_| areas.with(|a| parse_quick_add(&title.get(), today(), a)));
    let placeholder = if due_today {
        "Neue Aufgabe für heute …"
    } else {
        "Neue Aufgabe …"
    };

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if title.get_untracked().trim().is_empty() {
            return;
        }
        let p = parsed.get_untracked();
        let (first_remind, more_reminds) = checko_core::split_reminds(&remind.get_untracked());
        store.add(NewTask {
            title: p.title,
            priority: p
                .priority
                .unwrap_or_else(|| parse_priority(&priority.get_untracked())),
            area: p
                .area
                .or_else(|| Some(area_sel.get_untracked()).filter(|a| !a.is_empty())),
            due: p.due.or_else(|| due.get_untracked().parse().ok()),
            time: p
                .time
                .or_else(|| NaiveTime::parse_from_str(&time.get_untracked(), "%H:%M").ok()),
            tags: p.tags,
            recurrence: p
                .recurrence
                .or_else(|| repeat.get_untracked())
                .map(|mut r| {
                    if full && r.until.is_none() {
                        r.until = store.quick_add_until.get_untracked();
                    }
                    r
                }),
            appointment: kind.get_untracked(),
            remind: first_remind,
            remind_more: more_reminds,
            end: NaiveTime::parse_from_str(&end.get_untracked(), "%H:%M").ok(),
            room: Some(room.get_untracked()).filter(|r| !r.trim().is_empty()),
            ready: NaiveTime::parse_from_str(&ready.get_untracked(), "%H:%M").ok(),
            tech: tech
                .get_untracked()
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect(),
            notes: notes.get_untracked().trim().to_string(),
            images: images.get_untracked(),
        });
        end.set(String::new());
        room.set(String::new());
        ready.set(String::new());
        tech.set(String::new());
        notes.set(String::new());
        images.set(Vec::new());
        remind.set(Vec::new());
        title.set(String::new());
        time.set(String::new());
        repeat.set(None);
        kind.set(None);
        priority.set("4".into());
        area_sel.set(area.get_untracked().unwrap_or_default());
        due.set(default_due());
        if let Some(cb) = on_added {
            cb.run(());
        } else if let Some(el) = input.get() {
            let _ = el.focus();
        }
    };

    // Chips that show what was recognised, e.g. "📅 Morgen · 14:00".
    let preview = move || {
        let p = parsed.get();
        let today = today();
        let mut chips = Vec::new();
        if let Some(d) = p.due {
            let mut label = due_label(d, today);
            if let Some(t) = p.time {
                label.push_str(&format!(" · {}", t.format("%H:%M")));
            }
            chips.push((Glyph::Calendar, label, "chip-date"));
        }
        if let Some(r) = p.recurrence {
            chips.push((Glyph::Repeat, r.label(), "chip-date"));
        }
        if let Some(pr) = p.priority {
            chips.push((Glyph::Level, priority_name(pr).to_string(), "chip-prio"));
        }
        if let Some(a) = p.area.clone() {
            chips.push((Glyph::Pin, format!("Kategorie: {a}"), "chip-area"));
        }
        for t in &p.tags {
            chips.push((Glyph::Notes, format!("#{t}"), "chip-tag"));
        }
        chips
    };
    let has_tokens = move || !title.get().trim().is_empty();
    // automatic kind: with a time it becomes an appointment
    let eff_time = move || {
        parsed
            .with(|p| p.time)
            .or_else(|| NaiveTime::parse_from_str(&time.get(), "%H:%M").ok())
    };
    let is_appt = move || kind.get().unwrap_or_else(|| eff_time().is_some());
    let kind_label = move || {
        if is_appt() {
            match eff_time() {
                Some(t) => format!("Termin · {}", t.format("%H:%M")),
                None => "Termin".to_string(),
            }
        } else {
            "Aufgabe".to_string()
        }
    };
    let recognised_words = move || {
        parsed.with(|p| {
            p.tokens
                .iter()
                .filter(|t| t.kind != TokenKind::Tag)
                .map(|t| t.text.clone())
                .collect::<Vec<_>>()
                .join(", ")
        })
    };

    view! {
        <form class="task-form" on:submit=submit>
            <div class="quick-add">
                <Icon glyph=Glyph::Add size=18 />
                <input
                    node_ref=input
                    type="text"
                    aria-label="Neue Aufgabe"
                    aria-describedby="quick-add-hint"
                    placeholder=placeholder
                    autofocus=autofocus
                    bind:value=title
                />
                <kbd>"Enter"</kbd>
            </div>
            <Show
                when=has_tokens
            >
                <div id="quick-add-hint" class="parse-preview" aria-live="polite">
                    <span class="parse-title">
                        {move || parsed.with(|p| p.title.clone())}
                    </span>
                    {move || preview()
                        .into_iter()
                        .map(|(g, label, class)| view! {
                            <span class=format!("parse-chip {class}")>
                                <Icon glyph=g size=13 />
                                {label}
                            </span>
                        })
                        .collect_view()}
                    <span class="parse-chip chip-kind">
                        <Icon glyph=Glyph::Tasks size=13 />
                        <strong>{kind_label}</strong>
                        <button
                            type="button"
                            class="kind-switch"
                            on:click=move |_| kind.set(Some(!is_appt()))
                        >
                            {move || if is_appt() { "Als Aufgabe speichern" } else { "Als Termin speichern" }}
                        </button>
                    </span>
                    <span class="sr-only">"Wird gespeichert als " {kind_label} ". Erkannt: " {recognised_words}</span>
                </div>
            </Show>
            {full.then(|| {
                view! {
                    <div class="add-options">
                        <label class="add-field">
                            <span>"Datum"</span>
                            <input type="date" bind:value=due />
                        </label>
                        <label class="add-field">
                            <span>"Uhrzeit"</span>
                            <input type="time" bind:value=time />
                            <TimeQuick value=time />
                        </label>
                        <label class="add-field">
                            <span>"Kategorie"</span>
                            <select bind:value=area_sel>
                                <option value="">"Keine"</option>
                                <CategoryOptions current=area_sel />
                            </select>
                        </label>
                        <div class="add-field">
                            <span>
                                "Wiederholen"
                                {move || store.quick_add_until.get().filter(|_| full).map(|u| format!(" · bis {}", u.format("%d.%m.")))}
                            </span>
                            <RepeatPicker value=repeat on_change=Callback::new(move |r| repeat.set(r)) />
                        </div>
                        <div class="add-field">
                            <span>"Erinnerung"</span>
                            <RemindPicker value=remind on_change=Callback::new(move |v| remind.set(v)) />
                        </div>
                        <div class="add-field">
                            <span>"Dringlichkeit"</span>
                            <div class="urgency-dots" role="radiogroup" aria-label="Dringlichkeit">
                                {[("5", Priority::P5), ("4", Priority::P4), ("3", Priority::P3), ("2", Priority::P2), ("1", Priority::P1)]
                                    .into_iter()
                                    .map(|(v, p)| {
                                        let active = move || priority.get() == v;
                                        view! {
                                            <button
                                                type="button"
                                                role="radio"
                                                class="urgency-dot"
                                                class:active=active
                                                aria-checked=move || active().to_string()
                                                aria-label=priority_name(p)
                                                title=priority_name(p)
                                                on:click=move |_| priority.set(v.to_string())
                                            >
                                                <span class=priority_class(p)></span>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                        <div class="add-field">
                            <span>"Anzeigen als"</span>
                            <div class="seg-mini" role="radiogroup" aria-label="Anzeigen als">
                                {[("To-do", false), ("Termin", true)]
                                    .into_iter()
                                    .map(|(label, value)| {
                                        let active = move || is_appt() == value;
                                        view! {
                                            <button
                                                type="button"
                                                role="radio"
                                                class:active=active
                                                aria-checked=move || active().to_string()
                                                on:click=move |_| kind.set(Some(value))
                                            >
                                                {label}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                        <div class="add-field add-wide">
                            <button type="button" class="more-toggle" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                                {move || if more.get() { "Weniger" } else { "Mehr: Screenshot, Ende, Raum, Technik, Notizen" }}
                            </button>
                        </div>
                        <Show when=move || more.get()>
                        <div class="add-field add-wide">
                            <ShotPanel images=images on_read=on_read create_in=Signal::derive(move || Some(area_sel.get()).filter(|a| !a.is_empty())) />
                        </div>
                        <label class="add-field">
                            <span>"Ende (optional)"</span>
                            <input type="time" bind:value=end />
                        </label>
                        <label class="add-field">
                            <span>"Raum"</span>
                            <input type="text" placeholder="z. B. 144" bind:value=room />
                        </label>
                        <label class="add-field">
                            <span>"Technik bereit um"</span>
                            <input type="time" bind:value=ready />
                        </label>
                        <label class="add-field add-wide">
                            <span>"Technik (eine pro Zeile)"</span>
                            <textarea rows="3" placeholder="z. B. Stiller Alarm" bind:value=tech></textarea>
                        </label>
                        <label class="add-field add-wide">
                            <span>"Notizen"</span>
                            <textarea rows="2" bind:value=notes></textarea>
                        </label>
                        </Show>
                        <button type="submit" class="btn btn-primary add-submit" disabled=move || title.get().trim().is_empty()>
                            "Hinzufügen"
                        </button>
                    </div>
                }
            })}
            <div class="task-form-options" class:collapsed=move || full || title.get().trim().is_empty()>
                <label class="field">
                    <span class="sr-only">"Dringlichkeit"</span>
                    <select bind:value=priority aria-label="Dringlichkeit">
                        <option value="1">"🔴 Dringend"</option>
                        <option value="2">"🟠 Hoch"</option>
                        <option value="3">"🟡 Mittel"</option>
                        <option value="4">"⚪ Normal"</option>
                        <option value="5">"🟢 Kein Druck"</option>
                    </select>
                </label>
                <label class="field">
                    <span class="sr-only">"Kategorie"</span>
                    <select bind:value=area_sel aria-label="Kategorie">
                        <option value="">"Keine Kategorie"</option>
                        <CategoryOptions current=area_sel />
                    </select>
                </label>
                <label class="field">
                    <span class="sr-only">"Fällig am"</span>
                    <input type="date" aria-label="Fällig am" bind:value=due />
                </label>
                <button type="submit" class="btn btn-primary" disabled=move || title.get().trim().is_empty()>
                    "Hinzufügen"
                </button>
            </div>
        </form>
    }
}

/// `<option>`s for a category select: only the current Bereich, Überkategorie
/// first, subcategories indented below it.
#[component]
pub fn CategoryOptions(current: RwSignal<String>) -> impl IntoView {
    let store = Store::get();
    view! {
        {move || {
            let keep = current.get_untracked();
            store
                .category_choices(&keep)
                .into_iter()
                .map(|(name, child)| {
                    let label = if child { format!("\u{a0}\u{a0}↳ {name}") } else { name.clone() };
                    view! { <option value=name>{label}</option> }
                })
                .collect_view()
        }}
    }
}
