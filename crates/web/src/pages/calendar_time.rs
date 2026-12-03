//! Week and day view: days as columns, hours as rows, appointments as blocks.
//! Blocks can be dragged (mouse: just drag; phone: hold for a moment, then
//! drag) to another day or time; a tap / double click on an empty spot adds
//! an entry at that time.

use checko_core::{items_between, layout_overlaps, minutes, snap_time, CalendarItem, ItemKind};
use chrono::{Datelike, NaiveDate, Timelike};
use leptos::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast};

use super::calendar::{day_title, time_range, ItemChip, WEEKDAYS};
use crate::store::Store;
use crate::time::{now_local_time, today};
use crate::ui::{area_color, fine_pointer};

const DAY_MIN: f64 = 24.0 * 60.0;
/// Entries without an end are drawn at least this long (minutes).
const MIN_LEN: u32 = 30;
const SNAP: u32 = 15;

#[component]
pub fn TimeGrid(
    #[prop(into)] days: Signal<Vec<NaiveDate>>,
    selected: RwSignal<NaiveDate>,
    on_pick_day: Callback<NaiveDate>,
) -> impl IntoView {
    let store = Store::get();
    let both = expect_context::<super::calendar::CalBoth>();
    let dragging = RwSignal::new(false);
    let scroll = NodeRef::<leptos::html::Div>::new();

    let items = move || {
        let ds = days.get();
        let (from, to) = (ds[0], ds[ds.len() - 1]);
        store.events.with(|e| {
            store.tasks.with(|t| {
                items_between(e, t, from, to)
                    .into_iter()
                    .filter(|i| both.allows(store, i.category.as_deref()))
                    .collect::<Vec<_>>()
            })
        })
    };

    // minute hand, updated every minute
    let clock = RwSignal::new(now_local_time());
    if let Some(w) = web_sys::window() {
        let tick = Closure::<dyn Fn()>::new(move || clock.set(now_local_time()));
        let _ = w.set_interval_with_callback_and_timeout_and_arguments_0(
            tick.as_ref().unchecked_ref(),
            60_000,
        );
        tick.forget();
    }

    // scroll to the morning (or to now when today is visible), once per mount
    Effect::new(move |done: Option<bool>| {
        if done == Some(true) {
            return true;
        }
        let Some(el) = scroll.get() else { return false };
        let hour = if days.get_untracked().contains(&today()) {
            clock.get_untracked().hour().saturating_sub(1).clamp(0, 16)
        } else {
            7
        };
        el.set_scroll_top(el.scroll_height() * hour as i32 / 24);
        true
    });

    // phone: while a block is being dragged the page must not scroll
    Effect::new(move |_| {
        let Some(el) = scroll.get() else { return };
        let opts = web_sys::AddEventListenerOptions::new();
        opts.set_passive(false);
        let on_move = Closure::<dyn Fn(web_sys::TouchEvent)>::new(move |e: web_sys::TouchEvent| {
            if dragging.get_untracked() {
                e.prevent_default();
            }
        });
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options(
            "touchmove",
            on_move.as_ref().unchecked_ref(),
            &opts,
        );
        on_move.forget();
    });

    let n = move || days.get().len();
    view! {
        <section class="panel tl" aria-label=move || if n() == 1 { "Tagesansicht" } else { "Wochenansicht" } style=move || format!("--n:{}", n())>
            <div class="tl-row tl-head">
                <span class="tl-gutter"></span>
                {move || days.get().into_iter().map(|d| {
                    view! {
                        <button type="button" class="tl-dayhead" class:today=d == today() class:selected=move || selected.get() == d
                            aria-label=day_title(d)
                            on:click=move |_| on_pick_day.run(d)>
                            <span class="tl-wd">{WEEKDAYS[d.weekday().num_days_from_monday() as usize]}</span>
                            <span class="tl-num">{d.day()}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="tl-row tl-allday">
                <span class="tl-gutter">"Ganztag"</span>
                {move || {
                    let all = items();
                    days.get().into_iter().map(|d| {
                        let chips: Vec<CalendarItem> = all.iter().filter(|i| i.date == d && i.start.is_none()).cloned().collect();
                        view! { <div class="tl-allcol">{chips.into_iter().map(|i| view! { <ItemChip item=i /> }).collect_view()}</div> }
                    }).collect_view()
                }}
            </div>
            <div class="tl-scroll" node_ref=scroll>
                <div class="tl-body">
                    <div class="tl-hours" aria-hidden="true">
                        {(0..24).map(|h| view! { <span style=format!("top:{}%", h as f64 / 24.0 * 100.0)>{if h == 0 { String::new() } else { format!("{h:02}:00") }}</span> }).collect_view()}
                    </div>
                    {move || {
                        let all = items();
                        days.get().into_iter().map(|d| {
                            let timed: Vec<CalendarItem> = all.iter().filter(|i| i.date == d && i.start.is_some()).cloned().collect();
                            let spans: Vec<(u32, u32)> = timed.iter().map(|i| {
                                let s = minutes(i.start.unwrap_or_default());
                                (s, i.end.map(minutes).filter(|e| *e > s).unwrap_or(s))
                            }).collect();
                            let slots = layout_overlaps(&spans, MIN_LEN);
                            view! { <DayColumn day=d items=timed spans=spans slots=slots clock=clock dragging=dragging /> }
                        }).collect_view()
                    }}
                </div>
            </div>
        </section>
    }
}

/// Minutes since midnight at a vertical position inside a column.
fn minutes_at(col: &web_sys::Element, client_y: f64) -> f64 {
    let r = col.get_bounding_client_rect();
    ((client_y - r.top()) / r.height().max(1.0) * DAY_MIN).clamp(0.0, DAY_MIN)
}

/// The day column under a screen point.
fn column_at(x: f64, y: f64) -> Option<web_sys::Element> {
    web_sys::window()?
        .document()?
        .element_from_point(x as f32, y as f32)?
        .closest(".tl-col")
        .ok()?
}

#[component]
fn DayColumn(
    day: NaiveDate,
    items: Vec<CalendarItem>,
    spans: Vec<(u32, u32)>,
    slots: Vec<(usize, usize)>,
    clock: RwSignal<chrono::NaiveTime>,
    dragging: RwSignal<bool>,
) -> impl IntoView {
    let store = Store::get();
    let add_at = move |e: web_sys::MouseEvent| {
        // only an empty spot (not a block) adds something
        let Some(col) = e
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        if e.target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.closest(".tl-block").ok().flatten().is_some())
        {
            return;
        }
        let t = snap_time(minutes_at(&col, e.client_y() as f64), 30);
        store.quick_add_date.set(Some(day));
        store.quick_add_time.set(Some(t));
        store.quick_add_open.set(true);
    };
    let blocks = items
        .into_iter()
        .zip(spans)
        .zip(slots)
        .map(|((item, (s, e)), (col, cols))| {
            let end = e.max(s + MIN_LEN);
            view! { <Block item=item start=s end=end col=col cols=cols dragging=dragging /> }
        })
        .collect_view();
    view! {
        <div
            class="tl-col"
            class:today=day == today()
            data-day=day.to_string()
            title=if fine_pointer() { "Doppelklick: neuer Eintrag" } else { "" }
            on:dblclick=move |e| if fine_pointer() { add_at(e) }
            on:click=move |e| if !fine_pointer() { add_at(e) }
        >
            {blocks}
            {(day == today()).then(|| view! {
                <span class="tl-now" aria-hidden="true" style=move || format!("top:{}%", minutes(clock.get()) as f64 / DAY_MIN * 100.0)></span>
            })}
        </div>
    }
}

#[component]
fn Block(
    item: CalendarItem,
    start: u32,
    end: u32,
    col: usize,
    cols: usize,
    dragging: RwSignal<bool>,
) -> impl IntoView {
    let store = Store::get();
    let (kind, id) = (item.kind, item.id);
    let color = item
        .category
        .as_deref()
        .map(area_color)
        .unwrap_or_else(|| "var(--green)".to_string());
    let todo = !item.appointment;
    let time = time_range(&item).unwrap_or_default();
    let long_enough = end - start >= 45;

    // drag state
    let origin = StoredValue::new((0.0f64, 0.0f64));
    let pressed = StoredValue::new(false);
    let moved = StoredValue::new(false);
    let timer = StoredValue::new(None::<i32>);
    let offset = RwSignal::new((0.0f64, 0.0f64));
    let touch = StoredValue::new(false);
    let cancel_timer = move || {
        if let (Some(t), Some(w)) = (timer.get_value(), web_sys::window()) {
            w.clear_timeout_with_handle(t);
        }
        timer.set_value(None);
    };
    let open = move || {
        if kind == ItemKind::Event {
            store.event_detail.set(Some(id));
        } else {
            store.detail.set(Some(id));
        }
    };
    let on_down = move |e: leptos::ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        origin.set_value((e.client_x() as f64, e.client_y() as f64));
        pressed.set_value(true);
        moved.set_value(false);
        touch.set_value(e.pointer_type() != "mouse");
        if let Some(t) = e
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = t.set_pointer_capture(e.pointer_id());
        }
        if touch.get_value() {
            // hold ~0.35 s, then the block follows the finger
            cancel_timer();
            let fire = Closure::once_into_js(move || {
                timer.set_value(None);
                if pressed.get_value() {
                    dragging.set(true);
                    if let Some(w) = web_sys::window() {
                        let _ = w.navigator().vibrate_with_duration(15);
                    }
                }
            });
            timer.set_value(web_sys::window().and_then(|w| {
                w.set_timeout_with_callback_and_timeout_and_arguments_0(fire.unchecked_ref(), 350)
                    .ok()
            }));
        }
    };
    let on_move = move |e: leptos::ev::PointerEvent| {
        if !pressed.get_value() {
            return;
        }
        let (ox, oy) = origin.get_value();
        let (dx, dy) = (e.client_x() as f64 - ox, e.client_y() as f64 - oy);
        if !dragging.get_untracked() {
            if dx.abs() > 6.0 || dy.abs() > 6.0 {
                if touch.get_value() {
                    // moved before the hold finished: that is scrolling
                    cancel_timer();
                    pressed.set_value(false);
                } else {
                    dragging.set(true);
                }
            }
            if !dragging.get_untracked() {
                return;
            }
        }
        moved.set_value(true);
        offset.set((dx, dy));
    };
    let on_up = move |e: leptos::ev::PointerEvent| {
        cancel_timer();
        let was_dragging = dragging.get_untracked() && pressed.get_value();
        pressed.set_value(false);
        if !was_dragging {
            return;
        }
        dragging.set(false);
        offset.set((0.0, 0.0));
        if let Some(col_el) = column_at(e.client_x() as f64, e.client_y() as f64) {
            if let Some(day) = col_el
                .get_attribute("data-day")
                .and_then(|d| d.parse::<NaiveDate>().ok())
            {
                let (_, oy) = origin.get_value();
                let shift = (e.client_y() as f64 - oy)
                    / col_el.get_bounding_client_rect().height().max(1.0)
                    * DAY_MIN;
                let t = snap_time(start as f64 + shift, SNAP);
                store.move_to_slot(kind, id, day, t);
            }
        }
    };
    let on_cancel = move |_| {
        cancel_timer();
        pressed.set_value(false);
        dragging.set(false);
        offset.set((0.0, 0.0));
    };

    let style = move || {
        let (dx, dy) = offset.get();
        format!(
            "top:{}%;height:{}%;left:{}%;width:{}%;--c:{color};{}",
            start as f64 / DAY_MIN * 100.0,
            (end - start) as f64 / DAY_MIN * 100.0,
            col as f64 / cols as f64 * 100.0,
            100.0 / cols as f64,
            if dx != 0.0 || dy != 0.0 {
                format!("transform:translate({dx}px,{dy}px);z-index:5")
            } else {
                String::new()
            }
        )
    };
    view! {
        <div
            class="tl-block"
            class:task=todo
            class:done=item.done
            class:lifted=move || offset.get() != (0.0, 0.0)
            role="button"
            tabindex="0"
            title=item.title.clone()
            style=style
            on:pointerdown=on_down
            on:pointermove=on_move
            on:pointerup=on_up
            on:pointercancel=on_cancel
            on:click=move |e| {
                e.stop_propagation();
                if !moved.get_value() { open(); }
                moved.set_value(false);
            }
            on:keydown=move |e| if e.key() == "Enter" { open() }
        >
            <span class="tl-title">{item.title.clone()}</span>
            {long_enough.then(|| view! { <span class="tl-time">{time.clone()}</span> })}
        </div>
    }
}
