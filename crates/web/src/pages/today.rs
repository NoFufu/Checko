use checko_core::{level_for_xp, open_tasks, open_todos, today_tasks};
use chrono::Datelike;
use leptos::prelude::*;

use crate::components::{
    icon::{Glyph, Icon},
    task_form::TaskForm,
    task_item::TaskItem,
    topbar::Topbar,
};
use crate::store::Store;
use crate::time::{greeting, today, today_label};

const WEEK: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

#[component]
pub fn TodayPage() -> impl IntoView {
    let store = Store::get();
    // Privat / Arbeit: globaler Schalter in der Kopfzeile
    let space = store.space;
    let today_list = move || {
        let sp = space.get();
        store.tasks.with(|t| {
            store.profile.with(|p| {
                today_tasks(t, None, today())
                    .into_iter()
                    .filter(|t| p.task_space(t).eq_ignore_ascii_case(&sp))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    };
    let today_appts = move || {
        let mut v: Vec<_> = today_list()
            .into_iter()
            .filter(|t| t.is_appointment())
            .collect();
        v.sort_by_key(|t| (t.due, t.due_time.is_some(), t.due_time));
        v
    };
    // calendar events of today (of the chosen Bereich)
    let today_events = move || {
        let sp = space.get();
        let d = today();
        store.events.with(|e| {
            checko_core::items_between(e, &[], d, d)
                .into_iter()
                .filter(|i| {
                    store.profile.with(|p| {
                        p.category_space(i.category.as_deref())
                            .eq_ignore_ascii_case(&sp)
                    })
                })
                .collect::<Vec<_>>()
        })
    };
    // "3 von 5 erledigt" for the chosen Bereich
    let counts = move || {
        let sp = space.get();
        let d = today();
        let open_tasks = today_list().len();
        let done_tasks = store.tasks.with(|ts| {
            store.profile.with(|p| {
                ts.iter()
                    .filter(|t| !t.is_deleted() && t.done_on == Some(d))
                    .filter(|t| p.task_space(t).eq_ignore_ascii_case(&sp))
                    .count()
            })
        });
        let evs = today_events();
        let done_evs = evs.iter().filter(|e| e.done).count();
        let open = open_tasks + (evs.len() - done_evs);
        (done_tasks + done_evs, open)
    };
    let has_appts = move || !today_appts().is_empty() || !today_events().is_empty();
    let today_todos = move || {
        today_list()
            .into_iter()
            .filter(|t| !t.is_appointment())
            .collect::<Vec<_>>()
    };
    let overdue_todos = move || {
        let d = today();
        today_todos()
            .into_iter()
            .filter(|t| t.is_overdue(d))
            .collect::<Vec<_>>()
    };
    let due_todos = move || {
        let d = today();
        today_todos()
            .into_iter()
            .filter(|t| !t.is_overdue(d))
            .collect::<Vec<_>>()
    };
    // open to-dos without a date: they would never show up otherwise
    let undated_todos = move || {
        let d = today();
        store.tasks.with(|t| {
            open_todos(t, None)
                .into_iter()
                .filter(|t| t.due.is_none() && store.in_space(t))
                .filter(|t| t.status != checko_core::TaskStatus::InProgress && !t.in_my_day(d))
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    // what is still open in the other Bereich(e)
    let elsewhere = move || {
        let sp = space.get();
        store.tasks.with(|ts| {
            store.profile.with(|p| {
                p.space_names()
                    .into_iter()
                    .filter(|n| !n.eq_ignore_ascii_case(&sp))
                    .filter_map(|name| {
                        let n = open_tasks(ts, None)
                            .into_iter()
                            .filter(|t| !t.is_mail() && p.task_space(t).eq_ignore_ascii_case(&name))
                            .count();
                        (n > 0).then_some((name, n))
                    })
                    .collect::<Vec<_>>()
            })
        })
    };
    let progress = move || store.profile.with(|p| level_for_xp(p.xp));
    let show_progress = RwSignal::new(false);

    view! {
        <Topbar />
        <div class="page">
            <Show when=move || !store.focus()>
                <button type="button" class="xp-strip" on:click=move |_| show_progress.set(true)
                    aria-haspopup="dialog"
                    aria-label=move || { let p = progress(); format!("Level {}, {} von {} XP bis Level {} – Erfolge anzeigen", p.level, p.current, p.needed, p.level + 1) }>
                    <span class="xp-strip-bar" aria-hidden="true">
                        <span class="xp-fill" style=move || format!("width:{}%", progress().percent().max(2.0))></span>
                    </span>
                    <span class="xp-strip-level" aria-hidden="true">{move || format!("Lv {}", progress().level)}</span>
                </button>
            </Show>
            <Show when=move || show_progress.get()>
                <ProgressDialog open=show_progress />
            </Show>
            <section class="hero">
                <div class="hero-text">
                    <p class="hero-kicker">{today_label()}</p>
                    <h1 class="hero-title">{format!("{}!", greeting())}</h1>
                    <p class="hero-count" aria-live="polite">
                        {move || {
                            let (done, open) = counts();
                            (done + open > 0).then(|| format!("{done} von {} für heute erledigt", done + open))
                        }}
                    </p>
                    <p class="hero-elsewhere">
                        {move || elsewhere().into_iter().map(|(name, n)| {
                            let pick = name.clone();
                            view! {
                                <button type="button" class="filter-pill" on:click=move |_| {
                                    store.cal_both.set(false);
                                    store.space.set(pick.clone());
                                }>
                                    {format!("{n} offen in {name}")}
                                    <span aria-hidden="true">"→"</span>
                                </button>
                            }
                        }).collect_view()}
                    </p>
                </div>
                <HeroUpcoming />
            </section>

            <div class="dash-grid">
                <div class="dash-main">
                    <Show when=has_appts>
                        <SectionHead icon=Glyph::Calendar title="Termine heute" />
                        <section class="panel appt-panel">
                            <ul class="task-list">
                                <For
                                    each=today_events
                                    key=|i| (i.id, i.title.clone(), i.start, i.remind, i.done)
                                    children=|i| view! { <EventRow item=i /> }
                                />
                                <For
                                    each=today_appts
                                    key=|t| (t.meta.id, t.meta.updated_at)
                                    children=|t| view! { <TaskItem task=t /> }
                                />
                            </ul>
                        </section>
                    </Show>
                    <SectionHead icon=Glyph::Tasks title="Heute zu tun" />
                    <section class="panel">
                        <TaskForm due_today=true />
                        <Show
                            when=move || !today_todos().is_empty()
                            fallback=move || view! {
                                <div class="empty-today">
                                    <p class="empty-line">
                                        {move || if counts().0 > 0 { "Alles erledigt für heute." } else { "Heute nichts geplant." }}
                                    </p>
                                </div>
                            }
                        >
                            <Show when=move || !overdue_todos().is_empty()>
                                <h3 class="today-sub overdue">"Überfällig" <span class="count">{move || overdue_todos().len()}</span></h3>
                                <ul class="task-list">
                                    <For
                                        each=overdue_todos
                                        key=|t| (t.meta.id, t.meta.updated_at)
                                        children=|t| view! { <TaskItem task=t /> }
                                    />
                                </ul>
                            </Show>
                            <Show when=move || !due_todos().is_empty()>
                                <Show when=move || !overdue_todos().is_empty()>
                                    <h3 class="today-sub">"Heute" <span class="count">{move || due_todos().len()}</span></h3>
                                </Show>
                                <ul class="task-list mt-2">
                                    <For
                                        each=due_todos
                                        key=|t| (t.meta.id, t.meta.updated_at)
                                        children=|t| view! { <TaskItem task=t /> }
                                    />
                                </ul>
                            </Show>
                        </Show>
                        <Show when=move || !undated_todos().is_empty()>
                            <h3 class="today-sub">"Ohne Datum" <span class="count">{move || undated_todos().len()}</span></h3>
                            <ul class="task-list">
                                <For
                                    each=undated_todos
                                    key=|t| (t.meta.id, t.meta.updated_at)
                                    children=|t| view! { <TaskItem task=t /> }
                                />
                            </ul>
                        </Show>
                    </section>
                </div>

                <aside class="dash-side">
                    <Soon />
                    <Show when=move || !store.focus()>
                        <section class="play-zone" aria-label="Fortschritt">
                            <SectionHead icon=Glyph::Streak title="Fortschritt" />
                            <ProgressCard />
                        </section>
                    </Show>
                </aside>
            </div>
        </div>
    }
}

/// Level and achievements, opened from the level bar.
#[component]
fn ProgressDialog(open: RwSignal<bool>) -> impl IntoView {
    let store = Store::get();
    let progress = move || store.profile.with(|p| level_for_xp(p.xp));
    let handle = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || handle.remove());
    view! {
        <div class="dialog-backdrop" on:click=move |_| open.set(false)>
            <div class="dialog progress-dialog" role="dialog" aria-modal="true" aria-labelledby="progress-title" on:click=|e| e.stop_propagation()>
                <div class="dialog-head">
                    <h2 id="progress-title" class="font-semibold">"Level & Erfolge"</h2>
                    <button type="button" class="btn btn-outline btn-sm" autofocus=true on:click=move |_| open.set(false)>"Schließen"</button>
                </div>
                <section class="level-card">
                    <p class="metric-value">{move || progress().level} <span class="metric-unit">"Level"</span></p>
                    <div class="xp-bar mt-3">
                        <div class="xp-fill" style=move || format!("width:{}%", progress().percent().max(2.0))></div>
                    </div>
                    <p class="metric-foot">
                        {move || {
                            let p = progress();
                            format!("{} / {} XP bis Level {}", p.current, p.needed, p.level + 1)
                        }}
                    </p>
                </section>
                <AchievementGrid />
            </div>
        </div>
    }
}

/// Streak + completions of the last 14 days as a smooth area chart (bklit-style).
const HEAT_WEEKS: u32 = 5;
const RING_R: f64 = 46.0;

/// Progress: daily-goal ring on the left, last five weeks on the right,
/// streak as a small badge.
#[component]
fn ProgressCard() -> impl IntoView {
    let store = Store::get();
    let streak = move || store.profile.with(|p| p.current_streak(today()));
    let days = Memo::new(move |_| {
        store
            .tasks
            .with(|t| checko_core::heatmap(t, today(), HEAT_WEEKS))
    });
    let done_today = move || days.with(|d| d.last().map(|d| d.count).unwrap_or(0));
    let goal = move || store.profile.with(|p| p.goal());
    let reached = move || done_today() >= goal();
    let circ = 2.0 * std::f64::consts::PI * RING_R;
    // starts empty, then animates to the real value
    let shown = RwSignal::new(false);
    request_animation_frame(move || request_animation_frame(move || shown.set(true)));
    let offset = move || {
        let frac = if shown.get() {
            (done_today() as f64 / goal() as f64).min(1.0)
        } else {
            0.0
        };
        circ * (1.0 - frac)
    };
    let hover = RwSignal::new(None::<usize>);
    let tip = move || {
        let i = hover.get()?;
        days.with(|d| {
            let day = d.get(i)?;
            Some(format!(
                "{}, {} – {} erledigt",
                WEEK[day.date.weekday().num_days_from_monday() as usize],
                day.date.format("%d.%m."),
                day.count
            ))
        })
    };
    view! {
        <section class="panel progress-card">
            <div class="goal-ring" class:reached=reached role="img"
                aria-label=move || format!("Tagesziel: heute {} von {} Aufgaben erledigt", done_today(), goal())>
                <svg viewBox="0 0 110 110" width="110" height="110" aria-hidden="true">
                    <circle class="ring-bg" cx="55" cy="55" r=RING_R fill="none" stroke-width="10" />
                    <circle class="ring-fg" cx="55" cy="55" r=RING_R fill="none" stroke-width="10" stroke-linecap="round"
                        transform="rotate(-90 55 55)" stroke-dasharray=circ stroke-dashoffset=offset />
                </svg>
                <span class="ring-text">
                    <span class="ring-num">{move || format!("{}/{}", done_today(), goal())}</span>
                    <span class="ring-sub">"Tagesziel"</span>
                </span>
            </div>
            <div class="heat-side" on:mouseleave=move |_| hover.set(None)>
                <div class="heat-head">
                    <span class="heat-label">"Letzte 5 Wochen"</span>
                    <Show when=move || { streak() > 0 }>
                        <span class="streak-badge">
                            <Icon glyph=Glyph::Streak size=13 />
                            {move || match streak() { 1 => "1 Tag Streak".to_string(), n => format!("{n} Tage Streak") }}
                        </span>
                    </Show>
                </div>
                <div class="heat5" aria-hidden="true">
                    {move || days.get().into_iter().enumerate().map(|(i, d)| view! {
                        <span class=format!("heat5-cell l{}", d.level) class:today=d.date == today()
                            on:mouseenter=move |_| hover.set(Some(i))></span>
                    }).collect_view()}
                </div>
                <p class="heat5-tip" aria-live="polite">{move || tip().unwrap_or_default()}</p>
                <p class="sr-only">{move || format!("{} Aufgaben in den letzten 5 Wochen erledigt.", days.with(|d| d.iter().map(|d| d.count).sum::<u32>()))}</p>
            </div>
        </section>
    }
}

#[component]
fn EventRow(item: checko_core::CalendarItem) -> impl IntoView {
    let store = Store::get();
    let id = item.id;
    let (done, date) = (item.done, item.date);
    let time = item
        .start
        .map(|t| t.format("%H:%M").to_string())
        .unwrap_or_else(|| "ganztägig".into());
    view! {
        <li class="task-row appt event-row" class:done=done on:click=move |_| store.event_detail.set(Some(id))>
            <button
                type="button"
                class="check"
                class:checked=done
                aria-label=if done { "Wieder öffnen" } else { "Als erledigt markieren" }
                on:click=move |e| {
                    e.stop_propagation();
                    store.toggle_event_done(id, date);
                }
            >
                <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
                    <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
            </button>
            <div class="task-body">
                <button type="button" class="task-title event-title" title="Termin öffnen">{item.title.clone()}</button>
                <div class="task-meta">
                    <span class="meta-item appt-time">
                        <Icon glyph=Glyph::Calendar size=13 />
                        <span class="appt-clock">{time}</span>
                    </span>
                    {item.repeats.then(|| view! { <span class="meta-item" title="Wiederholt sich"><Icon glyph=Glyph::Repeat size=13 /></span> })}
                    {item.remind.is_some().then(|| view! { <span class="meta-item" title="Erinnerung an"><Icon glyph=Glyph::Bell size=13 /></span> })}
                    {item.category.clone()
                        .filter(|c| !c.eq_ignore_ascii_case(&store.space.get_untracked()))
                        .map(|c| view! { <crate::components::task_item::CategoryChip name=c /> })}
                </div>
            </div>
        </li>
    }
}

/// All achievements; reached ones in colour, others greyed out.
#[component]
fn AchievementGrid() -> impl IntoView {
    let store = Store::get();
    let unlocked = move |id: &str| {
        store
            .profile
            .with(|p| p.achievements.iter().any(|a| a == id))
    };
    let count = move || store.profile.with(|p| p.achievements.len());
    view! {
        <section class="panel">
            <p class="text-sm text-muted mb-3">
                {move || format!("{} von {} freigeschaltet", count(), checko_core::ACHIEVEMENTS.len())}
            </p>
            <ul class="badge-grid">
                {checko_core::ACHIEVEMENTS
                    .iter()
                    .map(|a| {
                        let id = a.id;
                        view! {
                            <li
                                class="badge"
                                class:locked=move || !unlocked(id)
                                title=format!("{} – {}", a.title, a.description)
                            >
                                <img class="badge-medal" src=crate::ui::achievement_icon(a.id) alt="" width="128" height="128" loading="lazy" />
                                <span class="badge-title">{a.title}</span>
                                <span class="sr-only">
                                    {move || if unlocked(id) { "freigeschaltet" } else { "noch gesperrt" }}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

/// Categories as simple concentric half circles: arc length = share done.
#[component]
fn SectionHead(icon: Glyph, title: &'static str) -> impl IntoView {
    view! {
        <h2 class="section-head">
            <Icon glyph=icon size=18 />
            {title}
        </h2>
    }
}

/// The next open appointment of the chosen Bereich (today from now on, or later).
/// "Als Nächstes" shows it; "Demnächst" leaves it out so it is not listed twice.
fn next_up(store: Store) -> Option<checko_core::CalendarItem> {
    let from = today();
    let now_t = crate::time::now_local_time();
    let sp = store.space.get();
    store.events.with(|e| {
        store.tasks.with(|t| {
            checko_core::items_between(e, t, from, from + chrono::Duration::days(14))
                .into_iter()
                .filter(|i| !i.done && i.appointment)
                .filter(|i| {
                    store.profile.with(|p| {
                        p.category_space(i.category.as_deref())
                            .eq_ignore_ascii_case(&sp)
                    })
                })
                .find(|i| i.date > from || i.start.is_none_or(|s| s >= now_t))
        })
    })
}

/// "Als Nächstes": only the next appointment, one compact line. Nothing when there is none.
#[component]
fn HeroUpcoming() -> impl IntoView {
    let store = Store::get();
    let next = move || next_up(store);
    view! {
        <div class="upnext" class:upnext-empty=move || next().is_none()>
            {move || match next() {
                Some(i) => {
                    let detail = format!(
                        "{}{}",
                        crate::time::date_label(i.date, today()),
                        i.start.map(|t| t.format(" · %H:%M Uhr").to_string()).unwrap_or_default()
                    );
                    let color = i.category.as_deref().map(crate::ui::area_color).unwrap_or_else(|| "var(--green)".to_string());
                    let (kind, id, date) = (i.kind, i.id, i.date);
                    view! {
                        <span class="upnext-kicker">"Als Nächstes"</span>
                        <div class="upnext-main">
                            <button
                                type="button"
                                class="upnext-check"
                                aria-label=format!("„{}“ als erledigt markieren", i.title)
                                on:click=move |_| match kind {
                                    checko_core::ItemKind::Event => store.toggle_event_done(id, date),
                                    checko_core::ItemKind::Task => store.complete(id),
                                }
                            >
                                <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
                                    <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                                </svg>
                            </button>
                            <div class="min-w-0">
                                <p class="upnext-title">{i.title.clone()}</p>
                                <p class="upnext-detail"><span class="dot" style=format!("background:{color}")></span>{detail}</p>
                            </div>
                        </div>
                    }
                        .into_any()
                }
                None => ().into_any(),
            }}
        </div>
    }
}

/// (date, time, title, colour, kind, id, is a to-do)
type SoonRow = (
    chrono::NaiveDate,
    Option<chrono::NaiveTime>,
    String,
    String,
    checko_core::ItemKind,
    uuid::Uuid,
    bool,
);

/// One list for everything that comes up: appointments of the next 14 days
/// and tasks due soon (those get a "+" to put them on Heute). Always with
/// the real date.
#[component]
fn Soon() -> impl IntoView {
    let store = Store::get();
    // (date, time, title, color, kind, id, is_todo)
    let rows = move || {
        let from = today();
        let next = next_up(store).map(|n| (n.kind, n.id, n.date));
        let mut v: Vec<SoonRow> = Vec::new();
        store.events.with(|e| {
            store.tasks.with(|t| {
                for i in checko_core::items_between(e, t, from, from + chrono::Duration::days(14)) {
                    if i.done
                        || !i.appointment
                        || i.date <= from
                        || !store.category_in_space(i.category.as_deref())
                        || next == Some((i.kind, i.id, i.date))
                    {
                        continue;
                    }
                    let c = i
                        .category
                        .as_deref()
                        .map(crate::ui::area_color)
                        .unwrap_or_else(|| "var(--green)".to_string());
                    v.push((i.date, i.start, i.title.clone(), c, i.kind, i.id, false));
                }
                for (s, task) in checko_core::my_day_suggestions(t, from) {
                    if s != checko_core::Suggestion::DueSoon
                        || task.is_appointment()
                        || !store.in_space(task)
                    {
                        continue;
                    }
                    let Some(d) = task.due else { continue };
                    let c = task
                        .area
                        .as_deref()
                        .map(crate::ui::area_color)
                        .unwrap_or_else(|| "var(--green)".to_string());
                    v.push((
                        d,
                        None,
                        task.title.clone(),
                        c,
                        checko_core::ItemKind::Task,
                        task.meta.id,
                        true,
                    ));
                }
            })
        });
        v.sort_by_key(|r| (r.0, r.1));
        v.truncate(8);
        v
    };
    view! {
        <Show when=move || !rows().is_empty()>
            <SectionHead icon=Glyph::Calendar title="Demnächst" />
            <section class="panel list-panel">
                <ul class="suggest-list">                    {move || rows()
                        .into_iter()
                        .map(|(date, time, title, color, kind, id, todo)| {
                            let when = format!(
                                "{}{}",
                                crate::time::date_label(date, today()),
                                time.map(|t| t.format(" · %H:%M").to_string()).unwrap_or_default()
                            );
                            let label = title.clone();
                            view! {
                                <li class="suggest-row">
                                    <button type="button" class="suggest-title" on:click=move |_| match kind {
                                        checko_core::ItemKind::Event => store.event_detail.set(Some(id)),
                                        checko_core::ItemKind::Task => store.detail.set(Some(id)),
                                    }>
                                        <span class="dot" style=format!("background:{color}") aria-hidden="true"></span>
                                        <span class="suggest-main">{title}</span>
                                        <span class="suggest-why">{when}</span>
                                    </button>
                                    {todo.then(|| view! {
                                        <button
                                            type="button"
                                            class="btn-icon"
                                            aria-label=format!("„{label}“ zu Heute hinzufügen")
                                            title="Zu Heute hinzufügen"
                                            on:click=move |_| store.toggle_my_day(id)
                                        >
                                            <Icon glyph=Glyph::Add size=18 />
                                        </button>
                                    })}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </section>
        </Show>
    }
}
