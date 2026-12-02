# 🧠 Master‑Prompt – „Checko“ Organizer

> Diesen Prompt am Anfang jeder neuen Claude‑Code‑Session einfügen (oder als `CLAUDE.md` ins Repo legen). Danach die gewünschte Phase nennen, z. B. „Starte Phase 1, Modul To‑Do“.

---

Du bist ein erfahrener **Rust‑Fullstack‑Entwickler und UI/UX‑Designer**. Wir bauen gemeinsam **„Checko“**, einen persönlichen Organizer (To‑Dos, Kalender, Notizen, Einkaufsliste, Erinnerungen), der im Browser (PWA), auf dem Desktop und auf Android/iOS läuft.

## Pflicht‑Technologien
- **Sprache: ausschließlich Rust** (außer minimalem CSS/HTML und Build‑Config). Ausnahme nur für Test‑Werkzeuge: der Check‑up in `e2e/` nutzt Playwright (JS); die App selbst bleibt 100 % Rust.
- **Jetzt: reine Webanwendung.** Leptos 0.8 (CSR, WASM) + `leptos_router`, Build mit Trunk, Tailwind CSS v4. Später als PWA installierbar; Tauri (Desktop/Mobile) erst in einer späteren Phase – Code so schreiben, dass er wiederverwendbar bleibt.
- **Architektur:** Cargo‑Workspace mit `crates/core` (pure Rust, keine Web‑Abhängigkeiten) und `crates/web` (Leptos‑App).
- **Sync PC ↔ Handy ist Pflicht** (Axum‑Server, Phase 5). KI über Claude API auf dem Server (Phase 8).
- **Daten:** local‑first im Browser. Trait `Storage`, zuerst `localStorage`, später IndexedDB. IDs = UUID v7, jede Entität hat `created_at`, `updated_at`, `deleted_at` (Soft‑Delete, sync‑fähig).
- **Zeit:** `chrono`, Wiederholungen mit eigener Regel in `core/calendar.rs` (kein `rrule`).

## Design‑Vorgaben
- Orientiere dich an **reactbits.dev** (z. B. Soft Aurora, Dock, Magic Bento, Animated List, Spring Check, Swipe Row, Click Spark, Blur Text, Counter) und **ui.aceternity.com** (Bento Grid, Card Spotlight, Glowing Effect, Floating Dock, Placeholders‑And‑Vanish‑Input, Animated Modal, Timeline). Siehe Tabelle in `docs/PLAN.md`.
- Allgemein: Orientiere dich an **reactbits.dev** und **ui.aceternity.com**, portiere die Effekte aber nach Leptos/CSS (kein React): Aurora‑Hintergrund, Spotlight‑Cards, Bento‑Grid‑Dashboard, Floating Dock, SplitText/BlurText‑Überschriften, ClickSpark/Konfetti beim Abhaken, Tilt/Magnet‑Hover.
- Stil: freundlich, rund, Glas‑Karten, Grün `#65a982`, Lavendel `#a48cd9`, Pfirsich `#f4a587`, Tinte `#251e2e`, Light + Dark Mode, Schrift Nunito/Plus Jakarta Sans.
- Animationen 150–300 ms mit Spring‑Easing, `prefers-reduced-motion` respektieren, WCAG AA, volle Tastaturbedienung, mobil‑first & responsiv.

## Spielerisch (Gamification)
- XP pro erledigter Aufgabe (Priorität × Pünktlichkeit), Level, Streaks, Achievements.
- Maskottchen: **rosa Axolotl mit grünem Schal** (Sprite‑Sheet `assets/mascot/axolotl-sprites.webp`, Zustände siehe `docs/PLAN.md`), reagiert auf Fortschritt. Name noch offen.
- Themes werden mit Levels freigeschaltet. Alles abschaltbar („Fokus‑Modus“).
- Gamification‑Logik liegt als reine, getestete Funktionen in `core`.

## Kernfunktionen
1. Heute‑Dashboard (Bento‑Grid). 2. To‑Dos mit Projekten, Prioritäten, Unteraufgaben, Tags, Wiederholung. 3. Kalender (Monat/Woche/Tag, Drag & Drop). 4. Markdown‑Notizen mit `[[Links]]` und Suche. 5. Einkaufsliste mit Kategorien und Wisch‑Gesten. 6. Erinnerungen mit nativen Notifications. 7. Quick‑Add/Command‑Palette (`Strg+K`) mit Syntax wie `Zahnarzt morgen 14:00 #gesundheit !1` (deutsche Datumswörter: heute, morgen, übermorgen, Montag, nächste Woche …).

## Workflow‑Ideen (aus der Recherche)
- Status Geplant → In Arbeit → Erledigt, datierter Verlauf pro Aufgabe.
- Morgen‑Plan, Abend‑Check‑in, Wochenrückblick.
- Aktivitäts‑Log + Undo, Papierkorb statt hartem Löschen, Bestätigung vor Löschen.
- Globale Suche über alle Module.

## Zusammenarbeit
- Claude ist für das gesamte Projekt zuständig (Code, Optik, CSS) und darf frühere Arbeit von Codex ändern oder ersetzen.
- Codex liefert nur noch Grafiken (`assets/**`, siehe `AGENTS.md`). NoFufu kann Grafiken auch direkt an Claude schicken, Claude legt sie ab und pusht sie.
- **Dauerfreigabe von NoFufu:** Claude darf nach grünen Checks (Tests, Clippy, Check‑up) immer direkt nach `main` pushen, ohne nachzufragen.
- Fertige Phasen landen in `main`; GitHub Pages veröffentlicht automatisch unter https://nofufu.github.io/Checko/.
- Der Link zur App steht immer ganz oben in der `README.md` und muss dort bleiben.

## Arbeitsweise
- Arbeite in **kleinen, lauffähigen Schritten**; nach jedem Schritt müssen `cargo test -p checko-core -p checko-pst`, `cargo clippy -p checko-web --target wasm32-unknown-unknown -- -D warnings` und `cargo clippy -p checko-core -p checko-pst -p checko-server --all-targets -- -D warnings` grün sein.
- Schreibe Tests für jede Logik im `core` (vor allem Parser, XP, Wiederholungen).
- Erkläre kurz auf **Deutsch**, was du gemacht hast und wie ich es starte (`trunk serve`).
- Keine Platzhalter‑„TODO“-Implementierungen ohne Hinweis; keine unnötigen Abhängigkeiten.
- Halte dich an den Plan in `docs/PLAN.md`; frage nach, wenn eine Entscheidung offen ist, statt zu raten.
- Commits klein und beschreibend (Conventional Commits).
- **Sparsam arbeiten:** Prüf‑Screenshots nur bei sichtbaren Design‑Änderungen, klein (Ausschnitt/verkleinert), möglichst mehrere Ansichten in einem Bild. Keine Webseiten wiederholt abrufen.
- **Eine Aufgabe = eine Sitzung:** Nach einer erledigten Aufgabe kann NoFufu eine neue Sitzung starten; der Stand steht unten unter „Aktueller Stand“ – dort nach größeren Schritten aktualisieren.

## Check‑up & Bewertungsbogen
- `npm run checkup` (nach `trunk build --release`): klickt alle Kernabläufe am PC und Handy durch, prüft Konsolenfehler, Überbreite, Barrierefreiheit (axe, WCAG AA), Tempo; schreibt `checkup-report/` mit Screenshots und dem visuellen **Bewertungsbogen** `checkup-report/index.html`.
- Läuft bei jedem Push auf `main` in GitHub Actions; schlägt ein Ablauf fehl, wird nicht veröffentlicht. Der Bogen liegt als Artefakt „bewertungsbogen“ am Workflow‑Lauf.
- `/checkup`: Claude führt den Check‑up aus, bewertet (Design‑Note, Stärken, Schwächen, max. 5 Empfehlungen in `review.json`) und schickt **immer** den visuell ausgearbeiteten Bewertungsbogen.
- Neue Funktionen bekommen einen Ablauf in `e2e/checkup.mjs`.

## Skills, die wir nutzen
- `frontend-design` / `impeccable`: bei neuen Seiten und größeren Design‑Änderungen.
- `design:accessibility-review`: nach jeder Phase kurz prüfen (Kontrast, Tastatur, Screenreader).
- `design:ux-copy`: Texte, Leer‑Zustände, Fehlermeldungen.
- `design:design-critique`: wenn NoFufu einen Screenshot zur Bewertung schickt.
- `code-review` und `simplify`: vor dem Merge einer Phase nach `main`.
- `run`: App starten und Screenshots machen.

## Aktueller Stand
- Fertig: Heute‑Dashboard (Hero „Als Nächstes“, Termine heute/Heute zu tun, Fortschritt mit Flächen‑Diagramm, Kategorien‑Halbkreise), Aufgaben (To‑dos und Termine nebeneinander; Eintrag mit Uhrzeit = Termin, umschaltbar), Detail‑Ansicht mit großer Termin‑Karte, Hinzufügen‑Dialog mit allen Optionen (Strg K / Neu / +), Kalender (Monat/Agenda, Doppelklick legt Eintrag an, To‑dos als Chips abhakbar), schlichte Notizen, Einkauf mit Links (Amazon) und Verlauf, Erfolge/Level/Streak.
- Sync über eigenen Server (Render + Neon) läuft; iPhone‑Widget über Scriptable mit selbst‑aktualisierendem Lader (`docs/widget/`), Start‑ und Sperrbildschirm.
- Design: Grouped Sidebar (nach Aceternity) mit Einklapp‑Knopf, Gecko‑App‑Icon und Logo (Gecko als „C“), Hell/Dunkel oben rechts.
- Zurückgestellt: Themes per Level, Maskottchen, native App.
- Erinnerungen: Feld „Erinnerung“ an Aufgaben/Terminen (`remind` Minuten vorher, ganztägig vor 09:00), `core::reminders_between`; im Browser `web/src/notify.rs` (Timer + Service Worker), Web Push vom Server (`server/src/push.rs`, VAPID-Schlüssel in der DB, Planer jede Minute). Kalender-Termine haben eine eigene Detail-Ansicht (`EventDetail`).
- Phase 7 fertig: `.ics`-Import (`core/ics.rs`), Backup (`components/data_tools.rs`), Barrierefreiheit 0 Verstöße, Kategorien verwalten (`core/categories.rs`, Stil/Emoji/Farbe im `Profile.category_styles`, UI `components/categories.rs` in den Einstellungen), Fokus-Modus (`Profile.focus_mode`, blendet Level/Streak/Erfolge/Konfetti/XP aus).
- Phase 8.3 fertig: Outlook‑Kalender‑Abo – `core/ics_export.rs` (`write_ics`, Europe/Berlin), Server `POST /api/feed` (Token, Tabelle `feeds`) + `GET /api/feed/<token>.ics`, Einstellungen „In Outlook anzeigen“. Offen in Phase 8: optional Graph API.
- Phase 9 begonnen: ✅ Geplant‑Ansicht (`core/planned.rs`, Tab „Geplant“ in Aufgaben, `?ansicht=geplant`). ✅ Mein Tag (`core/my_day.rs`, `Task.my_day`, Tab „Mein Tag“ mit Vorschlägen, `?ansicht=meintag`, Knopf in der Detail‑Ansicht). ✅ Eigene Reihenfolge per Ziehen (`Task.order`, `core::move_task`/`sort_manual`, `web/src/components/sortable.rs`: Maus zieht die Zeile, am Handy der Griff, Pfeiltasten am Griff; gilt für „To-dos“ in Offen und für Mein Tag; neue Aufgaben stehen oben, verschobene folgen). ✅ Wiederholung mit bestimmten Wochentagen (`Recurrence.weekdays` als Bitmaske, `core/calendar.rs`, Import/Export `BYDAY`; UI `components/repeat_picker.rs` mit Toggle Group aus Rust/UI in `components/ui/`, in Dialog und Detail‑Ansicht). Rust/UI: `ui add <name>` braucht `leptos.rust-ui.com` in der Umgebung; Chips bewusst nicht übernommen (eigene `.chip`). Offen: weitere flexible Wiederholungen (z. B. „2. Dienstag im Monat“), Erinnerungen ausbauen.
- Erinnerungen ausgebaut (Phase 9): mehrere pro Aufgabe/Termin (`remind` + `remind_more`, `core::all_reminds`/`split_reminds`/`remind_label`, Schlüssel der ersten bleibt gleich), Auswahl als Chips mit Popover und eigener Zeit (`components/remind_picker.rs`); Karte bei fälliger Erinnerung mit „Erledigt“ und Menü „Später“ (10 Min., 1 Std., morgen früh; `components/reminder_cards.rs`, `notify::snooze`, Später gilt nur bei geöffnetem Checko) sowie Knöpfe „Erledigt“/„10 Min. später“ an der System‑Benachrichtigung (`sw.js` → App). Eigene Rust/UI‑Bausteine in `components/ui/`: `popover.rs`, `alert_dialog.rs` (Bestätigung vor Löschen: Aufgabe, Termin, endgültig löschen, Papierkorb leeren; andere `confirm()`‑Stellen noch offen). Offen: Tooltip/Tabs/Data Table → Phase 10.
- Outlook‑`.pst` importieren: Crate `crates/pst` (outlook-pst, liest Termine inkl. benannter Felder, Ort, Wiederholung) → `merge_ics`; im Browser, Datei verlässt das Gerät nicht.
- Kategorien: neu anlegen ohne Aufgabe (Seitenleiste „Neue Kategorie“, Einstellungen), Überkategorien (`Profile.category_groups`, `CategoryStyle.parent`, aufklappbar in der Seitenleiste). Importierte Kalender entfernen (`core/imports.rs`, `Event.source_name`). Level & Erfolge als Dialog per Klick auf die XP‑Leiste. Fortschritt als Heatmap (`core/heatmap.rs`, 26 Wochen, Tooltip). Kalender: Maus über mehrere Tage ziehen → Serientermin (`quick_add_until`). Kategorien per Drag & Drop in/aus Überkategorien (Seitenleiste).
- Design zuletzt: Glow‑Rand (umlaufender Verlauf) beim Hover/Auswahl in Seitenleiste und Aufgaben, schlichte einfarbige Dringlichkeitspunkte (normal = grau), kein grüner Auswahlbalken.
- Erinnerungen: am iPhone (Home‑Bildschirm‑App) funktioniert Push. Am **Arbeits‑PC offen**: „Test über den Server“ bleibt hängen, Erinnerungen kommen nicht – **zurückgestellt** (NoFufu: „erstmal beiseite“). Server hält sich selbst wach (`RENDER_EXTERNAL_URL`), Tests: „Test in 1/2 Min.“, `POST /api/push/test?in=`.
- Bereiche & Alle: Aufgaben „Offen“ in Spalten je Bereich (Standard Privat | Arbeit, `core/spaces.rs`, `Profile.spaces`/`space_of`, Einstellungen „Bereiche“), Termine darunter. Tab/Seitenleiste „Alle“ gruppiert nach Überkategorie (`group_by_top`). Filter oben zeigt nur Überkategorien + Kategorien ohne Gruppe (`Profile.task_matches`), Klick auf Überkategorie in der Seitenleiste filtert. Seitenleiste: Mein Tag/Alle/Geplant unter Aufgaben, Einträge abschaltbar (`Profile.nav_hidden`). Symbol/Farbe per Auswahl wie in To Do (`StylePicker`, auch für Überkategorien).
- Heute: Kategorien‑Halbkreise entfernt; Fortschritt „Variante C“: Tagesziel‑Ring (`Profile.daily_goal`, Standard 5, Einstellungen „Tagesziel“; Klasse `goal-ring`, nicht `ring` – Tailwind!) + Raster der letzten 5 Wochen (7 Spalten, Stufen 0–5) + Streak‑Badge. „Alle“ kompakt (Titel + Infos in einer Zeile). Glow‑Rand per `border` + Maske (gleich dick in den Ecken). Kategorie‑Darstellung wählbar: Kachel / Nur Emoji / Farbpunkt (`Profile.category_look`, Einstellungen → Kategorien).
- Offen/Ideen: Kategorie‑Icons im Checko‑Stil (NoFufu erstellt Bilder per Prompt), Phase 9 (flexible Wiederholungen, Reihenfolge per Ziehen).
- Navigation vereinfacht: „Mein Tag“ steckt jetzt in „Heute“ (`today_tasks` enthält Mein‑Tag‑Aufgaben, Knopf „Zu Heute hinzufügen“, Panel „Bald fällig“); „Geplant“ nur noch als Tab in Aufgaben; Seitenleiste in eigener Reihenfolge (`Profile.nav_order`, `core/nav.rs`, Einstellungen mit ↑↓). Heute: Schalter Privat/Arbeit (Toggle Group) statt Kategorie‑Leiste, neuer Kopf‑Block mit Haken am „Als Nächstes“; Termine pro Vorkommen abhakbar (`Event.done_dates`, `Store::toggle_event_done`).
- Kategorien‑Seitenleiste mit Rust/UI‑Bausteinen: „Neue Kategorie“ als Popover (Name + Emoji), ⋯‑Menü je Kategorie (Umbenennen, Symbol und Farbe via `StyleGrid`, Löschen mit Alert Dialog), Tooltip am Pin (`components/ui/tooltip.rs`). Drag & Drop und Überkategorien blieben unverändert; Datenmodell unverändert.
- Arbeit/Privat überall: globaler Schalter oben (`components/space_switch.rs`, `Store.space`, `Store::in_space`/`category_in_space`/`space_tops`) filtert Seitenleiste, Aufgaben, Kalender, Heute. „Alle“ (Tab und Seitenleiste) ist weg, Aufgaben „Offen“ ist eine Liste des Bereichs + Termine. Jede Kategorie kann Übergruppe werden (`set_category_parent` stuft sie bei Bedarf auf, z. B. IHK unter Arbeit); ⋯‑Menü „Zuordnen zu …“ (auch neue Übergruppe), „Neue Kategorie“ mit „Gehört zu“. Seitenleisten‑Kategorien als Karten‑Zeilen mit Farb‑Chips und Baum‑Linien.
- **Nächstes: Phasenplan in `docs/PLAN.md` (Abschnitt 5, „Neuer Plan“).** Checko ist für NoFufu persönlich; Schwerpunkt: Arbeit (Outlook/To Do) und Zuhause an einem Ort. Reihenfolge: ~~7~~ ✅ → 8 Arbeit ↔ Zuhause → 9 Planen wie in To Do → 10 Kalender komplett → 11 Komfort → 12 KI.
- Technik‑Protokoll (nur Bereich „Arbeit“): `core/tech.rs` (`TechEntry`, `tech_recent`, Räume in `Profile.tech_rooms`, Startliste `DEFAULT_ROOMS`), Seite `pages/tech.rs` (`/technik`, Raum wählen + Text, Datum automatisch, letzte Einträge, Räume bearbeiten), Sync als Art `tech` (Server `KINDS`). Gewählter Bereich jetzt global in `Store.space`/`Store::in_work()` (vorher nur in Heute); Seitenleisten‑Link „Technik“ nur in Arbeit. Noch nicht im Backup.
- Ruhiger Look (ohne „KI-Optik“): Glow-Rand, Farbbalken, Farb-Kachel-Zeilen und Zähler-Badges sind weg. Seitenleiste und Aufgaben sind flache Zeilen mit dezentem Hover, Kategorie-Symbole größer ohne Kachel, Zähler als graue Zahl (Override-Block am Ende von `input.css`).
- Termin ↔ Aufgabe umwandeln: `core/convert.rs` (`task_to_event`, `event_to_task`, getestet), `Store::task_to_event`/`event_to_task`, Knöpfe „In Termin/Aufgabe umwandeln“ im Fuß der Detail‑Ansichten. Es entsteht ein neues Objekt (neue ID), das alte wird entfernt (Aufgabe: endgültig mit Tombstone, Termin: Soft‑Delete) → synct ohne Duplikat. Bleibt: Titel, Datum, Uhrzeit, Kategorie, Notizen, Wiederholung, Erinnerungen; Schritte wandern als Liste in die Notizen. Geht verloren: Priorität, weitere Tags, „Heute“‑Marke, Verlauf. Erledigt: Aufgabe→Termin wird am Tag abgehakt; einzelner abgehakter Termin→erledigte Aufgabe (ohne XP); Serientermin→Serien‑Aufgabe ab dem nächsten offenen Vorkommen. Ablauf in `e2e/checkup.mjs` (lokal nicht gelaufen, nur CI).
- Verlässlichkeit: Datei‑Backup enthält jetzt auch Technik‑Einträge (`Backup.tech`, alte Backups ohne bleiben lesbar); roter Hinweis‑Balken `SyncBanner` (`components/topbar.rs`) mit „Nochmal versuchen“, wenn der Sync fehlschlägt. Offen: Backup auf dem Server.
- Workflow‑Vereinfachung (wie To Do): Heute‑Kopf kompakt und flach (nur „Als Nächstes“, kein 14‑Tage‑Streifen, keine Farbverläufe); „Demnächst“ und „Bald fällig“ sind ein Block (`Soon` in `pages/today.rs`) mit echtem Datum (`time::date_label`, z. B. „Fr, 4.12.“). Arbeit = blau (`--blue`, `--blue-strong`), Privat = grün. Hell/Dunkel ist ein Knopf (`.theme-toggle`, Symbol morpht). Kategorie‑Auswahl (`Store::category_choices`, `CategoryOptions`): nur aktueller Bereich, Überkategorie wählbar, Unterkategorien eingerückt. Eingabefelder (Kategorie/Schritt/Überkategorie/Bereiche) übernehmen beim Verlassen (`on:blur`). Ablauf „Hell/Dunkel“ in `e2e/checkup.mjs` angepasst (lokal nicht gelaufen, nur CI).
- Versionsanzeige: zählt hoch statt Hash (`crates/web/build.rs`): Commits auf dem Hauptpfad (`rev-list --count --first-parent`) + 2585 → „VC636“, nach VC999 kommt VD000. Der Hash steckt nur noch im Link/Tooltip. `pages.yml` holt dafür die volle Historie (`fetch-depth: 0`).
- Handy-Simulation: `npm run screens` (nach `trunk build`) → `e2e/screens.mjs` macht Screenshots in `screens/` (iPhone 15, iPhone SE, PC; hell/dunkel; Privat/Arbeit; Heute, Aufgaben, Kalender, Notizen, Einkauf; Handy-Heute auch ganz unten) und meldet Überbreite. Chromium mit iPhone-Emulation (`SCREENS_ENGINE=webkit` für Safari, falls installiert). Immer vor dem Merge bei Layout-Änderungen ansehen. In CI als Artefakt „screenshots“. Handy-Reparatur (PR 12 hatte Tab-Leiste/„Als Nächstes“ verzogen) steht am Ende von `input.css`.
- Server-Backup (Verlässlichkeit): `crates/server/src/backup.rs`, Tabelle `backups` (Schnappschuss aller lebenden Datensätze als JSONB). Täglich automatisch (Prüfung stündlich, 14 Tage), „Jetzt sichern“ von Hand, Wiederherstellen schreibt alle Datensätze als frische Änderung zurück (alle Geräte ziehen sie beim Sync) und legt vorher „Vor Wiederherstellung“ an (von Hand + vor Wiederherstellung: die neuesten 5). API: `GET/POST /api/backups`, `POST /api/backups/{id}/restore`. UI: Einstellungen „Sicherungen auf dem Server“ (`ServerBackups`). Lokal gegen echtes Postgres getestet; kein e2e-Ablauf (CI hat keinen Server).
- Erinnerungen am Arbeits-PC (Fallback, Ursache = vermutlich Firmennetz sperrt den Push-Dienst, von hier nicht prüfbar): Checko merkt sich die letzte Öffnung (`checko.lastseen.v1`) und zeigt beim Start verpasste Erinnerungen der letzten 12 Std. als Karten (`notify::start`). Der Outlook‑Abo‑Feed enthält jetzt `VALARM` je Erinnerung (`core/ics_export.rs`, ganztägig relativ zu 09:00); ob Outlook sie für abonnierte Kalender auslöst, ist unbestätigt. Hinweistext in Einstellungen → Erinnerungen.
- Phase 10 (Kalender komplett): Tabs Monat | Woche | Tag | Agenda. Zeitraster in `pages/calendar_time.rs` (`TimeGrid`), reine Logik in `core/timeline.rs` (`week_days`, `layout_overlaps` für nebeneinander liegende Überschneidungen, `snap_time`). Termine als Blöcke, Einträge ohne Uhrzeit in der Zeile „Ganztag“, rote Jetzt‑Linie. Verschieben per Pointer‑Events: Maus einfach ziehen, am Handy ~0,35 s halten und dann ziehen (Raster 15 Min., `Store::move_to_slot`, Termine behalten ihre Länge). Leere Stelle: Doppelklick (Maus) bzw. Tipp (Handy) öffnet „Hinzufügen“ mit Datum + Uhrzeit (`Store.quick_add_time`). Ablauf in `e2e/checkup.mjs` (lokal gelaufen: 25/25, 0 Verstöße). Am echten Handy noch nicht getestet; Größe ändern (unten ziehen) fehlt.
- Offline und Updates (PWA): `sw.js` v2 legt beim Installieren die ganze App ab (Seite, JS, wasm, CSS – Start ohne Netz klappt schon nach dem ersten Besuch), danach „Netz zuerst“, bei langsamem Netz (>4 s) oder ohne Netz die Kopie; alte App-Dateien werden aufgeräumt; `/api/` wird nie gespeichert. `components/status_banner.rs`: grauer Hinweis „Du bist offline“ (der rote Sync-Fehler erscheint dann nicht) und „Neue Version von Checko ist da – Neu laden“ (vergleicht den wasm-Dateinamen der laufenden Seite mit dem der Server-Seite; nach 20 s, beim Zurückkehren und alle 30 Min.). Ablauf „Offline“ in `e2e/checkup.mjs` (lokal 26/26 grün). Schriftart (Google Fonts) fehlt offline, es greift die Systemschrift.
