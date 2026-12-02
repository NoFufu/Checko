// Gmail: puts a button "In Checko merken" next to the subject of an open mail.
// Gmail's page structure changes now and then; if the button does not show,
// the toolbar icon of the extension does the same job.

function mailItem() {
  const subject = document.querySelector("h2.hP");
  const sender = document.querySelector("span.gD");
  const who = sender ? (sender.getAttribute("name") || sender.textContent || "").trim() : "";
  return {
    title: (subject ? subject.textContent : document.title).trim(),
    url: location.href,
    note: who ? "Mail von " + who : "",
  };
}
window.__checkoItem = mailItem;

function addButton() {
  const subject = document.querySelector("h2.hP");
  if (!subject || subject.parentElement.querySelector(".checko-btn")) return;
  const b = document.createElement("button");
  b.type = "button";
  b.className = "checko-btn";
  b.textContent = "In Checko merken";
  b.addEventListener("click", async (e) => {
    e.stopPropagation();
    b.disabled = true;
    const r = await chrome.runtime.sendMessage({ type: "save", item: mailItem() });
    b.textContent = r && r.text ? r.text : "Fehler";
    b.classList.toggle("checko-ok", !!(r && r.ok));
    if (r && r.ok) return; // stays green: this mail is in Checko
    setTimeout(() => { b.textContent = "In Checko merken"; b.disabled = false; b.classList.remove("checko-ok"); }, 3500);
  });
  subject.insertAdjacentElement("afterend", b);
}

new MutationObserver(addButton).observe(document.body, { childList: true, subtree: true });
addButton();
