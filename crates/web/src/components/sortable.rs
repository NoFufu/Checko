//! Put tasks in your own order: drag a row with the mouse, drag the grip with a
//! finger, or press the arrow keys on the grip. The order itself lives in
//! `checko_core::move_task`; this file only turns gestures into moves.

use std::cell::{Cell, RefCell};
use std::time::Duration;

use leptos::ev::{DragEvent, KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use uuid::Uuid;
use wasm_bindgen::JsCast;
use web_sys::Element;

use crate::store::Store;

const ROW: &str = ".task-row[data-id]";
const LIST: &str = "ul.task-list[data-sortable]";
/// Pixels from the screen edge where dragging starts to scroll the page.
const SCROLL_ZONE: i32 = 90;

/// A row being dragged with a finger (pointer events on the grip).
struct Touch {
    row: Element,
    pointer: i32,
    start_y: i32,
    start_scroll: f64,
    target: Option<(Uuid, bool)>,
}

thread_local! {
    /// Task being dragged with the mouse (the browser hides its id during dragover).
    static DRAGGING: Cell<Option<Uuid>> = const { Cell::new(None) };
    /// Row currently showing the drop line.
    static MARKED: RefCell<Option<Element>> = const { RefCell::new(None) };
    static TOUCH: RefCell<Option<Touch>> = const { RefCell::new(None) };
}

fn row_of(target: Option<web_sys::EventTarget>) -> Option<Element> {
    target?
        .dyn_into::<Element>()
        .ok()?
        .closest(ROW)
        .ok()
        .flatten()
}

fn list_of(row: &Element) -> Option<Element> {
    row.closest(LIST).ok().flatten()
}

fn id_of(row: &Element) -> Option<Uuid> {
    row.get_attribute("data-id")
        .and_then(|s| Uuid::parse_str(&s).ok())
}

/// Ids of the sortable rows of a list, top to bottom.
fn row_ids(list: &Element) -> Vec<Uuid> {
    let kids = list.children();
    (0..kids.length())
        .filter_map(|i| kids.item(i))
        .filter_map(|k| id_of(&k))
        .collect()
}

fn in_lower_half(row: &Element, y: f64) -> bool {
    let r = row.get_bounding_client_rect();
    y > r.top() + r.height() / 2.0
}

/// Show the drop line above/below `row` (or hide it with `None`).
fn mark(target: Option<(&Element, bool)>) {
    let old = MARKED.with(|m| m.borrow_mut().take());
    if let Some(old) = old {
        let _ = old.class_list().remove_2("drop-before", "drop-after");
    }
    if let Some((row, after)) = target {
        let _ = row
            .class_list()
            .add_1(if after { "drop-after" } else { "drop-before" });
        MARKED.with(|m| *m.borrow_mut() = Some(row.clone()));
    }
}

fn commit(store: Store, list: &Element, moving: Uuid, target: Uuid, after: bool) {
    store.move_task(row_ids(list), moving, target, after);
}

// ---- mouse: the whole row is draggable ----

pub fn start_drag(id: Uuid) {
    DRAGGING.with(|d| d.set(Some(id)));
}

pub fn end_drag() {
    DRAGGING.with(|d| d.set(None));
    mark(None);
}

/// The row under the mouse while dragging, if it is in the same list as the dragged task.
fn drag_target(e: &DragEvent) -> Option<(Element, Element, Uuid, Uuid)> {
    let moving = DRAGGING.with(Cell::get)?;
    let row = row_of(e.target())?;
    let list = list_of(&row)?;
    let target = id_of(&row)?;
    row_ids(&list)
        .contains(&moving)
        .then_some((row, list, moving, target))
}

pub fn on_dragover(e: DragEvent) {
    let Some((row, _, moving, target)) = drag_target(&e) else {
        return;
    };
    e.prevent_default();
    if target == moving {
        mark(None);
    } else {
        mark(Some((&row, in_lower_half(&row, e.client_y() as f64))));
    }
}

pub fn on_drop(e: DragEvent, store: Store) {
    let Some((row, list, moving, target)) = drag_target(&e) else {
        return;
    };
    e.prevent_default();
    commit(
        store,
        &list,
        moving,
        target,
        in_lower_half(&row, e.client_y() as f64),
    );
    end_drag();
}

// ---- finger: drag the grip ----

pub fn grip_down(e: PointerEvent) {
    // With a mouse the whole row is dragged instead.
    if crate::ui::fine_pointer() {
        return;
    }
    let Some(grip) = e
        .current_target()
        .and_then(|t| t.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Some(row) = grip.closest(ROW).ok().flatten() else {
        return;
    };
    e.prevent_default();
    e.stop_propagation();
    let _ = grip.set_pointer_capture(e.pointer_id());
    let _ = row.class_list().add_1("lifting");
    let scroll = web_sys::window()
        .and_then(|w| w.scroll_y().ok())
        .unwrap_or(0.0);
    TOUCH.with(|t| {
        *t.borrow_mut() = Some(Touch {
            row,
            pointer: e.pointer_id(),
            start_y: e.client_y(),
            start_scroll: scroll,
            target: None,
        });
    });
}

pub fn grip_move(e: PointerEvent) {
    TOUCH.with(|t| {
        let mut t = t.borrow_mut();
        let Some(st) = t.as_mut().filter(|s| s.pointer == e.pointer_id()) else {
            return;
        };
        let Some(win) = web_sys::window() else { return };
        let (x, y) = (e.client_x(), e.client_y());

        // scroll the page when the finger nears the top or bottom edge
        let height = win
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(0.0) as i32;
        if y < SCROLL_ZONE {
            win.scroll_by_with_x_and_y(0.0, -14.0);
        } else if y > height - SCROLL_ZONE {
            win.scroll_by_with_x_and_y(0.0, 14.0);
        }

        // the row follows the finger (also while the page scrolls)
        let scrolled = win.scroll_y().unwrap_or(0.0) - st.start_scroll;
        let dy = f64::from(y - st.start_y) + scrolled;
        let _ = st
            .row
            .set_attribute("style", &format!("transform: translateY({dy}px)"));

        // which other row is under the finger?
        st.target = None;
        let Some(doc) = win.document() else { return };
        let list = list_of(&st.row);
        for el in doc.elements_from_point(x as f32, y as f32).iter() {
            let Ok(el) = el.dyn_into::<Element>() else {
                continue;
            };
            let Some(row) = el.closest(ROW).ok().flatten() else {
                continue;
            };
            if row == st.row || list_of(&row) != list {
                continue;
            }
            if let Some(id) = id_of(&row) {
                let after = in_lower_half(&row, f64::from(y));
                mark(Some((&row, after)));
                st.target = Some((id, after));
            }
            break;
        }
        if st.target.is_none() {
            mark(None);
        }
    });
}

fn finish_touch(e: &PointerEvent) -> Option<(Touch, Option<Element>)> {
    let st = TOUCH.with(|t| {
        let mut t = t.borrow_mut();
        if t.as_ref().is_some_and(|s| s.pointer == e.pointer_id()) {
            t.take()
        } else {
            None
        }
    })?;
    let _ = st.row.class_list().remove_1("lifting");
    let _ = st.row.remove_attribute("style");
    mark(None);
    let list = list_of(&st.row);
    Some((st, list))
}

pub fn grip_up(e: PointerEvent, store: Store) {
    let Some((st, list)) = finish_touch(&e) else {
        return;
    };
    if let (Some((target, after)), Some(list), Some(moving)) = (st.target, list, id_of(&st.row)) {
        commit(store, &list, moving, target, after);
    }
}

pub fn grip_cancel(e: PointerEvent) {
    let _ = finish_touch(&e);
}

// ---- keyboard: arrow keys on the grip ----

pub fn grip_key(e: KeyboardEvent, id: Uuid, store: Store) {
    let step: isize = match e.key().as_str() {
        "ArrowUp" => -1,
        "ArrowDown" => 1,
        _ => return,
    };
    let Some(grip) = e
        .current_target()
        .and_then(|t| t.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Some(list) = grip
        .closest(ROW)
        .ok()
        .flatten()
        .and_then(|row| list_of(&row))
    else {
        return;
    };
    e.prevent_default();
    e.stop_propagation();
    let ids = row_ids(&list);
    let Some(at) = ids.iter().position(|i| *i == id) else {
        return;
    };
    let Some(next) = at.checked_add_signed(step).filter(|n| *n < ids.len()) else {
        return;
    };
    store.move_task(ids.clone(), id, ids[next], step > 0);
    store.notify(format!("Position {} von {}", next + 1, ids.len()), None);
    // the row is rebuilt after a move: give the focus back to its grip
    set_timeout(
        move || {
            let found = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| {
                    d.query_selector(&format!(".task-row[data-id=\"{id}\"] .row-grip"))
                        .ok()
                        .flatten()
                })
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(el) = found {
                let _ = el.focus();
            }
        },
        Duration::from_millis(30),
    );
}
