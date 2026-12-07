//! Reads the PDF "Tagesplan – tabellarische Übersicht der Standorte" of the room
//! planner into bookings. The PDF is a table, so the reader works with the position
//! of every text piece (the browser delivers them), not with plain text.
//!
//! Columns: Beginn–Ende | Veranstaltet von | Raum | Teilnehmende | Ressourcen
//! (Menge, Name; "09.00 Uhr" = Bereitstellung; "IT-Info: …" = Hinweis) | VA-Nr. | Kostenstelle.
//! The column positions are taken from the header row, so another page size or a
//! slightly different layout still works. The plan has no title: the organiser's
//! name is used.

use chrono::NaiveTime;

use crate::booking::{parse_date, parse_time, Booking};

/// One piece of text on a PDF page. `y` grows downwards.
#[derive(Debug, Clone, PartialEq)]
pub struct TextItem {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub text: String,
}

fn same_row(a: f64, b: f64) -> bool {
    (a - b).abs() < 2.5
}

/// Groups items into rows (top to bottom), each row sorted left to right.
fn rows<'a>(items: &[&'a TextItem]) -> Vec<Vec<&'a TextItem>> {
    let mut sorted: Vec<&TextItem> = items.to_vec();
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut out: Vec<Vec<&TextItem>> = Vec::new();
    for it in sorted {
        match out.last_mut() {
            Some(r) if same_row(r[0].y, it.y) => r.push(it),
            _ => out.push(vec![it]),
        }
    }
    for r in &mut out {
        r.sort_by(|a, b| a.x.total_cmp(&b.x));
    }
    out
}

fn join(words: &[&TextItem]) -> String {
    words
        .iter()
        .map(|w| w.text.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// "09.00 Uhr" → 09:00
fn ready_time(text: &str) -> Option<NaiveTime> {
    let t = text.trim();
    let head = t.strip_suffix("Uhr").or_else(|| t.strip_suffix("uhr"))?;
    parse_time(head.trim())
}

fn qty_name(qty: u32, name: &str) -> String {
    if qty > 1 {
        format!("{qty}× {name}")
    } else {
        name.to_string()
    }
}

pub fn parse_day_plan(items: &[TextItem]) -> Vec<Booking> {
    let mut pages: Vec<usize> = items.iter().map(|i| i.page).collect();
    pages.sort_unstable();
    pages.dedup();
    pages
        .into_iter()
        .flat_map(|p| {
            let on_page: Vec<&TextItem> = items.iter().filter(|i| i.page == p).collect();
            parse_page(&on_page)
        })
        .collect()
}

fn find<'a>(items: &[&'a TextItem], pred: impl Fn(&str) -> bool) -> Option<&'a TextItem> {
    items.iter().copied().find(|i| pred(i.text.trim()))
}

fn parse_page(items: &[&TextItem]) -> Vec<Booking> {
    // day: from the headline "Tagesplan für Montag den 14.12.2026"
    let date = find(items, |t| t.contains("Tagesplan"))
        .and_then(|h| {
            let row: Vec<&TextItem> = items
                .iter()
                .copied()
                .filter(|i| same_row(i.y, h.y))
                .collect();
            join(&row).split_whitespace().find_map(parse_date)
        })
        .or_else(|| {
            items
                .iter()
                .find_map(|i| i.text.split_whitespace().find_map(parse_date))
        });
    let (Some(beginn), Some(veran), Some(raum), Some(teil), Some(ress), Some(va)) = (
        find(items, |t| t.starts_with("Beginn")),
        find(items, |t| t.starts_with("Veranstaltet")),
        find(items, |t| t == "Raum"),
        find(items, |t| t.starts_with("Teilneh")),
        find(items, |t| t.starts_with("Ressourcen")),
        find(items, |t| t.starts_with("VA-Nr")),
    ) else {
        return Vec::new();
    };
    let body_top = beginn.y + 20.0;
    let body_end = find(items, |t| t.starts_with("Summe")).map_or(f64::MAX, |s| s.y - 3.0);

    let time_limit = veran.x - 25.0;
    let mut starts: Vec<&TextItem> = items
        .iter()
        .copied()
        .filter(|i| {
            i.x < time_limit
                && i.y > body_top
                && i.y < body_end
                && i.text.trim().ends_with('-')
                && parse_time(i.text.trim().trim_end_matches('-')).is_some()
        })
        .collect();
    starts.sort_by(|a, b| a.y.total_cmp(&b.y));

    let mut out = Vec::new();
    for (n, s) in starts.iter().enumerate() {
        let y0 = s.y - 3.0;
        let y1 = starts.get(n + 1).map_or(body_end, |nx| nx.y - 3.0);
        let block: Vec<&TextItem> = items
            .iter()
            .copied()
            .filter(|i| i.y >= y0 && i.y < y1)
            .collect();
        let mut b = Booking {
            date,
            start: parse_time(s.text.trim().trim_end_matches('-')),
            ..Booking::default()
        };
        b.end = block
            .iter()
            .filter(|i| i.x < time_limit && i.y > s.y + 3.0 && i.y < s.y + 25.0)
            .find_map(|i| parse_time(i.text.trim()));

        // organiser and room share the first line
        let first_row: Vec<&TextItem> = block
            .iter()
            .copied()
            .filter(|i| same_row(i.y, s.y) && i.x >= time_limit && i.x < teil.x - 10.0)
            .collect();
        let mut segs: Vec<(f64, f64, Vec<&TextItem>)> = Vec::new(); // start, end, words
        let mut sorted = first_row;
        sorted.sort_by(|a, c| a.x.total_cmp(&c.x));
        for w in sorted {
            match segs.last_mut() {
                Some(last) if w.x - last.1 < 12.0 => {
                    last.1 = w.x + w.w;
                    last.2.push(w);
                }
                _ => segs.push((w.x, w.x + w.w, vec![w])),
            }
        }
        match segs.len() {
            0 => {}
            1 => {
                let centre = (segs[0].0 + segs[0].1) / 2.0;
                let mid = ((veran.x + 43.0) + (raum.x + 15.0)) / 2.0;
                let text = join(&segs[0].2);
                if centre < mid {
                    b.title = text;
                } else {
                    b.room = Some(text);
                }
            }
            _ => {
                b.title = join(&segs[0].2);
                b.room = Some(join(&segs[segs.len() - 1].2));
            }
        }

        // resources
        let res_items: Vec<&TextItem> = block
            .iter()
            .copied()
            .filter(|i| i.x >= ress.x - 4.0 && i.x < va.x - 8.0)
            .collect();
        let left = ress.x + 40.0; // "09.00 Uhr" and "IT-Info" start here
        let names_from = ress.x + 60.0; // names start here, the amount sits just before
        let mut info: Option<usize> = None;
        for row in rows(&res_items) {
            let mut rest: Vec<&TextItem> = row.clone();
            if row[0].x < left {
                let prefix: Vec<&TextItem> =
                    row.iter().copied().filter(|w| w.x < names_from).collect();
                if let Some(t) = ready_time(&join(&prefix)) {
                    b.ready.get_or_insert(t);
                    rest = row.iter().copied().filter(|w| w.x >= names_from).collect();
                } else {
                    // a hint of the organiser, may run over several lines
                    let text = join(&row);
                    let text = text
                        .strip_prefix("IT-Info:")
                        .unwrap_or(&text)
                        .trim()
                        .to_string();
                    match info {
                        Some(i) => {
                            b.tech[i].push(' ');
                            b.tech[i].push_str(&text);
                        }
                        None => {
                            info = Some(b.tech.len());
                            b.tech.push(format!("Info: {text}"));
                        }
                    }
                    continue;
                }
            }
            info = None;
            let mut qty = 1;
            if let Some(first) = rest.first() {
                if first.x < names_from {
                    if let Ok(n) = first.text.trim().parse::<u32>() {
                        qty = n.max(1);
                        rest.remove(0);
                    }
                }
            }
            let name = join(&rest);
            if !name.is_empty() {
                b.tech.push(qty_name(qty, &name));
            }
        }
        if !b.is_empty() {
            out.push(b);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    /// Positions from the real plan (names made up): page, x, y, width, text.
    fn items() -> Vec<TextItem> {
        include_str!("../tests/data/tagesplan.tsv")
            .lines()
            .map(|l| {
                let c: Vec<&str> = l.splitn(5, '\t').collect();
                TextItem {
                    page: c[0].parse().unwrap(),
                    x: c[1].parse().unwrap(),
                    y: c[2].parse().unwrap(),
                    w: c[3].parse().unwrap(),
                    text: c[4].to_string(),
                }
            })
            .collect()
    }

    fn t(h: u32, m: u32) -> Option<NaiveTime> {
        NaiveTime::from_hms_opt(h, m, 0)
    }

    #[test]
    fn reads_all_days() {
        let all = parse_day_plan(&items());
        assert_eq!(all.len(), 4 + 4 + 1 + 3);
        let first = &all[0];
        assert_eq!(first.date, NaiveDate::from_ymd_opt(2026, 12, 14));
        assert_eq!((first.start, first.end), (t(9, 0), t(16, 0)));
        assert_eq!(first.title, "Anton Muster");
        assert_eq!(first.room.as_deref(), Some("132"));
        assert_eq!(first.tech, vec!["Notebook", "Presenter", "Internet DSL"]);
        assert_eq!(first.ready, t(9, 0));
        // room with a longer name
        assert_eq!(all[3].room.as_deref(), Some("OW-Saal"));
        assert_eq!(all[3].tech, vec!["SWEAP-Tablet"]);
        assert_eq!(all[3].ready, None);
    }

    #[test]
    fn hint_and_long_names() {
        let all = parse_day_plan(&items());
        let kamin = &all[4];
        assert_eq!(kamin.date, NaiveDate::from_ymd_opt(2026, 12, 15));
        assert_eq!(kamin.room.as_deref(), Some("513"));
        assert_eq!(kamin.tech[0], "Notebook");
        assert!(kamin.tech[1].starts_with("Info: Hallo liebes EDV-Team"));
        assert!(kamin.tech[1].ends_with("Vielen Dank!"));
        let hausnetz = &all[5];
        assert_eq!(
            hausnetz.tech,
            vec!["Notebook mit Hausnetz/Intranet", "Drucker"]
        );
        let last_day = &all[10];
        assert_eq!(last_day.date, NaiveDate::from_ymd_opt(2026, 12, 17));
        assert_eq!(
            last_day.tech,
            vec![
                "Referent bringt ein Notebook mit",
                "Presenter",
                "Handmikrofone"
            ]
        );
        assert_eq!(last_day.ready, t(9, 0));
        assert_eq!(last_day.room.as_deref(), Some("OW-Saal"));
    }

    #[test]
    fn summary_is_not_a_booking() {
        let all = parse_day_plan(&items());
        assert!(all.iter().all(|b| b.title != "Summe"));
        assert_eq!(all.last().unwrap().room.as_deref(), Some("341"));
    }
}
