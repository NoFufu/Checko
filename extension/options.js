const msg = document.getElementById("msg");
chrome.storage.local.get(["server"]).then(({ server }) => {
  if (server) msg.textContent = "Verbunden mit " + server;
});
document.getElementById("save").addEventListener("click", async () => {
  try {
    const { server, token } = JSON.parse(atob(document.getElementById("code").value.trim()));
    if (!/^https:\/\//.test(server) || !token) throw new Error("bad");
    // servers outside onrender.com need a permission once
    const origin = new URL(server).origin + "/*";
    if (!(await chrome.permissions.contains({ origins: [origin] }))) {
      const ok = await chrome.permissions.request({ origins: [origin] });
      if (!ok) { msg.textContent = "Ohne Erlaubnis für den Server geht es nicht."; return; }
    }
    await chrome.storage.local.set({ server, token });
    document.getElementById("code").value = "";
    msg.textContent = "Verbunden ✓ – jetzt auf einer Mail oder Seite auf das TuuDoo-Symbol klicken.";
  } catch (_) {
    msg.textContent = "Der Code passt nicht. Bitte in TuuDoo neu kopieren.";
  }
});
