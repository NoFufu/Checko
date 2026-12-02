//! Helpers for the week and day view: week days, the layout of overlapping
//! appointments and snapping a time to the grid.

use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Timelike};

/// The seven days (Monday first) of the week that contains `d`.
pub fn week_days(d: NaiveDate) -> Vec<NaiveDate> {
    let monday = d - Duration::days(d.weekday().num_days_from_monday() as i64);
    (0..7).map(|i| monday + Duration::days(i)).collect()
}

/// Minutes since midnight.
pub fn minutes(t: NaiveTime) -> u32 {
    t.hour() * 60 + t.minute()
}

/// Time of day for `minutes` since midnight, rounded to `step` and kept
/// inside the day (the last slot is 23:45 for a 15-minute step).
pub fn snap_time(minutes: f64, step: u32) -> NaiveTime {
    let step = step.max(1);
    let m = ((minutes / step as f64).round() as i64 * step as i64).clamp(0, 24 * 60 - step as i64);
    NaiveTime::from_hms_opt((m / 60) as u32, (m % 60) as u32, 0).unwrap_or_default()
}

/// Where a block sits next to its neighbours: `(column, columns)` — the column
/// of the block and how many columns its overlapping group needs.
///
/// `spans` are `(start, end)` in minutes. Blocks shorter than `min_len`
/// count as `min_len` long, so short ones do not hide behind each other.
pub fn layout_overlaps(spans: &[(u32, u32)], min_len: u32) -> Vec<(usize, usize)> {
    let end_of = |s: &(u32, u32)| s.1.max(s.0 + min_len);
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_by_key(|&i| (spans[i].0, std::cmp::Reverse(end_of(&spans[i]))));
    let mut result = vec![(0usize, 1usize); spans.len()];
    let mut group: Vec<usize> = Vec::new();
    let mut group_end = 0;
    let mut col_ends: Vec<u32> = Vec::new();
    let flush =
        |group: &mut Vec<usize>, col_ends: &mut Vec<u32>, result: &mut Vec<(usize, usize)>| {
            for &i in group.iter() {
                result[i].1 = col_ends.len().max(1);
            }
            group.clear();
            col_ends.clear();
        };
    for i in order {
        let (start, end) = (spans[i].0, end_of(&spans[i]));
        if !group.is_empty() && start >= group_end {
            flush(&mut group, &mut col_ends, &mut result);
        }
        let col = match col_ends.iter().position(|&e| e <= start) {
            Some(c) => {
                col_ends[c] = end;
                c
            }
            None => {
                col_ends.push(end);
                col_ends.len() - 1
            }
        };
        result[i].0 = col;
        group.push(i);
        group_end = if group.len() == 1 {
            end
        } else {
            group_end.max(end)
        };
    }
    flush(&mut group, &mut col_ends, &mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn week_starts_on_monday() {
        let w = week_days(d(2026, 12, 3)); // Thursday
        assert_eq!(w[0], d(2026, 11, 30));
        assert_eq!(w[6], d(2026, 12, 6));
        assert_eq!(week_days(d(2026, 12, 6))[0], d(2026, 11, 30)); // Sunday
        assert_eq!(week_days(d(2026, 11, 30))[0], d(2026, 11, 30));
    }

    #[test]
    fn snapping() {
        assert_eq!(
            snap_time(14.0 * 60.0 + 6.0, 15),
            NaiveTime::from_hms_opt(14, 0, 0).unwrap()
        );
        assert_eq!(
            snap_time(14.0 * 60.0 + 8.0, 15),
            NaiveTime::from_hms_opt(14, 15, 0).unwrap()
        );
        assert_eq!(
            snap_time(-30.0, 15),
            NaiveTime::from_hms_opt(0, 0, 0).unwrap()
        );
        assert_eq!(
            snap_time(2000.0, 15),
            NaiveTime::from_hms_opt(23, 45, 0).unwrap()
        );
    }

    #[test]
    fn single_and_separate_blocks_use_full_width() {
        let l = layout_overlaps(&[(540, 600), (600, 660), (700, 760)], 30);
        assert_eq!(l, vec![(0, 1), (0, 1), (0, 1)]);
    }

    #[test]
    fn overlapping_blocks_share_columns() {
        // 9–10 and 9:30–10:30 overlap, 10:30–11 follows alone
        let l = layout_overlaps(&[(540, 600), (570, 630), (630, 660)], 30);
        assert_eq!(l[0], (0, 2));
        assert_eq!(l[1], (1, 2));
        assert_eq!(l[2], (0, 1));
    }

    #[test]
    fn short_blocks_count_as_min_length() {
        // two appointments without end at 9:00 and 9:10 would overlap with 30 min
        let l = layout_overlaps(&[(540, 540), (550, 550)], 30);
        assert_eq!(l[0].1, 2);
        assert_eq!(l[1].1, 2);
        assert_ne!(l[0].0, l[1].0);
    }

    #[test]
    fn a_column_is_reused_after_it_frees_up() {
        // long block 9–12, short 9–10 and 10–11 stack in the second column
        let l = layout_overlaps(&[(540, 720), (540, 600), (600, 660)], 30);
        assert_eq!(l[0], (0, 2));
        assert_eq!(l[1], (1, 2));
        assert_eq!(l[2], (1, 2));
    }

    #[test]
    fn empty_input() {
        assert!(layout_overlaps(&[], 30).is_empty());
    }
}
