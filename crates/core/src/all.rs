//! "Alles" view: every open task and appointment in one list, sorted by date.

use chrono::{Duration, NaiveDate};

use crate::{items_between, CalendarItem, Event, ItemKind, Task};

/// Open entries sorted by date: overdue tasks first, then one list per day
/// from `today` for `days` days. Done entries and past events are left out.
/// Tasks without a date are not part of it (see `open_todos`).
pub fn all_by_date(
    events: &[Event],
    tasks: &[Task],
    today: NaiveDate,
    days: i64,
) -> (Vec<CalendarItem>, Vec<(NaiveDate, Vec<CalendarItem>)>) {
    let from = tasks
        .iter()
        .filter(|t| !t.is_deleted() && t.status != crate::TaskStatus::Done)
        .filter_map(|t| t.due)
        .min()
        .map_or(today, |d| d.min(today));
    let mut overdue = Vec::new();
    let mut out: Vec<(NaiveDate, Vec<CalendarItem>)> = Vec::new();
    for i in items_between(events, tasks, from, today + Duration::days(days)) {
        if i.done {
            continue;
        }
        if i.date < today {
            if i.kind == ItemKind::Task {
                overdue.push(i);
            }
            continue;
        }
        match out.last_mut() {
            Some((d, v)) if *d == i.date => v.push(i),
            _ => out.push((i.date, vec![i])),
        }
    }
    (overdue, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap() + Duration::days(n)
    }

    #[test]
    fn sorts_tasks_and_events_by_date() {
        let now = Utc::now();
        let mut late = Task::new("Alt", now);
        late.due = Some(day(-2));
        let mut soon = Task::new("Bald", now);
        soon.due = Some(day(1));
        let undated = Task::new("Irgendwann", now);
        let mut done = Task::new("Fertig", now);
        done.due = Some(day(0));
        done.status = crate::TaskStatus::Done;
        let ev = Event::new("Zahnarzt", day(0), now);
        let (overdue, days) = all_by_date(&[ev], &[soon, late, undated, done], day(0), 30);
        assert_eq!(overdue.len(), 1);
        assert_eq!(overdue[0].title, "Alt");
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].0, day(0));
        assert_eq!(days[0].1[0].title, "Zahnarzt");
        assert_eq!(days[1].1[0].title, "Bald");
    }
}
