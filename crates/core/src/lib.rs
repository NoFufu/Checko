//! TuuDoo core: domain models and pure logic (no browser dependencies).

pub mod achievements;
pub mod all;
pub mod booking;
pub mod calendar;
pub mod categories;
pub mod convert;
pub mod gamification;
pub mod heatmap;
pub mod ics;
pub mod ics_export;
pub mod imports;
pub mod model;
pub mod my_day;
pub mod nav;
pub mod notes;
pub mod parse;
pub mod plan;
pub mod planned;
pub mod shopping;
pub mod spaces;
pub mod tasks;
pub mod tech;
pub mod timeline;

pub use achievements::{achievement, unlock_new, Achievement, Snapshot, ACHIEVEMENTS};
pub use all::all_by_date;
pub use booking::{parse_bookings, Booking};
pub use calendar::{
    all_reminds, items_between, month_grid, remind_label, reminders_between, shift_month,
    split_reminds, CalendarItem, Event, Freq, ItemKind, Recurrence, Reminder, ALL_DAY_REMINDER,
    WEEKDAY_SHORT,
};
pub use categories::*;
pub use convert::{event_to_task, task_to_event};
pub use gamification::{level_for_xp, xp_for_task, LevelProgress};
pub use heatmap::{heatmap, HeatDay};
pub use ics::{merge_ics, parse_ics, IcsEvent, ImportStats};
pub use ics_export::write_ics;
pub use imports::{delete_import, import_batches, ImportBatch};
pub use model::*;
pub use my_day::{my_day_suggestions, my_day_tasks, Suggestion};
pub use notes::*;
pub use parse::{parse_quick_add, ParsedTask, Token, TokenKind};
pub use plan::{parse_day_plan, TextItem};
pub use planned::{planned_groups, PlanGroup};
pub use shopping::*;
pub use spaces::{group_by_category, group_by_top, TopGroup, DEFAULT_SPACES};
pub use tasks::*;
pub use tech::{tech_recent, TechEntry, DEFAULT_ROOMS, WORK_SPACE};
pub use timeline::{layout_overlaps, minutes, snap_time, week_days};
