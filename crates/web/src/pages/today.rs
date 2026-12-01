use checko_core::{level_for_xp, today_tasks};
use chrono::Datelike;
use leptos::prelude::*;

use crate::components::{
    icon::{Glyph, Icon},
    task_form::TaskForm,
    task_item::TaskItem,
    topbar::Topbar,
    ui::toggle_group::{ToggleGroup, ToggleGroupItem},
};
use crate::store::Store;
use crate::time::{greeting, today, today_label};

const SPACE_KEY: &str = "checko.today.space";
const WEEK: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

#[component]
pub fn TodayPage() -> impl IntoView {
    let store = Store::get();
    // Wechsel Privat / Arbeit (merkt sich die letzte Wahl)
    let space = RwSignal::new(
        crate::store::load_string(SPACE_KEY)
            .unwrap_or_else(|| store.profile.with_untracked(|p| p.space_names()[0].clone())),
    );
    Effect::new(move |_| crate::store::save_string(SPACE_KEY, &space.get()));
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
        <div class="hero-space" role="group" aria-label="Bereich wählen">
            <ToggleGroup>
                {move || {
                    store
                        .profile
                        .with(|p| p.space_names())
                        .into_iter()
                        .map(|name| {
                            let n = name.clone();
                            let pick = name.clone();
                            view! {
                                <ToggleGroupItem
                                    class="px-4"
                                    title=format!("{name} anzeigen")
                                    pressed=Signal::derive(move || space.get().eq_ignore_ascii_case(&n))
                                    on_click=Callback::new(move |()| space.set(pick.clone()))
                                >
                                    {name}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()
                }}
            </ToggleGroup>
        </div>
                    <p class="hero-count" aria-live="polite">
                        {move || {
                            let (done, open) = counts();
                            if done + open == 0 {
                                "Heute ist noch nichts geplant.".to_string()
                            } else {
                                format!("{done} von {} erledigt", done + open)
                            }
                        }}
                    </p>
                    <div class="mt-4 flex flex-wrap gap-3">
                        <a class="btn btn-primary btn-lg" href=format!("{}/aufgaben", crate::BASE)>
                            <Icon glyph=Glyph::Add size=18 />
                            "Aufgabe hinzufügen"
                        </a>
                        <a class="btn btn-outline btn-lg" href=format!("{}/notizen", crate::BASE)>
                            <Icon glyph=Glyph::Notes size=18 />
                            "Notiz schreiben"
                        </a>
                    </div>
                </div>
                <HeroUpcoming space=space />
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
                            fallback=|| view! { <p class="empty-line">"Für heute ist nichts zu tun. Ein perfekter Start!"</p> }
                        >
                            <ul class="task-list mt-2">
                                <For
                                    each=today_todos
                                    key=|t| (t.meta.id, t.meta.updated_at)
                                    children=|t| view! { <TaskItem task=t /> }
                                />
                            </ul>
                        </Show>
                    </section>
                </div>

                <aside class="dash-side">
                    <SectionHead icon=Glyph::Calendar title="Demnächst" />
                    <UpcomingEvents />
                    <DueSoon />
                </aside>
            </div>

            <Show when=move || !store.focus()>
                <section class="play-zone" aria-label="Fortschritt">
                    <SectionHead icon=Glyph::Streak title="Fortschritt" />
                    <ProgressCard />
                </section>
            </Show>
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
                aria-label=move || format!("Heute {} von {} Aufgaben erledigt", done_today(), goal())>
                <svg viewBox="0 0 110 110" width="110" height="110" aria-hidden="true">
                    <circle class="ring-bg" cx="55" cy="55" r=RING_R fill="none" stroke-width="10" />
                    <circle class="ring-fg" cx="55" cy="55" r=RING_R fill="none" stroke-width="10" stroke-linecap="round"
                        transform="rotate(-90 55 55)" stroke-dasharray=circ stroke-dashoffset=offset />
                </svg>
                <span class="ring-text">
                    <span class="ring-num">{move || format!("{}/{}", done_today(), goal())}</span>
                    <span class="ring-sub">"heute"</span>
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
        .unwrap_or_else(|| "Ganzer Tag".into());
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
            <span class="appt-time urgency-4">
                <span class="appt-clock">{time}</span>
                <span class="appt-day">"Heute"</span>
            </span>
            <div class="task-body">
                <button type="button" class="task-title event-title" title="Termin öffnen">{item.title.clone()}</button>
                <div class="task-meta">
                    {item.repeats.then(|| view! { <span class="meta-item" title="Wiederholt sich"><Icon glyph=Glyph::Repeat size=13 /></span> })}
                    {item.remind.is_some().then(|| view! { <span class="meta-item" title="Erinnerung an"><Icon glyph=Glyph::Bell size=13 /></span> })}
                    {item.category.clone().map(|c| view! { <crate::components::task_item::CategoryChip name=c /> })}
                </div>
            </div>
        </li>
    }
}

/// Next events and dated tasks (14 days), max. 5.
#[component]
fn UpcomingEvents() -> impl IntoView {
    let store = Store::get();
    let items = move || {
        let from = today();
        store.events.with(|e| {
            store.tasks.with(|t| {
                checko_core::items_between(e, t, from, from + chrono::Duration::days(14))
                    .into_iter()
                    // today is already listed under "Termine heute"
                    .filter(|i| !i.done && i.appointment && i.date > from)
                    .take(5)
                    .collect::<Vec<_>>()
            })
        })
    };
    view! {
        <section class="panel list-panel">
            <Show
                when=move || !items().is_empty()
                fallback=|| view! {
                    <div class="list-empty">
                        <span class="list-icon"><Icon glyph=Glyph::Clock size=18 /></span>
                        <span>
                            <span class="block font-semibold">"Keine weiteren Termine"</span>
                            <span class="block text-sm text-muted">"Die nächsten 14 Tage sind frei."</span>
                        </span>
                    </div>
                }
            >
                <ul class="upcoming">
                    {move || items()
                        .into_iter()
                        .map(|i| {
                            let when = crate::time::due_label(i.date, today());
                            let time = i.start.map(|t| t.format(" · %H:%M").to_string()).unwrap_or_default();
                            let color = i.category.as_deref().map(crate::ui::area_color).unwrap_or_else(|| "var(--green)".to_string());
                            view! {
                                <li>
                                    <a class="upcoming-item" href=format!("{}/kalender", crate::BASE) style=format!("--c:{color}")>
                                        <span class="agenda-bar" aria-hidden="true"></span>
                                        <span class="min-w-0">
                                            <span class="block font-medium">{i.title.clone()}</span>
                                            <span class="block text-sm text-muted">{when}{time}</span>
                                        </span>
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Show>
        </section>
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

/// "Coming up": the next appointment with a countdown and a 14-day strip
/// that shows how many free days lie in between.
#[component]
fn HeroUpcoming(space: RwSignal<String>) -> impl IntoView {
    let store = Store::get();
    const DAYS: i64 = 14;
    let data = move || {
        let from = today();
        let to = from + chrono::Duration::days(DAYS - 1);
        store.events.with(|e| {
            store.tasks.with(|t| {
                checko_core::items_between(e, t, from, to)
                    .into_iter()
                    .filter(|i| !i.done && i.appointment)
                    .filter(|i| {
                        let sp = space.get();
                        store.profile.with(|p| {
                            p.category_space(i.category.as_deref())
                                .eq_ignore_ascii_case(&sp)
                        })
                    })
                    .collect::<Vec<_>>()
            })
        })
    };
    let next = move || {
        let now_t = crate::time::now_local_time();
        data()
            .into_iter()
            .find(|i| i.date > today() || i.start.is_none_or(|s| s >= now_t))
    };
    view! {
        <div class="upnext">
            {move || match next() {
                Some(i) => {
                    let days = (i.date - today()).num_days();
                    let when = match days {
                        0 => "Heute".to_string(),
                        1 => "Morgen".to_string(),
                        n => format!("in {n} Tagen"),
                    };
                    let detail = format!(
                        "{}{}",
                        crate::time::due_label(i.date, today()),
                        i.start.map(|t| t.format(" · %H:%M Uhr").to_string()).unwrap_or_default()
                    );
                    let color = i.category.as_deref().map(crate::ui::area_color).unwrap_or_else(|| "#16a34a".to_string());
                    let (kind, id, date) = (i.kind, i.id, i.date);
                    view! {
                        <div class="upnext-head">
                            <span class="upnext-kicker">"Als Nächstes"</span>
                            <span class="upnext-when" style=format!("--c:{color}")>{when}</span>
                        </div>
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
                            <div>
                                <p class="upnext-title">{i.title.clone()}</p>
                                <p class="upnext-detail">{detail}</p>
                            </div>
                        </div>
                    }
                        .into_any()
                }
                None => view! {
                    <div class="upnext-head"><span class="upnext-kicker">"Als Nächstes"</span></div>
                    <p class="upnext-title">"Die nächsten 14 Tage sind frei"</p>
                    <p class="upnext-detail">"Zeit für dich – oder trag etwas im Kalender ein."</p>
                }
                    .into_any(),
            }}
            <a class="upnext-strip" href=format!("{}/kalender", crate::BASE) aria-label="Zum Kalender">
                {move || {
                    let items = data();
                    let next_date = next().map(|i| i.date);
                    (0..DAYS)
                        .map(|k| {
                            let d = today() + chrono::Duration::days(k);
                            let day_items: Vec<_> = items.iter().filter(|i| i.date == d).collect();
                            let busy = !day_items.is_empty();
                            let tip = day_items.iter().map(|i| i.title.clone()).collect::<Vec<_>>().join(", ");
                            // free days between today and the next appointment
                            let gap = next_date.is_some_and(|n| d > today() && d < n);
                            let dots = day_items
                                .iter()
                                .take(3)
                                .map(|i| {
                                    let c = i.category.as_deref().map(crate::ui::area_color).unwrap_or_else(|| "#16a34a".to_string());
                                    view! { <span class="strip-dot" style=format!("background:{c}")></span> }
                                })
                                .collect_view();
                            let wd = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][chrono::Datelike::weekday(&d).num_days_from_monday() as usize];
                            view! {
                                <span
                                    class="strip-day"
                                    class:today={ k == 0 }
                                    class:busy=busy
                                    class:gap=gap
                                    class:next={ next_date == Some(d) }
                                    title=tip
                                >
                                    <span class="strip-wd">{wd}</span>
                                    <span class="strip-num">{chrono::Datelike::day(&d)}</span>
                                    <span class="strip-dots">{dots}</span>
                                </span>
                            }
                        })
                        .collect_view()
                }}
            </a>
            {move || {
                let free = next().map(|i| (i.date - today()).num_days() - 1).unwrap_or(0);
                (free > 0).then(|| view! { <p class="upnext-gap">{format!("{free} {} frei bis dahin", if free == 1 { "Tag" } else { "Tage" })}</p> })
            }}
        </div>
    }
}

/// Tasks due in the next days that are not on the list yet: one tap puts them on "Heute".
#[component]
fn DueSoon() -> impl IntoView {
    let store = Store::get();
    let items = move || {
        store.tasks.with(|ts| {
            checko_core::my_day_suggestions(ts, today())
                .into_iter()
                .filter(|(s, _)| *s == checko_core::Suggestion::DueSoon)
                .map(|(_, t)| t.clone())
                .take(5)
                .collect::<Vec<_>>()
        })
    };
    view! {
        <Show when=move || !items().is_empty()>
            <SectionHead icon=Glyph::Tasks title="Bald fällig" />
            <section class="panel list-panel">
                <ul class="suggest-list">
                    <For
                        each=items
                        key=|t| (t.meta.id, t.meta.updated_at)
                        children=move |t| {
                            let id = t.meta.id;
                            let title = t.title.clone();
                            let when = t.due.map(|d| crate::time::due_label(d, today())).unwrap_or_default();
                            view! {
                                <li class="suggest-row">
                                    <button type="button" class="suggest-title" on:click=move |_| store.detail.set(Some(id))>
                                        <span>{t.title.clone()}</span>
                                        <span class="suggest-why">{when}</span>
                                    </button>
                                    <button
                                        type="button"
                                        class="btn-icon"
                                        aria-label=format!("„{title}“ zu Heute hinzufügen")
                                        title="Zu Heute hinzufügen"
                                        on:click=move |_| store.toggle_my_day(id)
                                    >
                                        <Icon glyph=Glyph::Add size=18 />
                                    </button>
                                </li>
                            }
                        }
                    />
                </ul>
            </section>
        </Show>
    }
}
