//! "Wiederholen": Auswahl (täglich, wöchentlich …) plus Wochentag‑Leiste (Toggle Group aus Rust/UI).

use checko_core::{Freq, Recurrence, WEEKDAY_SHORT};
use chrono::Datelike;
use leptos::prelude::*;

use super::task_detail::{repeat_from, repeat_value};
use super::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use crate::time::today;

const WEEKDAY_LONG: [&str; 7] = [
    "Montag",
    "Dienstag",
    "Mittwoch",
    "Donnerstag",
    "Freitag",
    "Samstag",
    "Sonntag",
];

/// Select + weekday row. `class` styles the select.
#[component]
pub fn RepeatPicker(
    #[prop(into)] value: Signal<Option<Recurrence>>,
    on_change: Callback<Option<Recurrence>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let has_days = move || value.get().is_some_and(|r| !r.weekday_list().is_empty());
    let select_value = move || {
        if has_days() {
            "days"
        } else {
            repeat_value(value.get())
        }
    };
    // Keep the end date when the rule changes.
    let with_until = move |r: Option<Recurrence>| {
        r.map(|mut r| {
            r.until = value.get_untracked().and_then(|v| v.until);
            r
        })
    };
    let on_select = move |e: leptos::ev::Event| {
        let v = event_target_value(&e);
        let r = if v == "days" {
            let bit = 1u8 << today().weekday().num_days_from_monday();
            Some(Recurrence {
                weekdays: bit,
                ..Recurrence::every(Freq::Weekly)
            })
        } else {
            repeat_from(&v)
        };
        on_change.run(with_until(r));
    };
    let toggle = move |i: u32| {
        if let Some(mut r) = value.get_untracked() {
            r.weekdays ^= 1 << i;
            on_change.run(Some(r));
        }
    };

    view! {
        <select class=class prop:value=select_value on:change=on_select>
            <option value="">"Nie"</option>
            <option value="d">"Jeden Tag"</option>
            <option value="w">"Jede Woche"</option>
            <option value="2w">"Alle 2 Wochen"</option>
            <option value="days">"Bestimmte Wochentage"</option>
            <option value="m">"Jeden Monat"</option>
            <option value="y">"Jedes Jahr"</option>
        </select>
        <Show when=has_days>
            <div class="weekday-row" role="group" aria-label="Wochentage">
                <ToggleGroup class="w-full">
                    {(0..7u32)
                        .map(|i| {
                            view! {
                                <ToggleGroupItem
                                    title=WEEKDAY_LONG[i as usize]
                                    class="px-0"
                                    pressed=Signal::derive(move || {
                                        value.get().is_some_and(|r| r.weekdays & (1 << i) != 0)
                                    })
                                    on_click=Callback::new(move |()| toggle(i))
                                >
                                    {WEEKDAY_SHORT[i as usize]}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()}
                </ToggleGroup>
            </div>
        </Show>
    }
}
