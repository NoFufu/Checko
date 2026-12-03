// TuuDoo service worker.
// - On install the whole app (page, script, wasm, css) is stored, so TuuDoo also
//   starts without network right after the first visit.
// - Afterwards: network first (a new version shows up right away), but when the
//   network is slow or gone the stored copy is used (after 4 s).
// - Old app files (every build has new names) are removed so the storage does not fill up.
const CACHE = "checko-v2";
const SLOW_MS = 4000;
const APP_FILE = /\/(checko-web-[0-9a-f]+(_bg\.wasm|\.js)|output-[0-9a-f]+\.css)$/;

self.addEventListener("install", (e) => {
  e.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE);
      const res = await fetch("./", { cache: "reload" });
      const html = await res.clone().text();
      await cache.put(new URL("./", self.registration.scope).href, res);
      const files = new Set(["manifest.webmanifest", "assets/brand/icon-192.png?v=4"]);
      for (const m of html.matchAll(/["']([^"']+\.(?:wasm|js|css|webmanifest|png))["']/g)) files.add(m[1]);
      await Promise.all(
        [...files].map(async (f) => {
          try {
            const u = new URL(f, self.registration.scope);
            if (u.origin === location.origin) await cache.add(u.href);
          } catch (_) { /* a missing picture must not stop the install */ }
        })
      );
    })().catch(() => {}).then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (e) =>
  e.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  )
);

// After a page load: remove stored app files that the new page no longer uses.
async function prune(html) {
  const cache = await caches.open(CACHE);
  for (const req of await cache.keys()) {
    const path = new URL(req.url).pathname;
    if (APP_FILE.test(path) && !html.includes(path.split("/").pop())) await cache.delete(req);
  }
}

async function networkFirst(e, req) {
  const cache = await caches.open(CACHE);
  const key = req.mode === "navigate" ? new URL("./", self.registration.scope).href : req;
  const stored = await cache.match(key);
  // `no-cache`: always ask the server (GitHub Pages would otherwise answer from the browser cache for 10 minutes)
  const net = fetch(req, { cache: req.mode === "navigate" ? "no-cache" : "default" }).then((res) => {
    if (res.ok) {
      const copy = res.clone();
      e.waitUntil(
        cache.put(key, copy).then(() => (req.mode === "navigate" ? res.clone().text().then(prune) : undefined)).catch(() => {})
      );
    }
    return res;
  });
  if (!stored) return net.catch(() => Response.error());
  const slow = new Promise((resolve) => setTimeout(() => resolve(stored), SLOW_MS));
  return Promise.race([net.catch(() => stored), slow]);
}

self.addEventListener("fetch", (e) => {
  const req = e.request;
  const url = new URL(req.url);
  if (req.method !== "GET" || url.origin !== location.origin) return;
  // the server API and feeds are never stored
  if (url.pathname.includes("/api/")) return;
  e.respondWith(networkFirst(e, req));
});

// Reminders from the server (Web Push) – same tag as in-app reminders, so no doubles.
self.addEventListener("push", (e) => {
  let d = {};
  try { d = e.data ? e.data.json() : {}; } catch (_) { d = { title: e.data && e.data.text() }; }
  e.waitUntil(
    self.registration.showNotification(d.title || "TuuDoo", {
      body: d.body || "",
      tag: d.tag || undefined,
      actions: [
        { action: "done", title: "Erledigt" },
        { action: "later", title: "10 Min. später" },
      ],
      icon: new URL("assets/brand/icon-192.png", self.registration.scope).href,
      badge: new URL("assets/brand/favicon-64.png", self.registration.scope).href,
      data: { url: self.registration.scope },
    })
  );
});

// Tap on a notification: focus an open TuuDoo window or open one.
// Buttons "Erledigt" / "10 Min. später" are passed on to the app.
self.addEventListener("notificationclick", (e) => {
  e.notification.close();
  const url = (e.notification.data && e.notification.data.url) || self.registration.scope;
  const action = e.action;
  const tag = e.notification.tag;
  e.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((list) => {
      for (const c of list) {
        if (c.url.startsWith(self.registration.scope) && "focus" in c) {
          if (action) c.postMessage({ type: "reminder-action", action, tag });
          return action ? undefined : c.focus();
        }
      }
      // app closed: open it and hand the answer over in the address
      return self.clients.openWindow(action && tag ? url + "?erinnerung=" + action + "~" + tag : url);
    })
  );
});
