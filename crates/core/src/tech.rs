//! Technik-Protokoll (Arbeit): which equipment was set up in which room.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{Meta, Profile};

/// Only the Bereich with this name shows the protocol.
pub const WORK_SPACE: &str = "Arbeit";

/// Start list of rooms; the number in brackets is the seat count.
pub const DEFAULT_ROOMS: [&str; 22] = [
    "111 [12]",
    "132 [25]",
    "133 [12]",
    "134 [37]",
    "136 [25]",
    "139 [12]",
    "141 [18]",
    "143 [12]",
    "144 [14]",
    "146 [8]",
    "341 [27]",
    "511 [10]",
    "513 [44]",
    "522 [21]",
    "528 [46]",
    "OW-Saal [200]",
    "238 [10]",
    "319 [12]",
    "Medienraum (503) [5]",
    "Präsidium [14]",
    "EDV-Raum 154 [10]",
    "EDV-Raum 155 [16]",
];

/// One line of the protocol: "Raum X: this was set up". The date is `meta.created_at`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TechEntry {
    pub meta: Meta,
    pub room: String,
    pub text: String,
}

impl TechEntry {
    pub fn new(room: impl Into<String>, text: impl Into<String>, now: DateTime<Utc>) -> Self {
        Self {
            meta: Meta::new(now),
            room: room.into(),
            text: text.into().trim().to_string(),
        }
    }
}

impl Profile {
    /// The editable room list (the start list while nothing was saved).
    pub fn tech_room_list(&self) -> Vec<String> {
        if self.tech_rooms.is_empty() {
            DEFAULT_ROOMS.iter().map(|s| s.to_string()).collect()
        } else {
            self.tech_rooms.clone()
        }
    }

    /// Save rooms from text with one room per line (empty lines and duplicates are dropped).
    pub fn set_tech_rooms(&mut self, text: &str, now: DateTime<Utc>) {
        let mut rooms: Vec<String> = Vec::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if !rooms.iter().any(|r| r.eq_ignore_ascii_case(line)) {
                rooms.push(line.to_string());
            }
        }
        self.tech_rooms = rooms;
        self.updated_at = Some(now);
    }

    /// The room of the list that fits a typed room ("144" → "144 [14]"); the typed
    /// text itself when nothing fits.
    pub fn match_tech_room(&self, typed: &str) -> String {
        let name = |r: &str| r.split('[').next().unwrap_or(r).trim().to_lowercase();
        let want = name(typed);
        self.tech_room_list()
            .into_iter()
            .find(|r| name(r) == want)
            .unwrap_or_else(|| typed.trim().to_string())
    }

    /// Is this Bereich the work area (where the protocol is shown)?
    pub fn is_work_space(&self, space: &str) -> bool {
        space.trim().eq_ignore_ascii_case(WORK_SPACE)
    }
}

/// Newest entries first, not deleted; optionally only one room; at most `limit`.
pub fn tech_recent<'a>(
    entries: &'a [TechEntry],
    room: Option<&str>,
    limit: usize,
) -> Vec<&'a TechEntry> {
    let mut v: Vec<&TechEntry> = entries
        .iter()
        .filter(|e| e.meta.deleted_at.is_none())
        .filter(|e| room.is_none_or(|r| e.room == r))
        .collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.meta.created_at));
    v.truncate(limit);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn default_rooms_until_saved() {
        let mut p = Profile::default();
        assert_eq!(p.tech_room_list().len(), 22);
        p.set_tech_rooms("A1 [4]\n\n a1 [4] \nB2", Utc::now());
        assert_eq!(p.tech_room_list(), ["A1 [4]", "B2"]);
        assert!(p.updated_at.is_some());
    }

    #[test]
    fn recent_is_newest_first_and_filtered() {
        let now = Utc::now();
        let mut old = TechEntry::new("111 [12]", "Beamer", now - Duration::days(2));
        old.meta.created_at = now - Duration::days(2);
        let new = TechEntry::new("111 [12]", "  Mikrofon  ", now);
        let other = TechEntry::new("132 [25]", "HDMI", now - Duration::days(1));
        let mut gone = TechEntry::new("111 [12]", "weg", now);
        gone.meta.deleted_at = Some(now);
        let all = vec![old, new, other, gone];
        let r = tech_recent(&all, Some("111 [12]"), 10);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].text, "Mikrofon");
        assert_eq!(tech_recent(&all, None, 2).len(), 2);
    }

    #[test]
    fn typed_room_finds_the_list_entry() {
        let p = Profile::default();
        assert_eq!(p.match_tech_room("144"), "144 [14]");
        assert_eq!(p.match_tech_room(" 144 [14] "), "144 [14]");
        assert_eq!(p.match_tech_room("Aula"), "Aula");
    }

    #[test]
    fn work_space_check() {
        let p = Profile::default();
        assert!(p.is_work_space(" arbeit "));
        assert!(!p.is_work_space("Privat"));
    }
}
