// TuuDoo extension – saves a to-do in TuuDoo (POST /api/inbox).
// Opening: toolbar icon, right-click menu "In TuuDoo merken", or the button in Gmail.

async function settings() {
  const { server, token } = await chrome.storage.local.get(["server", "token"]);
  return { server, token };
}

async function save(item) {
  const { server, token } = await settings();
  if (!server || !token) {
    chrome.runtime.openOptionsPage();
    return { ok: false, text: "Erst mit TuuDoo verbinden (Einstellungen der Erweiterung)." };
  }
  try {
    const res = await fetch(server.replace(/\/$/, "") + "/api/inbox", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify(item),
    });
    if (res.status === 401) return { ok: false, text: "Anmeldung abgelaufen – Verbindungscode neu einfügen." };
    if (!res.ok) return { ok: false, text: "TuuDoo-Server meldet einen Fehler (" + res.status + ")." };
    const data = await res.json();
    return { ok: true, text: data.existing ? "Schon in TuuDoo ✓" : "In TuuDoo gemerkt ✓" };
  } catch (_) {
    return { ok: false, text: "Server nicht erreichbar – gleich noch einmal versuchen." };
  }
}

// Small message on the badge of the toolbar icon.
async function flash(tabId, result) {
  await chrome.action.setBadgeText({ tabId, text: result.ok ? "✓" : "!" });
  await chrome.action.setBadgeBackgroundColor({ tabId, color: result.ok ? "#15803d" : "#b4472a" });
  setTimeout(() => chrome.action.setBadgeText({ tabId, text: "" }), 4000);
}

function fromTab(tab) {
  const title = (tab.title || "").replace(/ - [^ ]+@[^ ]+ - Gmail$/, "").replace(/ - Gmail$/, "");
  return { title: title || tab.url, url: tab.url || "", note: "" };
}

chrome.action.onClicked.addListener(async (tab) => {
  // on Gmail the page script knows the subject and sender better than the tab title
  let item = fromTab(tab);
  try {
    const [r] = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: () => (window.__checkoItem ? window.__checkoItem() : null),
    });
    if (r && r.result) item = r.result;
  } catch (_) { /* page not accessible: tab title is used */ }
  const result = await save(item);
  await flash(tab.id, result);
});

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({ id: "checko", title: "In TuuDoo merken", contexts: ["page", "link", "selection"] });
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  const item = info.linkUrl
    ? { title: info.selectionText || info.linkUrl, url: info.linkUrl, note: "" }
    : { ...fromTab(tab), note: info.selectionText || "" };
  await flash(tab.id, await save(item));
});

// Button in Gmail
chrome.runtime.onMessage.addListener((msg, _sender, reply) => {
  if (msg && msg.type === "save") {
    save(msg.item).then(reply);
    return true;
  }
});
