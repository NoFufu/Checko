//! Setzt beim Build den Commit-Hash, die Versionsnummer und das Build-Datum (für die Versionsanzeige).
use std::process::Command;

fn main() {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let hash = std::env::var("GITHUB_SHA")
        .ok()
        .map(|s| s.chars().take(7).collect::<String>())
        .or_else(|| git(&["rev-parse", "--short=7", "HEAD"]))
        .unwrap_or_else(|| "dev".into());
    // Hochzählende Version: Anzahl der Commits auf dem Hauptpfad + fester Versatz.
    // 2636 = „VC636“ (C = 3. Buchstabe, 636). Nach 999 wechselt der Buchstabe: VC999 → VD000.
    let version = git(&["rev-list", "--count", "--first-parent", "HEAD"])
        .and_then(|n| n.parse::<u32>().ok())
        .map(|n| {
            let total = n + 2585;
            let letter = char::from_u32('A' as u32 + total / 1000).unwrap_or('?');
            format!("V{letter}{:03}", total % 1000)
        })
        .unwrap_or_else(|| "dev".into());
    let date = Command::new("date")
        .args(["-u", "+%d.%m.%Y %H:%M"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=CHECKO_COMMIT={hash}");
    println!("cargo:rustc-env=CHECKO_VERSION={version}");
    println!("cargo:rustc-env=CHECKO_BUILD_DATE={date} UTC");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
}
