//! Play: six quick games on the words the learner has met, the newest lessons first.
use std::sync::Arc;

use kotobu_core::path::{XpReason, GAME_CAP};
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, CardInfo, Saved};
use crate::icons::icon;
use crate::review::load_deck;
use crate::screens::{LangSwitch, ProfileButton};
use crate::ui::{failed, loading, shuffled, Choice, Say, TopBar};
use crate::{Ctx, View};

pub const ROUNDS: usize = 8;
const XP_EACH: u32 = 3;

/// (id, icon, name, Korean name, what you do)
pub const GAMES: [(&str, &str, &str, &str, &str); 6] = [
    ("karuta", "cards", "Karuta", "Card grab", "Hear a word, grab its card"),
    ("tiles", "tiles", "Word tiles", "Word tiles", "Build the word from its pieces"),
    ("sushi", "train", "Sushi train", "Market stall", "Catch the right plate as it passes"),
    ("listening", "sound", "Listening", "Listening", "Hear it, pick the meaning"),
    ("match", "match", "Match", "Match", "Pair each word with its meaning"),
    ("quiz", "quiz", "Quiz", "Quiz", "See the word, pick the meaning"),
];

pub fn game_name(g: &(&str, &str, &'static str, &'static str, &str), lang: &str) -> String {
    t(if lang == "ko" { g.3 } else { g.2 })
}

/// The words a game draws from: the last three lessons when they have enough, else everything
/// learned, topped up from the start of the course so the games work on day one.
pub fn pool(deck: &[CardInfo], s: &Saved) -> Vec<CardInfo> {
    let known: Vec<&CardInfo> = deck.iter().filter(|c| s.cards.iter().any(|x| x.id == c.id)).collect();
    let mut last: Vec<(&chrono::NaiveDate, &String)> =
        s.done.iter().filter(|(id, _)| crate::data::card_lang(id) == s.lang).map(|(id, d)| (d, id)).collect();
    last.sort();
    let recent: Vec<&String> = last.iter().rev().take(3).map(|(_, id)| *id).collect();
    let fresh: Vec<&CardInfo> = known.iter().copied().filter(|c| recent.contains(&&c.home)).collect();
    let mut out: Vec<CardInfo> = if fresh.len() >= ROUNDS { fresh } else { known }.into_iter().cloned().collect();
    for c in deck.iter().filter(|c| c.id.contains(':')) {
        if out.len() >= ROUNDS {
            break;
        }
        if !out.iter().any(|x| x.id == c.id) {
            out.push(c.clone());
        }
    }
    out
}

#[component]
pub fn Play() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let s = ctx.saved.get();
        let earned = s.progress.xp.game_xp_today(today());
        view! {
            <section class="play" aria-label=t("Play")>
                <div class="top toprow">
                    <h1 class="t">{t("Play")}</h1>
                    <div class="end phone-only"><LangSwitch compact=true/><ProfileButton/></div>
                </div>
                <p class="count">{t("Games use the words from your lessons. Today: {n} of {m} game XP.").replace("{n}", &earned.to_string()).replace("{m}", &GAME_CAP.to_string())}</p>
                <button class="row shoprow" on:click=move |_| ctx.view.set(View::Shop)>
                    <span class="ic">{icon("shop")}</span>
                    <span class="tx"><b>{t("Streak shop")}</b><span>{t("Spend XP on a streak freeze or reviver")}</span></span>
                    <span class="xp">{format!("{} XP", s.progress.xp.balance())}</span>
                </button>
                <div class="games">
                    {GAMES.iter().map(|g| {
                        let id = g.0;
                        view! {
                            <button class="game" on:click=move |_| ctx.view.set(View::Game(id.to_string()))>
                                <span class="ic">{icon(g.1)}</span>
                                <span class="tx"><b class="t">{game_name(g, &s.lang)}</b><span>{t(g.4)}</span></span>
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
            // a unit review and the catch-up are quiz rounds on their own words
            let (words, play, back) = ctx.saved.with_untracked(|s| {
                let all = crate::profile::with_custom(&d, s);
                if let Some(unit) = kind.strip_prefix("unit:") {
                    (all.iter().filter(|c| c.home.starts_with(&format!("{unit}."))).cloned().collect(), "quiz".to_string(), View::Learn)
                } else if kind == "catchup" {
                    (all.iter().filter(|c| s.missed.contains(&c.id)).cloned().collect(), "quiz".to_string(), View::Today)
                } else {
                    (pool(&all, s), kind.clone(), View::Play)
                }
            });
            let mut words: Vec<CardInfo> = shuffled(words);
            if words.len() < 4 {
                words = shuffled(ctx.saved.with_untracked(|s| pool(&d, s)));
            }
            view! { <Rounds kind=play words=Arc::new(words) back=back/> }.into_any()
        }
        Some(Err(e)) => failed(&e),
        None => loading(),
    }
}

#[component]
fn Rounds(kind: String, words: Arc<Vec<CardInfo>>, back: View) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let ui = ctx.saved.with_untracked(|s| s.ui.clone());
    let n = if kind == "match" { 1 } else { words.len().min(ROUNDS) };
    let pos = RwSignal::new(0usize);
    let score = RwSignal::new(0u32);
    let next = Callback::new(move |right: bool| {
        if right {
            score.update(|s| *s += 1);
        }
        audio::hush();
        pos.update(|p| *p += 1);
    });
    let back = StoredValue::new(back);
    let close = Callback::new(move |_| ctx.view.set(back.get_value()));
    let k2 = kind.clone();
    let body = move || {
        let i = pos.get();
        let kind = k2.clone();
        if i >= n {
            let total = if kind == "match" { words.len().min(6) as u32 } else { n as u32 };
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
                    <div class="stamp" aria-hidden="true">{icon("check")}</div>
                    <h1 class="t">{if got == total { t("A perfect round") } else { t("Round over") }}</h1>
                    <ul class="gains">
                        <li><b>{format!("{got}/{total}")}</b><span>{t("right")}</span></li>
                        {(xp > 0).then(|| view! { <li><b>{format!("+{xp} XP")}</b><span>{t("earned")}</span></li> })}
                    </ul>
                    <div class="rowbtns">
                        <button class="btn ghost" on:click=move |_| { score.set(0); pos.set(0) }>{t("Play again")}</button>
                        <button class="btn" on:click=move |_| ctx.view.set(back.get_value())>{t("Continue")}{icon("arrow")}</button>
                    </div>
                </div>
            }
            .into_any();
        }
        let w = words[i].clone();
        // three other words to stand beside the right one
        let rest = || {
            shuffled(
                words.iter().filter(|x| x.id != w.id && x.meaning.en != w.meaning.en && x.front != w.front).cloned().collect::<Vec<_>>(),
            )
        };
        let meanings = || {
            let mut o: Vec<String> = rest().iter().take(3).map(|x| x.meaning.get(&ui)).collect();
            o.push(w.meaning.get(&ui));
            o
        };
        let inner = match kind.as_str() {
            "quiz" => view! {
                <h2 class="t ask">{t("What does it mean?")}</h2>
                <div class="meet"><p class="big jp">{w.front.clone()}</p><Say text=w.front.clone() auto=true/></div>
                <Choice options=meanings() answer=w.meaning.get(&ui) on_done=next/>
            }
            .into_any(),
            "listening" => view! {
                <h2 class="t ask">{t("What did you hear?")}</h2>
                <div class="hear"><Say text=w.front.clone() big=true auto=true/></div>
                <Choice options=meanings() answer=w.meaning.get(&ui) on_done=next/>
            }
            .into_any(),
            "karuta" => {
                let mut o: Vec<String> = rest().iter().take(5).map(|x| x.front.clone()).collect();
                o.push(w.front.clone());
                view! {
                    <h2 class="t ask">{t("Grab the card you hear")}</h2>
                    <div class="hear"><Say text=w.front.clone() big=true auto=true/></div>
                    <div class="karuta"><Choice options=o answer=w.front.clone() jp=true why=w.meaning.get(&ui) on_done=next/></div>
                }
                .into_any()
            }
            "sushi" => {
                let mut o: Vec<String> = rest().iter().take(3).map(|x| x.front.clone()).collect();
                o.push(w.front.clone());
                view! { <Belt order=w.meaning.get(&ui) plates=shuffled(o) answer=w.front.clone() on_done=next/> }.into_any()
            }
            "tiles" => {
                let extra: Vec<char> = rest().iter().flat_map(|x| x.front.chars()).filter(|c| !w.front.contains(*c)).take(3).collect();
                view! { <Spell word=w.front.clone() meaning=w.meaning.get(&ui) extra=extra on_done=next/> }.into_any()
            }
            _ => {
                let six: Vec<CardInfo> = words.iter().take(6).cloned().collect();
                view! { <Pairs words=six score=score on_done=next/> }.into_any()
            }
        };
        view! { <div class="step">{inner}</div> }.into_any()
    };
    view! {
        <section class="page lesson" aria-label=t("Game")>
            <TopBar done=pos.into() total=n.max(1) on_close=close/>
            {body}
        </section>
    }
}

/// Sushi train / Market stall: the plates pass once; catch the one that was ordered.
#[component]
fn Belt(order: String, plates: Vec<String>, answer: String, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let result = RwSignal::new(None::<bool>);
    let answer = StoredValue::new(answer);
    let n = plates.len();
    let ko = ctx.saved.with_untracked(|s| s.lang == "ko");
    view! {
        <h2 class="t ask">{if ko { t("The customer wants:") } else { t("The order:") }}" "<span class="order">{order}</span></h2>
        <div class="belt" class:stopped=move || result.get().is_some()>
            {plates.into_iter().enumerate().map(|(i, p)| {
                let right = answer.with_value(|a| a == &p);
                let p2 = p.clone();
                view! {
                    <button class="plate jp" class:right=move || result.get().is_some() && right
                        style=format!("animation-delay: {}s", i as f64 * 1.6)
                        disabled=move || result.get().is_some()
                        // the last plate leaving the belt ends the round
                        on:animationend=move |_| if i + 1 == n && result.get_untracked().is_none() { result.set(Some(false)) }
                        on:click=move |_| { ctx.saved.with_untracked(|s| audio::speak(s, &p2)); result.set(Some(right)) }>{p.clone()}</button>
                }
            }).collect_view()}
        </div>
        {move || result.get().map(|right| view! {
            <div class=if right { "verdict right" } else { "verdict wrong" } role="status">
                <b>{if right { t("That's right") } else { t("Not quite") }}</b>
                {(!right).then(|| view! { <p>{t("The answer:")}" "<span class="jp">{answer.get_value()}</span></p> })}
                <button class="btn" on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
            </div>
        })}
    }
}

/// Word tiles: build the word letter by letter.
#[component]
fn Spell(word: String, meaning: String, extra: Vec<char>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let mut all: Vec<char> = word.chars().filter(|c| !c.is_whitespace()).collect();
    let target: String = all.iter().collect();
    all.extend(extra);
    let tiles = StoredValue::new(shuffled(all));
    let placed = RwSignal::new(Vec::<usize>::new());
    let checked = RwSignal::new(None::<bool>);
    let len = target.chars().count();
    let target = StoredValue::new(target);
    let word = StoredValue::new(word);
    let tile = move |i: usize, in_answer: bool| {
        let c = tiles.with_value(|t| t[i]);
        view! {
            <button class="tilebtn jp" disabled=move || checked.get().is_some() || (!in_answer && placed.with(|p| p.contains(&i)))
                on:click=move |_| placed.update(|p| if in_answer { p.retain(|&x| x != i) } else { p.push(i) })>{c.to_string()}</button>
        }
    };
    let check = move |_| {
        let built: String = placed.with(|p| tiles.with_value(|t| p.iter().map(|&i| t[i]).collect()));
        ctx.saved.with_untracked(|s| audio::speak(s, &word.get_value()));
        checked.set(Some(target.with_value(|t| *t == built)));
    };
    view! {
        <h2 class="t ask">{t("Build the word")}</h2>
        <p class="mn center big-mn">{meaning}</p>
        <div class="answer">{move || placed.get().into_iter().map(|i| tile(i, true)).collect_view()}</div>
        <div class="pool">{(0..tiles.with_value(Vec::len)).map(|i| tile(i, false)).collect_view()}</div>
        {move || match checked.get() {
            None => view! { <button class="btn" disabled=move || placed.with(Vec::len) < len on:click=check>{t("Check")}</button> }.into_any(),
            Some(right) => view! {
                <div class=if right { "verdict right" } else { "verdict wrong" } role="status">
                    <b>{if right { t("That's right") } else { t("Not quite") }}</b>
                    {(!right).then(|| view! { <p>{t("The answer:")}" "<span class="jp">{word.get_value()}</span></p> })}
                    <button class="btn" on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
                </div>
            }.into_any(),
        }}
    }
}

/// Match: tap a word, then its meaning. A pair found on the first try scores.
#[component]
fn Pairs(words: Vec<CardInfo>, score: RwSignal<u32>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let ui = ctx.saved.with_untracked(|s| s.ui.clone());
    let n = words.len();
    // a card is (pair number, is the meaning side, text)
    let cards: Vec<(usize, bool, String)> =
        shuffled(words.iter().enumerate().flat_map(|(i, w)| [(i, false, w.front.clone()), (i, true, w.meaning.get(&ui))]).collect());
    let found = RwSignal::new(Vec::<usize>::new());
    let missed = RwSignal::new(Vec::<usize>::new());
    let sel = RwSignal::new(None::<usize>);
    let bad = RwSignal::new(None::<(usize, usize)>);
    let cards = StoredValue::new(cards);
    let tap = move |k: usize| {
        let (pair, side, text) = cards.with_value(|c| c[k].clone());
        if !side {
            ctx.saved.with_untracked(|s| audio::speak(s, &text));
        }
        match sel.get_untracked() {
            None => sel.set(Some(k)),
            Some(j) if j == k => sel.set(None),
            Some(j) => {
                let (p2, s2, _) = cards.with_value(|c| c[j].clone());
                sel.set(None);
                if p2 == pair && s2 != side {
                    if !missed.with_untracked(|m| m.contains(&pair)) {
                        score.update(|s| *s += 1);
                    }
                    found.update(|f| f.push(pair));
                    if found.with_untracked(Vec::len) == n {
                        // the round's score is already counted pair by pair
                        set_timeout(move || on_done.run(false), std::time::Duration::from_millis(500));
                    }
                } else {
                    missed.update(|m| m.extend([pair, p2]));
                    bad.set(Some((j, k)));
                    set_timeout(move || bad.set(None), std::time::Duration::from_millis(450));
                }
            }
        }
    };
    view! {
        <h2 class="t ask">{t("Pair each word with its meaning")}</h2>
        <div class="pairs">
            {(0..n * 2).map(|k| {
                let (pair, side, text) = cards.with_value(|c| c[k].clone());
                view! {
                    <button class="pair" class:jp=!side
                        class:sel=move || sel.get() == Some(k)
                        class:bad=move || bad.get().is_some_and(|(a, b)| a == k || b == k)
                        class:found=move || found.with(|f| f.contains(&pair))
                        disabled=move || found.with(|f| f.contains(&pair))
                        on:click=move |_| tap(k)>{text}</button>
                }
            }).collect_view()}
        </div>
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
