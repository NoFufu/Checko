//! Small shared display helpers (colours and labels).

use checko_core::Priority;
use leptos::prelude::*;

/// Colour for a category dot. Default areas have fixed colours, custom ones
/// get a stable colour from a small palette.
pub fn area_color(area: &str) -> String {
    if let Some(c) = own_style(area).and_then(|s| s.color) {
        return c;
    }
    default_area_color(area).to_string()
}

/// The user's own style for a category (reactive when read inside a view).
fn own_style(name: &str) -> Option<checko_core::CategoryStyle> {
    use_context::<crate::store::Store>()?
        .profile
        .with(|p| p.category_style(name).cloned())
}

/// Colour without the user's own choice.
pub fn default_area_color(area: &str) -> &'static str {
    const PALETTE: [&str; 6] = [
        "#6fa8dc", "#e6a23c", "#d17fb0", "#5bb5a2", "#c9a227", "#8e9aaf",
    ];
    match area {
        "Arbeit" => "var(--blue)",
        "Privat" => "var(--green)",
        "Gesundheit" => "var(--peach)",
        _ => {
            let h = area
                .to_lowercase()
                .bytes()
                .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
            PALETTE[(h % PALETTE.len() as u32) as usize]
        }
    }
}

pub fn priority_name(p: Priority) -> &'static str {
    match p {
        Priority::P1 => "Dringend",
        Priority::P2 => "Hoch",
        Priority::P3 => "Mittel",
        Priority::P4 => "Normal",
        Priority::P5 => "Kein Druck",
    }
}

/// CSS class for the urgency dot.
pub fn priority_class(p: Priority) -> &'static str {
    match p {
        Priority::P1 => "urgency urgency-1",
        Priority::P2 => "urgency urgency-2",
        Priority::P3 => "urgency urgency-3",
        Priority::P4 => "urgency urgency-4",
        Priority::P5 => "urgency urgency-5",
    }
}

/// Icon of a category as a view: an Ionicon (own choice `i:<key>` or the
/// default for the name), an old emoji mapped to its Ionicon, or plain text.
pub fn category_icon(name: &str) -> AnyView {
    let value = own_style(name)
        .and_then(|s| s.emoji)
        .unwrap_or_else(|| default_category_icon(name));
    render_icon(&value)
}

/// Draw a stored icon value (see `category_icon`).
pub fn render_icon(value: &str) -> AnyView {
    let key = value
        .strip_prefix("i:")
        .or_else(|| crate::ionicons::key_for_emoji(value));
    match key.and_then(crate::ionicons::svg) {
        Some(inner) => view! {
            <svg class="ion" viewBox="0 0 512 512" aria-hidden="true" inner_html=inner></svg>
        }
        .into_any(),
        None => value.to_string().into_any(),
    }
}

/// Icon value without the user's own choice (`i:<key>`, or the first letter).
pub fn default_category_icon(name: &str) -> String {
    let n = name.to_lowercase();
    let pick = [
        (["arbeit", "job", "büro"].as_slice(), "work"),
        (&["privat", "zuhause", "home"], "home"),
        (&["gesundheit", "wellness"], "heart"),
        (&["arzt", "zahnarzt", "medizin", "termine arzt"], "doctor"),
        (&["bad", "badezimmer"], "bath"),
        (&["küche", "kochen", "essen", "rezept"], "kitchen"),
        (&["wohnzimmer", "schlafzimmer"], "living"),
        (&["balkon", "garten", "pflanzen"], "plant"),
        (&["einkauf", "einkaufen", "shopping"], "shop"),
        (&["auto", "auto & co"], "car"),
        (&["fahrrad"], "bike"),
        (&["sport", "fitness", "training"], "sport"),
        (&["haushalt", "putzen", "wohnung"], "clean"),
        (&["schule", "uni", "lernen", "studium", "ihk"], "school"),
        (&["finanzen", "geld", "steuer", "steuern"], "money"),
        (&["rechnung", "rechnungen"], "receipt"),
        (&["urlaub", "reise", "reisen"], "travel"),
        (&["familie", "kinder"], "people"),
        (&["geburtstag", "geschenke", "geschenk"], "gift"),
        (&["projekt", "projekte", "ideen", "idee"], "idea"),
        (&["zugänge", "zugang", "passwörter", "login"], "key"),
        (&["technik", "computer", "pc"], "computer"),
        (&["sonstiges", "allgemein"], "folder"),
        (&["freizeit", "hobby", "hobbys", "spiele"], "game"),
        (&["musik"], "music"),
        (&["haustier", "haustiere", "tiere"], "pet"),
        (&["mail", "mails", "post"], "mail"),
        (&["termine"], "calendar"),
    ];
    for (names, icon) in pick {
        if names.contains(&n.as_str()) {
            return format!("i:{icon}");
        }
    }
    "i:tag".to_string()
}

/// True on devices with a mouse/trackpad. Drag & drop is only enabled there,
/// because on touch screens it gets in the way of tapping.
pub fn fine_pointer() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(pointer: fine)").ok().flatten())
        .is_some_and(|m| m.matches())
}

/// Medal image for an achievement (graphics in assets/achievements/fade/).
pub fn achievement_icon(id: &str) -> String {
    let file = match id {
        "first-task" => "erster-haken",
        "ten-tasks" => "in-fahrt",
        "fifty-tasks" => "profi",
        "urgent" => "feuerwehr",
        "on-time-5" => "puenktlich",
        "early-bird" => "fruehaufsteher",
        "streak-3" => "dranbleiben",
        "streak-7" => "eine-woche-stark",
        "level-5" => "level-5",
        "organizer" => "ordnung-muss-sein",
        "shopper" => "einkaufsheld",
        "writer" => "notizbuch",
        _ => "erster-haken",
    };
    crate::asset(&format!("achievements/fade/{file}.svg"))
}
