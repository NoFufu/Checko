use leptos::prelude::*;
use leptos_router::components::A;

use super::categories::StyleGrid;
use super::icon::{Glyph, Icon};
use super::logo::Logo;
use super::task_item::DRAG_TYPE;
use super::ui::alert_dialog::AlertDialog;
use super::ui::popover::{Popover, PopoverContent};
use super::ui::tooltip::Tooltip;
use crate::store::Store;
use crate::time::today;
use crate::ui::area_color;
use crate::BASE;
use checko_core::{open_tasks, today_tasks};

struct Item {
    href: &'static str,
    label: &'static str,
    icon: Glyph,
}

const MAIN: [Item; 5] = [
    Item {
        href: "/",
        label: "Heute",
        icon: Glyph::Today,
    },
    Item {
        href: "/aufgaben",
        label: "Aufgaben",
        icon: Glyph::Tasks,
    },
    Item {
        href: "/kalender",
        label: "Kalender",
        icon: Glyph::Calendar,
    },
    Item {
        href: "/notizen",
        label: "Notizen",
        icon: Glyph::Notes,
    },
    Item {
        href: "/einkauf",
        label: "Einkauf",
        icon: Glyph::Shopping,
    },
];

/// Lists like in Microsoft To Do, shown under "Aufgaben" (desktop only).
pub const SMART: [(&str, &str, Glyph); 1] = [("alle", "Alle", Glyph::All)];

/// Labels of the main links in their default order.
pub fn main_labels() -> Vec<&'static str> {
    MAIN.iter().map(|i| i.label).collect()
}

/// Sidebar links that can be switched off in the settings.
pub fn optional_links() -> Vec<&'static str> {
    let mut v = vec!["Heute"];
    v.extend(SMART.iter().map(|(_, l, _)| *l));
    v.extend(["Kalender", "Notizen", "Einkauf"]);
    v
}

fn smart_link(key: &'static str, label: &'static str, glyph: Glyph, store: Store) -> impl IntoView {
    let query = leptos_router::hooks::use_query_map();
    let loc = leptos_router::hooks::use_location();
    let active = move || {
        loc.pathname.get().ends_with("/aufgaben")
            && query.with(|q| q.get("ansicht")).as_deref() == Some(key)
    };
    let count = move || -> usize { store.tasks.with(|t| open_tasks(t, None).len()) };
    view! {
        <a href=format!("{BASE}/aufgaben?ansicht={key}") class="nav-item nav-sub" title=label
            aria-current=move || active().then_some("page")>
            <Icon glyph=glyph size=18 />
            <span class="nav-label">{label}</span>
            <Show when=move || { count() > 0 }>
                <span class="nav-count">{count}</span>
            </Show>
        </a>
    }
}

/// MIME type for dragging a category (into/out of an Überkategorie).
const CAT_DRAG: &str = "application/x-checko-category";

/// Category name carried by a drag from the sidebar.
fn dragged_category(e: &leptos::ev::DragEvent) -> Option<String> {
    e.data_transfer()?
        .get_data(CAT_DRAG)
        .ok()
        .filter(|s| !s.is_empty())
}

/// Is a category (not a task) being dragged? (`getData` is empty during dragover.)
fn dragging_category(e: &leptos::ev::DragEvent) -> bool {
    e.data_transfer()
        .map(|dt| {
            dt.types()
                .includes(&wasm_bindgen::JsValue::from_str(CAT_DRAG), 0)
        })
        .unwrap_or(false)
}

/// Task id carried by a drag from a task row.
fn dragged_task(e: &leptos::ev::DragEvent) -> Option<uuid::Uuid> {
    e.data_transfer()?.get_data(DRAG_TYPE).ok()?.parse().ok()
}

fn nav_link(it: &'static Item, store: Store) -> impl IntoView {
    // Dropping a task on "Heute" moves it to today.
    let drop_ok = it.href == "/";
    let over = RwSignal::new(false);
    // Small counters: tasks for today on "Heute", open tasks on "Aufgaben".
    let count = move || -> usize {
        store.tasks.with(|t| match it.href {
            "/" => today_tasks(t, None, today()).len(),
            "/aufgaben" => open_tasks(t, None).len(),
            "/einkauf" => store.shopping.with(|s| checko_core::open_count(s)),
            "/notizen" => store
                .notes
                .with(|n| n.iter().filter(|n| n.meta.deleted_at.is_none()).count()),
            _ => 0,
        })
    };
    view! {
        <div
            class="nav-drop"
            class:drop-over=move || over.get()
            on:dragover=move |e| if drop_ok { e.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |e| {
                over.set(false);
                if let (true, Some(id)) = (drop_ok, dragged_task(&e)) {
                    e.prevent_default();
                    let time = store.tasks.with_untracked(|ts| ts.iter().find(|t| t.meta.id == id).and_then(|t| t.due_time));
                    store.set_due(id, Some(today()), time);
                }
            }
        >
            <A href=format!("{BASE}{}", it.href) exact=true attr:class="nav-item" attr:title=it.label>
                <Icon glyph=it.icon size=20 />
                <span class="nav-label">{it.label}</span>
                <Show when=move || { count() > 0 }>
                    <span class="nav-count">{count}</span>
                </Show>
            </A>
        </div>
    }
}

const OPEN_KEY: &str = "checko-sidebar-open";
const GROUP_KEY: &str = "checko-sidebar-categories-open";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn load_flag(key: &str, default: bool) -> bool {
    storage()
        .and_then(|s| s.get_item(key).ok().flatten())
        .map(|v| v != "false")
        .unwrap_or(default)
}

fn save_flag(key: &str, value: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, if value { "true" } else { "false" });
    }
}

/// Main navigation, after the Aceternity "Grouped Sidebar": a white card on a
/// grey frame, plain links, a divider, collapsible groups with indented items
/// and a small arrow button on the edge that collapses it to a 70 px icon rail.
/// Open/closed and the group state are remembered in this browser.
/// On small screens only the main links are shown, as a bottom bar.
#[component]
pub fn Sidebar() -> impl IntoView {
    let store = Store::get();
    let open = RwSignal::new(load_flag(OPEN_KEY, true));
    let cats_open = RwSignal::new(load_flag(GROUP_KEY, true));
    let cats_over = RwSignal::new(false);
    Effect::new(move |_| save_flag(OPEN_KEY, open.get()));
    Effect::new(move |_| save_flag(GROUP_KEY, cats_open.get()));
    view! {
        <aside class="sidebar" class:open=move || open.get() class:collapsed=move || !open.get() aria-label="Seitenleiste">
            <button
                type="button"
                class="sidebar-toggle"
                aria-label=move || if open.get() { "Seitenleiste einklappen" } else { "Seitenleiste ausklappen" }
                aria-expanded=move || open.get().to_string()
                title=move || if open.get() { "Einklappen" } else { "Ausklappen" }
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
                    <path d="M5 12h14M5 12l4 4M5 12l4-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
            </button>
            <div class="sidebar-scroll">
                <a href=format!("{BASE}/") class="sidebar-brand" aria-label="Checko Startseite">
                    <img class="brand-mark" src=crate::asset("brand/gecko-mark.png") alt="" width="24" height="24" />
                    <Logo />
                </a>

                <nav class="nav-section" aria-label="Hauptnavigation">
                    <button type="button" class="sidebar-search nav-item" title="Suchen / Neu (Strg K)" on:click=move |_| store.quick_add_open.set(true)>
                        <Icon glyph=Glyph::Search size=20 />
                        <span class="nav-label">"Suchen"</span>
                        <kbd>"Strg K"</kbd>
                    </button>
                    {move || {
                        let order = store.profile.with(|p| p.sorted_nav(&main_labels()));
                        order.into_iter().filter_map(|l| MAIN.iter().find(|i| i.label == l)).map(|it| {
                        let label = it.label;
                        let main = view! { <Show when=move || label == "Aufgaben" || store.nav_shown(label)>{nav_link(it, store)}</Show> };
                        let subs = (label == "Aufgaben").then(|| {
                            SMART
                                .iter()
                                .map(|&(k, l, g)| view! { <Show when=move || store.nav_shown(l)>{smart_link(k, l, g, store)}</Show> })
                                .collect_view()
                        });
                        view! { {main} {subs} }
                    }).collect_view()}}
                    <Show when=move || store.in_work()>
                        <A href=format!("{BASE}/technik") exact=true attr:class="nav-item" attr:title="Technik">
                            <Icon glyph=Glyph::Settings size=20 />
                            <span class="nav-label">"Technik"</span>
                        </A>
                    </Show>
                </nav>

                <div class="sidebar-divider" role="separator"></div>

                <div class="nav-group nav-collapsible">
                    <button
                        type="button"
                        class="group-head"
                        class:drop-over=move || cats_over.get()
                        on:dragover=move |e| if dragging_category(&e) { e.prevent_default(); cats_over.set(true); }
                        on:dragleave=move |_| cats_over.set(false)
                        on:drop=move |e| {
                            cats_over.set(false);
                            if let Some(cat) = dragged_category(&e) {
                                e.prevent_default();
                                store.set_category_parent(&cat, None);
                            }
                        }
                        aria-expanded=move || cats_open.get().to_string()
                        on:click=move |_| cats_open.update(|o| *o = !*o)
                    >
                        <Tooltip id="tip-cats" text="Kategorien: Klick filtert die Aufgaben. Ziehe eine Aufgabe auf eine Kategorie, um sie einzuordnen."><Icon glyph=Glyph::Pin size=20 /></Tooltip>
                        <span class="nav-label">"Kategorien"</span>
                        <span class="group-chevron" class:closed=move || !cats_open.get()><Icon glyph=Glyph::ChevronDown size=16 /></span>
                    </button>
                    <Show when=move || cats_open.get()>
                        <ul class="group-items area-list">
                            {move || {
                                let areas = store.areas();
                                let (groups, parent_of) = store.profile.with(|p| {
                                    let parents: Vec<Option<String>> = areas.iter().map(|a| p.category_parent(a).map(str::to_string)).collect();
                                    (p.category_groups.clone(), parents)
                                });
                                let loose = areas
                                    .iter()
                                    .zip(&parent_of)
                                    .filter(|(_, p)| p.is_none())
                                    .map(|(a, _)| view! { <CategoryLink name=a.clone() /> })
                                    .collect_view();
                                let grouped = groups
                                    .into_iter()
                                    .map(|g| {
                                        let inside: Vec<String> = areas
                                            .iter()
                                            .zip(&parent_of)
                                            .filter(|(_, p)| p.as_deref() == Some(g.as_str()))
                                            .map(|(a, _)| a.clone())
                                            .collect();
                                        view! { <CategoryGroup name=g items=inside /> }
                                    })
                                    .collect_view();
                                view! { {grouped} {loose} }
                            }}
                            <li><NewCategory /></li>
                        </ul>
                    </Show>
                </div>
                <a class="build-info" href=format!("https://github.com/NoFufu/Checko/commit/{}", env!("CHECKO_COMMIT")) target="_blank" rel="noopener"
                    title="Stand dieser Version – vergleiche mit dem letzten Commit auf GitHub">
                    {format!("Version {} · {}", env!("CHECKO_COMMIT"), env!("CHECKO_BUILD_DATE"))}
                </a>
            </div>
        </aside>
    }
}

/// An Überkategorie: collapsible list of its categories.
#[component]
fn CategoryGroup(name: String, items: Vec<String>) -> impl IntoView {
    let store = Store::get();
    let key = format!("checko-group-open-{name}");
    let open = RwSignal::new(load_flag(&key, true));
    Effect::new(move |_| save_flag(&key, open.get()));
    // open tasks of the group, including all its categories
    let g = name.clone();
    let count = Memo::new(move |_| {
        store.tasks.with(|ts| {
            store.profile.with(|p| {
                open_tasks(ts, None)
                    .into_iter()
                    .filter(|t| p.task_matches(t, Some(&g)))
                    .count()
            })
        })
    });
    let over = RwSignal::new(false);
    let group = name.clone();
    view! {
        <li class="cat-group" class:drop-over=move || over.get()
            on:dragover=move |e| if dragging_category(&e) { e.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |e| {
                over.set(false);
                if let Some(cat) = dragged_category(&e) {
                    e.prevent_default();
                    e.stop_propagation();
                    store.set_category_parent(&cat, Some(&group));
                }
            }>
            <div class="cat-group-row">            <a class="cat-group-link" href=format!("{BASE}/aufgaben?kategorie={}", js_sys::encode_uri_component(&name)) title=format!("Alle Aufgaben in {name}")>
                <span class="cat-icon" style=format!("--c:{}", area_color(&name))>{crate::ui::category_icon(&name)}</span>
                <span class="nav-label truncate">{name.clone()}</span>
            </a>
            <button type="button" class="cat-group-head nav-item" aria-label=format!("{name} auf- oder zuklappen") aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
                <span class="group-chevron" class:closed=move || !open.get()><Icon glyph=Glyph::ChevronDown size=14 /></span>
                <span class="nav-count">{count}</span>
            </button>
            </div>
            <Show when=move || open.get()>
                <ul class="cat-group-items">
                    {items.clone().into_iter().map(|n| view! { <CategoryLink name=n /> }).collect_view()}
                </ul>
            </Show>
        </li>
    }
}

/// "+ Neue Kategorie" at the end of the list: a popover with name and emoji.
#[component]
fn NewCategory() -> impl IntoView {
    let store = Store::get();
    let open = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let emoji = RwSignal::new(String::new());
    let save = move || {
        let t = text.get_untracked();
        let name = t.trim().trim_start_matches('#').trim().to_string();
        if name.is_empty() {
            return;
        }
        let existed = store.areas().contains(&name);
        store.new_category(&name);
        let e: String = emoji.get_untracked().trim().chars().take(4).collect();
        if !existed && !e.is_empty() {
            store.set_category_style(&name, Some(e), None);
        }
        text.set(String::new());
        emoji.set(String::new());
        open.set(false);
    };
    view! {
        <div class="cat-new-pop">
            <Popover open=open>
                <button type="button" class="nav-item new-cat" aria-haspopup="dialog" aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
                    <Icon glyph=Glyph::Add size=16 />
                    <span class="nav-label">"Neue Kategorie"</span>
                </button>
                <PopoverContent label="Neue Kategorie">
                    <form class="cat-new-form" on:submit=move |e| { e.prevent_default(); save(); }>
                        <label class="style-pop-head" for="new-cat-name">"Name"</label>
                        <input id="new-cat-name" class="cat-name-input" placeholder="z. B. Garten" bind:value=text />
                        <label class="style-pop-head" for="new-cat-emoji">"Emoji (optional)"</label>
                        <input id="new-cat-emoji" class="cat-name-input" placeholder="🌿" maxlength="8" bind:value=emoji />
                        <div class="style-pop-foot">
                            <button type="button" class="btn btn-outline btn-sm" on:click=move |_| open.set(false)>"Abbrechen"</button>
                            <button type="submit" class="btn btn-sm btn-primary">"Anlegen"</button>
                        </div>
                    </form>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum MenuMode {
    List,
    Rename,
    Style,
}

/// The "⋯" menu of a category: rename, icon/colour, delete (with confirmation).
#[component]
fn CategoryMenu(name: String) -> impl IntoView {
    let store = Store::get();
    let open = RwSignal::new(false);
    let mode = RwSignal::new(MenuMode::List);
    let confirm = RwSignal::new(false);
    let new_name = RwSignal::new(name.clone());
    Effect::new(move |_| {
        if open.get() {
            mode.set(MenuMode::List);
        }
    });
    // after a switch the clicked button is gone: move the focus into the new view
    Effect::new(move |_| {
        mode.track();
        set_timeout(
            || {
                let first = web_sys::window().and_then(|w| w.document()).and_then(|d| {
                    d.query_selector(".cat-menu .pop-panel input, .cat-menu .pop-panel button")
                        .ok()
                        .flatten()
                });
                if let Some(el) = first
                    .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok())
                {
                    let _ = el.focus();
                }
            },
            std::time::Duration::from_millis(0),
        );
    });
    let (n_rename, n_style, n_del, n_label) =
        (name.clone(), name.clone(), name.clone(), name.clone());
    let delete_name = name.clone();
    let reset_name = name.clone();
    view! {
        <div class="cat-menu">
            <Popover open=open>
                <button type="button" class="cat-menu-btn" aria-haspopup="menu" aria-expanded=move || open.get().to_string()
                    aria-label=format!("Menü für {n_label}")
                    on:click=move |e| { e.stop_propagation(); new_name.set(reset_name.clone()); open.update(|o| *o = !*o); }>
                    "⋯"
                </button>
                <PopoverContent label="Kategorie-Menü" align_end=true>
                    {let n_rename = n_rename.clone(); let n_style = n_style.clone(); move || match mode.get() {
                        MenuMode::List => view! {
                            <ul class="pop-list" role="menu">
                                <li role="none"><button type="button" role="menuitem" class="pop-item" on:click=move |_| mode.set(MenuMode::Rename)>"Umbenennen"</button></li>
                                <li role="none"><button type="button" role="menuitem" class="pop-item" on:click=move |_| mode.set(MenuMode::Style)>"Symbol und Farbe"</button></li>
                                <li role="none"><button type="button" role="menuitem" class="pop-item danger" on:click=move |_| { open.set(false); confirm.set(true); }>"Löschen"</button></li>
                            </ul>
                        }.into_any(),
                        MenuMode::Rename => {
                            let old = n_rename.clone();
                            view! {
                                <form class="cat-pop-form" on:submit=move |e| {
                                    e.prevent_default();
                                    let v = new_name.get_untracked();
                                    if !v.trim().is_empty() { store.rename_category_everywhere(&old, &v); }
                                    open.set(false);
                                }>
                                    <input class="cat-name-input" aria-label="Neuer Name" bind:value=new_name />
                                    <button type="submit" class="btn btn-sm btn-primary">"OK"</button>
                                </form>
                            }.into_any()
                        }
                        MenuMode::Style => view! {
                            <div class="cat-style-body">
                                <StyleGrid name=n_style.clone() on_done=Callback::new(move |_| open.set(false)) />
                            </div>
                        }.into_any(),
                    }}
                </PopoverContent>
            </Popover>
            <AlertDialog
                open=confirm
                title=format!("„{n_del}“ löschen?")
                description="Die Kategorie wird entfernt. Aufgaben und Termine darin bleiben erhalten."
                confirm_label="Löschen"
                on_confirm=Callback::new(move |_| store.delete_category_everywhere(&delete_name))
            />
        </div>
    }
}

/// One category inside the "Kategorien" group: click to filter the tasks,
/// drop a task onto it to file it there.
#[component]
fn CategoryLink(name: String) -> impl IntoView {
    let store = Store::get();
    let over = RwSignal::new(false);
    let n = name.clone();
    let count = Memo::new(move |_| store.tasks.with(|t| open_tasks(t, Some(&n)).len()));
    let href = format!(
        "{BASE}/aufgaben?kategorie={}",
        js_sys::encode_uri_component(&name)
    );
    let drop_name = name.clone();
    let drag_name = name.clone();
    let style = format!("--c:{}", area_color(&name));
    let icon = crate::ui::category_icon(&name);
    let title = name.clone();
    let menu_name = name.clone();
    view! {
        <li
            class="folder"
            class:drop-over=move || over.get()
            on:dragover=move |e| { e.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |e| {
                e.prevent_default();
                over.set(false);
                if let Some(cat) = dragged_category(&e) {
                    // dropped onto another category: join its Überkategorie (or none)
                    if cat != drop_name {
                        let parent = store.profile.with_untracked(|p| p.category_parent(&drop_name).map(str::to_string));
                        store.set_category_parent(&cat, parent.as_deref());
                    }
                } else if let Some(id) = dragged_task(&e) {
                    store.add_category(id, &drop_name);
                }
            }
        >
            <a href=href class="folder-link nav-item" title=title style=style
                draggable=crate::ui::fine_pointer().then_some("true")
                on:dragstart=move |e| {
                    if let Some(dt) = e.data_transfer() {
                        let _ = dt.set_data(CAT_DRAG, &drag_name);
                        dt.set_effect_allowed("move");
                    }
                }>
                <span class="cat-icon">{icon}</span>
                <span class="nav-label truncate">{name}</span>
                <Show when=move || count.get() != 0>
                    <span class="nav-count">{count}</span>
                </Show>
            </a>
            <CategoryMenu name=menu_name />
        </li>
    }
}
