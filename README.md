# TuuDoo ✅

> ## 👉 [**TuuDoo öffnen: nofufu.github.io/Checko**](https://nofufu.github.io/Checko/)
> Immer die aktuelle Version. Sie wird nach jeder Änderung in `main` automatisch neu veröffentlicht (dauert ca. 3–5 Minuten).

Dein persönlicher Organizer für **Privat** (Gelb/Orange) und **Arbeit** (Rot) an einem Ort: Aufgaben, Termine, Kalender, Notizen, Einkaufsliste und Erinnerungen. Komplett in **Rust** (Leptos + WebAssembly), läuft als App im Browser, am PC und am iPhone, mit Sync zwischen den Geräten.

> Hinweis: Die App hieß früher „Checko“. Repo, Code‑Pakete und der Web‑Pfad `/Checko` heißen noch so, sichtbar ist überall „TuuDoo“.

![Heute, hell](docs/screenshots/heute-hell.png)
![Heute, dunkel](docs/screenshots/heute-dunkel.png)

Am Handy:

![Handy, Heute und Aufgaben](docs/screenshots/handy.png)

## Was drin ist

- **Heute:** „Als Nächstes“, Heute zu tun, Demnächst, Tagesziel mit Streak.
- **Aufgaben:** Kategorien und Überkategorien, Termin ↔ Aufgabe umwandeln, eigene Reihenfolge, Wiederholungen, mehrere Erinnerungen.
- **Kalender:** Monat, Woche, Tag, Agenda; Termine per Ziehen verschieben; Outlook‑Abo und `.ics`/`.pst`‑Import.
- **Notizen, Einkauf, Technik‑Protokoll** (nur Arbeit).
- **Erinnerungen** mit Push (iPhone), Sync, Server‑Backup, Offline‑Betrieb.
- **Design:** TuuDoo‑Farben, Hell/Dunkel, Schriftgröße einstellbar.

## Starten

Einmalig einrichten:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm install
```

Entwicklungsserver (lädt bei Änderungen automatisch neu):

```bash
cd crates/web && trunk serve --open
```

Dann <[http://127.0.0.1:8080](https://nofufu.github.io/Checko/)> öffnen.

## Prüfen

```bash
cargo test -p checko-core
cargo clippy -p checko-web --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p checko-core -p checko-server --all-targets -- -D warnings
```

## Aufbau

| Ordner | Inhalt |
|---|---|
| `crates/core` | Datenmodelle, XP/Level‑Logik (pure Rust, getestet) |
| `crates/web` | Leptos‑Web‑App: Seiten, Komponenten, Tailwind‑Styles |
| `crates/server` | Sync‑Server (Axum + Postgres), läuft auf Render |
| `assets/` | TuuDoo‑Logo, App‑Icons |
| `docs/` | Plan, Master‑Prompt, Screenshots |

Synchronisieren einrichten: [docs/SYNC-SETUP.md](docs/SYNC-SETUP.md) · Mehr im [Plan](docs/PLAN.md).
