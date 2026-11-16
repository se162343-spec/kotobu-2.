//! Review: the flashcards. Cards come only from finished lessons and return on the day the
//! spaced-repetition engine picks. The warm-up on Today is the same session, capped at 20.
use std::collections::HashMap;
use std::sync::Arc;

use chrono::Datelike;
use kotobu_core::dates::DAY;
use kotobu_core::scheduler::{self, Options, MASTERED_LEVEL};
use leptos::prelude::*;

use crate::audio;
use crate::data::{now_ms, t, today, CardInfo};
use crate::icons::icon;
use crate::screens::{LangSwitch, ProfileButton};
use crate::ui::{failed, line_html, load, loading, sound_of, Say, TopBar};
use crate::{Ctx, View};

pub const WARMUP_CAP: usize = 20;

pub type Deck = HashMap<String, CardInfo>;

/// This language's card texts by id.
pub fn load_deck(lang: &str) -> RwSignal<Option<Result<Arc<Vec<CardInfo>>, String>>> {
    load::<Vec<CardInfo>>(format!("assets/content/{lang}/cards.json"))
}

#[component]
pub fn Review() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    let cards = RwSignal::new(load_deck(&lang.get_untracked()));
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            cards.set(load_deck(&l));
        }
        l
    });
    move || {
        let list = match cards.get().get() {
            Some(Ok(l)) => l,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        let s = ctx.saved.get();
        let now = now_ms();
        let mine = s.mine(&s.lang);
        let due = s.ready(&s.lang, now).len();
        let known = mine.iter().filter(|&&i| s.cards[i].srs.as_ref().is_some_and(|x| x.level >= MASTERED_LEVEL)).count();
        let learning = mine.len() - known;
        // the next seven days, today first
        let week: Vec<usize> = (0..7)
            .map(|d| {
                let end = kotobu_core::dates::start_of_day(now, d + 1);
                mine.iter()
                    .filter(|&&i| s.cards[i].srs.as_ref().and_then(|x| x.due).is_some_and(|x| x < end && (d == 0 || x >= end - DAY)))
                    .count()
                    + if d == 0 { mine.iter().filter(|&&i| s.cards[i].srs.is_none()).count() } else { 0 }
            })
            .collect();
        let top = *week.iter().max().unwrap_or(&1).max(&1);
        let bars = week
            .iter()
            .enumerate()
            .map(|(d, n)| {
                let day = today() + chrono::Duration::days(d as i64);
                let name = if d == 0 { t("Today") } else { t(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day.weekday().num_days_from_monday() as usize]) };
                view! { <li><span class="n">{*n}</span><span class="bar"><span style=format!("height: {}%", n * 100 / top)></span></span><span class="d">{name}</span></li> }
            })
            .collect_view();
        // word of the day: the same word all day, from the words of this language
        let words: Vec<&CardInfo> = list.iter().filter(|c| c.id.contains(':')).collect();
        let wotd = (!words.is_empty()).then(|| words[today().num_days_from_ce() as usize % words.len()].clone());
        let start = if due > 0 {
            view! {
                <div class="lesson-card review-card">
                    <div class="txt">
                        <p class="eyebrow"><span class="dot"></span>{t("Ready now")}</p>
                        <h2 class="t">{if due == 1 { t("1 card is waiting") } else { t("{n} cards are waiting").replace("{n}", &due.to_string()) }}</h2>
                        <p class="meta">{t("About {n} min").replace("{n}", &(due.min(100) / 6 + 1).to_string())}</p>
                    </div>
                    <div class="go"><button class="btn" on:click=move |_| ctx.view.set(View::Session(false))>{t("Start review")}{icon("arrow")}</button></div>
                </div>
            }
            .into_any()
        } else if mine.is_empty() {
            view! {
                <div class="lesson-card review-card"><div class="txt" style="padding-bottom: 20px">
                    <h2 class="t">{t("No cards yet")}</h2>
                    <p class="meta">{t("Words from your lessons arrive here.")}</p>
                </div>
                <div class="go"><button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Go to Learn")}{icon("arrow")}</button></div></div>
            }
            .into_any()
        } else {
            view! {
                <div class="lesson-card review-card"><div class="txt" style="padding-bottom: 20px">
                    <p class="eyebrow"><span class="dot"></span>{t("All caught up")}</p>
                    <h2 class="t">{t("Nothing to review right now")}</h2>
                    <p class="meta">{t("Your cards come back on the right day. See you then.")}</p>
                </div></div>
            }
            .into_any()
        };
        view! {
            <section class="review" aria-label=t("Review")>
                <div class="top toprow">
                    <h1 class="t">{t("Review")}</h1>
                    <div class="end phone-only"><LangSwitch compact=true/><ProfileButton/></div>
                </div>
                {start}
                <button class="row libraryrow" on:click=move |_| ctx.view.set(View::Library)>
                    <span class="ic">{icon("book")}</span>
                    <span class="tx"><b>{t("Library")}</b><span>{t("Your decks, kanji and your own words")}</span></span>
                    {icon("next")}
                </button>
                <ul class="stats3">
                    <li><b>{mine.len()}</b><span>{t("cards")}</span></li>
                    <li><b>{learning}</b><span>{t("learning")}</span></li>
                    <li><b>{known}</b><span>{t("well known")}</span></li>
                </ul>
                <div class="group">
                    <h2>{t("Coming up")}</h2>
                    <ul class="weekbars">{bars}</ul>
                </div>
                {wotd.map(|w| {
                    let snd = sound_of(&s, &w.front, &w.reading, "");
                    view! {
                        <div class="group">
                            <h2>{t("Word of the day")}</h2>
                            <div class="wotd">
                                <Say text=w.front.clone()/>
                                <div class="tx">
                                    <b class="jp" lang=s.lang.clone()>{w.front.clone()}</b>
                                    {(!snd.is_empty()).then(|| view! { <span class="rd">{if s.lang == "ja" && w.reading != w.front { format!("{} · {snd}", w.reading) } else { snd }}</span> })}
                                    <span>{w.meaning.get(&s.ui)}</span>
                                </div>
                            </div>
                        </div>
                    }
                })}
            </section>
        }
        .into_any()
    }
}

/// A review session. `warmup` is Today's first stop: at most 20 cards, yesterday's misses first.
#[component]
pub fn Session(warmup: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let deck = load_deck(&lang);
    on_cleanup(audio::hush);
    let queue = StoredValue::new(ctx.saved.with_untracked(|s| {
        let d = if warmup { s.due(&s.lang, now_ms()) } else { s.ready(&s.lang, now_ms()) };
        d.into_iter().take(if warmup { WARMUP_CAP } else { 100 }).collect::<Vec<usize>>()
    }));
    move || {
        let list = match deck.get() {
            Some(Ok(l)) => l,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        let by_id: Deck =
            ctx.saved.with_untracked(|s| crate::profile::with_custom(&list, s)).into_iter().map(|c| (c.id.clone(), c)).collect();
        view! { <Cards deck=Arc::new(by_id) queue=queue.get_value() warmup=warmup/> }.into_any()
    }
}

#[component]
fn Cards(deck: Arc<Deck>, queue: Vec<usize>, warmup: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let first = queue.len();
    let queue = RwSignal::new(queue);
    let pos = RwSignal::new(0usize);
    let shown = RwSignal::new(false);
    let again = RwSignal::new(0u32);
    let back = if warmup { View::Today } else { View::Review };
    let close = {
        let back = back.clone();
        Callback::new(move |_| ctx.view.set(back.clone()))
    };
    // the bar counts cards finished for today, not repeats
    let done = Signal::derive(move || pos.get().min(first + again.get() as usize).saturating_sub(again.get() as usize).min(first));
    let grade = move |g: u8| {
        let Some(i) = queue.with_untracked(|q| q.get(pos.get_untracked()).copied()) else { return };
        ctx.saved.update(|s| s.answer(i, g, now_ms()));
        if g == 1 {
            // forgotten: it comes back at the end of this session until it sticks
            again.update(|a| *a += 1);
            queue.update(|q| q.push(i));
        }
        audio::hush();
        shown.set(false);
        pos.update(|p| *p += 1);
    };
    let body = move || {
        let p = pos.get();
        let Some(i) = queue.with(|q| q.get(p).copied()) else {
            if warmup || ctx.saved.with_untracked(|s| s.due(&s.lang, now_ms()).is_empty()) {
                ctx.saved.update(|s| {
                    s.warm_on = Some(today());
                    s.check_day();
                });
            }
            let back = back.clone();
            return view! {
                <div class="step finish">
                    <div class="stamp" aria-hidden="true">{icon("check")}</div>
                    <h1 class="t">{if warmup { t("Warm-up done") } else { t("Review done") }}</h1>
                    <ul class="gains">
                        <li><b>{first}</b><span>{t("cards reviewed")}</span></li>
                        {(again.get_untracked() > 0).then(|| view! { <li><b>{again.get_untracked()}</b><span>{t("needed another look; they come first tomorrow")}</span></li> })}
                    </ul>
                    <button class="btn" on:click=move |_| ctx.view.set(back.clone())>{t("Continue")}{icon("arrow")}</button>
                </div>
            }
            .into_any();
        };
        let s = ctx.saved.get_untracked();
        let card = s.cards[i].clone();
        let Some(info) = deck.get(&card.id).cloned() else {
            // a card whose text is gone from the course: drop it from the session quietly
            pos.update(|p| *p += 1);
            return ().into_any();
        };
        let days = scheduler::preview(card.srs.as_ref(), now_ms(), &Options::default());
        let when = move |g: usize| match days[g] {
            0 => t("today"),
            1 => t("1 day"),
            n if n < 30 => t("{n} days").replace("{n}", &n.to_string()),
            n if n < 365 => t("{n} mo").replace("{n}", &(n / 30).to_string()),
            n => t("{n} yr").replace("{n}", &format!("{:.1}", n as f64 / 365.0)),
        };
        let snd = sound_of(&s, &info.front, &info.reading, "");
        let rd = if s.lang == "ja" && !info.reading.is_empty() && info.reading != info.front {
            if snd.is_empty() {
                info.reading.clone()
            } else {
                format!("{} · {snd}", info.reading)
            }
        } else {
            snd
        };
        let is_new = card.srs.is_none();
        let front = info.front.clone();
        let jl = s.lang.clone();
        let answer = move || {
            shown.get().then(|| {
                let ex = (!info.ex.is_empty()).then(|| view! {
                    <div class="ex"><p class="jp" lang=jl.clone() inner_html=line_html(&s, &kotobu_core::lang::japanese::extract_kanji_kana(&info.ex).0, &info.ex)></p><p>{info.exm.get(&s.ui)}</p></div>
                });
                view! {
                    <div class="back">
                        {(!rd.is_empty()).then(|| view! { <p class="rd">{rd.clone()}</p> })}
                        <p class="mn">{info.meaning.get(&s.ui)}</p>
                        {ex}
                        <Say text=front.clone() auto=true/>
                    </div>
                }
            })
        };
        let buttons = move || {
            if shown.get() {
                let b = |g: u8, cls: &'static str, label: String| {
                    view! {
                        <button class=format!("grade {cls}") on:click=move |_| grade(g)><b>{label}</b><span>{when(g as usize)}</span></button>
                    }
                };
                view! { <div class="grades">{b(1, "again", t("Again"))}{b(2, "hard", t("Hard"))}{b(3, "good", t("Good"))}{b(4, "easy", t("Easy"))}</div> }.into_any()
            } else {
                view! { <button class="btn" on:click=move |_| shown.set(true)>{t("Show answer")}</button> }.into_any()
            }
        };
        view! {
            <div class="step">
                <div class="flash" class:open=move || shown.get()>
                    {is_new.then(|| view! { <span class="newtag">{t("New")}</span> })}
                    <p class="big jp" style=format!("font-size: clamp(22px, {}px, 48px)", 260 / info.front.chars().count().max(1)) lang=ctx.saved.with_untracked(|s| s.lang.clone())>{info.front.clone()}</p>
                    {answer}
                </div>
                {buttons}
            </div>
        }
        .into_any()
    };
    view! {
        <section class="page lesson" aria-label=t("Review")>
            <TopBar done=done total=first.max(1) on_close=close/>
            {body}
        </section>
    }
}
