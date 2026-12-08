//! Small pieces every screen shares.
use std::sync::Arc;

use kotobu_core::lang::{japanese, korean};
use kotobu_core::Rng;
use leptos::prelude::*;
use serde::de::DeserializeOwned;

use crate::audio;
use crate::data::{fetch_json, now_ms, t, Saved};
use crate::icons::icon;
use crate::Ctx;

pub fn rng() -> Rng {
    // the clock, not std's (there is none in a browser)
    Rng::seeded(now_ms() as u32 ^ (js_sys::Math::random() * 4e9) as u32)
}

thread_local! {
    /// Beta 16: when the last multiple-choice answer was picked (ms), so a lesson can tell a fast answer
    static PICKED_AT: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// When the last multiple-choice answer was picked (js time, ms).
/// Beta 18: the moment an answer was checked (for the lesson's timing).
pub fn mark_picked() {
    PICKED_AT.with(|c| c.set(js_sys::Date::now()));
}

pub fn picked_at() -> f64 {
    PICKED_AT.with(|c| c.get())
}

/// Beta 16: a word's strength as five dots, the same everywhere (cards, lessons, games, Library).
#[component]
pub fn Dots(n: u8, #[prop(optional)] label: bool) -> impl IntoView {
    let n = n.clamp(1, 5);
    view! {
        <span class="dots5" class:m={n == 5} role="img" aria-label=format!("{} · {}/5", crate::data::stage_name(n), n)>
            {(1..=5u8).map(|k| view! { <i class:f={k <= n}></i> }).collect_view()}
            {label.then(|| view! { <span class="dl">{crate::data::stage_name(n)}</span> })}
        </span>
    }
}

pub fn shuffled<T>(mut v: Vec<T>) -> Vec<T> {
    rng().shuffle(&mut v);
    v
}

/// Fetch a content file once; `None` while it loads.
pub fn load<T: DeserializeOwned + Send + Sync + 'static>(url: String) -> RwSignal<Option<Result<Arc<T>, String>>> {
    // a file read once stays in memory, so coming back to a screen draws it at once, with no "loading" moment
    if let Some(v) = LOADED.with(|m| m.borrow().get(&url).cloned()).and_then(|v| v.downcast::<T>().ok()) {
        return RwSignal::new(Some(Ok(v)));
    }
    let sig = RwSignal::new(None);
    leptos::task::spawn_local(async move {
        let got = fetch_json::<T>(&url).await.map(Arc::new);
        if let Ok(v) = &got {
            LOADED.with(|m| m.borrow_mut().insert(url, v.clone() as Arc<dyn std::any::Any + Send + Sync>));
        }
        sig.set(Some(got))
    });
    sig
}

thread_local! {
    static LOADED: std::cell::RefCell<std::collections::HashMap<String, Arc<dyn std::any::Any + Send + Sync>>> = Default::default();
}

pub fn loading() -> AnyView {
    view! { <div class="loading" role="status">{t("Getting the line ready…")}</div> }.into_any()
}

pub fn failed(e: &str) -> AnyView {
    // always a way out: some screens hide the tabs
    let ctx = expect_context::<crate::Ctx>();
    view! {
        <div class="step finish">
            <p class="note" role="alert">{t("This didn't load. Please try again.")}<br/><small>{e.to_string()}</small></p>
            <button class="btn" on:click=move |_| ctx.view.set(crate::View::Learn)>{t("Back to the map")}</button>
        </div>
    }
    .into_any()
}

thread_local! {
    /// Kanji the learner knows well (from their "well known" cards), for the "only new kanji" setting.
    static KNOWN: std::cell::RefCell<std::collections::HashSet<char>> = Default::default();
}

pub fn set_known_kanji(k: std::collections::HashSet<char>) {
    KNOWN.with(|x| *x.borrow_mut() = k);
}

pub fn is_known_kanji(c: char) -> bool {
    KNOWN.with(|x| x.borrow().contains(&c))
}

/// Ruby markup as the learner wants it: furigana only over kanji (Beta 14), and with "only new kanji"
/// on, none over the kanji they know well.
pub fn tidy_ruby(s: &Saved, html: &str) -> String {
    let html = japanese::kanji_only_ruby(html);
    if s.furi_new {
        japanese::hide_known_ruby(&html, &is_known_kanji)
    } else {
        html
    }
}

/// A line as HTML: with furigana when there is some and the learner wants it.
pub fn line_html(s: &Saved, text: &str, ruby: &str) -> String {
    if s.furigana && !ruby.is_empty() {
        tidy_ruby(s, &japanese::sanitize_ruby(ruby))
    } else {
        japanese::escape_html(text)
    }
}

/// How a line sounds, in Latin letters (empty when the learner turned that off).
pub fn sound_of(s: &Saved, text: &str, reading: &str, romanization: &str) -> String {
    if !s.romaji {
        String::new()
    } else if s.lang == "ko" {
        if romanization.is_empty() {
            korean::romanize(text)
        } else {
            romanization.to_string()
        }
    } else {
        japanese::kana_to_romaji(if reading.is_empty() { text } else { reading })
    }
}

/// A round button that says a line.
#[component]
pub fn Say(text: String, #[prop(optional)] big: bool, #[prop(optional)] auto: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let go = {
        let text = text.clone();
        move || ctx.saved.with_untracked(|s| audio::speak(s, &text))
    };
    // Beta 12: nothing plays by itself any more (David); `auto` is kept so callers still compile
    let _ = auto;
    view! { <button class=if big { "say big" } else { "say" } aria-label=t("Listen") on:click=move |_| go()>{icon("sound")}</button> }
}

/// Pick one of a few answers. Shows what was right, then moves on with `on_done(right?)`.
#[component]
pub fn Choice(
    options: Vec<String>,
    /// the right answer's text
    answer: String,
    #[prop(optional)] jp: bool,
    #[prop(optional)] why: String,
    on_done: Callback<bool>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let picked = RwSignal::new(None::<String>);
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let opts = StoredValue::new(shuffled(options));
    let answer = StoredValue::new(answer);
    let buttons = move || {
        opts.get_value()
            .into_iter()
            .map(|o| {
                let right = answer.with_value(|a| a == &o);
                let o2 = o.clone();
                let o3 = o.clone();
                let state = move || match picked.get() {
                    Some(_) if right => "opt right",
                    Some(p) if p == o2 => "opt wrong",
                    Some(_) => "opt off",
                    None => "opt",
                };
                view! {
                    <button class=state class:jp=jp lang=jp.then(|| lang.clone()) disabled=move || picked.get().is_some()
                        on:click=move |_| {
                            PICKED_AT.with(|c| c.set(js_sys::Date::now()));
                            picked.set(Some(o3.clone()))
                        }>{o.clone()}</button>
                }
            })
            .collect_view()
    };
    let after = move || {
        picked.get().map(|p| {
            let right = answer.with_value(|a| a == &p);
            let why = (!right && !why.is_empty()).then(|| why.clone());
            view! {
                <div class=if right { "verdict right" } else { "verdict wrong" } role="status">
                    <b>{if right { t("That's right") } else { t("Not quite") }}</b>
                    {(!right).then(|| view! { <p>{t("The answer:")}" "<span class:jp=jp>{answer.get_value()}</span></p> })}
                    {why.map(|w| view! { <p class="why">{w}</p> })}
                    <button class="btn" autofocus on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
                </div>
            }
        })
    };
    view! { <div class="choices">{buttons}</div>{after} }
}

/// The bar at the top of a lesson, story or game: close, and how far along.
#[component]
pub fn TopBar(done: Signal<usize>, #[prop(into)] total: Signal<usize>, on_close: Callback<()>) -> impl IntoView {
    let pct = move || (done.get() * 100 / total.get().max(1)).min(100);
    view! {
        <div class="topbar">
            <button class="chip round" aria-label=t("Close") on:click=move |_| on_close.run(())>{icon("close")}</button>
            <div class="prog" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow=pct><div style=move || format!("width: {}%", pct())></div></div>
        </div>
    }
}
