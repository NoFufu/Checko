//! Own order of the main sidebar links.

use chrono::{DateTime, Utc};

use crate::Profile;

impl Profile {
    /// `default` sorted by `nav_order`; labels not in the order keep their default place at the end.
    pub fn sorted_nav(&self, default: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = self
            .nav_order
            .iter()
            .filter(|l| default.contains(&l.as_str()))
            .cloned()
            .collect();
        out.dedup();
        for d in default {
            if !out.iter().any(|o| o == d) {
                out.push(d.to_string());
            }
        }
        out
    }

    /// Move a link one place up (`delta` = -1) or down (`delta` = 1).
    pub fn move_nav(&mut self, label: &str, delta: i32, default: &[&str], now: DateTime<Utc>) {
        let mut list = self.sorted_nav(default);
        let Some(i) = list.iter().position(|l| l == label) else {
            return;
        };
        let j = i as i32 + delta;
        if j < 0 || j as usize >= list.len() {
            return;
        }
        list.swap(i, j as usize);
        self.nav_order = list;
        self.updated_at = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: [&str; 3] = ["Heute", "Aufgaben", "Kalender"];

    #[test]
    fn default_and_move() {
        let mut p = Profile::default();
        assert_eq!(p.sorted_nav(&D), ["Heute", "Aufgaben", "Kalender"]);
        p.move_nav("Kalender", -1, &D, Utc::now());
        assert_eq!(p.sorted_nav(&D), ["Heute", "Kalender", "Aufgaben"]);
        p.move_nav("Heute", -1, &D, Utc::now()); // already first
        assert_eq!(p.sorted_nav(&D), ["Heute", "Kalender", "Aufgaben"]);
    }
}
