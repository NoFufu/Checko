use checko_core::{
    items_between, month_grid, parse_quick_add, shift_month, week_days, CalendarItem, Event,
    ItemKind,
};
use chrono::{Datelike, Duration, NaiveDate, NaiveTime};
use leptos::prelude::*;
use uuid::Uuid;
use wasm_bindgen::JsCast;

use super::calendar_time::TimeGrid;
use crate::components::{
    icon::{Glyph, Icon},
    task_detail::repeat_from,
    topbar::Topbar,
};
use crate::store::Store;
use crate::time::{now, today};
use crate::ui::area_color;

const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];
pub(super) const WEEKDAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
const WEEKDAYS_LONG: [&str; 7] = [
    "Montag",
    "Dienstag",
    "Mittwoch",
    "Donnerstag",
    "Freitag",
    "Samstag",
    "Sonntag",
];
const DRAG: &str = "application/x-checko-calendar";

pub(super) fn day_title(d: NaiveDate) -> String {
    format!(
        "{}, {}. {}",
        WEEKDAYS_LONG[d.weekday().num_days_from_monday() as usize],
        d.day(),
        MONTHS[d.month0() as usize]
    )
}

pub(super) fn time_range(i: &CalendarItem) -> Option<String> {
    let s = i.start?.format("%H:%M").to_string();
    Some(match i.end {
        Some(e) => format!("{s}–{}", e.format("%H:%M")),
        None => s,
    })
}

fn drag_data(i: &CalendarItem) -> String {
    let k = if i.kind == ItemKind::Event { "e" } else { "t" };
    format!("{k}:{}", i.id)
}

fn parse_drag(s: &str) -> Option<(ItemKind, Uuid)> {
    let (k, id) = s.split_once(':')?;
    let kind = if k == "e" {
        ItemKind::Event
    } else {
        ItemKind::Task
    };
    Some((kind, id.parse().ok()?))
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Month,
    Week,
    Day,
    Agenda,
}

/// "Privat + Arbeit" switch of the calendar: shows both Bereiche at once.
/// Kept on this device, so it stays as chosen.
#[derive(Clone, Copy)]
pub(super) struct CalBoth(pub RwSignal<bool>);

impl CalBoth {
    /// Is an item of this category shown? (reactive)
    pub(super) fn allows(self, store: Store, category: Option<&str>) -> bool {
        self.0.get() || store.category_in_space(category)
    }
}

const BOTH_KEY: &str = "checko.calendar.both";

#[component]
pub fn CalendarPage() -> impl IntoView {
    let store = Store::get();
    let both = CalBoth(RwSignal::new(
        crate::store::load_string(BOTH_KEY).as_deref() == Some("1"),
    ));
    provide_context(both);
    Effect::new(move |_| crate::store::save_string(BOTH_KEY, if both.0.get() { "1" } else { "0" }));
    let month = RwSignal::new(shift_month(today(), 0));
    let selected = RwSignal::new(today());
    let view_mode = RwSignal::new(View::Month);
    // days picked by pressing and dragging the mouse across the month
    let range = RwSignal::new(None::<(NaiveDate, NaiveDate)>);
    let finish = move |range: RwSignal<Option<(NaiveDate, NaiveDate)>>| {
        if let Some((a, b)) = range.get_untracked() {
            range.set(None);
            if a != b {
                let (from, to) = if a <= b { (a, b) } else { (b, a) };
                selected.set(from);
                store.quick_add_date.set(Some(from));
                store.quick_add_until.set(Some(to));
                store.quick_add_open.set(true);
            }
        }
    };
    // phone: hold a day ~0.4 s, then slide over more days
    let grid_ref = NodeRef::<leptos::html::Div>::new();
    let touch_selecting = RwSignal::new(false);
    touch_range(grid_ref, range, touch_selecting, move || finish(range));
    let finish_range = move |_| finish(range);

    let items = move |from: NaiveDate, to: NaiveDate| {
        store.events.with(|e| {
            store.tasks.with(|t| {
                items_between(e, t, from, to)
                    .into_iter()
                    .filter(|i| both.allows(store, i.category.as_deref()))
                    .collect::<Vec<_>>()
            })
        })
    };
    // days shown in the week / day view (the selected day sets the week)
    let shown_days = Signal::derive(move || match view_mode.get() {
        View::Day => vec![selected.get()],
        _ => week_days(selected.get()),
    });
    let unit = move || match view_mode.get() {
        View::Week => "Woche",
        View::Day => "Tag",
        _ => "Monat",
    };
    let set_view = move |v: View| {
        view_mode.set(v);
        // week / day follow the day picked before
        if matches!(v, View::Week | View::Day) {
            month.set(shift_month(selected.get_untracked(), 0));
        }
    };
    let step = move |dir: i32| match view_mode.get_untracked() {
        View::Week | View::Day => {
            let days = if view_mode.get_untracked() == View::Week {
                7
            } else {
                1
            };
            let d = selected.get_untracked() + Duration::days(days * dir as i64);
            selected.set(d);
            month.set(shift_month(d, 0));
        }
        _ => month.update(|m| *m = shift_month(*m, dir)),
    };
    let title = move || match view_mode.get() {
        View::Week => {
            let w = week_days(selected.get());
            format!(
                "{}.{}. – {}.{}.{} · KW {}",
                w[0].day(),
                w[0].month(),
                w[6].day(),
                w[6].month(),
                w[6].year(),
                w[0].iso_week().week()
            )
        }
        View::Day => format!("{} {}", day_title(selected.get()), selected.get().year()),
        _ => {
            let m = month.get();
            format!("{} {}", MONTHS[m.month0() as usize], m.year())
        }
    };
    let grid = move || {
        let m = month.get();
        month_grid(m.year(), m.month())
    };

    view! {
        <Topbar />
        <div class="page page-wide page-cal" on:pointerup=finish_range on:pointerleave=move |_| range.set(None)>
            <div class="page-head">
                <div>
                    <h1 class="page-h1">
                        {title}
                    </h1>
                    <p class="text-muted">"Termine und fällige Aufgaben. Einträge lassen sich auf einen anderen Tag ziehen."</p>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <label class="field view-select">
                        <span class="sr-only">"Ansicht"</span>
                        <select
                            aria-label="Ansicht"
                            on:change=move |e| set_view(match event_target_value(&e).as_str() {
                                "week" => View::Week,
                                "day" => View::Day,
                                "agenda" => View::Agenda,
                                _ => View::Month,
                            })
                            prop:value=move || match view_mode.get() {
                                View::Week => "week",
                                View::Day => "day",
                                View::Agenda => "agenda",
                                _ => "month",
                            }
                        >
                            <option value="month">"Monat"</option>
                            <option value="week">"Woche"</option>
                            <option value="day">"Tag"</option>
                            <option value="agenda">"Agenda"</option>
                        </select>
                    </label>
                    <div class="segmented" role="group" aria-label="Bereiche anzeigen">
                        <button type="button" class="segment" class:active=move || both.0.get()
                            aria-pressed=move || both.0.get().to_string()
                            title="Privat und Arbeit gleichzeitig zeigen"
                            on:click=move |_| both.0.update(|b| *b = !*b)><span class="both-long">"Privat + Arbeit"</span><span class="both-short">"Beide"</span></button>
                    </div>
                    <button type="button" class="btn-icon" aria-label=move || format!("Vorheriger {}", unit()) on:click=move |_| step(-1)>
                        <Icon glyph=Glyph::ChevronLeft size=18 />
                    </button>
                    <button type="button" class="btn btn-outline" on:click=move |_| { month.set(shift_month(today(), 0)); selected.set(today()); }>"Heute"</button>
                    <button type="button" class="btn-icon" aria-label=move || format!("Nächster {}", unit()) on:click=move |_| step(1)>
                        <Icon glyph=Glyph::ChevronRight size=18 />
                    </button>
                </div>
            </div>

            <div class="cal-layout">
                {move || range.get().filter(|(a, b)| a != b).map(|(a, b)| {
                    let (a, b) = if a <= b { (a, b) } else { (b, a) };
                    view! { <p class="cal-range-hint" role="status">{format!("{} – {} · loslassen für Serientermin", a.format("%d.%m."), b.format("%d.%m."))}</p> }
                })}
                <Show
                    when=move || view_mode.get() == View::Month
                    fallback=move || match view_mode.get() {
                        View::Agenda => view! { <Agenda selected=selected /> }.into_any(),
                        _ => view! { <TimeGrid days=shown_days selected=selected on_pick_day=Callback::new(move |d| { selected.set(d); month.set(shift_month(d, 0)); }) /> }.into_any(),
                    }
                >
                    <section class="panel cal-month" aria-label="Monatsansicht">
                        <div class="cal-weekdays">
                            {WEEKDAYS.iter().map(|d| view! { <span>{*d}</span> }).collect_view()}
                        </div>
                        <div class="cal-grid" node_ref=grid_ref class:selecting=move || touch_selecting.get()>
                            {move || {
                                let days = grid();
                                let (from, to) = (days[0], days[41]);
                                let all = items(from, to);
                                let m = month.get();
                                days.into_iter()
                                    .map(|d| {
                                        let day_items: Vec<CalendarItem> = all.iter().filter(|i| i.date == d).cloned().collect();
                                        view! { <DayCell day=d in_month=d.month() == m.month() items=day_items selected=selected range=range /> }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </section>
                </Show>

                <DayPanel selected=selected />
            </div>
        </div>
    }
}

/// Day under a screen point (cells carry `data-day`).
fn day_at(x: f64, y: f64) -> Option<NaiveDate> {
    let el = web_sys::window()?
        .document()?
        .element_from_point(x as f32, y as f32)?;
    el.closest("[data-day]")
        .ok()??
        .get_attribute("data-day")?
        .parse()
        .ok()
}

/// Touch: long press starts a range, sliding extends it, lifting the finger finishes.
/// Listeners are added by hand (not passive) so the page does not scroll while selecting.
fn touch_range(
    grid: NodeRef<leptos::html::Div>,
    range: RwSignal<Option<(NaiveDate, NaiveDate)>>,
    selecting: RwSignal<bool>,
    finish: impl Fn() + Copy + 'static,
) {
    use wasm_bindgen::closure::Closure;
    // runs again whenever the grid is created anew (e.g. back from Agenda)
    Effect::new(move |_| {
        let Some(el) = grid.get() else { return };
        let timer = StoredValue::new(None::<i32>);
        let start = StoredValue::new((0.0f64, 0.0f64));
        let cancel = move || {
            if let (Some(t), Some(w)) = (timer.get_value(), web_sys::window()) {
                w.clear_timeout_with_handle(t);
            }
            timer.set_value(None);
        };
        let opts = web_sys::AddEventListenerOptions::new();
        opts.set_passive(false);

        let on_start =
            Closure::<dyn Fn(web_sys::TouchEvent)>::new(move |e: web_sys::TouchEvent| {
                let Some(t) = e.touches().get(0) else { return };
                let (x, y) = (t.client_x() as f64, t.client_y() as f64);
                if e.target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|el| el.closest(".cal-chip").ok().flatten().is_some())
                {
                    return;
                }
                start.set_value((x, y));
                cancel();
                let fire = Closure::once_into_js(move || {
                    timer.set_value(None);
                    if let Some(d) = day_at(x, y) {
                        selecting.set(true);
                        range.set(Some((d, d)));
                        if let Some(w) = web_sys::window() {
                            let _ = w.navigator().vibrate_with_duration(15);
                        }
                    }
                });
                timer.set_value(web_sys::window().and_then(|w| {
                    w.set_timeout_with_callback_and_timeout_and_arguments_0(
                        fire.unchecked_ref(),
                        400,
                    )
                    .ok()
                }));
            });
        let on_move = Closure::<dyn Fn(web_sys::TouchEvent)>::new(move |e: web_sys::TouchEvent| {
            let Some(t) = e.touches().get(0) else { return };
            let (x, y) = (t.client_x() as f64, t.client_y() as f64);
            if selecting.get_untracked() {
                e.prevent_default();
                if let Some(d) = day_at(x, y) {
                    range.update(|r| {
                        if let Some((_, end)) = r {
                            *end = d;
                        }
                    });
                }
            } else {
                let (sx, sy) = start.get_value();
                if (x - sx).abs() > 8.0 || (y - sy).abs() > 8.0 {
                    cancel();
                }
            }
        });
        let on_end = Closure::<dyn Fn(web_sys::TouchEvent)>::new(move |e: web_sys::TouchEvent| {
            cancel();
            if selecting.get_untracked() {
                e.prevent_default();
                selecting.set(false);
                finish();
            }
        });
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options(
            "touchstart",
            on_start.as_ref().unchecked_ref(),
            &opts,
        );
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options(
            "touchmove",
            on_move.as_ref().unchecked_ref(),
            &opts,
        );
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options(
            "touchend",
            on_end.as_ref().unchecked_ref(),
            &opts,
        );
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options(
            "touchcancel",
            on_end.as_ref().unchecked_ref(),
            &opts,
        );
        // the grid lives as long as the page; keep the handlers alive with it
        on_start.forget();
        on_move.forget();
        on_end.forget();
    });
}

#[component]
fn DayCell(
    day: NaiveDate,
    in_month: bool,
    items: Vec<CalendarItem>,
    selected: RwSignal<NaiveDate>,
    range: RwSignal<Option<(NaiveDate, NaiveDate)>>,
) -> impl IntoView {
    let in_range = move || {
        range
            .get()
            .is_some_and(|(a, b)| a != b && day >= a.min(b) && day <= a.max(b))
    };
    let store = Store::get();
    let over = RwSignal::new(false);
    let extra = items.len().saturating_sub(3);
    let shown: Vec<CalendarItem> = items.into_iter().take(3).collect();
    let is_today = day == today();

    view! {
        <div
            class="cal-day"
            class:outside=!in_month
            class:today=is_today
            class:selected=move || selected.get() == day
            class:drop-over=move || over.get()
            class:in-range=in_range
            data-day=day.to_string()
            title="Doppelklick: neuer Eintrag · über mehrere Tage ziehen: Serientermin"
            on:pointerdown=move |e| {
                // only a plain press on the day itself (not on a chip) starts a range
                let on_chip = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.closest(".cal-chip").ok().flatten().is_some());
                if e.button() == 0 && e.pointer_type() == "mouse" && !on_chip {
                    range.set(Some((day, day)));
                }
            }
            on:pointerenter=move |_| range.update(|r| if let Some((_, end)) = r { *end = day; })
            on:click=move |_| selected.set(day)
            on:dblclick=move |_| {
                selected.set(day);
                store.quick_add_date.set(Some(day));
                store.quick_add_open.set(true);
            }
            on:dragover=move |e| { e.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |e| {
                e.prevent_default();
                over.set(false);
                if let Some((kind, id)) = e.data_transfer().and_then(|dt| dt.get_data(DRAG).ok()).as_deref().and_then(parse_drag) {
                    store.move_to_day(kind, id, day);
                    selected.set(day);
                }
            }
        >
            <button type="button" class="cal-num" aria-label=day_title(day) on:click=move |e| { e.stop_propagation(); selected.set(day) }>
                {day.day()}
            </button>
            <ul class="cal-items">
                {shown.into_iter().map(|i| view! { <li><ItemChip item=i /></li> }).collect_view()}
                {(extra > 0).then(|| view! { <li class="cal-more">{format!("+{extra} mehr")}</li> })}
            </ul>
        </div>
    }
}

#[component]
pub(super) fn ItemChip(item: CalendarItem) -> impl IntoView {
    let data = drag_data(&item);
    let color = item
        .category
        .as_deref()
        .map(area_color)
        .unwrap_or_else(|| "var(--green)".to_string());
    // to-dos look like a little checkbox chip, appointments like a block
    let is_todo = !item.appointment;
    let store = Store::get();
    let (kind, id) = (item.kind, item.id);
    view! {
        <span
            class="cal-chip"
            role="button"
            tabindex="0"
            on:click=move |e| {
                e.stop_propagation();
                if kind == ItemKind::Event { store.event_detail.set(Some(id)) } else { store.detail.set(Some(id)) }
            }
            on:keydown=move |e| if e.key() == "Enter" {
                if kind == ItemKind::Event { store.event_detail.set(Some(id)) } else { store.detail.set(Some(id)) }
            }
            class:task=is_todo
            class:done=item.done
            draggable=crate::ui::fine_pointer().then_some("true")
            title=item.title.clone()
            style=format!("--c:{color}")
            on:dragstart=move |e| {
                if let Some(dt) = e.data_transfer() {
                    let _ = dt.set_data(DRAG, &data);
                    dt.set_effect_allowed("move");
                }
            }
        >
            {item.start.map(|s| {
                let time = match &item.room {
                    Some(r) => format!("{} · Raum {r}", s.format("%H:%M")),
                    None => s.format("%H:%M").to_string(),
                };
                view! { <span class="cal-time">{time}</span> }
            })}
            <span class="cal-title">{item.title.clone()}</span>
        </span>
    }
}

#[component]
fn DayPanel(selected: RwSignal<NaiveDate>) -> impl IntoView {
    let store = Store::get();
    let both = expect_context::<CalBoth>();
    let title = RwSignal::new(String::new());
    let start = RwSignal::new(String::new());
    let end = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());

    let day_items = move || {
        let d = selected.get();
        store.events.with(|e| {
            store.tasks.with(|t| {
                items_between(e, t, d, d)
                    .into_iter()
                    .filter(|i| both.allows(store, i.category.as_deref()))
                    .collect::<Vec<_>>()
            })
        })
    };

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = title.get_untracked();
        if text.trim().is_empty() {
            return;
        }
        // "Zahnarzt 14:00 #gesundheit jede Woche" works here too.
        let areas = store.areas();
        let p = parse_quick_add(&text, selected.get_untracked(), &areas);
        let mut e = Event::new(&p.title, p.due.unwrap_or(selected.get_untracked()), now());
        e.start = NaiveTime::parse_from_str(&start.get_untracked(), "%H:%M")
            .ok()
            .or(p.time);
        e.end = NaiveTime::parse_from_str(&end.get_untracked(), "%H:%M").ok();
        e.category = p.area;
        e.recurrence = repeat_from(&repeat.get_untracked()).or(p.recurrence);
        let date = e.date;
        store.add_event(e);
        selected.set(date);
        title.set(String::new());
        start.set(String::new());
        end.set(String::new());
        repeat.set(String::new());
    };

    view! {
        <aside class="panel cal-side" aria-label="Ausgewählter Tag">
            <h2 class="cal-side-title">{move || day_title(selected.get())}</h2>
            <Show
                when=move || !day_items().is_empty()
                fallback=|| view! { <p class="text-sm text-muted">"Nichts geplant."</p> }
            >
                <ul class="cal-list">
                    {move || day_items().into_iter().map(|i| view! { <AgendaRow item=i /> }).collect_view()}
                </ul>
            </Show>

            <form class="cal-form" on:submit=submit>
                <h3 class="drawer-label">"Termin hinzufügen"</h3>
                <div class="quick-add">
                    <Icon glyph=Glyph::Add size=16 />
                    <input type="text" placeholder="z. B. Zahnarzt 14:00 #Gesundheit" aria-label="Termin" bind:value=title />
                </div>
                <div class="cal-form-times">
                    <label class="field"><span class="cal-form-label">"Von"</span><input type="time" aria-label="Von" bind:value=start /></label>
                    <label class="field"><span class="cal-form-label">"Bis"</span><input type="time" aria-label="Bis" bind:value=end /></label>
                </div>
                <div class="cal-form-actions">
                    <label class="field">
                        <span class="sr-only">"Wiederholen"</span>
                        <select aria-label="Wiederholen" bind:value=repeat>
                            <option value="">"Einmalig"</option>
                            <option value="d">"Jeden Tag"</option>
                            <option value="w">"Jede Woche"</option>
                            <option value="2w">"Alle 2 Wochen"</option>
                            <option value="m">"Jeden Monat"</option>
                            <option value="y">"Jedes Jahr"</option>
                        </select>
                    </label>
                    <button type="submit" class="btn btn-primary" disabled=move || title.get().trim().is_empty()>"Speichern"</button>
                </div>
            </form>
            <details class="cal-import">
                <summary>"Outlook-Kalender importieren / entfernen"</summary>
                <crate::components::data_tools::IcsImport compact=true />
                <crate::components::data_tools::ImportList />
            </details>
        </aside>
    }
}

/// One line in the day panel / agenda: time, title, repeat, actions.
#[component]
pub(super) fn AgendaRow(item: CalendarItem) -> impl IntoView {
    let store = Store::get();
    let id = item.id;
    let color = item
        .category
        .as_deref()
        .map(area_color)
        .unwrap_or_else(|| "var(--green)".to_string());
    let is_event = item.kind == ItemKind::Event;
    let time = time_range(&item).unwrap_or_else(|| "Ganztägig".into());
    view! {
        <li
            class="agenda-row"
            class:done=item.done
            class:todo=!item.appointment
            class:clickable=true
            style=format!("--c:{color}")
            title="Details öffnen"
            on:click=move |_| if is_event { store.event_detail.set(Some(id)) } else { store.detail.set(Some(id)) }
        >
            <span class="agenda-bar" aria-hidden="true"></span>
            <span class="agenda-time">{time}</span>
            <span class="flex-1 min-w-0">
                <span class="block font-medium agenda-name">{item.title.clone()}</span>
                <span class="block text-sm text-muted">
                    {if item.appointment { "Termin" } else { "Aufgabe" }}
                    {item.category.clone().map(|c| format!(" · {c}"))}
                    {item.repeats.then_some(" · wiederholt sich")}
                    {checko_core::all_reminds(item.remind, &item.remind_more).first().map(|m| format!(" · Erinnerung {}", checko_core::remind_label(*m)))}
                </span>
            </span>
            {{
                let done = item.done;
                let date = item.date;
                view! {
                    <button
                        type="button"
                        class="check agenda-check"
                        class:checked=done
                        aria-label=if done { "Wieder öffnen" } else { "Abhaken" }
                        on:click=move |e| {
                            e.stop_propagation();
                            if is_event {
                                store.toggle_event_done(id, date);
                            } else if done {
                                store.reopen(id)
                            } else {
                                store.complete(id)
                            }
                        }
                    >
                        <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
                            <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                        </svg>
                    </button>
                }
            }}
        </li>
    }
}

/// Next 30 days from the selected day, grouped by date.
#[component]
fn Agenda(selected: RwSignal<NaiveDate>) -> impl IntoView {
    let store = Store::get();
    let both = expect_context::<CalBoth>();
    let groups = move || {
        let from = selected.get();
        let to = from + Duration::days(30);
        let all = store.events.with(|e| {
            store.tasks.with(|t| {
                items_between(e, t, from, to)
                    .into_iter()
                    .filter(|i| both.allows(store, i.category.as_deref()))
                    .collect::<Vec<_>>()
            })
        });
        let mut out: Vec<(NaiveDate, Vec<CalendarItem>)> = Vec::new();
        for i in all.into_iter().filter(|i| !i.done) {
            match out.last_mut() {
                Some((d, v)) if *d == i.date => v.push(i),
                _ => out.push((i.date, vec![i])),
            }
        }
        out
    };
    view! {
        <section class="panel cal-agenda" aria-label="Agenda">
            <Show
                when=move || !groups().is_empty()
                fallback=|| view! { <p class="empty-line">"In den nächsten 30 Tagen ist nichts geplant."</p> }
            >
                {move || groups()
                    .into_iter()
                    .map(|(d, items)| view! {
                        <div class="agenda-day">
                            <h3 class="agenda-date" class:today=d == today()>{day_title(d)}</h3>
                            <ul class="cal-list">
                                {items.into_iter().map(|i| view! { <AgendaRow item=i /> }).collect_view()}
                            </ul>
                        </div>
                    })
                    .collect_view()}
            </Show>
        </section>
    }
}
