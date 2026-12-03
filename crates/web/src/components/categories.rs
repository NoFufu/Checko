//! Settings: manage categories (rename, emoji, colour, delete) and focus mode.

use leptos::prelude::*;

use crate::store::Store;
use crate::ui::{area_color, category_icon, default_area_color, default_category_icon};

/// Hex value for the colour picker (CSS variables of the defaults resolved).
fn hex_for(color: &str) -> String {
    match color {
        "var(--lavender)" => "#a48cd9".into(),
        "var(--blue)" => "#D61F45".into(),
        "var(--green)" => "#FFB000".into(),
        "var(--peach)" => "#f4a587".into(),
        c => c.to_string(),
    }
}

#[component]
pub fn CategoryManager() -> impl IntoView {
    let store = Store::get();
    let new_cat = RwSignal::new(String::new());
    view! {
        <GroupManager />
        <form class="cat-add" on:submit=move |e| { e.prevent_default(); store.new_category(&new_cat.get_untracked()); new_cat.set(String::new()); }>
            <input class="cat-name-input cat-add-input" placeholder="Neue Kategorie, z. B. Garten" aria-label="Neue Kategorie" bind:value=new_cat
                on:blur=move |_| { let v = new_cat.get_untracked(); if !v.trim().is_empty() { store.new_category(&v); new_cat.set(String::new()); } } />
            <button type="submit" class="btn btn-outline btn-sm">"Hinzufügen"</button>
        </form>
        <ul class="cat-manage">
            <For
                each=move || store.areas()
                key=|n| n.clone()
                children=move |name| view! { <CategoryRow name=name /> }
            />
        </ul>
        <p class="text-sm text-muted">
            "Neue Kategorien legst du oben an – oder einfach mit „#Garten“ in einer Aufgabe. "
            "Löschen entfernt nur die Kategorie – die Aufgaben bleiben."
        </p>
    }
}

const COLORS: [&str; 10] = [
    "#65a982", "#a48cd9", "#f4a587", "#6fa8dc", "#e6a23c", "#d17fb0", "#5bb5a2", "#c9a227",
    "#e06c75", "#8e9aaf",
];

/// Icon and colour of a category or Überkategorie, picked like in Microsoft
/// To Do: a button with the current icon opens a grid of emojis and colours.
#[component]
pub fn StylePicker(name: String) -> impl IntoView {
    let open = RwSignal::new(false);
    let (n3, n4, n5) = (name.clone(), name.clone(), name.clone());
    view! {
        <div class="style-picker" on:keydown=move |e| if e.key() == "Escape" { open.set(false); }>
            <button type="button" class="style-btn" style=move || format!("--c:{}", area_color(&n3))
                aria-expanded=move || open.get().to_string()
                aria-label=format!("Symbol und Farbe für {name}")
                title="Symbol und Farbe"
                on:click=move |_| open.update(|o| *o = !*o)>
                {move || category_icon(&n4)}
            </button>
            <Show when=move || open.get()>
                <div class="style-pop" role="dialog" aria-label="Symbol und Farbe">
                    <StyleGrid name=n5.clone() on_done=Callback::new(move |_| open.set(false)) />
                </div>
            </Show>
        </div>
    }
}

/// Grid of Ionicons; `current` is the stored value (`i:<key>`, old emoji or text).
#[component]
pub fn IconGrid(#[prop(into)] current: Signal<String>, on_pick: Callback<String>) -> impl IntoView {
    view! {
        <div class="emoji-grid">
            {crate::ionicons::ICONS.iter().map(|&(key, _, _, legacy)| {
                let value = format!("i:{key}");
                let v2 = value.clone();
                view! {
                    <button type="button" class="emoji-pick" aria-label=format!("Symbol {key}")
                        aria-pressed=move || { let c = current.get(); (c == v2 || legacy.contains(&c.as_str())).to_string() }
                        on:click=move |_| on_pick.run(value.clone())>
                        {crate::ui::render_icon(&format!("i:{key}"))}
                    </button>
                }
            }).collect_view()}
        </div>
    }
}

/// Icon grid, colours and "Standard"/"Fertig" – used by the
/// picker in the settings and by the sidebar menu.
#[component]
pub fn StyleGrid(name: String, on_done: Callback<()>) -> impl IntoView {
    let store = Store::get();
    let n = name.clone();
    let style = move || {
        store
            .profile
            .with(|p| p.category_style(&n).cloned().unwrap_or_default())
    };
    let (n1, n2) = (name.clone(), name.clone());
    let style1 = style.clone();
    let set_emoji = move |e: Option<String>| {
        let e = e.filter(|e| *e != default_category_icon(&n1));
        store.set_category_style(&n1, e, style1().color);
    };
    let style2 = style.clone();
    let set_color = move |c: Option<String>| {
        let c = c.filter(|c| *c != hex_for(default_area_color(&n2)));
        store.set_category_style(&n2, style2().emoji, c);
    };
    view! {
        <p class="style-pop-head">"Symbol"</p>
        <IconGrid current=Signal::derive({
            let style = style.clone();
            let n = name.clone();
            move || style().emoji.unwrap_or_else(|| default_category_icon(&n))
        }) on_pick=Callback::new({ let se = set_emoji.clone(); move |v: String| se(Some(v)) }) />
        <p class="style-pop-head">"Farbe"</p>
        <div class="color-grid">
            {COLORS.iter().map(|&c| {
                let set = set_color.clone();
                view! { <button type="button" class="color-pick" style=format!("background:{c}") aria-label=format!("Farbe {c}") on:click=move |_| set(Some(c.to_string()))></button> }
            }).collect_view()}
            <label class="color-pick color-own" title="Eigene Farbe">
                <span class="sr-only">"Eigene Farbe"</span>
                <input type="color" on:change={let set = set_color.clone(); move |e| set(Some(event_target_value(&e)))} />
            </label>
        </div>
        <div class="style-pop-foot">
            <button type="button" class="btn btn-outline btn-sm" on:click={let set_e = set_emoji.clone(); let n = name.clone(); move |_| { set_e(None); store.set_category_style(&n, None, None); }}>"Standard"</button>
            <button type="button" class="btn btn-sm btn-primary" on:click=move |_| on_done.run(())>"Fertig"</button>
        </div>
    }
}

#[component]
fn CategoryRow(name: String) -> impl IntoView {
    let store = Store::get();
    let n = name.clone();
    let new_name = RwSignal::new(name.clone());
    let color = Signal::derive({
        let n = n.clone();
        move || hex_for(&area_color(&n))
    });
    let custom = {
        let n = n.clone();
        move || {
            store.profile.with(|p| {
                p.category_style(&n)
                    .is_some_and(|s| s.emoji.is_some() || s.color.is_some())
            })
        }
    };
    let reset = {
        let n = n.clone();
        move |_| store.set_category_style(&n, None, None)
    };
    let rename = {
        let n = n.clone();
        move || {
            let v = new_name.get_untracked();
            if v.trim().is_empty() {
                new_name.set(n.clone());
            } else if v.trim() != n {
                store.rename_category_everywhere(&n, &v);
            }
        }
    };
    let delete = {
        let n = n.clone();
        move |_| {
            let ok = web_sys::window()
                .and_then(|w| {
                    w.confirm_with_message(&format!(
                        "Kategorie „{n}“ löschen? Die Aufgaben und Termine bleiben erhalten."
                    ))
                    .ok()
                })
                .unwrap_or(false);
            if ok {
                store.delete_category_everywhere(&n);
            }
        }
    };
    view! {
        <li class="cat-manage-row" style=move || format!("--c:{}", color.get())>
            <StylePicker name=name.clone() />
            <form class="cat-name-form" on:submit=move |e| { e.prevent_default(); rename(); }>
                <label class="sr-only" for=format!("cat-{name}")>{format!("Name von {name}")}</label>
                <input
                    id=format!("cat-{name}")
                    class="cat-name-input"
                    bind:value=new_name
                    on:blur={
                        let rename = rename.clone();
                        move |_| rename()
                    }
                />
            </form>
            <ParentSelect name=name.clone() />
            <Show when=custom.clone()>
                <button type="button" class="btn btn-outline btn-sm" on:click=reset.clone()>"Standard"</button>
            </Show>
            <button type="button" class="btn btn-outline btn-sm cat-delete" aria-label=format!("{name} löschen") on:click=delete>
                "Löschen"
            </button>
        </li>
    }
}

/// Bereiche (columns of the task page) and which Überkategorie goes where.
#[component]
pub fn SpaceManager() -> impl IntoView {
    let store = Store::get();
    let spaces = move || store.profile.with(|p| p.space_names());
    let text = RwSignal::new(spaces().join(", "));
    view! {
        <form class="cat-add" on:submit=move |e| { e.prevent_default(); store.set_spaces(&text.get_untracked()); text.set(spaces().join(", ")); }>
            <label class="sr-only" for="spaces-input">"Bereiche, mit Komma getrennt"</label>
            <input id="spaces-input" class="cat-name-input cat-add-input" bind:value=text placeholder="Privat, Arbeit"
                on:blur=move |_| { store.set_spaces(&text.get_untracked()); text.set(spaces().join(", ")); } />
            <button type="submit" class="btn btn-outline btn-sm">"Speichern"</button>
        </form>
        <ul class="space-assign">
            {move || store.tops().into_iter().map(|top| {
                let current = store.profile.with(|p| p.space_for_top(&top));
                let t = top.clone();
                view! {
                    <li class="space-row">
                        <span class="area-icon" aria-hidden="true" style=format!("--c:{}", area_color(&top))>{category_icon(&top)}</span>
                        <span class="space-name">{top.clone()}</span>
                        <select class="cat-parent" aria-label=format!("Bereich für {top}") prop:value=current.clone()
                            on:change=move |e| store.set_space_for_top(&t, &event_target_value(&e))>
                            {spaces().into_iter().map(|sp| { let sel = sp == current; view! { <option value=sp.clone() selected=sel>{sp.clone()}</option> } }).collect_view()}
                        </select>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

/// Look of the category icons: tile, plain emoji or dot.
#[component]
pub fn LookSwitch() -> impl IntoView {
    let store = Store::get();
    let opts = [
        ("", "Kachel"),
        ("emoji", "Nur Emoji"),
        ("punkt", "Farbpunkt"),
    ];
    view! {
        <div class="segmented" role="radiogroup" aria-label="Darstellung der Kategorien">
            {opts.into_iter().map(|(v, l)| {
                let on = move || store.profile.with(|p| p.category_look == v);
                view! {
                    <button type="button" role="radio" class="segment" class:active=on aria-checked=move || on().to_string()
                        on:click=move |_| store.profile.update(|p| { p.category_look = v.to_string(); p.updated_at = Some(crate::time::now()); })>
                        <span class=format!("look-demo look-demo-{}", if v.is_empty() { "kachel" } else { v }) aria-hidden="true">"🛁"</span>
                        {l}
                    </button>
                }
            }).collect_view()}
        </div>
    }
}

/// Which links the sidebar shows.
#[component]
pub fn NavManager() -> impl IntoView {
    let store = Store::get();
    view! {
        <div class="nav-manage">
            {move || {
                let main = crate::components::sidebar::main_labels();
                let order = store.profile.with(|p| p.sorted_nav(&main));
                let n = order.len();
                // main links in own order, then the sub links
                let subs: Vec<&'static str> = crate::components::sidebar::optional_links()
                    .into_iter()
                    .filter(|l| !main.contains(l))
                    .collect();
                let rows = order.into_iter().enumerate().map(|(i, l)| {
                    let label = main.iter().find(|m| **m == l).copied().unwrap_or("");
                    view! {
                        <div class="nav-check nav-row">
                            <label>
                                <input type="checkbox" prop:checked=move || label == "Aufgaben" || store.nav_shown(label)
                                    disabled=label == "Aufgaben"
                                    on:change=move |_| store.toggle_nav(label) />
                                {label}
                            </label>
                            <button type="button" class="btn-icon" disabled=i == 0
                                aria-label=format!("{label} nach oben") title="Nach oben"
                                on:click=move |_| store.move_nav(label, -1)>"↑"</button>
                            <button type="button" class="btn-icon" disabled=i + 1 == n
                                aria-label=format!("{label} nach unten") title="Nach unten"
                                on:click=move |_| store.move_nav(label, 1)>"↓"</button>
                        </div>
                    }
                }).collect_view();
                let sub_rows = subs.into_iter().map(|l| view! {
                    <label class="nav-check">
                        <input type="checkbox" prop:checked=move || store.nav_shown(l) on:change=move |_| store.toggle_nav(l) />
                        {l}
                    </label>
                }).collect_view();
                view! { {rows} {sub_rows} }
            }}
        </div>
    }
}

/// Drop-down: which Überkategorie a category belongs to.
#[component]
fn ParentSelect(name: String) -> impl IntoView {
    let store = Store::get();
    let groups = move || store.profile.with(|p| p.category_groups.clone());
    let n = name.clone();
    let current = move || {
        store
            .profile
            .with(|p| p.category_parent(&n).unwrap_or_default().to_string())
    };
    let n2 = name.clone();
    view! {
        <Show when=move || !groups().is_empty()>
            <select class="cat-parent" aria-label=format!("Überkategorie für {name}") prop:value=current.clone()
                on:change={
                    let n2 = n2.clone();
                    move |e| { let v = event_target_value(&e); store.set_category_parent(&n2, Some(v.as_str()).filter(|v| !v.is_empty())); }
                }>
                <option value="">"Keine Überkategorie"</option>
                {move || groups().into_iter().map(|g| view! { <option value=g.clone()>{g.clone()}</option> }).collect_view()}
            </select>
        </Show>
    }
}

/// Überkategorien: create, rename, delete.
#[component]
fn GroupManager() -> impl IntoView {
    let store = Store::get();
    let new_group = RwSignal::new(String::new());
    let groups = move || store.profile.with(|p| p.category_groups.clone());
    view! {
        <div class="group-manage">
            <p class="text-sm font-semibold">"Überkategorien"</p>
            <ul class="group-manage-list">
                <For each=groups key=|g| g.clone() children=move |g| {
                    let name = RwSignal::new(g.clone());
                    let (old, old2) = (g.clone(), g.clone());
                    view! {
                        <li class="group-chip">
                            <StylePicker name=g.clone() />
                            <input class="cat-name-input" aria-label=format!("Name der Überkategorie {g}") bind:value=name
                                on:change=move |_| store.rename_group(&old, &name.get_untracked()) />
                            <button type="button" class="btn btn-outline btn-sm" aria-label=format!("Überkategorie {g} löschen")
                                on:click=move |_| {
                                    let ok = web_sys::window().and_then(|w| w.confirm_with_message(&format!("Überkategorie „{old2}“ löschen? Die Kategorien darin bleiben.")).ok()).unwrap_or(false);
                                    if ok { store.delete_group(&old2); }
                                }>"Löschen"</button>
                        </li>
                    }
                } />
            </ul>
            <form class="cat-add" on:submit=move |e| { e.prevent_default(); store.add_group(&new_group.get_untracked()); new_group.set(String::new()); }>
                <input class="cat-name-input cat-add-input" placeholder="Neue Überkategorie, z. B. Zuhause" aria-label="Neue Überkategorie" bind:value=new_group
                    on:blur=move |_| { let v = new_group.get_untracked(); if !v.trim().is_empty() { store.add_group(&v); new_group.set(String::new()); } } />
                <button type="submit" class="btn btn-outline btn-sm">"Anlegen"</button>
            </form>
            <p class="text-sm text-muted">"Danach bei jeder Kategorie unten die Überkategorie wählen."</p>
        </div>
    }
}

/// Switch for focus mode (hides XP, level, streak, achievements, confetti).
#[component]
pub fn FocusSwitch() -> impl IntoView {
    let store = Store::get();
    view! {
        <label class="switch">
            <input
                type="checkbox"
                role="switch"
                prop:checked=move || store.focus()
                on:change=move |e| store.set_focus(event_target_checked(&e))
            />
            <span class="switch-track" aria-hidden="true"><span class="switch-thumb"></span></span>
            <span class="sr-only">"Fokus-Modus"</span>
        </label>
    }
}
