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
//! check every value before saving. A screenshot can show several bookings.

use chrono::{NaiveDate, NaiveTime};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Booking {
    pub title: String,
    pub date: Option<NaiveDate>,
    pub start: Option<NaiveTime>,
    pub end: Option<NaiveTime>,
    pub room: Option<String>,
    /// One entry per piece of equipment, e.g. "Stiller Alarm". An entry whose
    /// ready time differs from `ready` carries its own ("· bereit 09:00").
    pub tech: Vec<String>,
    /// When the equipment has to be set up (the earliest "Bereitstellung").
    pub ready: Option<NaiveTime>,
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

pub(crate) fn parse_date(token: &str) -> Option<NaiveDate> {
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
pub(crate) fn parse_time(token: &str) -> Option<NaiveTime> {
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

/// One equipment line: "1 Stück Stiller Alarm Bereitstellung: 08.30". Returns the
/// text and its ready time. A line "IT-Info bitte …" is a hint, kept as "Info: …".
fn parse_tech_line(line: &str) -> Option<(String, Option<NaiveTime>)> {
    let lower = line.to_lowercase();
    for key in ["it-info", "it info"] {
        if let Some(i) = lower.find(key) {
            let rest = line[i + key.len()..].trim();
            let mut tokens: Vec<&str> = rest.split_whitespace().collect();
            strip_noise(&mut tokens);
            let text = tokens.join(" ");
            return (!text.is_empty()).then(|| (format!("Info: {text}"), None));
        }
    }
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
    // leading noise such as a checkbox or "- - -" before the name
    while tokens
        .first()
        .is_some_and(|t| t.chars().count() <= 1 || t.chars().all(|c| !c.is_alphanumeric()))
    {
        tokens.remove(0);
    }
    let name = tokens.join(" ");
    if name.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return None;
    }
    Some((
        if qty > 1 {
            format!("{qty}× {name}")
        } else {
            name
        },
        ready,
    ))
}

fn is_booking_start(line: &str) -> bool {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    tokens.iter().any(|t| parse_date(t).is_some()) && tokens.iter().any(|t| parse_time(t).is_some())
}

/// Every booking found in the text (a screenshot can show several).
pub fn parse_bookings(text: &str) -> Vec<Booking> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let starts: Vec<usize> = (0..lines.len())
        .filter(|i| is_booking_start(lines[*i]))
        .collect();
    if starts.is_empty() {
        let b = parse_one(&lines);
        return if b.is_empty() { Vec::new() } else { vec![b] };
    }
    starts
        .iter()
        .enumerate()
        .map(|(n, &from)| {
            let to = starts.get(n + 1).copied().unwrap_or(lines.len());
            parse_one(&lines[from..to])
        })
        .filter(|b| !b.is_empty())
        .collect()
}

/// Drops the booking number "(100671/157496)" in front of a title.
fn strip_number(title: &str) -> String {
    let mut it = title.splitn(2, ' ');
    let first = it.next().unwrap_or("");
    if first.starts_with('(')
        && first.ends_with(')')
        && first.contains('/')
        && first.chars().any(|c| c.is_ascii_digit())
    {
        it.next().unwrap_or("").trim().to_string()
    } else {
        title.trim().to_string()
    }
}

fn parse_one(lines: &[&str]) -> Booking {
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
    for (i, l) in lines.iter().enumerate().skip(title_end.saturating_sub(1)) {
        let Some((label, value)) = label_of(l) else {
            continue;
        };
        last_label = Some(i);
        let value = value.trim();
        if label == "raum" && !value.is_empty() {
            b.room = Some(value.to_string());
        }
    }
    b.title = strip_number(&b.title);
    let mut found: Vec<(String, Option<NaiveTime>)> = Vec::new();
    if let Some(i) = last_label {
        for l in lines.iter().skip(i + 1) {
            if let Some(t) = parse_tech_line(l) {
                if !found.iter().any(|f| f.0 == t.0) {
                    found.push(t);
                }
            }
        }
    }
    b.ready = found.iter().filter_map(|f| f.1).min();
    b.tech = found
        .into_iter()
        .map(|(name, r)| match r {
            Some(r) if Some(r) != b.ready => format!("{name} · bereit {}", r.format("%H:%M")),
            _ => name,
        })
        .collect();
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Booking {
        parse_bookings(text).into_iter().next().unwrap_or_default()
    }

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
        let b = one(SAMPLE);
        assert_eq!(b.date, NaiveDate::from_ymd_opt(2026, 12, 10));
        assert_eq!(b.start, NaiveTime::from_hms_opt(8, 30, 0));
        assert_eq!(b.end, NaiveTime::from_hms_opt(15, 0, 0));
        assert_eq!(b.title, "Fachkundeprüfung Straßenpersonenverkehr mündlich-");
        assert_eq!(b.room.as_deref(), Some("144"));
        assert_eq!(b.tech, vec!["Stiller Alarm", "Personalausweis-Scanner"]);
        assert_eq!(b.ready, NaiveTime::from_hms_opt(8, 30, 0));
    }

    #[test]
    fn several_bookings_in_one_screenshot() {
        let text = "\
Montag, 07.12.2026 11.00 - 18.00 Uhr (128158/200949) Vollversammlung
Raum: 528
Veranstaltet von: Petra
- - - IT-Info bitte auf Podium 1 Tischmikrofon und 1 Tischmikrofon auf Stehpult
1 Stück Notebook Bereitstellung: 11.00
Presenter Bereitstellung: 11.00
2 Stück Handmikrofone Bereitstellung: 11.00
Montag, 07.12.2026 15.00 - 18.00 Uhr (127863/200603) Prüfung
Raum: ServiceCenter
Veranstaltet von: Gabriele
Presenter Bereitstellung: 15.00
Mittwoch, 09.12.2026 08.30 - 12.30 Uhr (101514/159213) Prüfung EU-Fahrerqualifikation (BKrFQG)
Raum: OW-Saal
Tablet-Box 1 (16 Tablets) Bereitstellung: 08.30
Personalausweis-Scanner Bereitstellung: 09.00
";
        let all = parse_bookings(text);
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].title, "Vollversammlung");
        assert_eq!(all[0].room.as_deref(), Some("528"));
        assert_eq!(all[0].ready, NaiveTime::from_hms_opt(11, 0, 0));
        assert_eq!(
            all[0].tech,
            vec![
                "Info: bitte auf Podium 1 Tischmikrofon und 1 Tischmikrofon auf Stehpult",
                "Notebook",
                "Presenter",
                "2× Handmikrofone"
            ]
        );
        assert_eq!(all[1].room.as_deref(), Some("ServiceCenter"));
        assert_eq!(all[1].tech, vec!["Presenter"]);
        assert_eq!(all[1].ready, NaiveTime::from_hms_opt(15, 0, 0));
        // a different ready time is kept on its own line
        assert_eq!(
            all[2].tech,
            vec![
                "Tablet-Box 1 (16 Tablets)",
                "Personalausweis-Scanner · bereit 09:00"
            ]
        );
    }

    #[test]
    fn quantity_and_missing_time() {
        let b = one("Raum: 12\n2 Stück Beamer\n3 Stk HDMI-Kabel Bereitstellung: 7:45");
        assert_eq!(b.tech, vec!["2× Beamer", "3× HDMI-Kabel"]);
        assert_eq!(b.ready, NaiveTime::from_hms_opt(7, 45, 0));
        assert_eq!(b.date, None);
    }

    #[test]
    fn colon_times_and_ocr_noise() {
        let b = one("Montag, 7.12.2026 9:00 - 10:30 Uhr Prüfung\nRaum : 511 [10]\nVeranstaltet von: X\n| Stiller Alarm");
        assert_eq!(b.start, NaiveTime::from_hms_opt(9, 0, 0));
        assert_eq!(b.room.as_deref(), Some("511 [10]"));
        assert_eq!(b.tech, vec!["Stiller Alarm"]);
    }

    #[test]
    fn unrelated_text_is_empty() {
        assert!(parse_bookings("Hallo Welt, das ist kein Termin").is_empty());
        assert!(parse_bookings("").is_empty());
    }
}
