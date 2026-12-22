use checko_core::{
    done_tasks, group_by_category, open_appointments, open_tasks, open_todos, planned_groups,
    trashed_tasks, PlanGroup, Task,
};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::components::ui::alert_dialog::AlertDialog;
use crate::components::ui::popover::{Popover, PopoverContent};
use crate::components::{
    icon::{Glyph, Icon},
    sortable,
    task_form::TaskForm,
    task_item::TaskItem,
    topbar::Topbar,
};
use crate::store::Store;

#[derive(Clone, Copy, PartialEq)]
enum View {
    Open,
    Planned,
    Done,
    Trash,
}

#[component]
pub fn TasksPage() -> impl IntoView {
    let store = Store::get();
    let view_tab = RwSignal::new(View::Open);
    // None = all areas
    let area = RwSignal::new(None::<String>);
    // "?kategorie=Bad" (from a category block or the sidebar) sets the filter.
    let query = use_query_map();
    // switching Privat / Arbeit clears the category filter
    Effect::new(move |prev: Option<String>| {
        let s = store.space.get();
        if prev.is_some_and(|p| p != s) {
            area.set(None);
        }
        s
    });
    Effect::new(move |_| {
        match query.with(|q| q.get("ansicht")).as_deref() {
            Some("geplant") => view_tab.set(View::Planned),
            _ => view_tab.set(View::Open),
        }
        if let Some(k) = query.with(|q| q.get("kategorie")) {
            area.set(Some(k));
            view_tab.set(View::Open);
        }
    });

    let open_count = move || {
        store.tasks.with(|t| {
            open_tasks(t, None)
                .into_iter()
                .filter(|t| store.in_space(t))
                .count()
        })
    };
    let done_count = move || {
        store.tasks.with(|t| {
            done_tasks(t, None)
                .into_iter()
                .filter(|t| store.in_space(t))
                .count()
        })
    };
    let planned = move || {
        let a = area.get();
        store.tasks.with(|ts| {
            let ts: Vec<Task> = ts
                .iter()
                .filter(|t| store.in_space(t) && store.matches(t, a.as_deref()))
                .cloned()
                .collect();
            planned_groups(&ts, None, crate::time::today())
                .into_iter()
                .map(|(g, v)| (g, v.into_iter().cloned().collect::<Vec<_>>()))
                .collect::<Vec<_>>()
        })
    };
    let planned_count = move || planned().iter().map(|(_, v)| v.len()).sum::<usize>();
    let confirm_empty = RwSignal::new(false);
    let more_open = RwSignal::new(false);
    let trash_count = move || store.tasks.with(|t| trashed_tasks(t).len());

    let list = move || {
        let a = area.get();
        store.tasks.with(|ts| {
            let items: Vec<_> = match view_tab.get() {
                View::Open => open_todos(ts, None),
                View::Planned => Vec::new(),
                View::Done => done_tasks(ts, None),
                View::Trash => trashed_tasks(ts),
            }
            .into_iter()
            .filter(|t| {
                view_tab.get() == View::Trash
                    || (view_tab.get() == View::Done && t.is_mail())
                    || (store.in_space(t) && store.matches(t, a.as_deref()))
            })
            .cloned()
            .collect();
            items
        })
    };

    // saved from mails (browser extension): own list, any Bereich
    // "" = all, otherwise only the mails of that Bereich (Privat / Arbeit)
    let mail_space = RwSignal::new(String::new());
    let all_mails = move || {
        store.tasks.with(|ts| {
            let mut v: Vec<Task> = open_tasks(ts, None)
                .into_iter()
                .filter(|t| t.is_mail())
                .cloned()
                .collect();
            v.sort_by_key(|t| std::cmp::Reverse(t.meta.created_at));
            v
        })
    };
    let mails = move || {
        let sp = mail_space.get();
        let v = all_mails();
        if sp.is_empty() {
            return v;
        }
        store.profile.with(|p| {
            v.into_iter()
                .filter(|t| p.task_space(t).eq_ignore_ascii_case(&sp))
                .collect()
        })
    };
    let has_mail = move || !all_mails().is_empty();

    let appointments = move || {
        let a = area.get();
        if view_tab.get() != View::Open {
            return Vec::new();
        }
        store.tasks.with(|ts| {
            open_appointments(ts, None)
                .into_iter()
                .filter(|t| store.in_space(t) && store.matches(t, a.as_deref()))
                .cloned()
                .collect::<Vec<_>>()
        })
    };

    let tab = move |v: View, label: &'static str, count: Box<dyn Fn() -> usize + Send + Sync>| {
        view! {
            <button
                type="button"
                role="tab"
                class="segment"
                class:active=move || view_tab.get() == v
                aria-selected=move || (view_tab.get() == v).to_string()
                on:click=move |_| view_tab.set(v)
            >
                {label}
                <span class="count">{count}</span>
            </button>
        }
    };

    view! {
        <Topbar />
        <div class="page page-wide">
            <div class="page-head">
                <div>
                    <h1 class="page-h1">"Aufgaben"</h1>
                </div>
            </div>

            <section class="panel">
                <TaskForm autofocus=true area=Signal::derive(move || area.get()) />
            </section>

            <div class="toolbar">
                <div class="segmented" role="tablist" aria-label="Ansicht">
                    {tab(View::Open, "Offen", Box::new(open_count))}
                    {tab(View::Done, "Erledigt", Box::new(done_count))}
                    // the rarely used views only show up while open
                    {move || match view_tab.get() {
                        View::Planned => Some(tab(View::Planned, "Geplant", Box::new(planned_count))),
                        View::Trash => Some(tab(View::Trash, "Papierkorb", Box::new(trash_count))),
                        _ => None,
                    }}
                </div>
                <div class="views-more">
                    <Popover open=more_open>
                        <button type="button" class="btn-icon" aria-haspopup="menu" aria-label="Weitere Ansichten" title="Weitere Ansichten"
                            aria-expanded=move || more_open.get().to_string()
                            on:click=move |_| more_open.update(|o| *o = !*o)>
                            "⋯"
                        </button>
                        <PopoverContent label="Weitere Ansichten" align_end=true>
                            <ul class="pop-list" role="menu">
                                <li role="none"><button type="button" role="menuitem" class="pop-item" on:click=move |_| { view_tab.set(View::Planned); more_open.set(false); }>
                                    "Geplant" <span class="count">{planned_count}</span>
                                </button></li>
                                <li role="none"><button type="button" role="menuitem" class="pop-item" on:click=move |_| { view_tab.set(View::Trash); more_open.set(false); }>
                                    "Papierkorb" <span class="count">{trash_count}</span>
                                </button></li>
                            </ul>
                        </PopoverContent>
                    </Popover>
                </div>
                <Show when=move || view_tab.get() != View::Trash>
                    <Show when=move || area.get().is_some()>
                        <button type="button" class="filter-pill" title="Filter aufheben" on:click=move |_| area.set(None)>
                            {move || area.get().unwrap_or_default()}
                            <span aria-hidden="true">"✕"</span>
                            <span class="sr-only">"Filter aufheben"</span>
                        </button>
                    </Show>
                </Show>
                <Show when=move || { view_tab.get() == View::Trash && trash_count() > 0 }>
                    <button type="button" class="btn btn-outline" on:click=move |_| confirm_empty.set(true)>
                        <Icon glyph=Glyph::Trash size=16 />
                        "Papierkorb leeren"
                    </button>
                    <AlertDialog
                        open=confirm_empty
                        title="Papierkorb leeren?"
                        description="Alles darin wird endgültig gelöscht. Das lässt sich nicht rückgängig machen."
                        confirm_label="Endgültig leeren"
                        on_confirm=Callback::new(move |_| store.empty_trash())
                    />
                </Show>
            </div>

            <Show when=move || view_tab.get() == View::Open>
                <div class="task-columns">
                    <div class="task-col">
                        <Grouped
                            items=Signal::derive(list)
                            sortable=true
                            empty="Nichts offen."
                        />
                        <Show when=move || !appointments().is_empty()>
                            <h2 class="list-heading list-heading-main">
                                "Termine"
                                <span class="count">{move || appointments().len()}</span>
                            </h2>
                            <Grouped
                                items=Signal::derive(appointments)
                                sortable=false
                                empty=""
                                flat=true
                            />
                        </Show>
                        <Show when=has_mail>
                            <div class="mail-head">
                                <h2 class="list-heading list-heading-main">
                                    "Gekennzeichnete Mails"
                                    <span class="count">{move || mails().len()}</span>
                                </h2>
                                <div class="segmented mail-filter" role="group" aria-label="Mails nach Bereich">
                                    <button type="button" class="segment" class:active=move || mail_space.get().is_empty()
                                        aria-pressed=move || mail_space.get().is_empty().to_string()
                                        on:click=move |_| mail_space.set(String::new())>"Alle"</button>
                                    {move || store.profile.with(|p| p.space_names()).into_iter().map(|n| {
                                        let (a, b, c) = (n.clone(), n.clone(), n.clone());
                                        view! {
                                            <button type="button" class="segment"
                                                class:active=move || mail_space.get().eq_ignore_ascii_case(&a)
                                                aria-pressed=move || mail_space.get().eq_ignore_ascii_case(&b).to_string()
                                                on:click=move |_| mail_space.set(c.clone())>{n}</button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <Grouped
                                items=Signal::derive(mails)
                                sortable=false
                                empty=""
                                flat=true
                            />
                        </Show>
                    </div>
                </div>
            </Show>

            <Show when=move || view_tab.get() == View::Planned>
                <div class="planned">
                    <Show
                        when=move || planned_count() != 0
                        fallback=|| view! { <section class="panel"><p class="empty-line px-3">"Nichts geplant."</p></section> }
                    >
                        <For
                            each=planned
                            key=|(g, v)| (*g as u8, v.iter().map(|t| (t.meta.id, t.meta.updated_at)).collect::<Vec<_>>())
                            children=move |(g, v)| view! {
                                <section class="plan-group" class:overdue=g == PlanGroup::Overdue>
                                    <h2 class="list-heading">
                                        {g.label()}
                                        <span class="count">{v.len()}</span>
                                    </h2>
                                    <section class="panel list-panel">
                                        <ul class="task-list">
                                            {v.into_iter().map(|t| view! { <TaskItem task=t /> }).collect_view()}
                                        </ul>
                                    </section>
                                </section>
                            }
                        />
                    </Show>
                </div>
            </Show>

            <Show when=move || view_tab.get() == View::Done>
                <div class="task-columns">
                    <div class="task-col">
                        <Grouped
                            items=Signal::derive(list)
                            sortable=false
                            empty="Noch nichts erledigt. Das erste Häkchen wartet!"
                        />
                    </div>
                </div>
            </Show>

            <Show when=move || view_tab.get() == View::Trash>
            <div class="task-columns">
                <div class="task-col">
                    <section class="panel list-panel">
                        <Show
                            when=move || !list().is_empty()
                            fallback=move || {
                                let text = match view_tab.get() {
                                    View::Open | View::Planned => "Keine offenen To-dos.",
                                    View::Done => "Noch nichts erledigt. Das erste Häkchen wartet!",
                                    View::Trash => "Der Papierkorb ist leer.",
                                };
                                view! { <p class="empty-line px-3">{text}</p> }
                            }
                        >
                            <ul
                                class="task-list"
                            >
                                <For
                                    each=list
                                    key=|t| (t.meta.id, t.meta.updated_at)
                                    children=move |t| {
                                        let tab = view_tab.get_untracked();
                                        view! { <TaskItem task=t trash=tab == View::Trash /> }
                                    }
                                />
                            </ul>
                        </Show>
                    </section>
                </div>
            </div>
            </Show>
        </div>
    }
}

type SubGroups = Vec<(String, Vec<Task>)>;

/// Tasks ordered like the sidebar: Überkategorie, inside it first the tasks
/// without subcategory, then one group per subcategory.
#[component]
fn Grouped(
    items: Signal<Vec<Task>>,
    sortable: bool,
    empty: &'static str,
    /// one plain list, no category headings
    #[prop(optional)]
    flat: bool,
) -> impl IntoView {
    let store = expect_context::<Store>();
    let groups = move || {
        let tops = store.space_tops();
        let cats = store.areas();
        let items = items.get();
        store.profile.with(|p| {
            group_by_category(items.iter().collect(), p, &tops, &cats)
                .into_iter()
                .map(|g| {
                    let n = g.count();
                    let direct: Vec<Task> = g.direct.into_iter().cloned().collect();
                    let subs: SubGroups = g
                        .subs
                        .into_iter()
                        .map(|(name, v)| (name, v.into_iter().cloned().collect()))
                        .collect();
                    (g.name, n, direct, subs)
                })
                .collect::<Vec<_>>()
        })
    };
    let list = move |tasks: Vec<Task>, hide: Vec<String>| {
        view! {
            <section class="panel list-panel">
                <ul
                    class="task-list"
                    data-sortable=sortable.then_some("")
                    on:dragover=move |e| if sortable { sortable::on_dragover(e) }
                    on:drop=move |e| if sortable { sortable::on_drop(e, store) }
                >
                    {tasks.into_iter().map(|t| view! { <TaskItem task=t sortable=sortable hide_cats=hide.clone() /> }).collect_view()}
                </ul>
            </section>
        }
    };
    view! {
        <Show
            when=move || !items.with(|v| v.is_empty())
            fallback=move || view! { <section class="panel list-panel"><p class="empty-line px-3">{empty}</p></section> }
        >
            {move || if flat { Some(list(items.get(), Vec::new())) } else { None }}
            {move || (!flat).then(|| {
                let all = groups();
                // the Überkategorie is named once: with a single group it is
                // already clear from the sidebar and the Privat/Arbeit switch
                let show_top = all.len() > 1;
                all.into_iter().map(|(name, n, direct, subs)| {
                let top = name.clone();
                let direct_view = (!direct.is_empty()).then(|| view! {
                    <div class="cat-sub">
                        {list(direct, vec![top.clone()])}
                    </div>
                });
                let subs_view = subs.into_iter().map(|(sub, v)| {
                    let hide = vec![sub.clone(), name.clone()];
                    view! {
                    <div class="cat-sub">
                        <h3 class="sub-heading">
                            <span class="area-icon" aria-hidden="true" style=format!("--c:{}", crate::ui::area_color(&sub))>{crate::ui::category_icon(&sub)}</span>
                            {sub}
                            <span class="count">{v.len()}</span>
                        </h3>
                        {list(v, hide)}
                    </div>
                }}).collect_view();
                view! {
                    <section class="cat-group">
                        {show_top.then(|| view! {
                            <h2 class="list-heading">
                                <span class="area-icon" aria-hidden="true" style=format!("--c:{}", crate::ui::area_color(&name))>{crate::ui::category_icon(&name)}</span>
                                {name.clone()}
                                <span class="count">{n}</span>
                            </h2>
                        })}
                        {direct_view}
                        {subs_view}
                    </section>
                }
            }).collect_view()})}
        </Show>
    }
}
