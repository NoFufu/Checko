mod components;
mod ionicons;
mod notify;
mod pages;
mod shot;
mod store;
mod sync;
mod time;
mod ui;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use components::{
    celebrate::CelebrationHost,
    quick_add::QuickAddDialog,
    sidebar::Sidebar,
    task_detail::{EventDetail, TaskDetail},
    toast::ToastHost,
};
use pages::{
    calendar::CalendarPage, notes::NotesPage, settings::SettingsPage, shopping::ShoppingPage,
    tasks::TasksPage, tech::TechPage, today::TodayPage,
};

/// URL prefix when hosted in a sub-folder (e.g. GitHub Pages: "/Checko").
/// Set at build time with `CHECKO_BASE=/Checko`.
pub const BASE: &str = match option_env!("CHECKO_BASE") {
    Some(b) => b,
    None => "",
};

/// Absolute URL for a file in `assets/`.
pub fn asset(path: &str) -> String {
    format!("{BASE}/assets/{path}")
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let store = store::Store::provide();
    sync::Sync::provide(store);
    components::theme::provide_theme();
    notify::start(store);
    // only one detail panel at a time
    Effect::new(move |_| {
        if store.detail.get().is_some() {
            store.event_detail.set(None);
        }
    });
    Effect::new(move |_| {
        if store.event_detail.get().is_some() {
            store.detail.set(None);
        }
    });
    view! {
        <Router base=BASE>
            <div class="app-shell" class:focus-mode=move || store.focus() class:look-emoji=move || store.profile.with(|p| p.category_look == "emoji") class:look-dot=move || store.profile.with(|p| p.category_look == "punkt") class:detail-open=move || store.detail.get().is_some() || store.event_detail.get().is_some()>
                <Sidebar />
                <main class="app-main">
                    <components::topbar::MobileHeader />
                    <components::topbar::SyncBanner />
                    <components::status_banner::StatusBanner />
                    <Routes fallback=|| view! { <p class="p-8">"Seite nicht gefunden."</p> }>
                        <Route path=path!("/") view=TodayPage />
                        <Route path=path!("/aufgaben") view=TasksPage />
                        <Route path=path!("/kalender") view=CalendarPage />
                        <Route path=path!("/notizen") view=NotesPage />
                        <Route path=path!("/einkauf") view=ShoppingPage />
                        <Route path=path!("/technik") view=TechPage />
                        <Route path=path!("/einstellungen") view=SettingsPage />
                    </Routes>
                </main>
            </div>
            <ToastHost />
            <components::reminder_cards::ReminderCards />
            <QuickAddDialog />
            <TaskDetail />
            <EventDetail />
            <CelebrationHost />
        </Router>
    }
}
