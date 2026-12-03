use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::components::ui::alert_dialog::AlertDialog;
use crate::components::{
    icon::{Glyph, Icon},
    topbar::Topbar,
};
use crate::store::Store;
use crate::sync::{ServerBackup, Sync, SyncStatus};

#[component]
pub fn SettingsPage() -> impl IntoView {
    let store = Store::get();
    let sync = Sync::get();
    let server = RwSignal::new(sync.config.get_untracked().server);
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let signed_in = move || sync.signed_in();

    let submit = move |create: bool| {
        sync.sign_in(
            store,
            server.get_untracked(),
            username.get_untracked(),
            password.get_untracked(),
            create,
        );
        password.set(String::new());
    };

    let status_text = move || match sync.status.get() {
        SyncStatus::Off => "Nicht verbunden – alles bleibt nur in diesem Browser.".to_string(),
        SyncStatus::Syncing => "Synchronisiere …".to_string(),
        SyncStatus::Idle => match sync.config.with(|c| c.last_sync) {
            Some(t) => format!("Synchronisiert · zuletzt {}", crate::time::local_label(t)),
            None => "Verbunden".to_string(),
        },
        SyncStatus::Error(e) => format!("Fehler: {e}"),
    };
    let is_error = move || matches!(sync.status.get(), SyncStatus::Error(_));

    // Four entries; ?tab=darstellung|bereiche|erinnerungen|konto picks one directly.
    let query = leptos_router::hooks::use_query_map();
    let tab = RwSignal::new(
        match query
            .get_untracked()
            .get("tab")
            .unwrap_or_default()
            .as_str()
        {
            "bereiche" => Tab::Bereiche,
            "erinnerungen" => Tab::Erinnerungen,
            "konto" => Tab::Konto,
            _ => Tab::Darstellung,
        },
    );

    view! {
        <Topbar />
        <div class="page settings">
            <div class="page-head">
                <h1 class="page-h1">"Einstellungen"</h1>
            </div>

            <div class="segmented settings-tabs" role="tablist" aria-label="Einstellungen">
                {Tab::ALL
                    .into_iter()
                    .map(|t| view! {
                        <button type="button" role="tab" class="segment" class:active=move || tab.get() == t
                            aria-selected=move || (tab.get() == t).to_string()
                            on:click=move |_| tab.set(t)>
                            {t.label()}
                        </button>
                    })
                    .collect_view()}
            </div>

            <Show when=move || tab.get() == Tab::Darstellung>
                <section class="panel settings-section settings-row">
                    <span class="block font-semibold">"Hell oder dunkel"</span>
                    <crate::components::theme::ThemeSwitch />
                </section>
                <crate::components::font_size::FontSizeSetting />
                <section class="panel settings-section settings-row">
                    <span>
                        <span class="block font-semibold">"Fokus-Modus"</span>
                        <span class="block text-sm text-muted">"Blendet XP, Level, Streak, Erfolge und Konfetti aus."</span>
                    </span>
                    <crate::components::categories::FocusSwitch />
                </section>
                <section class="panel settings-section settings-row">
                    <span>
                        <label class="block font-semibold" for="daily-goal">"Tagesziel"</label>
                        <span class="block text-sm text-muted">"So viele Aufgaben pro Tag füllen den Ring auf der Heute-Seite."</span>
                    </span>
                    <input id="daily-goal" class="cat-name-input goal-input" type="number" min="1" max="50"
                        prop:value=move || store.profile.with(|p| p.goal()).to_string()
                        on:change=move |e| {
                            let v = event_target_value(&e).parse::<u32>().unwrap_or(5).clamp(1, 50);
                            store.profile.update(|p| { p.daily_goal = v; p.updated_at = Some(crate::time::now()); });
                        } />
                </section>
            </Show>

            <Show when=move || tab.get() == Tab::Bereiche>
                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::Tasks size=18 />"Bereiche"</h2>
                    <p class="text-sm text-muted">"Welche Kategorie in welchen Bereich gehört."</p>
                    <crate::components::categories::SpaceManager />
                </section>
                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::Pin size=18 />"Kategorien"</h2>
                    <p class="text-sm text-muted">"Umbenennen, Emoji und Farbe wählen oder löschen. Gilt für alle Aufgaben und Termine."</p>
                    <div class="look-row"><span class="text-sm font-semibold">"Darstellung"</span><crate::components::categories::LookSwitch /></div>
                    <crate::components::categories::CategoryManager />
                </section>
                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::All size=18 />"Seitenleiste"</h2>
                    <crate::components::categories::NavManager />
                </section>
            </Show>

            <Show when=move || tab.get() == Tab::Erinnerungen>
                <NotifySetup />
                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::Calendar size=18 />"Kalender importieren"</h2>
                    <p class="text-sm text-muted">"Outlook-Kalender als .ics-Datei oder Outlook-Datendatei (.pst). Die Datei bleibt auf deinem Gerät. Auch direkt im Kalender möglich."</p>
                    <crate::components::data_tools::IcsImport />
                    <crate::components::data_tools::ImportList />
                </section>
                <Show when=signed_in>
                    <OutlookFeed />
                </Show>
            </Show>

            <Show when=move || tab.get() == Tab::Konto>
                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::Repeat size=18 />"Konto & Sync"</h2>
                    <p class="sync-status" class:error=is_error role="status">{status_text}</p>

                    <Show
                        when=signed_in
                        fallback=move || view! {
                            <form class="settings-form" on:submit=move |e| { e.prevent_default(); submit(false); }>
                                <label class="settings-field">
                                    <span>"Benutzername"</span>
                                    <input type="text" autocomplete="username" bind:value=username required=true />
                                </label>
                                <label class="settings-field">
                                    <span>"Passwort"</span>
                                    <input type="password" autocomplete="current-password" bind:value=password required=true minlength="8" />
                                </label>
                                <div class="flex flex-wrap gap-2">
                                    <button type="submit" class="btn btn-primary">"Anmelden"</button>
                                    <button type="button" class="btn btn-outline" on:click=move |_| submit(true)>"Konto erstellen"</button>
                                </div>
                                <p class="text-sm text-muted">
                                    "Auf dem ersten Gerät „Konto erstellen“, auf allen weiteren „Anmelden“. "
                                    "Was schon in diesem Browser gespeichert ist, wird dabei hochgeladen."
                                </p>
                            </form>
                        }
                    >
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="chip">{move || format!("Angemeldet als {}", sync.config.with(|c| c.username.clone().unwrap_or_default()))}</span>
                            <button type="button" class="btn btn-primary" on:click=move |_| sync.run(store)>"Jetzt synchronisieren"</button>
                            <button type="button" class="btn btn-outline" on:click=move |_| sync.sign_out()>"Abmelden"</button>
                        </div>
                    </Show>
                </section>

                <section class="panel settings-section">
                    <h2 class="section-head"><Icon glyph=Glyph::Notes size=18 />"Datensicherung"</h2>
                    <p class="text-sm text-muted">"Alles als Datei sichern und bei Bedarf wieder einspielen."</p>
                    <crate::components::data_tools::BackupTools />
                </section>

                <InstallApp />

                <Show when=signed_in>
                    <WidgetSetup />
                    <ExtensionSetup />
                </Show>

                <details class="settings-advanced" open=move || server.with(|s| s.trim().is_empty())>
                    <summary>"Erweitert"</summary>
                    <section class="panel settings-section">
                        <h2 class="section-head"><Icon glyph=Glyph::Settings size=18 />"Server"</h2>
                        <Show
                            when=signed_in
                            fallback=move || view! {
                                <label class="settings-field">
                                    <span>"Server-Adresse"</span>
                                    <input type="url" placeholder="https://checko-server.onrender.com" bind:value=server />
                                </label>
                            }
                        >
                            <p class="text-sm text-muted">{move || format!("Server: {}", sync.config.with(|c| c.server.clone()))}</p>
                        </Show>
                    </section>
                    <Show when=signed_in>
                        <ServerBackups />
                    </Show>
                </details>
            </Show>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Darstellung,
    Bereiche,
    Erinnerungen,
    Konto,
}

impl Tab {
    const ALL: [Tab; 4] = [
        Tab::Darstellung,
        Tab::Bereiche,
        Tab::Erinnerungen,
        Tab::Konto,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::Darstellung => "Darstellung",
            Tab::Bereiche => "Bereiche & Kategorien",
            Tab::Erinnerungen => "Erinnerungen & Kalender",
            Tab::Konto => "Konto & Daten",
        }
    }
}

/// Browser extension "In TuuDoo merken": one code (server + login) to paste into it.
#[component]
fn ExtensionSetup() -> impl IntoView {
    let sync = Sync::get();
    let msg = RwSignal::new(None::<String>);
    let copy = move |_| {
        let c = sync.config.get_untracked();
        let json = serde_json::json!({ "server": c.server, "token": c.token }).to_string();
        let code = web_sys::window().and_then(|w| w.btoa(&json).ok());
        if let (Some(w), Some(code)) = (web_sys::window(), code) {
            let _ = w.navigator().clipboard().write_text(&code);
            msg.set(Some(
                "Verbindungscode kopiert ✓ – jetzt in der Erweiterung einfügen.".into(),
            ));
        }
    };
    let zip = format!("{}/tuudoo-erweiterung.zip", crate::BASE);
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Add size=18 />"Erweiterung „In TuuDoo merken“"</h2>
            <p class="text-sm text-muted">
                "Für Chrome und Edge am PC: In Gmail erscheint neben dem Betreff ein Knopf, der aus der Mail eine Aufgabe mit Link macht. "
                "Auf jeder anderen Seite (auch Outlook im Web) geht es über das TuuDoo-Symbol oder die rechte Maustaste."
            </p>
            <ol class="widget-steps">
                <li><a href=zip download>"Erweiterung herunterladen (ZIP)"</a>" und entpacken."</li>
                <li>"Im Browser "<b>"chrome://extensions"</b>" öffnen, oben rechts „Entwicklermodus“ einschalten, dann "<b>"Entpackte Erweiterung laden"</b>" und den Ordner wählen."</li>
                <li>"Hier „Verbindungscode kopieren“ und in den Einstellungen der Erweiterung einfügen (öffnen sich beim ersten Klick von selbst)."</li>
            </ol>
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class="btn btn-primary" on:click=copy>"Verbindungscode kopieren"</button>
            </div>
            <p class="text-sm text-muted">"Der Code enthält deinen Zugang – nicht weitergeben. Sperrt die Firma Erweiterungen, geht das nur am privaten Gerät."</p>
            {move || msg.get().map(|m| view! { <p class="text-sm mt-2" role="status">{m}</p> })}
        </section>
    }
}

/// "Install as a program": button where the browser offers it, steps otherwise.
#[component]
fn InstallApp() -> impl IntoView {
    let win = web_sys::window();
    let standalone = win
        .as_ref()
        .and_then(|w| w.match_media("(display-mode: standalone)").ok().flatten())
        .is_some_and(|m| m.matches());
    let ua = win
        .as_ref()
        .and_then(|w| w.navigator().user_agent().ok())
        .unwrap_or_default();
    let ios = ua.contains("iPhone") || ua.contains("iPad");
    // Chrome / Edge keep the install offer in `window.checkoInstall` (see index.html)
    let offer = move || {
        web_sys::window()
            .and_then(|w| js_sys::Reflect::get(&w, &"checkoInstall".into()).ok())
            .filter(|v| !v.is_undefined() && !v.is_null())
    };
    let installed = RwSignal::new(false);
    let install = move |_| {
        if let Some(e) = offer() {
            if let Ok(f) = js_sys::Reflect::get(&e, &"prompt".into()) {
                if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                    let _ = f.call0(&e);
                    installed.set(true);
                }
            }
        }
    };
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Pin size=18 />"Als Programm installieren"</h2>
            {if standalone {
                view! { <p class="text-sm">"TuuDoo läuft schon als eigenes Programm ✓"</p> }.into_any()
            } else if ios {
                view! {
                    <p class="text-sm text-muted">
                        "iPhone: in Safari unten auf "<b>"Teilen"</b>" tippen, dann "<b>"Zum Home-Bildschirm"</b>". "
                        "TuuDoo öffnet sich danach wie eine App, ohne Adressleiste."
                    </p>
                }.into_any()
            } else {
                view! {
                    <p class="text-sm text-muted">
                        "Am PC (Edge oder Chrome) bekommt TuuDoo ein eigenes Fenster, ein Symbol in der Taskleiste und startet auf Wunsch mit Windows. "
                        "Es braucht keine Installation von Dateien und aktualisiert sich selbst."
                    </p>
                    <Show
                        when=move || offer().is_some()
                        fallback=|| view! {
                            <p class="text-sm text-muted">
                                "Kein Knopf hier? Dann in der Adressleiste rechts auf das Installieren-Symbol klicken oder im Browser-Menü "<b>"TuuDoo installieren"</b>" wählen. "
                                "Ist TuuDoo schon installiert, öffnest du es über das Startmenü."
                            </p>
                        }
                    >
                        <div>
                            <button type="button" class="btn btn-primary" on:click=install disabled=move || installed.get()>
                                {move || if installed.get() { "Fenster bestätigen …" } else { "TuuDoo installieren" }}
                            </button>
                        </div>
                    </Show>
                }.into_any()
            }}
        </section>
    }
}

/// Backups kept on the server: one per day (14 days) plus manual ones.
#[component]
fn ServerBackups() -> impl IntoView {
    let store = Store::get();
    let sync = Sync::get();
    let list = RwSignal::new(Vec::<ServerBackup>::new());
    let msg = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let pending = RwSignal::new(None::<ServerBackup>);
    let confirm_open = RwSignal::new(false);
    let load = move || {
        leptos::task::spawn_local(async move {
            match sync.backups().await {
                Ok(l) => list.set(l),
                Err(e) => msg.set(Some(e)),
            }
        });
    };
    load();
    let now_backup = move |_| {
        busy.set(true);
        leptos::task::spawn_local(async move {
            msg.set(Some(match sync.backup_now().await {
                Ok(()) => "Sicherung erstellt ✓".to_string(),
                Err(e) => e,
            }));
            busy.set(false);
            load();
        });
    };
    let restore = Callback::new(move |_: ()| {
        confirm_open.set(false);
        let Some(b) = pending.get_untracked() else {
            return;
        };
        busy.set(true);
        leptos::task::spawn_local(async move {
            match sync.restore_backup(b.id).await {
                Ok(()) => {
                    msg.set(Some(
                        "Wiederhergestellt ✓ – TuuDoo holt die Daten jetzt.".into(),
                    ));
                    sync.run(store);
                }
                Err(e) => msg.set(Some(e)),
            }
            busy.set(false);
            load();
        });
    });
    let label = |b: &ServerBackup| {
        let kind = match b.kind.as_str() {
            "auto" => "Automatisch",
            "manual" => "Von Hand",
            _ => "Vor Wiederherstellung",
        };
        let when = crate::time::local_label(b.created_at);
        format!("{kind} · {when} · {} Einträge", b.count)
    };
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Undo size=18 />"Sicherungen auf dem Server"</h2>
            <p class="text-sm text-muted">
                "Der Server speichert täglich automatisch eine Kopie aller Daten und hebt sie 14 Tage auf. "
                "So kommst du zurück, falls etwas versehentlich gelöscht wurde."
            </p>
            <div>
                <button type="button" class="btn btn-outline" disabled=move || busy.get() on:click=now_backup>"Jetzt sichern"</button>
            </div>
            <ul class="backup-list">
                <For each=move || list.get() key=|b| b.id let:b>
                    {
                        let text = label(&b);
                        let item = b.clone();
                        view! {
                            <li class="backup-row">
                                <span>{text}</span>
                                <button type="button" class="btn btn-outline btn-sm" disabled=move || busy.get()
                                    on:click=move |_| { pending.set(Some(item.clone())); confirm_open.set(true); }>
                                    "Wiederherstellen"
                                </button>
                            </li>
                        }
                    }
                </For>
            </ul>
            <Show when=move || list.with(|l| l.is_empty())>
                <p class="text-sm text-muted">"Noch keine Sicherung – die erste entsteht automatisch innerhalb einer Stunde."</p>
            </Show>
            {move || msg.get().map(|m| view! { <p class="text-sm mt-2" role="status">{m}</p> })}
            <AlertDialog
                open=confirm_open
                title="Sicherung wiederherstellen?"
                description="Alles aus dieser Sicherung kommt zurück, auch bereits Gelöschtes. Neuere Einträge bleiben erhalten. Vorher legt der Server noch eine Sicherung vom jetzigen Stand an."
                confirm_label="Wiederherstellen"
                on_confirm=restore
            />
        </section>
    }
}

/// Calendar feed: show TuuDoo's appointments in Outlook (subscription link).
#[component]
fn OutlookFeed() -> impl IntoView {
    let sync = Sync::get();
    let url = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let msg = RwSignal::new(None::<String>);
    let fetch = move |reset: bool| {
        busy.set(true);
        msg.set(None);
        leptos::task::spawn_local(async move {
            match sync.feed_url(reset).await {
                Ok(u) => {
                    url.set(Some(u));
                    if reset {
                        msg.set(Some(
                            "Neuer Link erstellt – der alte funktioniert nicht mehr.".into(),
                        ));
                    }
                }
                Err(e) => msg.set(Some(e)),
            }
            busy.set(false);
        });
    };
    let copy = move |_| {
        if let (Some(w), Some(u)) = (web_sys::window(), url.get_untracked()) {
            let _ = w.navigator().clipboard().write_text(&u);
            msg.set(Some("Link kopiert ✓".into()));
        }
    };
    let reset = move |_| {
        let ok = web_sys::window()
            .and_then(|w| {
                w.confirm_with_message("Neuen Link erstellen? Outlook muss dann neu abonnieren.")
                    .ok()
            })
            .unwrap_or(false);
        if ok {
            fetch(true);
        }
    };
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Calendar size=18 />"In Outlook anzeigen"</h2>
            <p class="text-sm text-muted">
                "Deine TuuDoo-Termine als Kalender-Abo – Outlook holt Änderungen von selbst (je nach Outlook alle paar Stunden). "
                "Aus Outlook importierte Termine sind nicht dabei, damit nichts doppelt erscheint."
            </p>
            <Show
                when=move || url.get().is_some()
                fallback=move || view! {
                    <div>
                        <button type="button" class="btn btn-primary" disabled=move || busy.get() on:click=move |_| fetch(false)>
                            {move || if busy.get() { "Einen Moment …" } else { "Abo-Link anzeigen" }}
                        </button>
                    </div>
                }
            >
                <input class="feed-url" readonly=true aria-label="Abo-Link" prop:value=move || url.get().unwrap_or_default()
                    on:focus=move |e| { event_target::<web_sys::HtmlInputElement>(&e).select(); } />
                <div class="flex flex-wrap items-center gap-2">
                    <button type="button" class="btn btn-primary" on:click=copy>"Link kopieren"</button>
                    <button type="button" class="btn btn-outline" disabled=move || busy.get() on:click=reset>"Neuen Link erstellen"</button>
                </div>
                <ol class="widget-steps">
                    <li><b>"Outlook im Web / neues Outlook:"</b>" Kalender → "<b>"Kalender hinzufügen"</b>" → "<b>"Aus dem Internet abonnieren"</b>" → Link einfügen, Name „TuuDoo“ → Importieren."</li>
                    <li><b>"Klassisches Outlook:"</b>" Kalender → "<b>"Kalender hinzufügen"</b>" → "<b>"Aus dem Internet …"</b>" → Link einfügen → Ja."</li>
                    <li>"Geht das in der Firma nicht, blockiert die IT externe Kalender – dann bleibt nur TuuDoo im Browser."</li>
                </ol>
                <p class="text-sm text-muted">"Wer den Link hat, sieht deine Termine – nicht weitergeben."</p>
            </Show>
            {move || msg.get().map(|m| view! { <p class="text-sm mt-2" role="status">{m}</p> })}
        </section>
    }
}

const WIDGET_TEMPLATE: &str = include_str!("../../../../docs/widget/checko-widget.js");

/// Copy-ready Scriptable script with server address and token filled in.
#[component]
fn WidgetSetup() -> impl IntoView {
    let sync = Sync::get();
    let copied = RwSignal::new(false);
    let script = move || {
        let c = sync.config.get();
        let app = web_sys::window()
            .and_then(|w| w.location().origin().ok())
            .map(|o| format!("{o}{}/", crate::BASE))
            .unwrap_or_default();
        WIDGET_TEMPLATE
            .replace("__SERVER__", &c.server)
            .replace("__TOKEN__", c.token.as_deref().unwrap_or_default())
            .replace("__APP__", &app)
    };
    let copy = move |_| {
        if let Some(w) = web_sys::window() {
            let _ = w.navigator().clipboard().write_text(&script());
            copied.set(true);
        }
    };
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Today size=18 />"iPhone-Widget"</h2>
            <p class="text-sm text-muted">
                "Zeigt heute fällige Aufgaben, den nächsten Termin und deinen Streak – auf dem Start- und auf dem Sperrbildschirm. "
                "Aktualisiert sich etwa alle 15 Minuten. Das Skript holt sich neue Designs automatisch, du richtest es nur einmal ein."
            </p>
            <ol class="widget-steps">
                <li>"Die kostenlose App "<b>"Scriptable"</b>" aus dem App Store laden."</li>
                <li>"Hier auf "<b>"„Widget-Skript kopieren“"</b>" tippen."</li>
                <li>"In Scriptable oben rechts "<b>"+"</b>" → Text einfügen → oben den Namen "<b>"TuuDoo"</b>" geben → Fertig. Hast du schon ein TuuDoo-Skript: dessen Text komplett ersetzen (einmalig)."</li>
                <li><b>"Startbildschirm:"</b>" lange drücken → "<b>"+"</b>" → "<b>"Scriptable"</b>" → Größe wählen → Widget antippen → bei "<b>"Script"</b>" „TuuDoo“ wählen."</li>
                <li><b>"Sperrbildschirm:"</b>" Sperrbildschirm lange drücken → "<b>"Anpassen"</b>" → Sperrbildschirm → Widget-Feld antippen → "<b>"Scriptable"</b>" → das breite Feld wählen → antippen → „TuuDoo“ wählen."</li>
            </ol>
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class="btn btn-primary" on:click=copy>
                    {move || if copied.get() { "Kopiert ✓" } else { "Widget-Skript kopieren" }}
                </button>
                <span class="text-sm text-muted">"Das Skript enthält deinen Zugangsschlüssel – nicht weitergeben."</span>
            </div>
        </section>
    }
}

/// Turn on reminders: permission, push subscription (with sync account), test.
#[component]
fn NotifySetup() -> impl IntoView {
    use web_sys::NotificationPermission as P;
    let perm = RwSignal::new(crate::notify::permission());
    let push = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let step = RwSignal::new(None::<&'static str>);
    let msg = RwSignal::new(None::<String>);
    let sync = Sync::get();
    let signed_in = move || sync.config.with(|c| c.token.is_some());
    leptos::task::spawn_local(async move { push.set(crate::notify::push_active().await) });
    let enable = move |_| {
        busy.set(true);
        msg.set(None);
        // the prompt must start right here, inside the tap
        let pending = crate::notify::ask_permission_now();
        leptos::task::spawn_local(async move {
            match crate::notify::enable_push(pending, move |t| step.set(Some(t))).await {
                Ok(()) => {
                    push.set(crate::notify::push_active().await);
                    msg.set(Some("Fertig! Erinnerungen sind an.".into()));
                }
                Err(e) => msg.set(Some(e)),
            }
            perm.set(crate::notify::permission());
            step.set(None);
            busy.set(false);
        });
    };
    let test = move |_| {
        leptos::task::spawn_local(async move {
            let r = crate::notify::try_show(
                "TuuDoo",
                "So sehen deine Erinnerungen aus. 🦎",
                "checko-test",
            )
            .await;
            msg.set(Some(match r {
                Ok(how) => format!(
                    "Gesendet ({how}). Nichts gesehen? Dann blockiert Windows/der Browser die Anzeige: \
                     „Nicht stören“ bzw. Fokus aus, und im Browser beim Schloss-Symbol links neben der Adresse \
                     „Benachrichtigungen: Zulassen“ prüfen."
                ),
                Err(e) => e,
            }));
        })
    };
    let ios_tab = crate::notify::ios_tab();
    let delayed = move |secs: u32| {
        msg.set(Some(format!(
            "✓ TuuDoo erinnert in {} Min., solange es geöffnet ist.\nServer wird gefragt …",
            secs / 60
        )));
        leptos::task::spawn_local(async move {
            msg.set(Some(crate::notify::delayed_test(secs).await));
        });
    };
    let server_test = move |_| {
        busy.set(true);
        msg.set(Some(
            "Server schickt einen Test … (schläft er, dauert es bis zu einer Minute)".into(),
        ));
        leptos::task::spawn_local(async move {
            msg.set(Some(match crate::notify::server_test().await {
                Ok(r) => format!("{r}\nKommt nichts an, obwohl „gesendet“ dasteht: Windows-„Nicht stören“/Fokus prüfen."),
                Err(e) => e,
            }));
            busy.set(false);
        });
    };
    let status = move || {
        if ios_tab {
            return "Im Safari-Tab erlaubt das iPhone keine Benachrichtigungen. So geht's: unten auf Teilen (□↑) → „Zum Home-Bildschirm“ → TuuDoo über das neue Symbol öffnen und hier auf „Erinnerungen aktivieren“ tippen.";
        }
        match (perm.get(), push.get(), signed_in()) {
        (P::Granted, true, _) => "An – auch wenn TuuDoo geschlossen ist.",
        (P::Granted, false, true) => "An, solange TuuDoo geöffnet ist. Tippe auf „Aktivieren“ für Erinnerungen bei geschlossener App.",
        (P::Granted, false, false) => "An, solange TuuDoo geöffnet ist. Mit Sync-Konto kommen sie auch bei geschlossener App.",
        (P::Denied, _, _) => "Blockiert – in den Browser- bzw. iPhone-Einstellungen für TuuDoo erlauben.",
        _ => "Noch aus.",
    }
    };
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Bell size=18 />"Erinnerungen"</h2>
            <p class="text-sm text-muted">
                "Bei Terminen und Aufgaben unter „Erinnerung“ einstellen, wann TuuDoo Bescheid gibt (z. B. 15 Min. vorher). "
                "Auf dem iPhone funktioniert das nur mit TuuDoo auf dem Home-Bildschirm (Teilen → Zum Home-Bildschirm)."
            </p>
            <p class="notify-status" class:on=move || perm.get() == P::Granted>{status}</p>
            <div class="flex flex-wrap items-center gap-2">
                <Show when=move || !ios_tab && !(perm.get() == P::Granted && (push.get() || !signed_in()))>
                    <button type="button" class="btn btn-primary" disabled=move || busy.get() on:click=enable>
                        {move || if busy.get() { step.get().unwrap_or("Einen Moment …") } else { "Erinnerungen aktivieren" }}
                    </button>
                </Show>
                <Show when=move || perm.get() == P::Granted>
                    <button type="button" class="btn btn-outline" on:click=test>"Test-Benachrichtigung"</button>
                </Show>
                <Show when=move || perm.get() == P::Granted>
                    <button type="button" class="btn btn-outline" on:click=move |_| delayed(60)>"Test in 1 Min."</button>
                    <button type="button" class="btn btn-outline" on:click=move |_| delayed(120)>"Test in 2 Min."</button>
                </Show>
                <Show when=move || perm.get() == P::Granted && signed_in()>
                    <button type="button" class="btn btn-outline" disabled=move || busy.get() on:click=server_test>"Test über den Server"</button>
                </Show>
            </div>
            {move || msg.get().map(|m| view! { <p class="text-sm mt-2 notify-msg">{m}</p> })}
            <p class="text-sm text-muted mt-2">
                "Kommt der Test am Arbeits-PC nicht an, sperrt vermutlich die Firma den Push-Dienst des Browsers. "
                "Dann gilt: Ist TuuDoo offen, erscheinen Erinnerungen wie gewohnt, und was zwischendurch fällig wurde (bis 12 Stunden), "
                "zeigt TuuDoo beim nächsten Öffnen als Karte. Die Erinnerungen stehen außerdem im Outlook-Abo (siehe „In Outlook anzeigen“)."
            </p>
        </section>
    }
}
