//! Bereiche (e.g. Privat / Arbeit) and top-level categories.
//!
//! A task's *top-level* is the Überkategorie of its main category, or the
//! category itself. Every top-level belongs to one Bereich: the one with the
//! same name, an explicit choice in `Profile.space_of`, or the first Bereich.

use chrono::{DateTime, Utc};

use crate::{Profile, Task};

pub const DEFAULT_SPACES: [&str; 2] = ["Privat", "Arbeit"];

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

impl Profile {
    pub fn space_names(&self) -> Vec<String> {
        if self.spaces.is_empty() {
            DEFAULT_SPACES.iter().map(|s| s.to_string()).collect()
        } else {
            self.spaces.clone()
        }
    }

    /// Überkategorie of a category, or the category itself.
    pub fn top_level<'a>(&'a self, category: &'a str) -> &'a str {
        self.category_parent(category).unwrap_or(category)
    }

    /// Top-level of a task (from its first category); `None` without category.
    pub fn task_top<'a>(&'a self, t: &'a Task) -> Option<&'a str> {
        t.categories().first().map(|c| self.top_level(c))
    }

    /// Does the task belong to this top-level (any of its categories)?
    pub fn task_in_top(&self, t: &Task, top: &str) -> bool {
        t.categories().iter().any(|c| same(self.top_level(c), top))
    }

    /// Does a category belong to the filter (itself or its Überkategorie)?
    pub fn category_matches(&self, category: &str, filter: Option<&str>) -> bool {
        filter.is_none_or(|f| same(category, f) || same(self.top_level(category), f))
    }

    /// Filter of the task lists: a category or an Überkategorie; `None` = all.
    pub fn task_matches(&self, t: &Task, filter: Option<&str>) -> bool {
        filter.is_none_or(|f| {
            t.categories()
                .iter()
                .any(|c| self.category_matches(c, Some(f)))
        })
    }

    pub fn space_for_top(&self, top: &str) -> String {
        let spaces = self.space_names();
        if let Some(s) = spaces.iter().find(|s| same(s, top)) {
            return s.clone();
        }
        self.space_of
            .iter()
            .find(|(t, s)| same(t, top) && spaces.iter().any(|x| same(x, s)))
            .map(|(_, s)| s.clone())
            .unwrap_or_else(|| spaces[0].clone())
    }

    pub fn task_space(&self, t: &Task) -> String {
        match self.task_top(t) {
            Some(top) => self.space_for_top(top),
            None => self.space_names()[0].clone(),
        }
    }

    /// Bereich of a category (or of "no category" = the first Bereich).
    pub fn category_space(&self, category: Option<&str>) -> String {
        match category {
            Some(c) => self.space_for_top(self.top_level(c)),
            None => self.space_names()[0].clone(),
        }
    }

    pub fn set_space_for_top(&mut self, top: &str, space: &str, now: DateTime<Utc>) {
        self.space_of.retain(|(t, _)| !same(t, top));
        self.space_of.push((top.to_string(), space.to_string()));
        self.updated_at = Some(now);
    }

    /// Rename the Bereiche (comma separated list in the settings).
    pub fn set_spaces(&mut self, spaces: Vec<String>, now: DateTime<Utc>) {
        let mut v: Vec<String> = Vec::new();
        for s in spaces.into_iter().map(|s| s.trim().to_string()) {
            if !s.is_empty() && !v.iter().any(|x| same(x, &s)) {
                v.push(s);
            }
        }
        self.spaces = v;
        self.updated_at = Some(now);
    }
}

/// Tasks grouped by top-level, in the order of `tops`; tasks without a
/// category come last under "Ohne Kategorie".
pub fn group_by_top<'a>(
    tasks: Vec<&'a Task>,
    profile: &Profile,
    tops: &[String],
) -> Vec<(String, Vec<&'a Task>)> {
    let mut out: Vec<(String, Vec<&Task>)> = tops.iter().map(|t| (t.clone(), Vec::new())).collect();
    let mut rest = Vec::new();
    for t in tasks {
        let top = profile.task_top(t).map(str::to_string);
        match top.and_then(|top| out.iter_mut().find(|(n, _)| same(n, &top))) {
            Some((_, v)) => v.push(t),
            None => match profile.task_top(t) {
                Some(top) => out.push((top.to_string(), vec![t])),
                None => rest.push(t),
            },
        }
    }
    out.retain(|(_, v)| !v.is_empty());
    if !rest.is_empty() {
        out.push(("Ohne Kategorie".to_string(), rest));
    }
    out
}

/// One Überkategorie with its tasks: those directly in it first, then one
/// group per subcategory (same structure as the sidebar).
#[derive(Debug, Clone, PartialEq)]
pub struct TopGroup<'a> {
    pub name: String,
    pub direct: Vec<&'a Task>,
    pub subs: Vec<(String, Vec<&'a Task>)>,
}

impl TopGroup<'_> {
    pub fn count(&self) -> usize {
        self.direct.len() + self.subs.iter().map(|(_, v)| v.len()).sum::<usize>()
    }
}

/// Tasks grouped like the sidebar: Überkategorie (order of `tops`), inside it
/// the tasks without subcategory, then one group per subcategory (order of
/// `categories`). Tasks without a category come last under "Ohne Kategorie".
pub fn group_by_category<'a>(
    tasks: Vec<&'a Task>,
    profile: &Profile,
    tops: &[String],
    categories: &[String],
) -> Vec<TopGroup<'a>> {
    let mut out: Vec<TopGroup> = tops
        .iter()
        .map(|t| TopGroup {
            name: t.clone(),
            direct: Vec::new(),
            subs: Vec::new(),
        })
        .collect();
    let mut rest = Vec::new();
    for t in tasks {
        // the most specific category wins: a task tagged "Arbeit" and "IHK"
        // belongs under IHK, not directly under Arbeit
        let cats = t.categories();
        let pick = cats
            .iter()
            .find(|c| !same(profile.top_level(c), c))
            .or_else(|| cats.first());
        let Some(cat) = pick.map(|c| c.to_string()) else {
            rest.push(t);
            continue;
        };
        let top = profile.top_level(&cat).to_string();
        let at = match out.iter().position(|g| same(&g.name, &top)) {
            Some(i) => i,
            None => {
                out.push(TopGroup {
                    name: top.clone(),
                    direct: Vec::new(),
                    subs: Vec::new(),
                });
                out.len() - 1
            }
        };
        let g = &mut out[at];
        if same(&cat, &top) {
            g.direct.push(t);
        } else if let Some((_, v)) = g.subs.iter_mut().find(|(n, _)| same(n, &cat)) {
            v.push(t);
        } else {
            g.subs.push((cat, vec![t]));
        }
    }
    out.retain(|g| g.count() > 0);
    for g in &mut out {
        g.subs.sort_by_key(|(n, _)| {
            categories
                .iter()
                .position(|c| same(c, n))
                .unwrap_or(usize::MAX)
        });
    }
    if !rest.is_empty() {
        out.push(TopGroup {
            name: "Ohne Kategorie".to_string(),
            direct: rest,
            subs: Vec::new(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        let now = Utc::now();
        let mut p = Profile::default();
        p.add_group("Wohnung", now);
        p.add_group("Arbeit", now);
        p.add_category("Bad", now);
        p.add_category("IHK", now);
        p.set_category_parent("Bad", Some("Wohnung"), now);
        p.set_category_parent("IHK", Some("Arbeit"), now);
        p
    }

    fn task(cat: Option<&str>) -> Task {
        let mut t = Task::new("x", Utc::now());
        t.area = cat.map(str::to_string);
        t
    }

    #[test]
    fn top_level_and_space() {
        let p = profile();
        assert_eq!(p.top_level("Bad"), "Wohnung");
        assert_eq!(p.top_level("Privat"), "Privat");
        assert_eq!(p.task_space(&task(Some("IHK"))), "Arbeit");
        assert_eq!(p.task_space(&task(Some("Bad"))), "Privat"); // default
        assert_eq!(p.task_space(&task(None)), "Privat");
        assert!(p.task_in_top(&task(Some("bad")), "Wohnung"));
        assert!(p.task_matches(&task(Some("Bad")), Some("Wohnung")));
        assert!(p.task_matches(&task(Some("Bad")), Some("Bad")));
        assert!(!p.task_matches(&task(Some("IHK")), Some("Wohnung")));
        assert!(p.task_matches(&task(None), None));
    }

    #[test]
    fn category_space_defaults() {
        let p = Profile::default();
        assert_eq!(p.category_space(None), "Privat");
        assert_eq!(p.category_space(Some("Arbeit")), "Arbeit");
    }

    #[test]
    fn own_assignment_and_spaces() {
        let mut p = profile();
        p.set_space_for_top("Wohnung", "Arbeit", Utc::now());
        assert_eq!(p.task_space(&task(Some("Bad"))), "Arbeit");
        p.set_spaces(
            vec!["Zuhause".into(), " ".into(), "Job".into(), "job".into()],
            Utc::now(),
        );
        assert_eq!(p.space_names(), vec!["Zuhause", "Job"]);
        // old assignment points to a Bereich that no longer exists
        assert_eq!(p.task_space(&task(Some("Bad"))), "Zuhause");
    }

    #[test]
    fn grouping_by_category() {
        let mut p = profile();
        p.add_category("Zugänge", Utc::now());
        p.set_category_parent("Zugänge", Some("Arbeit"), Utc::now());
        let ts = [
            task(Some("Zugänge")),
            task(Some("IHK")),
            task(Some("Arbeit")),
            task(Some("IHK")),
            task(None),
        ];
        let tops = vec!["Arbeit".to_string()];
        let cats = vec!["IHK".to_string(), "Zugänge".to_string()];
        let g = group_by_category(ts.iter().collect(), &p, &tops, &cats);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].name, "Arbeit");
        assert_eq!(g[0].direct.len(), 1);
        let subs: Vec<_> = g[0]
            .subs
            .iter()
            .map(|(n, v)| (n.as_str(), v.len()))
            .collect();
        assert_eq!(subs, vec![("IHK", 2), ("Zugänge", 1)]);
        assert_eq!(g[0].count(), 4);
        assert_eq!(g[1].name, "Ohne Kategorie");
    }

    #[test]
    fn grouping_prefers_most_specific_category() {
        let p = profile();
        let mut t = task(Some("Arbeit"));
        t.tags.push("IHK".into());
        let tops = vec!["Arbeit".to_string()];
        let cats = vec!["IHK".to_string()];
        let g = group_by_category(vec![&t], &p, &tops, &cats);
        assert_eq!(g[0].direct.len(), 0);
        assert_eq!(g[0].subs[0].0, "IHK");
    }

    #[test]
    fn grouping() {
        let p = profile();
        let ts = [
            task(Some("IHK")),
            task(None),
            task(Some("Bad")),
            task(Some("Privat")),
        ];
        let tops = vec!["Wohnung".to_string(), "Arbeit".to_string()];
        let g: Vec<_> = group_by_top(ts.iter().collect(), &p, &tops)
            .into_iter()
            .map(|(n, v)| (n, v.len()))
            .collect();
        assert_eq!(
            g,
            vec![
                ("Wohnung".into(), 1),
                ("Arbeit".into(), 1),
                ("Privat".into(), 1),
                ("Ohne Kategorie".into(), 1)
            ]
        );
    }
}
