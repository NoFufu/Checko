//! Erinnerungen: mehrere pro Aufgabe/Termin als Chips, neue über ein Popover
//! (feste Vorschläge oder eigene Zeit, z. B. „20 Min. vorher“).

use checko_core::{all_reminds, remind_label};
use leptos::prelude::*;

use super::icon::{Glyph, Icon};
use super::ui::popover::{Popover, PopoverContent};

/// Vorschläge im Popover (Minuten vor dem Zeitpunkt).
const PRESETS: [u32; 6] = [0, 5, 15, 30, 60, 1440];
/// Höchstens ein Jahr vorher.
const MAX_MINUTES: u32 = 60 * 24 * 365;

/// Eigene Zeit aus Zahl und Einheit (Minuten pro Einheit) → Minuten.
pub fn custom_minutes(amount: &str, unit_minutes: &str) -> Option<u32> {
    let a: u32 = amount.trim().parse().ok()?;
    let u: u32 = unit_minutes.parse().ok()?;
    a.checked_mul(u).filter(|m| *m > 0 && *m <= MAX_MINUTES)
}

#[component]
pub fn RemindPicker(
    #[prop(into)] value: Signal<Vec<u32>>,
    on_change: Callback<Vec<u32>>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let amount = RwSignal::new("20".to_string());
    let unit = RwSignal::new("1".to_string());
    let add = move |m: u32| {
        let mut v = value.get_untracked();
        v.push(m);
        crate::notify::ensure_permission();
        on_change.run(all_reminds(None, &v));
        open.set(false);
    };
    let remove = move |m: u32| {
        let v: Vec<u32> = value
            .get_untracked()
            .into_iter()
            .filter(|x| *x != m)
            .collect();
        on_change.run(v);
    };
    view! {
        <div class="remind-picker">
            <ul class="remind-chips" aria-label="Erinnerungen">
                <For each=move || value.get() key=|m| *m let:m>
                    <li class="chip chip-remind">
                        <Icon glyph=Glyph::Bell size=12 />
                        {remind_label(m)}
                        <button
                            type="button"
                            class="chip-x"
                            aria-label=format!("Erinnerung „{}“ entfernen", remind_label(m))
                            on:click=move |_| remove(m)
                        >
                            "×"
                        </button>
                    </li>
                </For>
            </ul>
            <Popover open>
                <button
                    type="button"
                    class="chip chip-add"
                    aria-haspopup="dialog"
                    aria-expanded=move || open.get().to_string()
                    on:click=move |_| open.update(|o| *o = !*o)
                >
                    {move || if value.with(|v| v.is_empty()) { "+ Erinnerung" } else { "+ Weitere" }}
                </button>
                <PopoverContent label="Erinnerung hinzufügen">
                    <ul class="pop-list">
                        {PRESETS
                            .iter()
                            .map(|m| {
                                let m = *m;
                                view! {
                                    <li>
                                        <button
                                            type="button"
                                            class="pop-item"
                                            disabled=move || value.with(|v| v.contains(&m))
                                            on:click=move |_| add(m)
                                        >
                                            {remind_label(m)}
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <form
                        class="pop-custom"
                        on:submit=move |e| {
                            e.prevent_default();
                            if let Some(m) = custom_minutes(&amount.get_untracked(), &unit.get_untracked()) {
                                add(m);
                            }
                        }
                    >
                        <span class="pop-title">"Eigene Zeit"</span>
                        <div class="pop-custom-row">
                            <input type="number" min="1" max="999" inputmode="numeric" aria-label="Anzahl" bind:value=amount />
                            <select aria-label="Einheit" bind:value=unit>
                                <option value="1">"Minuten"</option>
                                <option value="60">"Stunden"</option>
                                <option value="1440">"Tage"</option>
                            </select>
                            <span>"vorher"</span>
                        </div>
                        <button type="submit" class="btn btn-primary btn-sm">"Hinzufügen"</button>
                        <p class="pop-hint">"Ohne Uhrzeit zählt 9:00 Uhr."</p>
                    </form>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::custom_minutes;

    #[test]
    fn custom_time() {
        assert_eq!(custom_minutes("20", "1"), Some(20));
        assert_eq!(custom_minutes(" 2 ", "60"), Some(120));
        assert_eq!(custom_minutes("3", "1440"), Some(4320));
        assert_eq!(custom_minutes("0", "1"), None);
        assert_eq!(custom_minutes("x", "1"), None);
        assert_eq!(custom_minutes("999", "1440"), None);
    }
}
