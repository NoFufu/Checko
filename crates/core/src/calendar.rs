//! Calendar: events, simple repeat rules and the combined view of events + tasks.

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Meta, Priority, Task, TaskStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Freq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// "Every `interval` days/weeks/months/years", optionally until a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recurrence {
    pub freq: Freq,
    pub interval: u32,
    #[serde(default)]
    pub until: Option<NaiveDate>,
    /// Weekly only: chosen weekdays as bits (Mo = 1, Di = 2, … So = 64).
    /// 0 = the weekday of the start date.
    #[serde(default)]
    pub weekdays: u8,
}

pub const WEEKDAY_SHORT: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

fn add_months(d: NaiveDate, months: u32) -> NaiveDate {
    let total = d.year() * 12 + d.month0() as i32 + months as i32;
    let (y, m) = (total / 12, total % 12 + 1);
    // clamp e.g. 31 Jan + 1 month -> 28/29 Feb
    (1..=d.day())
        .rev()
        .find_map(|day| NaiveDate::from_ymd_opt(y, m as u32, day))
        .unwrap_or(d)
}

impl Recurrence {
    pub fn every(freq: Freq) -> Self {
        Self {
            freq,
            interval: 1,
            until: None,
            weekdays: 0,
        }
    }

    /// Chosen weekdays (Mo = 0 … So = 6) for a weekly rule.
    pub fn weekday_list(&self) -> Vec<u32> {
        if self.freq != Freq::Weekly {
            return Vec::new();
        }
        (0..7).filter(|i| self.weekdays & (1 << i) != 0).collect()
    }

    /// All occurrences from `start` on, in order (endless; callers bound it).
    fn dates(&self, start: NaiveDate) -> Box<dyn Iterator<Item = NaiveDate> + '_> {
        let days = self.weekday_list();
        if days.is_empty() {
            return Box::new((0..100_000).map(move |n| self.nth(start, n)));
        }
        let monday = start - Duration::days(start.weekday().num_days_from_monday() as i64);
        let step = self.interval.max(1) as i64;
        Box::new(
            (0..100_000i64)
                .flat_map(move |n| {
                    let week = monday + Duration::weeks(n * step);
                    days.clone()
                        .into_iter()
                        .map(move |d| week + Duration::days(d as i64))
                })
                .filter(move |d| *d >= start),
        )
    }

    /// The n-th occurrence after `start` (n = 0 is `start` itself).
    fn nth(&self, start: NaiveDate, n: u32) -> NaiveDate {
        let k = n * self.interval.max(1);
        match self.freq {
            Freq::Daily => start + Duration::days(k as i64),
            Freq::Weekly => start + Duration::weeks(k as i64),
            Freq::Monthly => add_months(start, k),
            Freq::Yearly => add_months(start, k * 12),
        }
    }

    /// First occurrence strictly after `after`.
    pub fn next_after(&self, start: NaiveDate, after: NaiveDate) -> Option<NaiveDate> {
        self.dates(start)
            .take_while(|d| self.until.is_none_or(|u| *d <= u))
            .find(|d| *d > after)
    }

    /// All occurrences in `from..=to`.
    pub fn occurrences(&self, start: NaiveDate, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
        self.dates(start)
            .take_while(|d| *d <= to && self.until.is_none_or(|u| *d <= u))
            .filter(|d| *d >= from)
            .collect()
    }

    /// German label, e.g. "Jede Woche", "Alle 2 Monate".
    pub fn label(&self) -> String {
        let (one, many) = match self.freq {
            Freq::Daily => ("Jeden Tag", "Tage"),
            Freq::Weekly => ("Jede Woche", "Wochen"),
            Freq::Monthly => ("Jeden Monat", "Monate"),
            Freq::Yearly => ("Jedes Jahr", "Jahre"),
        };
        let base = if self.interval <= 1 {
            one.to_string()
        } else {
            format!("Alle {} {many}", self.interval)
        };
        let days = self.weekday_list();
        if days.is_empty() {
            return base;
        }
        let names: Vec<&str> = days.iter().map(|i| WEEKDAY_SHORT[*i as usize]).collect();
        if self.interval <= 1 {
            format!("Jede Woche: {}", names.join(", "))
        } else {
            format!("{base}: {}", names.join(", "))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub meta: Meta,
    pub title: String,
    pub date: NaiveDate,
    #[serde(default)]
    pub start: Option<NaiveTime>,
    #[serde(default)]
    pub end: Option<NaiveTime>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub recurrence: Option<Recurrence>,
    /// Reminder: minutes before the start (all-day: before 09:00). `None` = off.
    #[serde(default)]
    pub remind: Option<u32>,
    /// Further reminders (minutes before), besides `remind`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remind_more: Vec<u32>,
    /// UID from an imported calendar file, so a re-import updates instead of duplicating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_uid: Option<String>,
    /// File the event was imported from (e.g. "outlook.ics"), to remove an import again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// Days on which this event (or one occurrence of a repeating event) was ticked off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_dates: Vec<NaiveDate>,
}

impl Event {
    pub fn new(title: &str, date: NaiveDate, now: DateTime<Utc>) -> Self {
        Self {
            meta: Meta::new(now),
            title: title.trim().to_string(),
            date,
            start: None,
            end: None,
            category: None,
            notes: String::new(),
            recurrence: None,
            remind: None,
            remind_more: Vec::new(),
            source_uid: None,
            source_name: None,
            done_dates: Vec::new(),
        }
    }

    /// Tick off or reopen the occurrence on `date`; returns whether it is now done.
    pub fn toggle_done(&mut self, date: NaiveDate) -> bool {
        if let Some(i) = self.done_dates.iter().position(|d| *d == date) {
            self.done_dates.remove(i);
            false
        } else {
            self.done_dates.push(date);
            true
        }
    }

    pub fn dates_between(&self, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
        match self.recurrence {
            Some(r) => r.occurrences(self.date, from, to),
            None if self.date >= from && self.date <= to => vec![self.date],
            None => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Event,
    Task,
}

/// One entry on a calendar day (an event occurrence or a task due that day).
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarItem {
    pub kind: ItemKind,
    pub id: Uuid,
    pub title: String,
    pub date: NaiveDate,
    pub start: Option<NaiveTime>,
    pub end: Option<NaiveTime>,
    pub category: Option<String>,
    pub done: bool,
    pub priority: Option<Priority>,
    pub repeats: bool,
    /// Time block look (events and appointment tasks) instead of a to-do chip.
    pub appointment: bool,
    /// Room of an appointment (shown next to the time).
    pub room: Option<String>,
    /// Minutes before the start to send a reminder.
    pub remind: Option<u32>,
    /// Further reminders (minutes before the start).
    pub remind_more: Vec<u32>,
}

/// Events and due tasks between two dates, sorted by date and time
/// (open before done, all-day items first within a day).
pub fn items_between(
    events: &[Event],
    tasks: &[Task],
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<CalendarItem> {
    let mut out = Vec::new();
    for e in events.iter().filter(|e| e.meta.deleted_at.is_none()) {
        for d in e.dates_between(from, to) {
            out.push(CalendarItem {
                kind: ItemKind::Event,
                id: e.meta.id,
                title: e.title.clone(),
                date: d,
                start: e.start,
                end: e.end,
                category: e.category.clone(),
                done: e.done_dates.contains(&d),
                priority: None,
                repeats: e.recurrence.is_some(),
                appointment: true,
                room: None,
                remind: e.remind,
                remind_more: e.remind_more.clone(),
            });
        }
    }
    for t in tasks.iter().filter(|t| !t.is_deleted()) {
        let Some(d) = t.due else { continue };
        if d < from || d > to {
            continue;
        }
        out.push(CalendarItem {
            kind: ItemKind::Task,
            id: t.meta.id,
            title: t.title.clone(),
            date: d,
            start: t.due_time,
            end: t.end_time.filter(|e| t.due_time.is_some_and(|s| *e > s)),
            category: t.area.clone(),
            done: t.status == TaskStatus::Done,
            priority: Some(t.priority),
            repeats: t.recurrence.is_some(),
            appointment: t.is_appointment(),
            room: t.room.clone().filter(|r| !r.trim().is_empty()),
            remind: t.remind,
            remind_more: t.remind_more.clone(),
        });
    }
    // per day: open before done, all-day before timed, then by time
    out.sort_by(|a, b| {
        (
            a.date,
            a.done,
            a.start.is_some(),
            a.start,
            a.kind == ItemKind::Task,
        )
            .cmp(&(
                b.date,
                b.done,
                b.start.is_some(),
                b.start,
                b.kind == ItemKind::Task,
            ))
    });
    out
}

/// 6 weeks × 7 days for a month view, starting on the Monday on/before the 1st.
pub fn month_grid(year: i32, month: u32) -> Vec<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
    let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    (0..42).map(|i| start + Duration::days(i)).collect()
}

/// Same day in the previous / next month (clamped), for month navigation.
pub fn shift_month(d: NaiveDate, delta: i32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(d);
    if delta >= 0 {
        add_months(first, delta as u32)
    } else {
        let total = first.year() * 12 + first.month0() as i32 + delta;
        NaiveDate::from_ymd_opt(total.div_euclid(12), (total.rem_euclid(12) + 1) as u32, 1)
            .unwrap_or(first)
    }
}

/// All reminder offsets (minutes before) of an item: the first one plus the
/// further ones, sorted, without doubles. Biggest offset (earliest) first.
pub fn all_reminds(first: Option<u32>, more: &[u32]) -> Vec<u32> {
    let mut v: Vec<u32> = first.into_iter().chain(more.iter().copied()).collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.dedup();
    v
}

/// Splits a list of offsets back into `(remind, remind_more)`.
pub fn split_reminds(list: &[u32]) -> (Option<u32>, Vec<u32>) {
    let v = all_reminds(None, list);
    match v.split_first() {
        Some((first, rest)) => (Some(*first), rest.to_vec()),
        None => (None, Vec::new()),
    }
}

/// Short German text for an offset, e.g. "15 Min. vorher", "1 Tag vorher".
pub fn remind_label(minutes: u32) -> String {
    match minutes {
        0 => "Zum Zeitpunkt".to_string(),
        m if m % 1440 == 0 => {
            let d = m / 1440;
            format!("{d} {} vorher", if d == 1 { "Tag" } else { "Tage" })
        }
        m if m % 60 == 0 => format!("{} Std. vorher", m / 60),
        m if m > 60 => format!("{} Std. {} Min. vorher", m / 60, m % 60),
        m => format!("{m} Min. vorher"),
    }
}

/// Reference time for all-day items when computing reminders.
pub const ALL_DAY_REMINDER: (u32, u32) = (9, 0);

/// One reminder that is due.
#[derive(Debug, Clone, PartialEq)]
pub struct Reminder {
    /// Stable key (item id + date) so a reminder is only sent once.
    pub key: String,
    pub id: Uuid,
    pub title: String,
    /// e.g. "Heute · 14:00" is built by the caller; here: start time if any.
    pub start: Option<NaiveTime>,
    pub date: NaiveDate,
    /// Local time the reminder fires.
    pub at: NaiveDateTime,
}

/// Reminders (of open events and tasks with `remind` set) that fire in
/// `(after, until]` local time. Repeating events are expanded.
pub fn reminders_between(
    events: &[Event],
    tasks: &[Task],
    after: NaiveDateTime,
    until: NaiveDateTime,
) -> Vec<Reminder> {
    // a reminder can be up to a few days before the item, so look ahead
    let from = after.date();
    let to = until.date() + Duration::days(8);
    let (h, m) = ALL_DAY_REMINDER;
    let mut out: Vec<Reminder> = Vec::new();
    for i in items_between(events, tasks, from, to)
        .into_iter()
        .filter(|i| !i.done)
    {
        let start = i
            .start
            .unwrap_or_else(|| NaiveTime::from_hms_opt(h, m, 0).unwrap_or_default());
        for minutes in all_reminds(i.remind, &i.remind_more) {
            let at = i.date.and_time(start) - Duration::minutes(minutes as i64);
            if at > after && at <= until {
                // the first reminder keeps the old key (already sent ones stay sent)
                let key = if Some(minutes) == i.remind {
                    format!("{}:{}", i.id, i.date)
                } else {
                    format!("{}:{}:{}", i.id, i.date, minutes)
                };
                out.push(Reminder {
                    key,
                    id: i.id,
                    title: i.title.clone(),
                    start: i.start,
                    date: i.date,
                    at,
                });
            }
        }
    }
    out.sort_by_key(|r| r.at);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn event_done_only_for_one_occurrence() {
        let mut e = Event::new("Miete zahlen", d(2026, 12, 1), Utc::now());
        e.recurrence = Some(Recurrence::every(Freq::Monthly));
        assert!(e.toggle_done(d(2026, 12, 1)));
        let items = items_between(&[e.clone()], &[], d(2026, 12, 1), d(2027, 1, 31));
        let done: Vec<_> = items.iter().map(|i| i.done).collect();
        assert_eq!(done, vec![true, false]);
        assert!(!e.toggle_done(d(2026, 12, 1)));
        assert!(e.done_dates.is_empty());
    }

    #[test]
    fn recurrence_steps() {
        let weekly = Recurrence::every(Freq::Weekly);
        assert_eq!(
            weekly.next_after(d(2026, 11, 2), d(2026, 11, 20)),
            Some(d(2026, 11, 23))
        );
        let monthly = Recurrence::every(Freq::Monthly);
        assert_eq!(
            monthly.next_after(d(2026, 1, 31), d(2026, 1, 31)),
            Some(d(2026, 2, 28))
        );
        let two_days = Recurrence {
            freq: Freq::Daily,
            interval: 2,
            until: Some(d(2026, 11, 6)),
            weekdays: 0,
        };
        assert_eq!(
            two_days.occurrences(d(2026, 11, 1), d(2026, 11, 1), d(2026, 11, 30)),
            [d(2026, 11, 1), d(2026, 11, 3), d(2026, 11, 5)]
        );
        assert_eq!(two_days.next_after(d(2026, 11, 1), d(2026, 11, 5)), None);
        assert_eq!(
            Recurrence::every(Freq::Yearly).next_after(d(2024, 2, 29), d(2024, 3, 1)),
            Some(d(2025, 2, 28))
        );
        assert_eq!(
            Recurrence {
                freq: Freq::Weekly,
                interval: 2,
                until: None,
                weekdays: 0,
            }
            .label(),
            "Alle 2 Wochen"
        );
    }

    #[test]
    fn weekly_with_chosen_weekdays() {
        // Mo + Mi + Fr, start Montag 2. Nov. 2026
        let r = Recurrence {
            weekdays: 0b001_0101,
            ..Recurrence::every(Freq::Weekly)
        };
        assert_eq!(
            r.occurrences(d(2026, 11, 2), d(2026, 11, 2), d(2026, 11, 9)),
            [
                d(2026, 11, 2),
                d(2026, 11, 4),
                d(2026, 11, 6),
                d(2026, 11, 9)
            ]
        );
        assert_eq!(
            r.next_after(d(2026, 11, 2), d(2026, 11, 6)),
            Some(d(2026, 11, 9))
        );
        assert_eq!(r.label(), "Jede Woche: Mo, Mi, Fr");
        // alle 2 Wochen Di + Do, Start Mittwoch: der Mittwoch selbst zählt nicht
        let r2 = Recurrence {
            interval: 2,
            weekdays: 0b000_1010,
            ..Recurrence::every(Freq::Weekly)
        };
        assert_eq!(
            r2.occurrences(d(2026, 11, 4), d(2026, 11, 1), d(2026, 11, 30)),
            [d(2026, 11, 5), d(2026, 11, 17), d(2026, 11, 19)]
        );
        assert_eq!(r2.label(), "Alle 2 Wochen: Di, Do");
        // until gilt weiter
        let r3 = Recurrence {
            until: Some(d(2026, 11, 4)),
            ..r
        };
        assert_eq!(r3.next_after(d(2026, 11, 2), d(2026, 11, 4)), None);
        // alte Daten ohne `weekdays` bleiben lesbar
        let old: Recurrence = serde_json::from_str(r#"{"freq":"Weekly","interval":1}"#).unwrap();
        assert_eq!(old, Recurrence::every(Freq::Weekly));
    }

    #[test]
    fn grid_and_navigation() {
        let g = month_grid(2026, 11);
        assert_eq!(g.len(), 42);
        assert_eq!(g[0], d(2026, 10, 26)); // Monday before 1 Nov 2026 (a Sunday)
        assert_eq!(shift_month(d(2026, 11, 20), 1), d(2026, 12, 1));
        assert_eq!(shift_month(d(2026, 1, 15), -1), d(2025, 12, 1));
    }

    #[test]
    fn combined_items() {
        let now = Utc::now();
        let mut e = Event::new("Yoga", d(2026, 11, 2), now);
        e.start = NaiveTime::from_hms_opt(18, 0, 0);
        e.recurrence = Some(Recurrence::every(Freq::Weekly));
        let mut t = Task::new("Steuer", now);
        t.due = Some(d(2026, 11, 16));
        let items = items_between(&[e], &[t], d(2026, 11, 16), d(2026, 11, 22));
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].kind, ItemKind::Task); // all-day first
        assert!(items[1].repeats);
    }

    #[test]
    fn done_items_come_last() {
        let now = chrono::Utc::now();
        let day = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut done = Task::new("IHK Veranstaltung", now);
        done.due = Some(day);
        done.status = TaskStatus::Done;
        let mut open = Task::new("Neue Mail", now);
        open.due = Some(day);
        open.due_time = NaiveTime::from_hms_opt(7, 30, 0);
        let items = items_between(&[], &[done, open], day, day);
        assert_eq!(items[0].title, "Neue Mail");
        assert!(items[1].done);
    }

    #[test]
    fn reminders() {
        let now = chrono::Utc::now();
        let day = d(2026, 11, 26);
        let at = |h, m| day.and_hms_opt(h, m, 0).unwrap();
        let mut dentist = Event::new("Zahnarzt", day, now);
        dentist.start = NaiveTime::from_hms_opt(14, 0, 0);
        dentist.remind = Some(15);
        let mut birthday = Event::new("Papa Geburtstag", day, now);
        birthday.remind = Some(0); // all-day → 09:00
        let silent = Event::new("Ohne Erinnerung", day, now);
        let mut task = Task::new("Rezept abholen", now);
        task.due = Some(day);
        task.due_time = NaiveTime::from_hms_opt(8, 0, 0);
        task.remind = Some(60);
        let mut done = task.clone();
        done.meta = Meta::new(now);
        done.status = TaskStatus::Done;

        let events = [dentist, birthday, silent];
        let tasks = [task, done];
        let all = reminders_between(&events, &tasks, at(0, 0), at(23, 59));
        let titles: Vec<_> = all.iter().map(|r| (r.title.as_str(), r.at)).collect();
        assert_eq!(
            titles,
            vec![
                ("Rezept abholen", at(7, 0)),
                ("Papa Geburtstag", at(9, 0)),
                ("Zahnarzt", at(13, 45))
            ]
        );
        // window is (after, until]
        assert_eq!(
            reminders_between(&events, &tasks, at(13, 44), at(13, 45)).len(),
            1
        );
        assert!(reminders_between(&events, &tasks, at(13, 45), at(13, 50)).is_empty());
        // one day before
        let mut ev = Event::new("Flug", d(2026, 11, 27), now);
        ev.start = NaiveTime::from_hms_opt(10, 0, 0);
        ev.remind = Some(24 * 60);
        let r = reminders_between(&[ev], &[], at(9, 0), at(11, 0));
        assert_eq!(r[0].at, at(10, 0));
        assert!(r[0].key.ends_with("2026-11-27"));
    }

    #[test]
    fn several_reminders() {
        let now = chrono::Utc::now();
        let day = d(2026, 11, 26);
        let at = |h, m| day.and_hms_opt(h, m, 0).unwrap();
        let mut ev = Event::new("Zahnarzt", day, now);
        ev.start = NaiveTime::from_hms_opt(14, 0, 0);
        (ev.remind, ev.remind_more) = split_reminds(&[15, 60, 15]);
        assert_eq!((ev.remind, ev.remind_more.clone()), (Some(60), vec![15]));
        let r = reminders_between(&[ev], &[], at(0, 0), at(23, 59));
        let times: Vec<_> = r.iter().map(|r| r.at).collect();
        assert_eq!(times, vec![at(13, 0), at(13, 45)]);
        assert!(r[0].key.ends_with("2026-11-26"));
        assert!(r[1].key.ends_with(":15"));
        assert_eq!(split_reminds(&[]), (None, vec![]));
    }

    #[test]
    fn remind_labels() {
        assert_eq!(remind_label(0), "Zum Zeitpunkt");
        assert_eq!(remind_label(10), "10 Min. vorher");
        assert_eq!(remind_label(90), "1 Std. 30 Min. vorher");
        assert_eq!(remind_label(120), "2 Std. vorher");
        assert_eq!(remind_label(1440), "1 Tag vorher");
        assert_eq!(remind_label(2880), "2 Tage vorher");
    }
}
