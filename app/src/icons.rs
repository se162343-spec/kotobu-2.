//! Kotobu's line icons (1.75 stroke, round caps), the same set as the Window Seat boards.
use leptos::prelude::*;

fn path(name: &str) -> &'static str {
    match name {
        "today" => r#"<path d="M3 17h18M6.5 13.5a5.5 5.5 0 0 1 11 0M12 4v2M4.6 7.6 6 9M19.4 7.6 18 9M8 20.5h8"/>"#,
        "learn" => r#"<circle cx="6" cy="18" r="2"/><circle cx="18" cy="6" r="2"/><path d="M8 18h6a3 3 0 0 0 0-6h-4a3 3 0 0 1 0-6h6"/>"#,
        "review" => r#"<rect x="8" y="4" width="12" height="15" rx="2.5"/><path d="M4.5 8v9.5A2.5 2.5 0 0 0 7 20h8"/>"#,
        "read" => r#"<path d="M12 6.5C10 5 7 4.5 4 5v13c3-.5 6 0 8 1.5 2-1.5 5-2 8-1.5V5c-3-.5-6 0-8 1.5zM12 6.5v13"/>"#,
        "play" => r#"<rect x="3" y="7" width="18" height="10" rx="5"/><path d="M8 10.5v3M6.5 12h3M15.5 11h.01M17.5 13h.01"/>"#,
        "flame" => r#"<path d="M12 3c.5 3 5 5 5 10a5 5 0 0 1-10 0c0-2 .9-3.3 2-4.3.2 1.3.8 2 1.5 2.3C10.3 8 10.5 5.2 12 3z"/>"#,
        "user" => r#"<circle cx="12" cy="8.5" r="3.5"/><path d="M5 20c.8-3.5 3.5-5.5 7-5.5s6.2 2 7 5.5"/>"#,
        "check" => r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#,
        "arrow" => r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#,
        "close" => r#"<path d="M6 6l12 12M18 6 6 18"/>"#,
        "prev" => r#"<path d="M15 6l-6 6 6 6"/>"#,
        "next" => r#"<path d="M9 6l6 6-6 6"/>"#,
        "settings" => r#"<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>"#,
        "sound" => r#"<path d="M4 9.5v5h3.5L12 18V6L7.5 9.5zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>"#,
        "pause" => r#"<path d="M9 6v12M15 6v12"/>"#,
        "snow" => r#"<path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9M9.5 4.5 12 7l2.5-2.5M9.5 19.5 12 17l2.5 2.5"/>"#,
        "chart" => r#"<path d="M4 20h16M7 16v-5M12 16V6M17 16v-8"/>"#,
        "seal" => r#"<circle cx="12" cy="10" r="6"/><path d="M8.5 15 7 21l5-2.5 5 2.5-1.5-6M9.5 10l2 2 3.5-3.5"/>"#,
        "flag" => r#"<path d="M6 21V4M6 5h11l-2.5 4 2.5 4H6"/>"#,
        "cards" => {
            r#"<rect x="3.5" y="6" width="9" height="13" rx="2" transform="rotate(-8 8 12.5)"/><rect x="11.5" y="5" width="9" height="13" rx="2" transform="rotate(8 16 11.5)"/>"#
        }
        "tiles" => {
            r#"<rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.5"/>"#
        }
        "train" => {
            r#"<rect x="5" y="3.5" width="14" height="13" rx="3"/><path d="M5 10.5h14M8.5 20l1.5-3.5M15.5 20 14 16.5M9 13.5h.01M15 13.5h.01"/>"#
        }
        "match" => r#"<path d="M4 8h6M14 8h6M4 16h6M14 16h6M10 8c3 0 1 8 4 8M10 16c3 0 1-8 4-8"/>"#,
        "quiz" => r#"<circle cx="12" cy="12" r="8.5"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .9-1 1.7M12 16.5h.01"/>"#,
        _ => r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11"/>"#, // book
    }
}

pub fn icon(name: &'static str) -> impl IntoView {
    view! { <svg class="i" viewBox="0 0 24 24" aria-hidden="true" inner_html=path(name)></svg> }
}

/// The living streak flame (1.0's): an outline that sways, a core that breathes, a tip that
/// lifts off. `lit` once today counts; `big` adds the glow and embers of the Streak page.
pub fn flame(lit: bool, big: bool) -> impl IntoView {
    let embers = if big {
        r#"<circle class="em" cx="10" cy="14" r="1.1" style="--x:-7px"/><circle class="em" cx="13" cy="13" r="0.9" style="--x:6px;animation-delay:.9s"/><circle class="em" cx="12" cy="15" r="1" style="--x:2px;animation-delay:1.7s"/>"#
    } else {
        ""
    };
    let svg = format!(
        r#"<path class="o" d="M12 3c.5 3 5 5 5 10a5 5 0 0 1-10 0c0-2 .9-3.3 2-4.3.2 1.3.8 2 1.5 2.3C10.3 8 10.5 5.2 12 3z"/><path class="c" d="M12 10.5c.4 1.6 2.6 2.6 2.6 5a2.6 2.6 0 0 1-5.2 0c0-1 .5-1.7 1-2.2.2.6.5 1 .9 1.1-.1-1.5.2-2.8.7-3.9z"/><ellipse class="t" cx="12" cy="4" rx="1.3" ry="1.8"/>{embers}"#
    );
    view! { <span class="kf" class:lit=lit class:big=big aria-hidden="true"><svg viewBox="0 0 24 24" inner_html=svg></svg></span> }
}
