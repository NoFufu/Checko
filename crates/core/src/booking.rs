//! Reads a room booking (text from a screenshot, e.g. via OCR) into an appointment:
//! date, time, title, room and especially the equipment ("Technik") to set up.
//!
//! The text is expected to look like the booking screen of the room planner:
//!
//! ```text
//! Donnerstag, 10.12.2026  08.30 - 15.00 Uhr  (100671/157496) Fachkundeprüfung …
//! Raum: 144
//! Raumgruppe: Bielefeld
//! Anzahl der Teilnehmenden : 6
//! Veranstaltet von: Volker Uflacker
//! 1 Stück  Stiller Alarm  Bereitstellung: 08.30
//! ```
//!
//! OCR is never perfect, so the reader is tolerant and the app lets the user
//! check every value before saving.

use chrono::{NaiveDate, NaiveTime};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Booking {
    pub title: String,
    pub date: Option<NaiveDate>,
    pub start: Option<NaiveTime>,
    pub end: Option<NaiveTime>,
    pub room: Option<String>,
    /// One entry per piece of equipment, e.g. "Stiller Alarm · bereit 08:30".
    pub tech: Vec<String>,
    /// Further details (room group, participants, organiser, cost centre), one per line.
    pub notes: String,
}

impl Booking {
    /// Anything useful found at all?
    pub fn is_empty(&self) -> bool {
        self.date.is_none() && self.room.is_none() && self.tech.is_empty() && self.title.is_empty()
    }
}

const LABELS: [&str; 6] = [
    "raumgruppe",
    "raum",
    "anzahl",
    "terminstatus",
    "kostenstelle",
    "veranstaltet",
];

fn trim_token(t: &str) -> &str {
    t.trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '(' | ')' | '[' | ']' | '|'))
}

fn parse_date(token: &str) -> Option<NaiveDate> {
    let t = trim_token(token).trim_end_matches('.');
    let mut it = t.split('.');
    let d: u32 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let y: i32 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1000..=9999).contains(&y) {
        return None;
    }
    NaiveDate::from_ymd_opt(y, m, d)
}

/// "08.30", "8:30" or "08,30".
fn parse_time(token: &str) -> Option<NaiveTime> {
    let t = trim_token(token);
    let (h, m) = t.split_once(['.', ':', ','])?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

/// Drops checkbox / icon leftovers ("O", "|", "☐") from the end of a line.
fn strip_noise(tokens: &mut Vec<&str>) {
    while let Some(last) = tokens.last() {
        let junk = last.chars().count() <= 1 && !last.chars().all(|c| c.is_ascii_digit())
            || last.chars().all(|c| !c.is_alphanumeric());
        if junk {
            tokens.pop();
        } else {
            break;
        }
    }
}

fn label_of(line: &str) -> Option<(&'static str, &str)> {
    let (head, value) = line.split_once([':', ';'])?;
    let head = head.trim().to_lowercase();
    LABELS
        .iter()
        .find(|l| head.starts_with(**l))
        .map(|l| (*l, value.trim()))
}

/// One equipment line: "1 Stück Stiller Alarm Bereitstellung: 08.30".
fn parse_tech_line(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    let (head, ready) = match lower.find("bereitstellung") {
        Some(i) => (
            &line[..i],
            line[i + "bereitstellung".len()..]
                .split_whitespace()
                .find_map(parse_time),
        ),
        None => (line, None),
    };
    let mut tokens: Vec<&str> = head.split_whitespace().collect();
    strip_noise(&mut tokens);
    // leading "1 Stück"
    let mut qty = 1u32;
    if tokens.len() >= 2 {
        if let Ok(n) = tokens[0].parse::<u32>() {
            let unit = tokens[1].to_lowercase();
            if unit.starts_with("st") {
                qty = n.max(1);
                tokens.drain(..2);
            }
        }
    }
    // leading noise such as a checkbox before the name
    while tokens.first().is_some_and(|t| t.chars().count() <= 1) {
        tokens.remove(0);
    }
    let name = tokens.join(" ");
    if name.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return None;
    }
    let mut out = if qty > 1 {
        format!("{qty}× {name}")
    } else {
        name
    };
    if let Some(r) = ready {
        out.push_str(&format!(" · bereit {}", r.format("%H:%M")));
    }
    Some(out)
}

pub fn parse_booking(text: &str) -> Booking {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut b = Booking::default();

    // date, times and title come from the first line that holds a date
    let mut title_end = 0;
    if let Some((i, line)) = lines
        .iter()
        .enumerate()
        .find(|(_, l)| l.split_whitespace().any(|t| parse_date(t).is_some()))
    {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let date_at = tokens
            .iter()
            .position(|t| parse_date(t).is_some())
            .unwrap_or(0);
        b.date = parse_date(tokens[date_at]);
        let mut after = date_at + 1;
        let mut times = Vec::new();
        for (k, t) in tokens.iter().enumerate().skip(date_at + 1) {
            if let Some(tm) = parse_time(t) {
                if times.len() < 2 {
                    times.push(tm);
                    after = k + 1;
                }
            } else if t.eq_ignore_ascii_case("uhr") && !times.is_empty() {
                after = k + 1;
                break;
            }
        }
        b.start = times.first().copied();
        b.end = times.get(1).copied().filter(|e| Some(*e) > b.start);
        let mut rest: Vec<&str> = tokens[after..].to_vec();
        // dashes between the times
        while rest
            .first()
            .is_some_and(|t| matches!(*t, "-" | "–" | "bis"))
        {
            rest.remove(0);
        }
        strip_noise(&mut rest);
        b.title = rest.join(" ");
        title_end = i + 1;
        // the title may continue on the next line(s) until the first label
        for l in lines.iter().skip(i + 1).take(2) {
            if label_of(l).is_some() || l.contains(':') {
                break;
            }
            let mut t: Vec<&str> = l.split_whitespace().collect();
            strip_noise(&mut t);
            if t.is_empty() {
                break;
            }
            if !b.title.is_empty() {
                b.title.push(' ');
            }
            b.title.push_str(&t.join(" "));
            title_end += 1;
        }
    }

    // labelled lines, then the equipment below the last label
    let mut last_label = None;
    let mut notes = Vec::new();
    for (i, l) in lines.iter().enumerate().skip(title_end.saturating_sub(1)) {
        let Some((label, value)) = label_of(l) else {
            continue;
        };
        last_label = Some(i);
        let value = value.trim();
        match label {
            "raum" => {
                if !value.is_empty() {
                    b.room = Some(value.to_string());
                }
            }
            "raumgruppe" => notes.push(format!("Raumgruppe: {value}")),
            "anzahl" => notes.push(format!("Teilnehmende: {value}")),
            "kostenstelle" => notes.push(format!("Kostenstelle: {value}")),
            "veranstaltet" => notes.push(format!("Veranstaltet von: {value}")),
            _ => {}
        }
    }
    b.notes = notes.join("\n");
    if let Some(i) = last_label {
        for l in lines.iter().skip(i + 1) {
            if let Some(t) = parse_tech_line(l) {
                if !b.tech.contains(&t) {
                    b.tech.push(t);
                }
            }
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Donnerstag, 10.12.2026 08.30 - 15.00 Uhr (100671/157496) Fachkundeprüfung Straßenpersonenverkehr - O
mündlich-
Raum: 144
Raumgruppe: Bielefeld
Anzahl der Teilnehmenden : 6
Terminstatus: Gebucht
Kostenstelle: 1030303
Veranstaltet von: Volker Uflacker
1 Stück Stiller Alarm Bereitstellung: 08.30 O
Personalausweis-Scanner Bereitstellung: 08.30 [J
";

    #[test]
    fn reads_the_room_booking() {
        let b = parse_booking(SAMPLE);
        assert_eq!(b.date, NaiveDate::from_ymd_opt(2026, 12, 10));
        assert_eq!(b.start, NaiveTime::from_hms_opt(8, 30, 0));
        assert_eq!(b.end, NaiveTime::from_hms_opt(15, 0, 0));
        assert_eq!(
            b.title,
            "(100671/157496) Fachkundeprüfung Straßenpersonenverkehr mündlich-"
        );
        assert_eq!(b.room.as_deref(), Some("144"));
        assert_eq!(
            b.tech,
            vec![
                "Stiller Alarm · bereit 08:30",
                "Personalausweis-Scanner · bereit 08:30"
            ]
        );
        assert!(b.notes.contains("Raumgruppe: Bielefeld"));
        assert!(b.notes.contains("Teilnehmende: 6"));
        assert!(b.notes.contains("Veranstaltet von: Volker Uflacker"));
    }

    #[test]
    fn quantity_and_missing_time() {
        let b = parse_booking("Raum: 12\n2 Stück Beamer\n3 Stk HDMI-Kabel Bereitstellung: 7:45");
        assert_eq!(b.tech, vec!["2× Beamer", "3× HDMI-Kabel · bereit 07:45"]);
        assert_eq!(b.date, None);
    }

    #[test]
    fn colon_times_and_ocr_noise() {
        let b = parse_booking("Montag, 7.12.2026 9:00 - 10:30 Uhr Prüfung\nRaum : 511 [10]\nVeranstaltet von: X\n| Stiller Alarm");
        assert_eq!(b.start, NaiveTime::from_hms_opt(9, 0, 0));
        assert_eq!(b.room.as_deref(), Some("511 [10]"));
        assert_eq!(b.tech, vec!["Stiller Alarm"]);
    }

    #[test]
    fn unrelated_text_is_empty() {
        assert!(parse_booking("Hallo Welt, das ist kein Termin").is_empty());
        assert!(parse_booking("").is_empty());
    }
}
