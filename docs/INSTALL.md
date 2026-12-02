# Checko als Programm installieren

**Empfehlung: Checko bleibt eine installierbare Web-App (PWA).** Eine eigene Programmdatei (Tauri) lohnt sich jetzt nicht.

| | PWA (jetzt) | Tauri-App (später, falls nötig) |
|---|---|---|
| Windows | Edge/Chrome → „Checko installieren“. Eigenes Fenster, Taskbar-Symbol, Autostart möglich, aktualisiert sich selbst | `.exe`/`.msi` bauen und verteilen; auf dem Firmen-PC oft durch die IT blockiert |
| iPhone | Safari → Teilen → „Zum Home-Bildschirm“ (läuft schon so) | Braucht einen Mac mit Xcode und ein Apple-Entwicklerkonto (99 $/Jahr), neue Version jedes Mal über TestFlight/App Store |
| Android | Chrome → „App installieren“ | APK bauen |
| Offline | Ja (seit Phase 10: App wird beim ersten Besuch gespeichert) | Ja |
| Erinnerungen | Web Push (Firmennetz kann sie sperren) | Echte System-Benachrichtigungen ohne Push-Dienst – der einzige echte Vorteil |
| Aufwand | Fertig | Mittel bis groß, dazu laufende Pflege je System |

Wann Tauri sinnvoll wird: wenn am Arbeits-PC der Push-Dienst dauerhaft gesperrt bleibt und Erinnerungen dort wichtig sind. Dann wäre eine Windows-Version (WebView2) mit lokalen Benachrichtigungen der nächste Schritt. Der Code ist dafür vorbereitet (`core` ohne Web-Abhängigkeiten).

## Windows (Edge oder Chrome)
1. https://nofufu.github.io/Checko/ öffnen.
2. Einstellungen → „Als Programm installieren“ → **Checko installieren** (oder in der Adressleiste das Installieren-Symbol).
3. Optional: Edge → `edge://apps` → Checko → „Beim Anmelden starten“.

Geht die Installation am Firmen-PC nicht, hat die IT sie gesperrt. Dann bleibt Checko ein normaler Browser-Tab (Lesezeichen setzen).

## iPhone
Safari → Teilen → **Zum Home-Bildschirm**. Nur so funktionieren Erinnerungen (Push) auf dem iPhone.
