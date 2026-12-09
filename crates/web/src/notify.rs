//! Reminders as system notifications.
//!
//! Two ways, both use the same tag per reminder so nothing shows twice:
//! - **In the app:** while TuuDoo is open, a timer checks every 30 s and shows
//!   due reminders via the service worker (works on PC and in the open PWA).
//! - **Push:** when signed in to sync, the browser subscribes to Web Push and
//!   the server sends reminders even when TuuDoo is closed (iPhone: only for
//!   the app on the home screen, iOS 16.4+).

use std::time::Duration;

use checko_core::reminders_between;
use chrono::{NaiveDate, NaiveDateTime};
use gloo_net::http::Request;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    NotificationOptions, NotificationPermission, PushSubscriptionOptionsInit,
    ServiceWorkerRegistration,
};

use crate::store::Store;
use crate::sync::Sync;
use crate::time::due_label;

const SENT_KEY: &str = "checko.reminded.v1";

/// Is the Notification API available at all (not in every browser / iOS Safari tab)?
pub fn supported() -> bool {
    web_sys::window()
        .map(|w| js_sys::Reflect::has(&w, &JsValue::from_str("Notification")).unwrap_or(false))
        .unwrap_or(false)
}

/// iPhone/iPad in a normal Safari tab: Apple allows notifications only for
/// web apps started from the home screen.
pub fn ios_tab() -> bool {
    let Some(w) = web_sys::window() else {
        return false;
    };
    let ua = w.navigator().user_agent().unwrap_or_default();
    let ios = ua.contains("iPhone") || ua.contains("iPad");
    let standalone = w
        .match_media("(display-mode: standalone)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    ios && !standalone
}

pub fn permission() -> NotificationPermission {
    if supported() {
        web_sys::Notification::permission()
    } else {
        NotificationPermission::Denied
    }
}

/// Ask once (only from a click) – called when a reminder is switched on.
pub fn ensure_permission() {
    if let Some(p) = ask_permission_now() {
        leptos::task::spawn_local(async move {
            let _ = wait_permission(Some(p)).await;
        });
    }
}

/// Start the permission prompt. Must be called straight from the click handler:
/// iPhone and some browsers only show the prompt (and otherwise let it hang)
/// when it is requested while the tap is still "fresh", not after an `await`.
pub fn ask_permission_now() -> Option<js_sys::Promise> {
    if supported() && permission() == NotificationPermission::Default {
        web_sys::Notification::request_permission().ok()
    } else {
        None
    }
}

/// Wait for a prompt started with `ask_permission_now` (max. 60 s).
pub async fn wait_permission(pending: Option<js_sys::Promise>) -> NotificationPermission {
    // already decided: asking again can hang in installed app windows
    if let Some(p) = pending {
        // a dismissed or quiet prompt can stay open for a long time
        let _ = within(p, 60_000).await;
    }
    permission()
}

fn local_now() -> NaiveDateTime {
    let d = js_sys::Date::new_0();
    NaiveDate::from_ymd_opt(d.get_full_year() as i32, d.get_month() + 1, d.get_date())
        .and_then(|day| day.and_hms_opt(d.get_hours(), d.get_minutes(), d.get_seconds()))
        .unwrap_or_default()
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

const SEEN_KEY: &str = "checko.lastseen.v1";

fn last_seen() -> Option<NaiveDateTime> {
    let v = storage()?.get_item(SEEN_KEY).ok().flatten()?;
    NaiveDateTime::parse_from_str(&v, "%Y-%m-%dT%H:%M:%S").ok()
}

fn save_last_seen(t: NaiveDateTime) {
    if let Some(s) = storage() {
        let _ = s.set_item(SEEN_KEY, &t.format("%Y-%m-%dT%H:%M:%S").to_string());
    }
}

fn sent() -> Vec<String> {
    storage()
        .and_then(|s| s.get_item(SENT_KEY).ok().flatten())
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

fn mark_sent(key: &str) {
    let mut all = sent();
    all.push(key.to_string());
    let skip = all.len().saturating_sub(300);
    if let (Some(s), Ok(v)) = (storage(), serde_json::to_string(&all[skip..])) {
        let _ = s.set_item(SENT_KEY, &v);
    }
}

/// Wait for a JS promise, but give up after `ms` (some company networks block
/// the browser's push service, then `subscribe()` never answers).
async fn within(p: js_sys::Promise, ms: i32) -> Result<JsValue, &'static str> {
    let timer = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_1(
                &resolve,
                ms,
                &JsValue::from_str("__timeout__"),
            );
        }
    });
    let race = js_sys::Promise::race(&js_sys::Array::of2(&p, &timer));
    match JsFuture::from(race).await {
        Ok(v) if v.as_string().as_deref() == Some("__timeout__") => Err("timeout"),
        Ok(v) => Ok(v),
        Err(_) => Err("error"),
    }
}

/// Abort signal that fires after `ms` (so a hanging request cannot block forever).
fn deadline(ms: i32) -> Option<web_sys::AbortSignal> {
    let c = web_sys::AbortController::new().ok()?;
    let signal = c.signal();
    let abort = wasm_bindgen::closure::Closure::once_into_js(move || c.abort());
    web_sys::window()?
        .set_timeout_with_callback_and_timeout_and_arguments_0(abort.unchecked_ref(), ms)
        .ok()?;
    Some(signal)
}

const SLOW_SERVER: &str = "Server antwortet nicht. Der Gratis-Server schläft manchmal – in einer Minute noch einmal tippen. \
     Im Firmennetz kann er auch gesperrt sein.";

async fn registration() -> Option<ServiceWorkerRegistration> {
    let sw = web_sys::window()?.navigator().service_worker();
    let reg = within(sw.ready().ok()?, 8000).await.ok()?;
    reg.dyn_into().ok()
}

/// Show one notification (via the service worker so it also works in the PWA).
pub async fn show(title: &str, body: &str, tag: &str) {
    let _ = try_show(title, body, tag).await;
}

/// Like `show`, but says which way worked or why it failed (for the test button).
pub async fn try_show(title: &str, body: &str, tag: &str) -> Result<&'static str, String> {
    if permission() != NotificationPermission::Granted {
        return Err("Benachrichtigungen sind für TuuDoo in diesem Browser nicht erlaubt.".into());
    }
    let opts = NotificationOptions::new();
    opts.set_body(body);
    opts.set_tag(tag);
    opts.set_icon(&crate::asset("brand/icon-192.png"));
    add_actions(&opts);
    if let Some(reg) = registration().await {
        if let Ok(p) = reg.show_notification_with_options(title, &opts) {
            return match within(p, 5000).await {
                Ok(_) => Ok("über den Service Worker"),
                Err(e) => Err(format!("Service Worker hat abgelehnt ({e}).")),
            };
        }
    }
    web_sys::Notification::new_with_options(title, &opts)
        .map(|_| "direkt")
        .map_err(|_| "Der Browser hat die Benachrichtigung abgelehnt.".to_string())
}

/// Buttons "Erledigt" / "10 Min. später" on the system notification (the service
/// worker passes the click on to the app, see `sw.js`).
fn add_actions(opts: &NotificationOptions) {
    let actions = js_sys::Array::new();
    for (action, title) in [("done", "Erledigt"), ("later", "10 Min. später")] {
        let a = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&a, &"action".into(), &action.into());
        let _ = js_sys::Reflect::set(&a, &"title".into(), &title.into());
        actions.push(&a);
    }
    let _ = js_sys::Reflect::set(opts, &"actions".into(), &actions);
}

pub fn body_for(date: NaiveDate, start: Option<chrono::NaiveTime>) -> String {
    let mut s = due_label(date, crate::time::today());
    if let Some(t) = start {
        s.push_str(&format!(" · {}", t.format("%H:%M")));
    }
    s
}

/// A reminder that fired and is waiting for an answer (shown as a card in the app).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DueReminder {
    /// `<id>:<date>[:<minutes>]`, also the notification tag.
    pub key: String,
    pub title: String,
    pub date: NaiveDate,
    pub start: Option<chrono::NaiveTime>,
}

impl DueReminder {
    pub fn id(&self) -> Option<Uuid> {
        self.key.get(..36)?.parse().ok()
    }

    pub fn body(&self) -> String {
        body_for(self.date, self.start)
    }
}

const SNOOZE_KEY: &str = "checko.snoozed.v1";

fn snoozed() -> Vec<(DueReminder, NaiveDateTime)> {
    storage()
        .and_then(|s| s.get_item(SNOOZE_KEY).ok().flatten())
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

fn save_snoozed(list: &[(DueReminder, NaiveDateTime)]) {
    if let (Some(s), Ok(v)) = (storage(), serde_json::to_string(list)) {
        let _ = s.set_item(SNOOZE_KEY, &v);
    }
}

/// Show the reminder card and the system notification.
fn announce(store: Store, r: DueReminder) {
    store.due_reminders.update(|v| {
        if !v.iter().any(|x| x.key == r.key) {
            v.push(r.clone());
        }
    });
    let body = r.body();
    chime();
    leptos::task::spawn_local(async move { show(&r.title, &body, &r.key).await });
}

/// Short two-note chime for a reminder card (the open app). The browser only
/// allows sound after the person has clicked or typed in TuuDoo once.
pub fn chime() {
    let _ = (|| -> Result<(), JsValue> {
        let ctx = web_sys::AudioContext::new()?;
        let _ = ctx.resume();
        let t = ctx.current_time();
        for (i, freq) in [880.0_f32, 1318.5].into_iter().enumerate() {
            let osc = ctx.create_oscillator()?;
            let gain = ctx.create_gain()?;
            osc.set_type(web_sys::OscillatorType::Sine);
            osc.frequency().set_value(freq);
            let start = t + i as f64 * 0.18;
            gain.gain().set_value_at_time(0.0001, start)?;
            gain.gain()
                .exponential_ramp_to_value_at_time(0.25, start + 0.02)?;
            gain.gain()
                .exponential_ramp_to_value_at_time(0.0001, start + 0.5)?;
            osc.connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&ctx.destination())?;
            osc.start_with_when(start)?;
            osc.stop_with_when(start + 0.55)?;
        }
        Ok(())
    })();
}

/// Look up a reminder by its key (card list first, then the stored task / event).
fn find_reminder(store: Store, key: &str) -> Option<DueReminder> {
    if let Some(r) = store
        .due_reminders
        .with_untracked(|v| v.iter().find(|r| r.key == key).cloned())
    {
        return Some(r);
    }
    let id: Uuid = key.get(..36)?.parse().ok()?;
    let date: NaiveDate = key.get(37..47)?.parse().ok()?;
    let task = store.tasks.with_untracked(|ts| {
        ts.iter()
            .find(|t| t.meta.id == id)
            .map(|t| (t.title.clone(), t.due_time))
    });
    let (title, start) = task.or_else(|| {
        store.events.with_untracked(|es| {
            es.iter()
                .find(|e| e.meta.id == id)
                .map(|e| (e.title.clone(), e.start))
        })
    })?;
    Some(DueReminder {
        key: key.to_string(),
        title,
        date,
        start,
    })
}

/// Close the card for a reminder.
pub fn dismiss(store: Store, key: &str) {
    store.due_reminders.update(|v| v.retain(|r| r.key != key));
}

/// "Erledigt": finish the task (events are just closed).
pub fn mark_done(store: Store, key: &str) {
    if let Some(id) = find_reminder(store, key).and_then(|r| r.id()) {
        let open = store.tasks.with_untracked(|ts| {
            ts.iter().any(|t| {
                t.meta.id == id && !t.is_deleted() && t.status != checko_core::TaskStatus::Done
            })
        });
        if open {
            store.complete(id);
        }
    }
    dismiss(store, key);
}

/// "Später": the reminder shows again after `minutes` (while TuuDoo is open).
pub fn snooze(store: Store, key: &str, minutes: i64) {
    snooze_until(store, key, local_now() + chrono::Duration::minutes(minutes));
}

/// "Morgen früh": next day 9:00.
pub fn snooze_tomorrow(store: Store, key: &str) {
    let next = (local_now().date() + chrono::Duration::days(1)).and_hms_opt(9, 0, 0);
    if let Some(at) = next {
        snooze_until(store, key, at);
    }
}

fn snooze_until(store: Store, key: &str, until: NaiveDateTime) {
    if let Some(r) = find_reminder(store, key) {
        let mut list = snoozed();
        list.retain(|(x, _)| x.key != key);
        list.push((r, until));
        save_snoozed(&list);
    }
    dismiss(store, key);
}

/// Answer from a button on the system notification.
fn handle_action(store: Store, action: &str, key: &str) {
    match action {
        "done" => mark_done(store, key),
        "later" => snooze(store, key, 10),
        _ => {}
    }
}

/// Clicks on notification buttons arrive from the service worker as messages,
/// or in the address (`?erinnerung=<aktion>~<key>`) when the app was closed.
fn listen_for_actions(store: Store) {
    let Some(w) = web_sys::window() else { return };
    let handler = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
        move |e: web_sys::MessageEvent| {
            let d = e.data();
            if js_sys::Reflect::get(&d, &"type".into())
                .ok()
                .and_then(|t| t.as_string())
                .as_deref()
                != Some("reminder-action")
            {
                return;
            }
            let get = |k: &str| {
                js_sys::Reflect::get(&d, &k.into())
                    .ok()
                    .and_then(|v| v.as_string())
            };
            if let (Some(a), Some(k)) = (get("action"), get("tag")) {
                handle_action(store, &a, &k);
            }
        },
    );
    w.navigator()
        .service_worker()
        .set_onmessage(Some(handler.as_ref().unchecked_ref()));
    handler.forget();
    if let Ok(search) = w.location().search() {
        if let Some(v) = search
            .trim_start_matches('?')
            .split('&')
            .find_map(|p| p.strip_prefix("erinnerung="))
        {
            let v = v.replace("%7E", "~").replace("%3A", ":");
            if let Some((a, k)) = v.split_once('~') {
                handle_action(store, a, k);
            }
            if let Ok(h) = w.history() {
                let _ = h.replace_state_with_url(
                    &JsValue::NULL,
                    "",
                    Some(&format!("{}/", crate::BASE)),
                );
            }
        }
    }
}

/// Start the in-app timer (call once at app start).
pub fn start(store: Store) {
    listen_for_actions(store);
    // Reminders that came due while TuuDoo was closed are still shown (as cards)
    // when it opens again – at most the last 12 hours. This is the fallback when
    // the push service is blocked (e.g. company network).
    let from = last_seen()
        .map(|t| t.max(local_now() - chrono::Duration::hours(12)))
        .unwrap_or_else(|| local_now() - chrono::Duration::minutes(10));
    let last = StoredValue::new(from.min(local_now()));
    let tick = move || {
        if permission() != NotificationPermission::Granted {
            return;
        }
        let now = local_now();
        let due = store.events.with_untracked(|e| {
            store
                .tasks
                .with_untracked(|t| reminders_between(e, t, last.get_value(), now))
        });
        last.set_value(now);
        save_last_seen(now);
        let done = sent();
        for r in due.into_iter().filter(|r| !done.contains(&r.key)) {
            mark_sent(&r.key);
            announce(
                store,
                DueReminder {
                    key: r.key,
                    title: r.title,
                    date: r.date,
                    start: r.start,
                },
            );
        }
        // snoozed reminders that are due again
        let (again, waiting): (Vec<_>, Vec<_>) =
            snoozed().into_iter().partition(|(_, at)| *at <= now);
        if !again.is_empty() {
            save_snoozed(&waiting);
            for (r, _) in again {
                announce(store, r);
            }
        }
    };
    tick();
    let _ = set_interval_with_handle(tick, Duration::from_secs(30));
}

#[derive(Serialize)]
struct Subscribe {
    subscription: serde_json::Value,
    tz: i32,
}

/// Turn on push (server sends reminders while TuuDoo is closed).
/// Returns a German error text on failure.
/// Turn on push. `step` shows what is happening right now (for the button).
pub async fn enable_push(
    pending: Option<js_sys::Promise>,
    step: impl Fn(&'static str),
) -> Result<(), String> {
    step("Frage nach Erlaubnis … (Hinweis oben im Browser / auf dem Bildschirm bestätigen)");
    match wait_permission(pending).await {
        NotificationPermission::Granted => {}
        NotificationPermission::Denied => {
            return Err("Benachrichtigungen sind für TuuDoo blockiert. Bitte in den Browser-/iPhone-Einstellungen für TuuDoo erlauben und noch einmal tippen.".into());
        }
        _ => {
            return Err("Die Erlaubnis-Abfrage wurde nicht beantwortet. Auf dem iPhone muss TuuDoo vom Home-Bildschirm gestartet sein; dann noch einmal tippen und „Erlauben“ wählen.".into());
        }
    }
    let sync = Sync::get();
    let cfg = sync.config.get_untracked();
    let Some(token) = cfg.token.clone() else {
        // no account: in-app reminders only
        return Ok(());
    };
    let server = cfg.server.trim_end_matches('/').to_string();
    step("Verbinde mit dem Server …");
    let key = Request::get(&format!("{server}/api/push/key"))
        .abort_signal(deadline(70_000).as_ref())
        .send()
        .await
        .map_err(|_| SLOW_SERVER.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    step("Starte Hintergrund-Dienst …");
    let reg = registration()
        .await
        .ok_or("Kein Service Worker – bitte Seite neu laden (privates Fenster und manche Firmen-Richtlinien blockieren ihn).")?;
    let opts = PushSubscriptionOptionsInit::new();
    opts.set_user_visible_only(true);
    opts.set_application_server_key(&JsValue::from_str(key.trim()));
    let push = reg.push_manager().map_err(|_| {
        "Push wird hier nicht unterstützt (iPhone: TuuDoo zum Home-Bildschirm hinzufügen)."
    })?;
    step("Melde beim Push-Dienst des Browsers an …");
    let sub = match within(
        push.subscribe_with_options(&opts)
            .map_err(|_| "Push wird nicht unterstützt.")?,
        20000,
    )
    .await
    {
        Ok(sub) => sub,
        Err("timeout") => return Err(
            "Der Push-Dienst des Browsers antwortet nicht – im Firmennetz ist er oft gesperrt. \
             Erinnerungen kommen trotzdem, solange TuuDoo geöffnet ist. Zu Hause oder am Handy klappt Push meist."
                .into(),
        ),
        Err(_) => return Err("Push-Anmeldung abgelehnt (Browser-Einstellungen prüfen).".into()),
    };
    let json = js_sys::JSON::stringify(&sub).map_err(|_| "Fehler beim Lesen der Anmeldung.")?;
    let subscription: serde_json::Value =
        serde_json::from_str(&String::from(json)).map_err(|e| e.to_string())?;
    let tz = -(js_sys::Date::new_0().get_timezone_offset() as i32);
    step("Speichere auf dem Server …");
    let resp = Request::post(&format!("{server}/api/push/subscribe"))
        .header("Authorization", &format!("Bearer {token}"))
        .abort_signal(deadline(70_000).as_ref())
        .json(&Subscribe { subscription, tz })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| SLOW_SERVER.to_string())?;
    if resp.ok() {
        Ok(())
    } else {
        Err(format!("Server-Fehler {}", resp.status()))
    }
}

/// Ask the server to send a test push right now; returns its report.
pub async fn server_test() -> Result<String, String> {
    server_test_in(0).await
}

/// Test reminder after `secs`: shown by the open app *and* pushed by the server
/// (same tag, so it appears only once). Tests the real path, also with TuuDoo closed.
pub async fn delayed_test(secs: u32) -> String {
    let title = "TuuDoo-Test";
    let body = format!("Test-Erinnerung nach {} Min. – es klappt! 🦎", secs / 60);
    let fire = wasm_bindgen::closure::Closure::once_into_js(move || {
        leptos::task::spawn_local(async move { show(title, &body, "checko-delayed-test").await });
    });
    if let Some(w) = web_sys::window() {
        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(
            fire.unchecked_ref(),
            secs as i32 * 1000,
        );
    }
    let app = format!(
        "✓ TuuDoo erinnert in {} Min., solange es geöffnet ist.",
        secs / 60
    );
    if Sync::get().config.with_untracked(|c| c.token.is_none()) {
        return app;
    }
    match server_test_in(secs).await {
        Ok(r) => format!("{app}\n{r}"),
        Err(e) => format!("{app}\n✗ Server: {e}"),
    }
}

async fn server_test_in(secs: u32) -> Result<String, String> {
    let cfg = Sync::get().config.get_untracked();
    let token = cfg.token.ok_or("Nicht angemeldet")?;
    let server = cfg.server.trim_end_matches('/').to_string();
    // first: is the server reachable at all (and awake)? Says clearly where it hangs.
    Request::get(&format!("{server}/health"))
        .abort_signal(deadline(60_000).as_ref())
        .send()
        .await
        .map_err(|_| {
            "Der Server ist nicht erreichbar (nach 60 s keine Antwort). Entweder schläft der Gratis-Server noch – \
             in einer Minute noch einmal – oder das Netz blockiert ihn."
                .to_string()
        })?;
    let resp = Request::post(&format!("{server}/api/push/test?in={secs}"))
        .header("Authorization", &format!("Bearer {token}"))
        .abort_signal(deadline(40_000).as_ref())
        .send()
        .await
        .map_err(|_| {
            "Der Server ist erreichbar, aber der Test kam nach 40 s nicht zurück. Wahrscheinlich antwortet der Push-Dienst des Browsers nicht (Firmennetz?)."
                .to_string()
        })?;
    if !resp.ok() {
        return Err(format!(
            "Server-Fehler {} – ist der Server schon auf dem neuesten Stand?",
            resp.status()
        ));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// Is this browser already subscribed to push?
pub async fn push_active() -> bool {
    let Some(reg) = registration().await else {
        return false;
    };
    let Ok(pm) = reg.push_manager() else {
        return false;
    };
    let Ok(p) = pm.get_subscription() else {
        return false;
    };
    JsFuture::from(p)
        .await
        .map(|v| !v.is_null() && !v.is_undefined())
        .unwrap_or(false)
}
