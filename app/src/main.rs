//! Kotobu 2.0's screens. The same build runs in the Tauri shell and in a plain browser.
mod data;
mod icons;
mod map;
mod screens;

use std::sync::Arc;

use leptos::prelude::*;

use data::{fetch_json, Art, Level, Saved};
use icons::icon;
use screens::{LangSwitch, Learn, LessonPreview, Settings, Soon, Today};

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Today,
    Learn,
    Review,
    Read,
    Play,
    Settings,
    Lesson(String),
}

#[derive(Clone, Copy)]
pub struct Ctx {
    pub saved: RwSignal<Saved>,
    pub view: RwSignal<View>,
    pub levels: RwSignal<Option<Arc<Vec<Level>>>>,
    /// the window's width, for the phone and PC layouts
    pub vw: RwSignal<f64>,
}

const TABS: [(View, &str, &str); 5] = [
    (View::Today, "today", "Today"),
    (View::Learn, "learn", "Learn"),
    (View::Review, "review", "Review"),
    (View::Read, "read", "Read"),
    (View::Play, "play", "Play"),
];

fn width() -> f64 {
    window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(390.0)
}

#[component]
fn App() -> impl IntoView {
    let ctx = Ctx {
        saved: RwSignal::new(Saved::load()),
        view: RwSignal::new(View::Today),
        levels: RwSignal::new(None),
        vw: RwSignal::new(width()),
    };
    provide_context(ctx);
    provide_context(StoredValue::new(Art::load()));
    let _ = window_event_listener(leptos::ev::resize, move |_| ctx.vw.set(width()));

    // save, and let the page's tokens follow the palette, theme and language
    Effect::new(move |_| {
        ctx.saved.with(|s| {
            s.save();
            if let Some(el) = document().document_element() {
                let _ = el.set_attribute("data-palette", &s.palette);
                let _ = el.set_attribute("data-theme", &s.theme);
                let _ = el.set_attribute("data-lang", &s.lang);
            }
        })
    });

    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    Effect::new(move |_| {
        let l = lang.get();
        ctx.levels.set(None);
        leptos::task::spawn_local(async move {
            match fetch_json::<Vec<Level>>(&format!("assets/content/{l}/levels.json")).await {
                Ok(v) if lang.get_untracked() == l => ctx.levels.set(Some(Arc::new(v))),
                Ok(_) => {}
                Err(e) => leptos::logging::error!("{e}"),
            }
        });
    });
    Effect::new(move |_| {
        ctx.view.track();
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });

    let go = move |v: View| move |_| ctx.view.set(v.clone());
    let current = move |v: &View| {
        let v = v.clone();
        move || (ctx.view.get() == v).then_some("page")
    };
    let screen = move || {
        match ctx.view.get() {
        View::Today => view! { <Today/> }.into_any(),
        View::Learn => view! { <Learn/> }.into_any(),
        View::Review => view! { <Soon title="Review" line="Your cards come back here on the right day. This opens in the next build, with the lesson screens." art_n=1/> }.into_any(),
        View::Read => view! { <Soon title="Read" line="Short stories made only from words you know. They arrive in a later build." art_n=3/> }.into_any(),
        View::Play => view! { <Soon title="Play" line="Quick games for the words you're learning. They arrive in a later build." art_n=4/> }.into_any(),
        View::Settings => view! { <Settings/> }.into_any(),
        View::Lesson(id) => view! { <LessonPreview id=id/> }.into_any(),
    }
    };

    view! {
        <div class="shell">
            <aside class="side">
                <p class="brand t">"Kotobu"</p>
                <LangSwitch/>
                <nav aria-label="Tabs">
                    {TABS.iter().map(|(v, ic, label)| view! {
                        <button class="nav" aria-current=current(v) on:click=go(v.clone())>{icon(ic)}{*label}</button>
                    }).collect_view()}
                </nav>
                <div class="grow"></div>
                <div class="foot">
                    <span class="nav">{icon("flame")}<span><strong>{move || ctx.saved.with(|s| s.progress.streak.current(data::today()))}</strong>" day streak"</span></span>
                    <button class="nav" aria-current=current(&View::Settings) on:click=go(View::Settings)>{icon("settings")}"Settings"</button>
                </div>
            </aside>
            <main class="app">{screen}</main>
        </div>
        <div class="tabfade" aria-hidden="true"></div>
        <nav class="tabs" aria-label="Tabs">
            {TABS.iter().map(|(v, ic, label)| view! {
                <button class="tab" aria-current=current(v) aria-label=*label on:click=go(v.clone())>{icon(ic)}<span class="lbl">{*label}</span></button>
            }).collect_view()}
        </nav>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
