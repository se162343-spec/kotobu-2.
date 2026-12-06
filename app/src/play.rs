//! Play: six quick games on the words the learner has met, the newest lessons first.
use std::sync::Arc;

use kotobu_core::path::{XpReason, GAME_CAP};
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::audio;
use crate::data::{t, today, CardInfo, Saved};
use crate::icons::icon;
use crate::review::load_deck;
use crate::screens::{LangSwitch, ProfileButton};
use crate::ui::{failed, loading, shuffled, Choice, Say, TopBar};
use crate::{Ctx, View};

pub const ROUNDS: usize = 8;
const XP_EACH: u32 = 3;

/// (id, English name, Korean-course name, what you do). Ids stay as they were so old saves still match.
pub const GAMES: [(&str, &str, &str, &str); 6] = [
    ("karuta", "Karuta Duel", "Card Duel", "Hear a word, grab its card before your rival does"),
    ("tiles", "Tile Drop", "Tile Drop", "Catch the falling letters in the right order"),
    ("sushi", "Sushi Rush", "Plate Rush", "Grab the plate the customer ordered as it rolls by"),
    ("listening", "Last Train", "Last Train", "Hear the announcement, find the platform in time"),
    ("match", "Memory Pairs", "Memory Pairs", "Flip cards to pair each word with its meaning"),
    ("quiz", "Lightning 60", "Lightning 60", "As many right answers as you can in 60 seconds"),
];

pub fn game_name(g: &(&str, &'static str, &'static str, &str), lang: &str) -> String {
    t(if lang == "ko" { g.2 } else { g.1 })
}

#[wasm_bindgen(module = "/src/games.js")]
extern "C" {
    #[wasm_bindgen(js_name = art)]
    fn game_art(id: &str, lang: &str) -> String;
    #[wasm_bindgen(js_name = best)]
    fn game_best(lang: &str, id: &str) -> u32;
    #[wasm_bindgen(js_name = stop)]
    fn stop_game();
    #[wasm_bindgen(js_name = start)]
    fn start_game(el: &web_sys::Element, words: &JsValue, opt: &JsValue, say: &JsValue, done: &JsValue, quit: &JsValue, ans: &JsValue);
}

/// The words a game draws from: words due soon first, then the last three lessons when they have enough, else
/// everything learned, topped up from the start of the course so the games work on day one.
pub fn pool(deck: &[CardInfo], s: &Saved) -> Vec<CardInfo> {
    pool_of(deck, s, ROUNDS)
}

/// The same, topped up to at least `min` words (the games want more than a quiz round).
pub fn pool_of(deck: &[CardInfo], s: &Saved, min: usize) -> Vec<CardInfo> {
    let known: Vec<&CardInfo> = deck.iter().filter(|c| s.cards.iter().any(|x| x.id == c.id)).collect();
    let mut last: Vec<(&chrono::NaiveDate, &String)> =
        s.done.iter().filter(|(id, _)| crate::data::card_lang(id) == s.lang).map(|(id, d)| (d, id)).collect();
    last.sort();
    let recent: Vec<&String> = last.iter().rev().take(3).map(|(_, id)| *id).collect();
    let fresh: Vec<&CardInfo> = known.iter().copied().filter(|c| recent.contains(&&c.home)).collect();
    // Beta 16: words due in the next three days come first (a game is then a review that counts); brand-new
    // words (met, not yet reviewed) only when there is nothing else
    let soon = crate::data::now_ms() + 3 * kotobu_core::dates::DAY;
    let srs_of = |c: &CardInfo| s.cards.iter().find(|x| x.id == c.id).and_then(|x| x.srs.as_ref());
    let due: Vec<&CardInfo> = known.iter().copied().filter(|c| srs_of(c).and_then(|x| x.due).is_some_and(|d| d <= soon)).collect();
    let mut out: Vec<CardInfo> = if due.len() >= min {
        due
    } else {
        let mut v = due;
        let rest = if fresh.len() >= min { fresh } else { known };
        let (old, new): (Vec<&CardInfo>, Vec<&CardInfo>) = rest.into_iter().partition(|c| srs_of(c).is_some());
        for c in old.into_iter().chain(new) {
            if !v.iter().any(|x| x.id == c.id) {
                v.push(c);
            }
        }
        v
    }
    .into_iter()
    .cloned()
    .collect();
    // Beta 14: one or two of today's Discover words (the Hard ones first) always join the game
    let mut disc = s.disc_today();
    disc.sort_by_key(|(_, hard)| !hard);
    for (id, _) in disc.iter().take(2).rev() {
        if let Some(c) = deck.iter().find(|c| &c.id == id) {
            out.retain(|x| x.id != c.id);
            out.insert(0, c.clone());
        }
    }
    for c in deck.iter().filter(|c| c.id.contains(':')) {
        if out.len() >= min {
            break;
        }
        if !out.iter().any(|x| x.id == c.id) {
            out.push(c.clone());
        }
    }
    out
}

/// Practice (Beta 17): everything extra in one place, cards, stories and games, all on words you know. None of
/// it is needed for the day; every answer moves the words' dots.
#[component]
pub fn Play() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    let stories = RwSignal::new(crate::read::load_stories(&lang.get_untracked()));
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            stories.set(crate::read::load_stories(&l));
        }
        l
    });
    move || {
        let s = ctx.saved.get();
        let earned = s.progress.xp.game_xp_today(today());
        let cards = s.ready(&s.lang, crate::data::now_ms()).len();
        let story = stories.get().get().and_then(|r| r.ok()).and_then(|l| crate::read::next_story(&l, &s));
        view! {
            <section class="play" aria-label=t("Practice")>
                <div class="top toprow">
                    <h1 class="t">{t("Practice")}</h1>
                    <div class="end phone-only"><LangSwitch compact=true/><ProfileButton/></div>
                </div>
                <p class="count">{t("All extra, on words you know. Every answer moves their dots.")}</p>
                <button class="row" on:click=move |_| ctx.view.set(View::Review)>
                    <span class="ic">{icon("review")}</span>
                    <span class="tx"><b>{t("Flashcards")}</b><span>{if cards == 0 { t("Nothing waiting right now") } else if cards == 1 { t("1 card ready") } else { t("{n} cards ready").replace("{n}", &cards.to_string()) }}</span></span>
                    {icon("next")}
                </button>
                <h2 class="eyebrow">{t("Stories")}</h2>
                {story.map(|st| {
                    let id = st.id.clone();
                    view! {
                        <button class="row" on:click=move |_| ctx.view.set(View::Story(id.clone()))>
                            <span class="ic">{icon("read")}</span>
                            <span class="tx"><b><span class="jp">{st.tj.clone()}</span>" · "{st.te.get(&s.ui)}</b><span>{t("Next for you · made from words you know")}</span></span>
                            {icon("next")}
                        </button>
                    }
                })}
                <button class="row" on:click=move |_| ctx.view.set(View::Read)>
                    <span class="ic">{icon("read")}</span>
                    <span class="tx"><b>{t("All stories")}</b><span>{t("By level, with the dictionary")}</span></span>
                    {icon("next")}
                </button>
                <h2 class="eyebrow">{t("Games")}" · "{t("{n} of {m} game XP today").replace("{n}", &earned.to_string()).replace("{m}", &GAME_CAP.to_string())}</h2>
                <div class="glist">
                    {GAMES.iter().map(|g| {
                        let id = g.0;
                        let best = game_best(&s.lang, id);
                        view! {
                            <button class="gcard" on:click=move |_| ctx.view.set(View::Game(id.to_string()))>
                                <span class="art" aria-hidden="true" inner_html=game_art(id, &s.lang)></span>
                                <span class="tx">
                                    <b class="t">{game_name(g, &s.lang)}</b>
                                    <span>{t(g.3)}</span>
                                    <span class="best">{if best > 0 { t("Best: {n}").replace("{n}", &best.to_string()) } else { t("Not played yet") }}</span>
                                </span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </section>
        }
    }
}

#[component]
pub fn Game(kind: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let deck = load_deck(&ctx.saved.with_untracked(|s| s.lang.clone()));
    on_cleanup(audio::hush);
    move || match deck.get() {
        Some(Ok(d)) => {
            let all = ctx.saved.with_untracked(|s| crate::profile::with_custom(&d, s));
            // Beta 16: a unit of phrases gets the real unit review (build and say); a unit of letters and the
            // catch-up are quiz rounds on their own words
            if let Some(unit) = kind.strip_prefix("unit:") {
                let phrases = ctx.levels.get_untracked().is_some_and(|lv| {
                    lv.iter().flat_map(|l| l.units.iter()).any(|u| {
                        u.lessons.first().and_then(|l| l.id.rsplit_once('.')).is_some_and(|x| x.0 == unit)
                            && u.lessons.iter().any(|l| l.kind != "script")
                    })
                });
                if phrases {
                    return view! { <crate::lesson::UnitReview key=unit.to_string()/> }.into_any();
                }
            }
            let quiz = ctx.saved.with_untracked(|s| {
                if let Some(unit) = kind.strip_prefix("unit:") {
                    Some((all.iter().filter(|c| c.home.starts_with(&format!("{unit}."))).cloned().collect::<Vec<_>>(), if ctx.flow.get_untracked() { View::Today } else { View::Learn }))
                } else if kind == "catchup" {
                    Some((all.iter().filter(|c| s.missed.contains(&c.id)).cloned().collect(), View::Today))
                } else {
                    None
                }
            });
            match quiz {
                Some((words, back)) => {
                    let mut words: Vec<CardInfo> = shuffled(words);
                    if words.len() < 4 {
                        words = shuffled(ctx.saved.with_untracked(|s| pool(&all, s)));
                    }
                    view! { <Rounds words=Arc::new(words) back=back/> }.into_any()
                }
                None => {
                    let words = ctx.saved.with_untracked(|s| pool_of(&all, s, 16));
                    view! { <Arcade kind=kind.clone() words=words/> }.into_any()
                }
            }
        }
        Some(Err(e)) => failed(&e),
        None => loading(),
    }
}

/// Letters a word is built from in Tile Drop: kana for Japanese (from the reading), hangul for Korean.
fn tile_letters(c: &CardInfo, lang: &str) -> String {
    let src = if lang == "ja" && !c.reading.is_empty() { &c.reading } else { &c.front };
    src.chars()
        .filter(
            |&ch| {
                if lang == "ko" {
                    ('\u{AC00}'..='\u{D7A3}').contains(&ch)
                } else {
                    ('\u{3041}'..='\u{30FA}').contains(&ch) || ch == 'ー'
                }
            },
        )
        .collect()
}

/// Words and every line the games show, in the learner's language.
fn game_labels(lang: &str) -> serde_json::Map<String, serde_json::Value> {
    let ko = lang == "ko";
    let pairs: Vec<(&str, &str)> = vec![
        ("karuta.name", if ko { "Card Duel" } else { "Karuta Duel" }),
        ("karuta.d", "Hear a word, grab its card before your rival does"),
        ("karuta.r1", "First to 6 cards wins"),
        ("karuta.r2", "Your rival gets faster each round"),
        ("karuta.r3", "A wrong grab costs a heart"),
        ("tiles.name", "Tile Drop"),
        ("tiles.d", "Catch the falling letters in the right order"),
        ("tiles.r1", "Build the word before the tiles land"),
        ("tiles.r2", "Each word speeds things up"),
        ("tiles.r3", "3 hearts"),
        ("sushi.name", if ko { "Plate Rush" } else { "Sushi Rush" }),
        ("sushi.d", "Grab the plate the customer ordered as it rolls by"),
        ("sushi.r1", "Tap the right plate on the belt"),
        ("sushi.r2", "The belt speeds up with every order"),
        ("sushi.r3", "Miss an order and lose a heart"),
        ("train.name", "Last Train"),
        ("train.d", "Hear the announcement, find the platform in time"),
        ("train.r1", "Pick the meaning before the train leaves"),
        ("train.r2", "Streaks give bonus points"),
        ("train.r3", "3 hearts"),
        ("memory.name", "Memory Pairs"),
        ("memory.d", "Flip cards to pair each word with its meaning"),
        ("memory.r1", "Find all 6 pairs"),
        ("memory.r2", "Fewer flips, more stars"),
        ("memory.r3", "No timer, just focus"),
        ("light.name", "Lightning 60"),
        ("light.d", "As many right answers as you can in 60 seconds"),
        ("light.r1", "Streaks raise the multiplier up to ×4"),
        ("light.r2", "A miss resets it"),
        ("light.r3", "Beat your best"),
    ];
    let plain = [
        "Game",
        "Play",
        "Back to games",
        "Quit game",
        "Hear again",
        "Listen…",
        "You",
        "Rival",
        "Rival took {w}",
        "You beat the rival {a} to {b}.",
        "The rival won {b} to {a}. Rematch?",
        "Build the word for",
        "Words built: {n}",
        "Order",
        "Tap the right plate as it passes",
        "{n} in a row!",
        "Good catch",
        "That was {m}",
        "Missed: {m}",
        "Orders served: {n}",
        "Now announcing",
        "Departs",
        "Platform {n}",
        "Wrong platform",
        "Train left",
        "{n} streak",
        "Trains caught: {a} of {b}",
        "{n} flips",
        "All pairs in {f} flips and {s} seconds.",
        "Card",
        "What does it mean?",
        "{a} right out of {b}.",
        "Perfect",
        "Great run",
        "Nice try",
        "Round over",
        "score",
        "best",
        "New",
        "Games",
        "Play again",
    ];
    let mut m = serde_json::Map::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), t(v).into());
    }
    for k in plain {
        m.insert(k.to_string(), t(k).into());
    }
    m
}

/// One of the six games, run by games.js inside this box.
#[component]
fn Arcade(kind: String, words: Vec<CardInfo>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let host = NodeRef::<leptos::html::Section>::new();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let list: Vec<serde_json::Value> = words
        .iter()
        .filter(|c| !c.front.is_empty() && !c.meaning.get(&ui).is_empty())
        .map(|c| serde_json::json!({ "id": c.id, "f": c.front, "m": c.meaning.get(&ui), "t": tile_letters(c, &lang) }))
        .collect();
    let opt = serde_json::json!({ "id": kind, "lang": lang, "labels": game_labels(&lang) });
    let started = StoredValue::new(false);
    Effect::new(move |_| {
        let Some(el) = host.get() else { return };
        if started.get_value() {
            return;
        }
        started.set_value(true);
        let parse = |v: &serde_json::Value| js_sys::JSON::parse(&v.to_string()).unwrap_or(JsValue::NULL);
        let say = Closure::<dyn Fn(String)>::new(move |text: String| ctx.saved.with_untracked(|s| audio::speak(s, &text))).into_js_value();
        // Beta 16: the first answer on each word this round, handed to the word's memory when the round ends
        let answers = StoredValue::new(Vec::<(String, bool)>::new());
        let ans = Closure::<dyn Fn(String, bool)>::new(move |id: String, right: bool| {
            answers.update_value(|a| {
                if !a.iter().any(|(x, _)| *x == id) {
                    a.push((id, right))
                }
            })
        })
        .into_js_value();
        let done = Closure::<dyn Fn(u32, u32) -> u32>::new(move |score: u32, stars: u32| {
            let before = ctx.saved.with_untracked(|s| s.progress.xp.total);
            let got = answers.get_value();
            answers.set_value(vec![]);
            ctx.saved.update(|s| {
                let now = crate::data::now_ms();
                for (id, right) in &got {
                    s.touch(id, *right, now);
                }
                s.games += 1;
                s.progress.xp.add((score / 20 + stars * 2).min(15), XpReason::Game, today());
                s.used();
            });
            ctx.saved.with_untracked(|s| s.progress.xp.total) - before
        })
        .into_js_value();
        // on today's ride, leaving the game after it counted goes on to the day's summary
        let quit = Closure::<dyn Fn()>::new(move || {
            let used = ctx.saved.with_untracked(|s| s.used_on == Some(today()));
            ctx.view.set(if used { crate::screens::after_stop(ctx, View::Play) } else { View::Play })
        })
        .into_js_value();
        start_game(&el, &parse(&serde_json::Value::Array(list.clone())), &parse(&opt), &say, &done, &quit, &ans);
    });
    on_cleanup(stop_game);
    view! { <section class="page g10" aria-label=t("Game") node_ref=host></section> }
}

/// A unit review or the catch-up: eight "what does it mean?" rounds on the unit's own words.
#[component]
fn Rounds(words: Arc<Vec<CardInfo>>, back: View) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let ui = ctx.saved.with_untracked(|s| s.ui.clone());
    let n = words.len().min(ROUNDS);
    let pos = RwSignal::new(0usize);
    let score = RwSignal::new(0u32);
    let ids: Vec<String> = words.iter().map(|w| w.id.clone()).collect();
    let next = Callback::new(move |right: bool| {
        if right {
            score.update(|s| *s += 1);
        }
        // Beta 16: each answer reaches the word's one memory
        if let Some(id) = ids.get(pos.get_untracked()) {
            ctx.saved.update(|s| s.touch(id, right, crate::data::now_ms()));
        }
        audio::hush();
        pos.update(|p| *p += 1);
    });
    let back = StoredValue::new(back);
    let close = Callback::new(move |_| ctx.view.set(back.get_value()));
    let body = move || {
        let i = pos.get();
        if i >= n {
            let total = n as u32;
            let got = score.get_untracked().min(total);
            let before = ctx.saved.with_untracked(|s| s.progress.xp.total);
            ctx.saved.update(|s| {
                s.games += 1;
                s.progress.xp.add(got * XP_EACH, XpReason::Game, today());
                s.used();
            });
            let xp = ctx.saved.with_untracked(|s| s.progress.xp.total) - before;
            return view! {
                <div class="step finish">
                    <div class="stamp ring" aria-hidden="true"><svg viewBox="0 0 88 88"><circle cx="44" cy="44" r="38" class="rg"/><path d="M28 45l11 11 21-23" class="ck"/></svg></div>
                    <h1 class="t">{if got == total { t("A perfect round") } else { t("Round over") }}</h1>
                    <ul class="gains">
                        <li><b>{format!("{got}/{total}")}</b><span>{t("right")}</span></li>
                        {(xp > 0).then(|| view! { <li><b>{format!("+{xp} XP")}</b><span>{t("earned")}</span></li> })}
                    </ul>
                    <div class="rowbtns">
                        <button class="btn ghost" on:click=move |_| { score.set(0); pos.set(0) }>{t("Play again")}</button>
                        <button class="btn" on:click=move |_| ctx.view.set(crate::screens::after_stop(ctx, back.get_value()))>{t("Continue")}{icon("arrow")}</button>
                    </div>
                </div>
            }
            .into_any();
        }
        let w = words[i].clone();
        let mut o: Vec<String> = shuffled(
            words.iter().filter(|x| x.id != w.id && x.meaning.en != w.meaning.en && x.front != w.front).cloned().collect::<Vec<_>>(),
        )
        .iter()
        .take(3)
        .map(|x| x.meaning.get(&ui))
        .collect();
        o.push(w.meaning.get(&ui));
        view! {
            <div class="step">
                <h2 class="t ask">{t("What does it mean?")}</h2>
                <div class="meet"><p class="big jp">{w.front.clone()}</p><Say text=w.front.clone() auto=true/></div>
                <Choice options=o answer=w.meaning.get(&ui) on_done=next/>
            </div>
        }
        .into_any()
    };
    view! {
        <section class="page lesson" aria-label=t("Game")>
            <TopBar done=pos.into() total=n.max(1) on_close=close/>
            {body}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kotobu_core::scheduler::Card;

    #[test]
    fn games_use_recent_lessons_and_always_have_enough_words() {
        let card = |id: &str, home: &str| CardInfo { id: id.into(), home: home.into(), front: id.into(), ..CardInfo::default() };
        let mut deck: Vec<CardInfo> = (0..20).map(|i| card(&format!("ja:N5:{i}"), &format!("N5.0.{}", i / 4))).collect();
        deck.push(card("N5.0.0#0", "N5.0.0"));
        let mut s = Saved::default();
        // nothing learned yet: the start of the word list fills the round
        assert_eq!(pool(&deck, &s).len(), ROUNDS);
        // four lessons done, twelve cards in the last three: only those are used
        for (l, day) in [(0, 1), (1, 2), (2, 3), (3, 4)] {
            s.done.insert(format!("N5.0.{l}"), chrono::NaiveDate::from_ymd_opt(2026, 11, day).unwrap());
        }
        s.cards = deck.iter().filter(|c| c.home.as_str() < "N5.0.4").map(|c| Card::new(c.id.clone())).collect();
        let p = pool(&deck, &s);
        assert_eq!(p.len(), 12);
        assert!(p.iter().all(|c| c.home != "N5.0.0"));
    }
}
