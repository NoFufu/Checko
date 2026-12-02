use leptos::prelude::*;

use crate::asset;

/// The TuuDoo logo (mark + wordmark). Two versions: dark letters for the light
/// theme and light letters for the dark theme (CSS shows the right one).
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <span class="wordmark" role="img" aria-label="TuuDoo">
            <img class="logo-for-light" src=asset("brand/tuudoo-light.svg") alt="" width="1060" height="400" />
            <img class="logo-for-dark" src=asset("brand/tuudoo-dark.svg") alt="" width="1060" height="400" />
        </span>
    }
}
