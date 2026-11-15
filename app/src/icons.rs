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
        _ => r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11"/>"#, // book
    }
}

pub fn icon(name: &'static str) -> impl IntoView {
    view! { <svg class="i" viewBox="0 0 24 24" aria-hidden="true" inner_html=path(name)></svg> }
}
