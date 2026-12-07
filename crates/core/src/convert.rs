//! Turn a to-do into an appointment and back.
//!
//! Both directions build a *new* item (new id) from the old one; the caller removes the
//! old one. Kept: title, date, time, category, notes, repeat rule and reminders.
//! Not kept: priority, tags beyond the first category, my-day mark, history log.

use chrono::{DateTime, NaiveDate, Utc};

use crate::{Event, Task, TaskStatus};

/// To-do → appointment. A to-do without a date lands on `today`; one without a time
/// becomes an all-day appointment. Steps move into the notes as a check list.
/// A finished to-do becomes an appointment that is ticked off on its day.
pub fn task_to_event(t: &Task, today: NaiveDate, now: DateTime<Utc>) -> Event {
    let date = t.due.unwrap_or(today);
    let mut e = Event::new(&t.title, date, now);
    e.start = t.due_time;
    e.end = t.end_time;
    e.category = t.categories().first().map(|c| c.to_string());
    e.notes = notes_with_steps(t);
    e.recurrence = t.recurrence;
    e.remind = t.remind;
    e.remind_more = t.remind_more.clone();
    if t.status == TaskStatus::Done {
        e.done_dates.push(date);
    }
    e
}

/// Appointment → to-do (kept as a to-do even if it has a time: `appointment = Some(false)`).
/// A repeating appointment becomes a repeating to-do starting at its next open
/// occurrence (today or later); a single ticked-off appointment becomes a finished
/// to-do (no XP is given for that).
pub fn event_to_task(e: &Event, today: NaiveDate, now: DateTime<Utc>) -> Task {
    let mut t = Task::new(&e.title, now);
    t.notes = e.notes.clone();
    t.area = e.category.clone();
    t.due_time = e.start;
    t.appointment = Some(false);
    t.recurrence = e.recurrence;
    t.remind = e.remind;
    t.remind_more = e.remind_more.clone();
    t.due = Some(match e.recurrence {
        Some(r) => r
            .occurrences(e.date, today, today + chrono::Duration::days(800))
            .into_iter()
            .find(|d| !e.done_dates.contains(d))
            .unwrap_or(e.date),
        None => e.date,
    });
    if e.recurrence.is_none() && !e.done_dates.is_empty() {
        t.status = TaskStatus::Done;
        t.done_at = Some(now);
        t.done_on = e.done_dates.last().copied();
    }
    t
}

fn notes_with_steps(t: &Task) -> String {
    // events have no own fields for room and equipment: keep them as text
    let mut notes = t.notes.trim_end().to_string();
    let mut extra = Vec::new();
    if let Some(r) = t.room.as_deref().filter(|r| !r.is_empty()) {
        extra.push(format!("Raum: {r}"));
    }
    if !t.tech.is_empty() {
        extra.push(format!("Technik: {}", t.tech.join(", ")));
    }
    if !extra.is_empty() {
        if !notes.is_empty() {
            notes.push_str("\n\n");
        }
        notes.push_str(&extra.join("\n"));
    }
    let t = &Task { notes, ..t.clone() };
    if t.steps.is_empty() {
        return t.notes.clone();
    }
    let steps: Vec<String> = t
        .steps
        .iter()
        .map(|s| format!("- [{}] {}", if s.done { "x" } else { " " }, s.text))
        .collect();
    if t.notes.trim().is_empty() {
        steps.join("\n")
    } else {
        format!("{}\n\n{}", t.notes.trim_end(), steps.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Freq, Recurrence, Step};
    use chrono::NaiveTime;
    use uuid::Uuid;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn room_and_tech_move_into_the_notes() {
        let now = Utc::now();
        let mut t = Task::new("Prüfung", now);
        t.due = NaiveDate::from_ymd_opt(2026, 12, 10);
        t.room = Some("144".into());
        t.tech = vec!["Stiller Alarm".into(), "Scanner".into()];
        let e = task_to_event(&t, t.due.unwrap(), now);
        assert!(e.notes.contains("Raum: 144"));
        assert!(e.notes.contains("Technik: Stiller Alarm, Scanner"));
    }

    #[test]
    fn task_becomes_event_and_keeps_fields() {
        let now = Utc::now();
        let mut t = Task::new("Zahnarzt", now);
        t.due = Some(day(5));
        t.due_time = NaiveTime::from_hms_opt(14, 0, 0);
        t.area = Some("Privat".into());
        t.notes = "Karte mitnehmen".into();
        t.recurrence = Some(Recurrence::every(Freq::Yearly));
        t.remind = Some(30);
        t.remind_more = vec![1440];
        t.steps.push(Step {
            id: Uuid::now_v7(),
            text: "Termin bestätigen".into(),
            done: true,
        });
        let e = task_to_event(&t, day(1), now);
        assert_ne!(e.meta.id, t.meta.id);
        assert_eq!(e.title, "Zahnarzt");
        assert_eq!(e.date, day(5));
        assert_eq!(e.start, t.due_time);
        assert_eq!(e.category.as_deref(), Some("Privat"));
        assert_eq!(e.recurrence, t.recurrence);
        assert_eq!((e.remind, e.remind_more.clone()), (Some(30), vec![1440]));
        assert!(e.notes.starts_with("Karte mitnehmen"));
        assert!(e.notes.contains("- [x] Termin bestätigen"));
        assert!(e.done_dates.is_empty());
    }

    #[test]
    fn task_without_date_or_time_is_all_day_today() {
        let now = Utc::now();
        let e = task_to_event(&Task::new("Idee", now), day(3), now);
        assert_eq!(e.date, day(3));
        assert_eq!(e.start, None);
    }

    #[test]
    fn done_task_becomes_ticked_event() {
        let now = Utc::now();
        let mut t = Task::new("Bericht", now);
        t.due = Some(day(2));
        t.complete(now, day(2));
        let e = task_to_event(&t, day(4), now);
        assert_eq!(e.done_dates, vec![day(2)]);
    }

    #[test]
    fn event_becomes_todo_with_time_kept() {
        let now = Utc::now();
        let mut e = Event::new("Meeting", day(7), now);
        e.start = NaiveTime::from_hms_opt(9, 30, 0);
        e.category = Some("Arbeit".into());
        e.remind = Some(10);
        let t = event_to_task(&e, day(1), now);
        assert_eq!(t.due, Some(day(7)));
        assert_eq!(t.due_time, e.start);
        assert_eq!(t.area.as_deref(), Some("Arbeit"));
        assert!(!t.is_appointment());
        assert_eq!(t.remind, Some(10));
        assert!(t.is_open());
    }

    #[test]
    fn done_single_event_becomes_done_task_without_xp() {
        let now = Utc::now();
        let mut e = Event::new("Anruf", day(2), now);
        e.toggle_done(day(2));
        let t = event_to_task(&e, day(4), now);
        assert_eq!(t.status, TaskStatus::Done);
        assert_eq!(t.xp_awarded, 0);
        assert_eq!(t.done_on, Some(day(2)));
    }

    #[test]
    fn repeating_event_starts_at_next_open_occurrence() {
        let now = Utc::now();
        let mut e = Event::new("Team", day(1), now);
        e.recurrence = Some(Recurrence::every(Freq::Daily));
        e.toggle_done(day(4));
        let t = event_to_task(&e, day(4), now);
        assert_eq!(t.due, Some(day(5)));
        assert!(t.is_open());
        assert_eq!(t.recurrence, e.recurrence);
    }
}
