//! Kotobu 2.0's screens. The same build runs in the Tauri shell and in a plain browser.
mod audio;
mod avatars;
mod data;
mod draw;
mod icons;
mod lesson;
mod map;
mod mic;
mod play;
mod profile;
mod read;
mod review;
mod screens;
mod sfx;
mod sky;
mod ui;

use std::collections::HashMap;
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use data::{fetch_json, t, Art, Level, Saved};
use icons::icon;
use screens::{Checkpoint, LangSwitch, Learn, Today};

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Today,
    Learn,
    Review,
    Read,
    Play,
    Lesson(String),
    /// a review session; true for the Review part of today's session (due cards, then a few new useful words)
    Session(bool),
    /// Beta 17: the 3-minute reviews for a short day (they keep the streak)
    Quick,
    /// the end of today's session: what was learned, refreshed, and what is due tomorrow
    DayDone,
    Story(String),
    Dictionary,
    Game(String),
    Checkpoint(String),
    Profile,
    Progress,
    Streak,
    Rewards,
    Library,
    Settings,
}

impl View {
    /// Lessons, reviews, stories and games fill the screen: no tabs, no profile button.
    fn focused(&self) -> bool {
        matches!(self, View::Lesson(_) | View::Session(_) | View::Quick | View::Story(_) | View::Game(_) | View::Checkpoint(_) | View::DayDone)
    }

    /// Beta 17: the tab a page belongs to (Practice holds cards, stories and games; Today holds the map).
    fn tab(&self) -> View {
        match self {
            View::Review | View::Read | View::Play | View::Story(_) | View::Dictionary | View::Game(_) => View::Play,
            View::Profile | View::Progress | View::Streak | View::Rewards | View::Library | View::Settings => View::Profile,
            _ => View::Today,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Ctx {
    pub saved: RwSignal<Saved>,
    pub view: RwSignal<View>,
    pub levels: RwSignal<Option<Arc<Vec<Level>>>>,
    /// the window's width, for the phone and PC layouts
    pub vw: RwSignal<f64>,
    /// the dictionary's search words, shared with the header search on PC
    pub query: RwSignal<String>,
    /// in today's session each part leads straight into the next (Review, New, Use)
    pub flow: RwSignal<bool>,
}

const TABS: [(View, &str, &str); 3] = [(View::Today, "today", "Today"), (View::Play, "play", "Practice"), (View::Profile, "user", "Me")];

fn width() -> f64 {
    window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(390.0)
}

#[component]
fn App() -> impl IntoView {
    let ctx = Ctx {
        saved: RwSignal::new(Saved::load()),
        // a preview link may open a lesson or a game straight away: #lesson=N5.0.0 or #game=karuta
        view: RwSignal::new({
            let h: String = window().location().hash().unwrap_or_default();
            if let Some(id) = h.strip_prefix("#lesson=") {
                View::Lesson(id.to_string())
            } else if let Some(id) = h.strip_prefix("#game=") {
                View::Game(id.to_string())
            } else {
                View::Today
            }
        }),
        levels: RwSignal::new(None),
        vw: RwSignal::new(width()),
        query: RwSignal::new(String::new()),
        flow: RwSignal::new(false),
    };
    provide_context(ctx);
    provide_context(StoredValue::new(Art::load()));
    let _ = window_event_listener(leptos::ev::resize, move |_| ctx.vw.set(width()));

    // save, and let the page's tokens follow the learner's choices
    Effect::new(move |_| {
        ctx.saved.with(|s| {
            s.save();
            if let Some(el) = document().document_element() {
                for (k, v) in [
                    ("data-palette", s.palette.as_str()),
                    ("data-theme", &s.theme),
                    ("data-lang", &s.lang),
                    ("data-text", &s.text.to_string()),
                    ("data-easy", if s.easy_read { "on" } else { "off" }),
                    ("lang", &s.ui),
                ] {
                    let _ = el.set_attribute(k, v);
                }
            }
        })
    });

    sfx::start();
    Effect::new(move |_| sfx::set_on(ctx.saved.with(|s| s.sfx)));
    Effect::new(move |_| sfx::set_volume(ctx.saved.with(|s| s.sfx_vol) as f64 / 100.0));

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

    // the app's own words in the chosen language; the whole app is drawn again when they arrive
    let ui = Memo::new(move |_| ctx.saved.with(|s| s.ui.clone()));
    let words = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let u = ui.get();
        leptos::task::spawn_local(async move {
            let m = if u == "en" {
                HashMap::new()
            } else {
                fetch_json::<HashMap<String, String>>(&format!("assets/content/ui.{u}.json")).await.unwrap_or_default()
            };
            data::set_words(m);
            words.set(Some(u));
        });
    });

    // the ride ends whenever the learner is back on a normal screen
    Effect::new(move |_| {
        if !ctx.view.with(View::focused) && ctx.flow.get_untracked() {
            ctx.flow.set(false);
        }
    });
    // the kanji the learner knows well, for "furigana only on new kanji"
    let known_deck = RwSignal::new(None::<RwSignal<Option<Result<Arc<Vec<data::CardInfo>>, String>>>>);
    Effect::new(move |_| known_deck.set(Some(review::load_deck(&lang.get()))));
    Effect::new(move |_| {
        let Some(Ok(d)) = known_deck.get().and_then(|d| d.get()) else { return };
        let known = ctx.saved.with(|s| {
            let ids: std::collections::HashSet<&str> = s
                .cards
                .iter()
                .filter(|c| c.srs.as_ref().is_some_and(|x| x.level >= kotobu_core::scheduler::MASTERED_LEVEL))
                .map(|c| c.id.as_str())
                .collect();
            d.iter()
                .filter(|c| ids.contains(c.id.as_str()))
                .flat_map(|c| c.front.chars())
                .filter(|c| kotobu_core::lang::japanese::is_kanji(*c))
                .collect()
        });
        ui::set_known_kanji(known);
    });

    Effect::new(move |_| {
        if ctx.view.get() != View::Dictionary {
            ctx.query.set(String::new());
        }
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    // Esc (and the phone's back key, which the shell sends as Esc) leaves a page the way its close button does
    // COSMIC-style keys: Ctrl K searches, Alt 1-3 opens a tab, 1-4 picks a lesson answer
    let _ = window_event_listener(leptos::ev::keydown, move |e| {
        let k = e.key();
        if (e.ctrl_key() || e.meta_key()) && k.eq_ignore_ascii_case("k") {
            if let Some(el) = document().get_element_by_id("find") {
                e.prevent_default();
                let _ = el.unchecked_into::<web_sys::HtmlElement>().focus();
            }
            return;
        }
        if e.alt_key() && !ctx.view.with_untracked(View::focused) {
            let to = match k.as_str() {
                "1" => View::Today,
                "2" => View::Play,
                "3" => View::Profile,
                _ => return,
            };
            e.prevent_default();
            ctx.view.set(to);
            return;
        }
        let typing = document().active_element().is_some_and(|a| matches!(a.tag_name().as_str(), "INPUT" | "TEXTAREA"));
        if matches!(ctx.view.get_untracked(), View::Lesson(_) | View::Checkpoint(_))
            && !typing
            && !e.ctrl_key()
            && !e.meta_key()
            && !e.alt_key()
        {
            if let Ok(n @ 1..=4) = k.parse::<u32>() {
                // the newest question on screen is the last list of choices
                if let Ok(list) = document().query_selector_all(".screen .choices") {
                    if let Some(last) = list.item(list.length().saturating_sub(1)) {
                        if let Ok(Some(b)) =
                            last.unchecked_into::<web_sys::Element>().query_selector(&format!("button:nth-of-type({n}):not([disabled])"))
                        {
                            e.prevent_default();
                            b.unchecked_into::<web_sys::HtmlElement>().click();
                        }
                    }
                }
                return;
            }
        }
        if k == "Escape" {
            let back = match ctx.view.get_untracked() {
                View::Lesson(_) | View::Checkpoint(_) if !ctx.flow.get_untracked() => View::Learn,
                View::Session(false) => View::Review,
                View::Story(_) | View::Dictionary => View::Read,
                View::Game(_) | View::Review | View::Read => View::Play,
                View::Progress | View::Streak | View::Rewards | View::Library | View::Settings => View::Profile,
                _ => View::Today,
            };
            ctx.view.set(back);
        }
    });

    let started = Memo::new(move |_| ctx.saved.with(|s| s.started));
    let focused = Memo::new(move |_| ctx.view.with(View::focused) || !started.get());
    let screen = move || {
        if !started.get() {
            return view! { <profile::Start/> }.into_any();
        }
        // each screen fades up as it opens (the wrapper is only rebuilt when the screen changes)
        let inner = match ctx.view.get() {
            View::Today => view! { <Today/> }.into_any(),
            View::Learn => view! { <Learn/> }.into_any(),
            View::Review => view! { <review::Review/> }.into_any(),
            View::Read => view! { <read::Read/> }.into_any(),
            View::Play => view! { <play::Play/> }.into_any(),
            View::Lesson(id) => view! { <lesson::LessonPlayer id=id/> }.into_any(),
            View::Session(warmup) => view! { <review::Session warmup=warmup/> }.into_any(),
            View::Quick => view! { <review::Session warmup=true quick=true/> }.into_any(),
            View::DayDone => view! { <screens::DayDone/> }.into_any(),
            View::Story(id) => view! { <read::Reader id=id/> }.into_any(),
            View::Dictionary => view! { <read::Dictionary/> }.into_any(),
            View::Game(kind) => view! { <play::Game kind=kind/> }.into_any(),
            View::Checkpoint(id) => view! { <Checkpoint id=id/> }.into_any(),
            View::Profile => view! { <profile::Profile/> }.into_any(),
            View::Progress => view! { <profile::Progress/> }.into_any(),
            View::Streak => view! { <profile::StreakPage/> }.into_any(),
            View::Rewards => view! { <profile::Rewards/> }.into_any(),
            View::Library => view! { <profile::Library/> }.into_any(),
            View::Settings => view! { <profile::Settings/> }.into_any(),
        };
        view! { <div class="screen">{inner}</div> }.into_any()
    };

    move || {
        if words.get().is_none() {
            return ().into_any();
        }
        let go = move |v: View| move |_| ctx.view.set(v.clone());
        let current = move |v: &View| {
            let v = v.clone();
            move || (ctx.view.with(View::tab) == v).then_some("page")
        };
        view! {
            <div class="shell" class:focused=move || focused.get()>
                <aside class="side">
                    <p class="brand t"><span class="seal jp" aria-hidden="true">{move || if ctx.saved.with(|s| s.lang == "ko") { "말" } else { "言" }}</span>"Kotobu"</p>
                    <nav aria-label=t("Tabs")>
                        {TABS.iter().map(|(v, ic, label)| view! {
                            <button class="nav" aria-current=current(v) on:click=go(v.clone())>{icon(ic)}{t(label)}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grow"></div>
                    <div class="foot">
                        <button class="nav" on:click=go(View::Streak)>{move || icons::flame(ctx.saved.with(|s| s.progress.streak.last_date == Some(data::today())), false)}<span><strong>{move || ctx.saved.with(|s| s.progress.streak.current(data::today()))}</strong>" "{t("day streak")}</span></button>
                    </div>
                </aside>
                <div class="col">
                    <header class="hbar" class:hide=move || focused.get()>
                        <label class="find">
                            {icon("search")}
                            <input id="find" type="search" autocomplete="off" placeholder=t("Search a word") aria-label=t("Search a word")
                                prop:value=move || ctx.query.get()
                                on:input=move |e| {
                                    ctx.query.set(event_target_value(&e));
                                    if ctx.view.get_untracked() != View::Dictionary { ctx.view.set(View::Dictionary) }
                                }/>
                            <kbd>"Ctrl K"</kbd>
                        </label>
                        <LangSwitch/>
                    </header>
                    <main class="app">{screen}</main>
                </div>
            </div>
            <div class="tabfade" aria-hidden="true" class:hide=move || focused.get()></div>
            <nav class="tabs" aria-label=t("Tabs") class:hide=move || focused.get()>
                {TABS.iter().map(|(v, ic, label)| view! {
                    <button class="tab" aria-current=current(v) aria-label=t(label) on:click=go(v.clone())>{icon(ic)}<span class="lbl">{t(label)}</span></button>
                }).collect_view()}
            </nav>
        }
        .into_any()
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
