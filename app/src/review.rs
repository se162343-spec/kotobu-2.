//! Review: the flashcards. Cards come only from finished lessons and return on the day the
//! spaced-repetition engine picks. Discover (Beta 14, Today's first stop) is the same session: at most 20
//! due reviews, oldest and weakest first, then up to 5 new useful words marked Easy or Hard.
use std::collections::HashMap;
use std::sync::Arc;

use kotobu_core::scheduler::{self, Options};
use leptos::prelude::*;

use crate::audio;
use crate::data::{now_ms, t, today, CardInfo, KanjiInfo};
use crate::icons::icon;
use crate::ui::{failed, line_html, load, loading, sound_of, Say, SayProps, TopBar};
use crate::{Ctx, View};

pub const WARMUP_CAP: usize = 20;
/// New useful words a day in Discover.
pub const NEW_CAP: usize = 5;

/// Today's new useful words for Discover: words of today's lesson first (they match its topic), then the
/// words waiting from earlier lessons; at most 5 a day, counting the ones already met today.
pub fn discover_picks(s: &crate::data::Saved, deck: &[CardInfo], lesson: Option<&str>) -> Vec<CardInfo> {
    let met = s.disc_today();
    let left = NEW_CAP.saturating_sub(met.len());
    let day = Some(today());
    let waiting = |id: &str| match s.cards.iter().position(|c| c.id == id) {
        Some(i) => s.undiscovered(i, day),
        None => true,
    };
    let fresh = |c: &&CardInfo| crate::data::is_core_word(&c.id) && !met.iter().any(|(m, _)| m == &c.id) && waiting(&c.id);
    let topic = deck.iter().filter(|c| lesson.is_some_and(|l| c.home == l)).filter(fresh);
    let have: std::collections::HashSet<&str> = s.cards.iter().map(|c| c.id.as_str()).collect();
    let backlog = deck.iter().filter(|c| have.contains(c.id.as_str())).filter(fresh);
    let mut out: Vec<CardInfo> = vec![];
    for c in topic.chain(backlog) {
        if out.len() >= left {
            break;
        }
        if !out.iter().any(|x| x.id == c.id) {
            out.push(c.clone());
        }
    }
    out
}

pub type Deck = HashMap<String, CardInfo>;

/// This language's card texts by id.
pub fn load_deck(lang: &str) -> RwSignal<Option<Result<Arc<Vec<CardInfo>>, String>>> {
    load::<Vec<CardInfo>>(format!("assets/content/{lang}/cards.json"))
}

/// Beta 18: the Practice tab. One Review button (the words due), weak words, the Library and dictionary,
/// and the six games (they use only words you already know).
#[component]
pub fn Review() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let s = ctx.saved.get();
        let now = now_ms();
        let mine = s.mine(&s.lang);
        let due = s.ready(&s.lang, now).len();
        let strength = |i: usize| crate::data::strength(s.cards[i].srs.as_ref());
        let learning = mine.iter().filter(|&&i| strength(i) <= 2).count();
        let familiar = mine.iter().filter(|&&i| strength(i) == 3).count();
        let strong = mine.len() - learning - familiar;
        let weak = weak_queue(&s).len();
        let wide = ctx.vw.get() >= 960.0;
        let (title, sub) = if mine.is_empty() {
            (t("No cards yet"), t("Words from your lessons arrive here."))
        } else if due == 0 {
            (t("All caught up"), t("The next ones come back later. Try a game or a story."))
        } else if due == 1 {
            (t("1 word to review"), t("Words come back just before you would forget them. One tap, nothing to set up."))
        } else {
            (t("{n} words to review").replace("{n}", &due.to_string()), t("Words come back just before you would forget them. One tap, nothing to set up."))
        };
        let hero = view! {
            <div class="rcard strong phero">
                <div class="pagehead"><span class="eyebrow s">{t("Review")}</span><span class="faint">{if due == 0 { t("Done for today") } else { t("About {n} min").replace("{n}", &(due.min(100) / 6 + 1).to_string()) }}</span></div>
                <h2 class="t">{title}</h2>
                <p class="dim">{sub}</p>
                {(!mine.is_empty()).then(|| view! { <p class="faint small">{t("{a} learning · {b} familiar · {c} strong").replace("{a}", &learning.to_string()).replace("{b}", &familiar.to_string()).replace("{c}", &strong.to_string())}</p> })}
                {(due > 0).then(|| view! { <button class="btn" on:click=move |_| ctx.view.set(View::Session(false))>{t("Start review")}{icon("arrow")}</button> })}
                {mine.is_empty().then(|| view! { <button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Go to Learn")}{icon("arrow")}</button> })}
            </div>
        };
        let chart = if s.lang == "ko" { t("Hangul and your words") } else { t("Kana, kanji and your words") };
        let check = crate::screens::checkpoint_due(&s, today()).then(|| {
            let stage = (s.done.len() / 40 + 1).min(6).to_string();
            view! {
                <button class="row" on:click=move |_| ctx.view.set(View::Checkpoint(stage.clone()))>
                    <span class="tile-ic">{icon("flag")}</span><span class="tx"><b>{t("Monthly checkpoint")}</b><span>{t("A real-life reading or listening task")}</span></span>{icon("next")}
                </button>
            }
        });
        let rows = view! {
            <div class="rows">
                <button class="row" disabled=weak == 0 on:click=move |_| ctx.view.set(View::Weak)>
                    <span class="tile-ic">{icon("target")}</span><span class="tx"><b>{t("Weak words")}</b><span>{if weak == 0 { t("Nothing weak right now") } else { t("{n} words you often miss").replace("{n}", &weak.to_string()) }}</span></span>{icon("next")}
                </button>
                <button class="row" on:click=move |_| ctx.view.set(View::Library)>
                    <span class="tile-ic jp">{if s.lang == "ko" { "한" } else { "あ" }}</span><span class="tx"><b>{t("Library")}</b><span>{chart}</span></span>{icon("next")}
                </button>
                <button class="row" on:click=move |_| ctx.view.set(View::Dictionary)>
                    <span class="tile-ic">{icon("search")}</span><span class="tx"><b>{t("Dictionary")}</b><span>{t("Look up any word")}</span></span>{icon("next")}
                </button>
                {check}
            </div>
        };
        let games = crate::play::game_cards(&s.lang);
        view! {
            <section class="practice" aria-label=t("Practice")>
                <h1 class="t">{t("Practice")}</h1>
                {if wide { view! { <div class="ptop">{hero}{rows}</div> }.into_any() } else { view! { {hero}{rows} }.into_any() }}
                <div class="pagehead"><h2 class="t">{t("Games")}</h2><span class="faint">{t("Only words you already know")}</span></div>
                {games}
            </section>
        }
        .into_any()
    }
}

/// Beta 18: weak words: missed ones first, then the weakest that have been reviewed, at most 12.
pub fn weak_queue(s: &crate::data::Saved) -> Vec<usize> {
    let mut v: Vec<usize> = s
        .mine(&s.lang)
        .into_iter()
        .filter(|&i| {
            let c = &s.cards[i];
            s.missed.contains(&c.id) || c.srs.as_ref().is_some_and(|x| x.lapses > 0 && crate::data::strength(Some(x)) <= 2)
        })
        .collect();
    v.sort_by_key(|&i| (!s.missed.contains(&s.cards[i].id), crate::data::strength(s.cards[i].srs.as_ref())));
    v.truncate(12);
    v
}

/// A review session. `warmup` is Today's Discover: at most 20 due cards, then up to 5 new useful words.
#[component]
pub fn Session(warmup: bool, #[prop(optional)] weak: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let deck = load_deck(&lang);
    on_cleanup(audio::hush);
    let queue = StoredValue::new(ctx.saved.with_untracked(|s| {
        if weak {
            return weak_queue(s);
        }
        let d = if warmup { s.due(&s.lang, now_ms()) } else { s.ready(&s.lang, now_ms()) };
        // Beta 16: a light day clears more of the pile, oldest first, and brings no new words
        let cap = if s.is_light(today()) { crate::data::LIGHT_CAP } else { WARMUP_CAP };
        d.into_iter().take(if warmup { cap } else { 100 }).collect::<Vec<usize>>()
    }));
    move || {
        let list = match deck.get() {
            Some(Ok(l)) => l,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        let news = if warmup && !ctx.saved.with_untracked(|s| s.is_light(today())) {
            let lesson = ctx.levels.get_untracked().and_then(|lv| {
                ctx.saved
                    .with_untracked(|s| crate::data::next_stop(&lv, &s.done))
                    .map(|at| lv[at.level].units[at.unit].lessons[at.lesson].id.clone())
            });
            ctx.saved.with_untracked(|s| discover_picks(s, &list, lesson.as_deref()))
        } else {
            vec![]
        };
        let by_id: Deck =
            ctx.saved.with_untracked(|s| crate::profile::with_custom(&list, s)).into_iter().map(|c| (c.id.clone(), c)).collect();
        view! { <Cards deck=Arc::new(by_id) queue=queue.get_value() news=news warmup=warmup/> }.into_any()
    }
}

/// 1.0.3's picture for a card: found from the English meaning (exact, then the first words of each sense).
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct PicMap {
    h: HashMap<String, String>,
    a: Vec<String>,
    d: HashMap<String, String>,
}

fn pic_for(m: &PicMap, en: &str) -> Option<String> {
    if let Some(p) = m.d.get(en) {
        return Some(p.clone());
    }
    let strip = |s: &str| -> String {
        let s = s.trim().to_lowercase();
        ["to ", "a ", "an ", "the "].iter().find_map(|p| s.strip_prefix(p).map(|r| r.trim().to_string())).unwrap_or(s)
    };
    for sense in en.split([';', ',', '/']).take(3) {
        let verb = sense.trim_start().to_lowercase().starts_with("to ");
        let s = strip(sense);
        // the sense without its brackets, and without a trailing bracket note
        let mut depth = 0;
        let a: String = s
            .chars()
            .filter(|c| {
                match c {
                    '(' => depth += 1,
                    ')' => depth = (depth - 1).max(0),
                    _ => {}
                }
                depth == 0 && *c != ')'
            })
            .collect();
        let a = a.split_whitespace().collect::<Vec<_>>().join(" ");
        let b = if s.contains(')') { a.clone() } else { s.split('(').next().unwrap_or("").trim().to_string() };
        let mut tries = vec![s.clone(), a.clone(), b, strip(&a)];
        for x in tries.clone() {
            if x.len() > 3 && x.ends_with('s') {
                tries.push(x[..x.len() - 1].to_string());
            }
        }
        for h in tries.into_iter().filter(|h| !h.is_empty()) {
            if let Some(p) = m.h.get(&h) {
                if !(verb && m.a.contains(&h)) {
                    return Some(p.clone());
                }
            }
        }
    }
    None
}

#[component]
fn Cards(deck: Arc<Deck>, queue: Vec<usize>, news: Vec<CardInfo>, warmup: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let first = queue.len();
    // Discover's new words: which one is up, and the ones marked Hard (they come back as flashcards at the end)
    let news = Arc::new(news);
    let n_new = news.len();
    let npos = RwSignal::new(0usize);
    let later = RwSignal::new(Vec::<usize>::new());
    let hards = RwSignal::new(0usize);
    let queue = RwSignal::new(queue);
    let pos = RwSignal::new(0usize);
    let shown = RwSignal::new(false);
    // which side faces you; once the answer is shown the card turns both ways
    let turned = RwSignal::new(false);
    let again = RwSignal::new(0u32);
    let back = if warmup { View::Learn } else { View::Review };
    let total = Signal::derive(move || queue.with(|q| q.len()) + n_new + later.with(|l| l.len()));
    let close = {
        let back = back.clone();
        Callback::new(move |_| ctx.view.set(back.clone()))
    };
    let done = Signal::derive(move || pos.get() + npos.get());
    let kopen = RwSignal::new(None::<String>);
    // the answered card is swept away (left when forgotten, right when remembered) before the next is dealt
    let leaving = RwSignal::new(None::<bool>);
    let next_card = move |i: usize, g: u8| {
        ctx.saved.update(|s| {
            s.answer(i, g, now_ms());
            s.skill(1, g > 1);
        });
        if g == 1 {
            // Beta 14: forgotten cards are not asked again today; they come first tomorrow, one level down
            again.update(|a| *a += 1);
        }
        audio::hush();
        kopen.set(None);
        shown.set(false);
        turned.set(false);
        leaving.set(None);
        pos.update(|p| *p += 1);
    };
    let grade = move |g: u8| {
        if leaving.get_untracked().is_some() {
            return;
        }
        let Some(i) = queue.with_untracked(|q| q.get(pos.get_untracked()).copied()) else { return };
        leaving.set(Some(g > 1));
        let ms = if window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches()) { 0 } else { 230 };
        set_timeout(move || next_card(i, g), std::time::Duration::from_millis(ms));
    };
    // a new word met in Discover: Easy joins the spaced deck (back in 3 days), Hard comes back as a flashcard today
    let pick = {
        let news = news.clone();
        move |hard: bool| {
            if leaving.get_untracked().is_some() {
                return;
            }
            let Some(w) = news.get(npos.get_untracked()).cloned() else { return };
            leaving.set(Some(!hard));
            let ms =
                if window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches()) { 0 } else { 230 };
            set_timeout(
                move || {
                    ctx.saved.update(|s| s.discover(&w.id, hard, now_ms()));
                    if hard {
                        hards.update(|h| *h += 1);
                        if let Some(i) = ctx.saved.with_untracked(|s| s.cards.iter().position(|c| c.id == w.id)) {
                            later.update(|l| l.push(i));
                        }
                    }
                    audio::hush();
                    leaving.set(None);
                    npos.update(|p| *p += 1);
                    if npos.get_untracked() >= n_new {
                        let l = later.get_untracked();
                        later.set(vec![]);
                        queue.update(|q| q.extend(l));
                    }
                },
                std::time::Duration::from_millis(ms),
            );
        }
    };
    let pick = StoredValue::new(pick);
    let cur = RwSignal::new(String::new());
    let rev = RwSignal::new(false);
    let lift = RwSignal::new(false);
    let pics = load::<PicMap>("assets/pics-map.json".into());
    let kanji = load::<HashMap<String, KanjiInfo>>("assets/content/kanji.json".into());
    let flip = move || {
        lift.set(true);
        set_timeout(move || lift.set(false), std::time::Duration::from_millis(600));
        turned.update(|t| *t = !*t);
        if shown.get_untracked() {
            return;
        }
        shown.set(true);
        // Beta 12: turning a card no longer reads it out; the sound button and the P key do
    };
    // 1.0.3's keys: Space (or Enter, Right arrow) turns the card; then 1 and 2/Enter in two-button mode,
    // 1 to 4 (3 or Enter is Good) in four-button mode; P says the word
    let keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() || kopen.with_untracked(|k| k.is_some()) {
            return;
        }
        if pos.get_untracked() >= queue.with_untracked(|q| q.len()) {
            // a new word in Discover: 1 Hard, 2 or Enter Easy, P says it
            if npos.get_untracked() < n_new {
                match e.key().as_str() {
                    "1" => pick.with_value(|p| p(true)),
                    "2" | "Enter" => pick.with_value(|p| p(false)),
                    "p" | "P" => ctx.saved.with_untracked(|s| cur.with_untracked(|c| audio::speak(s, c))),
                    _ => return,
                }
                e.prevent_default();
            }
            return;
        }
        let four = ctx.saved.with_untracked(|s| s.four);
        let k = e.key();
        let open = shown.get_untracked();
        match (k.as_str(), open) {
            (" " | "Enter" | "ArrowRight", false) | (" " | "ArrowLeft", true) => flip(),
            ("1", true) => grade(1),
            ("2", true) => grade(if four { 2 } else { 3 }),
            ("Enter" | "ArrowRight", true) => grade(3),
            ("3", true) if four => grade(3),
            ("4", true) if four => grade(4),
            ("p" | "P", _) => ctx.saved.with_untracked(|s| cur.with_untracked(|c| audio::speak(s, c))),
            _ => return,
        }
        e.prevent_default();
    });
    on_cleanup(move || keys.remove());
    let body = move || {
        let p = pos.get();
        let Some(i) = queue.with(|q| q.get(p).copied()) else {
            let k = npos.get();
            if let Some(w) = news.get(k).cloned() {
                return new_word(w, pick).into_any();
            }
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
                    <h1 class="t">{if warmup { t("Discover done") } else { t("Review done") }}</h1>
                    <ul class="gains">
                        <li><b>{first}</b><span>{t("cards reviewed")}</span></li>
                        {(n_new > 0).then(|| view! { <li><b>{n_new}</b><span>{t("new words met")}</span></li> })}
                        {(again.get_untracked() > 0).then(|| view! { <li><b>{again.get_untracked()}</b><span>{t("to see again tomorrow")}</span></li> })}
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
        // the romaji line and the furigana are worked out whatever the switches say now, so that
        // turning either switch on or off mid-session always shows or hides them (beta 10 fix)
        let rd = if s.lang == "ko" {
            kotobu_core::lang::korean::romanize(&info.front)
        } else {
            kotobu_core::lang::japanese::kana_to_romaji(if info.reading.is_empty() { &info.front } else { &info.reading })
        };
        let furi = (s.lang == "ja" && !info.reading.is_empty() && info.reading != info.front).then(|| info.reading.clone());
        cur.set(info.front.clone());
        let is_new = card.srs.is_none();
        let level = info.home.split('.').next().unwrap_or("").to_string();
        let tag = {
            let level = level.clone();
            // Beta 16: the word's five dots, the same strength lessons, games and stories move
            let st = crate::data::strength(card.srs.as_ref());
            move || view! { <span class="ctag">{is_new.then(|| view! { <span class="new">{t("New")}</span> })}<span>{level.clone()}</span><crate::ui::Dots n=st label=true/></span> }
        };
        let en = info.meaning.en.clone();
        let pic = move || {
            let name = pics.get().and_then(|r| r.ok()).and_then(|m| pic_for(&m, &en));
            crate::read::pic(&name, "card")
        };
        let jl = s.lang.clone();
        let (front_txt, meaning, ex_jp, ex_en, ui) =
            (info.front.clone(), info.meaning.get(&s.ui), info.ex.clone(), info.exm.get(&s.ui), s.ui.clone());
        // the word always fits the card on one line: its size follows the card's width (container units),
        // so こんにちは never breaks onto a second line on a phone; very long lines may wrap
        let n = info.front.chars().count().max(1);
        let size = if n > 12 {
            "font-size: clamp(20px, 7cqw, 30px)".to_string()
        } else {
            format!("font-size: clamp(20px, calc((100cqw - 16px) / {:.2}), 54px)", n as f32 * 1.08)
        };
        let word = {
            let (front_txt, size, jl, furi) = (front_txt.clone(), size.clone(), jl.clone(), furi.clone());
            move || {
                let shown = ctx.saved.with(|s| s.furigana);
                // Beta 14: furigana only over the kanji (お願いします gets ねが over 願, nothing over the kana)
                let html = match (&furi, shown) {
                    (Some(r), true) => ctx.saved.with(|s| crate::ui::tidy_ruby(s, &kotobu_core::lang::japanese::word_ruby(&front_txt, r))),
                    _ => kotobu_core::lang::japanese::escape_html(&front_txt),
                };
                view! { <p class="big jp" class:wrap={n > 12} style=size.clone() lang=jl.clone() inner_html=html></p> }
            }
        };
        let romaji = {
            let rd = rd.clone();
            move || (ctx.saved.with(|s| s.romaji) && !rd.is_empty()).then(|| view! { <p class="rd">{rd.clone()}</p> })
        };
        let example = {
            let (jl, ex_jp, ex_en) = (jl.clone(), ex_jp.clone(), ex_en.clone());
            move || {
                (!ex_jp.is_empty()).then(|| {
                    let html = ctx.saved.with(|s| line_html(s, &kotobu_core::lang::japanese::extract_kanji_kana(&ex_jp).0, &ex_jp));
                    view! { <div class="ex"><p class="jp" lang=jl.clone() inner_html=html></p><p>{ex_en.clone()}</p></div> }
                })
            }
        };
        let _ = ui;
        let speak = Say(SayProps { text: front_txt.clone(), big: false, auto: false });
        let speak_back = Say(SayProps { text: front_txt.clone(), big: false, auto: false });
        let front = {
            let (word, romaji, tag, meaning) = (word.clone(), romaji.clone(), tag.clone(), meaning.clone());
            move || {
                if rev.get() {
                    view! { <div class="mean">{tag()}<p class="mn big">{meaning.clone()}</p></div> }.into_any()
                } else {
                    view! { {tag()}{word()}{romaji()} }.into_any()
                }
            }
        };
        let chips = {
            let mut seen = Vec::new();
            for ch in info.front.chars().filter(|c| kotobu_core::lang::japanese::is_kanji(*c)) {
                if !seen.contains(&ch) {
                    seen.push(ch);
                }
            }
            move || {
                let seen = seen.clone();
                (!seen.is_empty()).then(|| {
                    let btns = seen
                        .into_iter()
                        .map(|ch| {
                            let c = ch.to_string();
                            let c2 = c.clone();
                            let m = move || kanji.get().and_then(|r| r.ok()).and_then(|k| k.get(&c2).map(|i| i.0.get(&ctx.saved.with(|s| s.ui.clone())))).unwrap_or_default();
                            view! { <button class="kchip" on:click=move |e| { e.stop_propagation(); kopen.set(Some(c.clone())); }><b class="jp" lang="ja">{ch}</b><span>{m}</span></button> }
                        })
                        .collect_view();
                    view! { <div class="kchips"><small>{t("Tap a kanji for details")}</small><div>{btns}</div></div> }
                })
            }
        };
        let back_face = {
            let (word, romaji, tag, meaning) = (word.clone(), romaji.clone(), tag.clone(), meaning.clone());
            move || {
                let (meaning, word, romaji) = (meaning.clone(), word.clone(), romaji.clone());
                view! {
                    {tag()}
                    {pic()}
                    {move || (!rev.get()).then(|| view! { <p class="mn big">{meaning.clone()}</p> })}
                    {move || rev.get().then(|| view! { {word()}{romaji()} })}
                    <div class="rule"></div>
                    {example()}
                    {chips()}
                }
            }
        };
        let buttons = move || {
            if shown.get() {
                let b = |g: u8, cls: &'static str, label: String| {
                    view! {
                        <button class=format!("grade {cls}") on:click=move |_| grade(g)><b>{label}</b><span>{when(g as usize)}</span></button>
                    }
                };
                if ctx.saved.with(|s| s.four) {
                    view! { <div class="grades">{b(1, "again", t("Again"))}{b(2, "hard", t("Hard"))}{b(3, "good", t("Good"))}{b(4, "easy", t("Easy"))}</div> }.into_any()
                } else {
                    view! { <div class="grades two">{b(1, "again", t("Don't remember"))}{b(3, "good", t("Remember"))}</div> }.into_any()
                }
            } else {
                view! { <button class="btn" on:click=move |_| flip()>{t("Show answer")}</button> }.into_any()
            }
        };
        view! {
            <div class="step">
                <div class="quick" role="group" aria-label=t("Card display")>
                    <button aria-pressed=move || ctx.saved.with(|s| s.romaji).to_string() on:click=move |_| ctx.saved.update(|s| s.romaji = !s.romaji)><i></i>"Romaji"</button>
                    <button aria-pressed=move || ctx.saved.with(|s| s.furigana).to_string() on:click=move |_| ctx.saved.update(|s| s.furigana = !s.furigana)><i></i>"Furigana"</button>
                    <button aria-pressed=move || rev.get().to_string() on:click=move |_| rev.update(|r| *r = !*r)><i></i>{t("Reverse")}</button>
                </div>
                <div class="card-scene deal" class:lift=move || lift.get() class:out-l=move || leaving.get() == Some(false) class:out-r=move || leaving.get() == Some(true) tabindex="0" role="button" aria-label=t("Flashcard. Press space or enter to flip.") on:click=move |_| flip()>
                    <div class="card3" class:flipped=move || turned.get()>
                        <div class="face front"><span class="spk" on:click=|e| e.stop_propagation()>{speak}</span>{front}</div>
                        <div class="face back"><span class="spk" on:click=|e| e.stop_propagation()>{speak_back}</span>{back_face}</div>
                    </div>
                </div>
                {let deck2 = deck.clone(); move || kopen.get().map(|c| kanji_sheet(c, kanji, deck2.clone(), kopen))}
                {buttons}
                <p class="hint">{move || if ctx.saved.with(|s| s.four) { t("Space to flip · 1 Again · 2 Hard · 3/Enter Good · 4 Easy · P = pronounce · Esc = end") } else { t("Tap or Space to flip · 1 Don't remember · 2/Enter Remember · P = pronounce · Esc = end") }}</p>
            </div>
        }
        .into_any()
    };
    let _ = (first, hards);
    view! {
        <section class="page lesson" aria-label=t("Review")>
            <TopBar done=done total=total on_close=close/>
            {body}
        </section>
    }
}

/// Discover: a new useful word, shown whole (word, reading, meaning, example), with Hard and Easy.
fn new_word(w: CardInfo, pick: StoredValue<impl Fn(bool) + Send + Sync + 'static>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let jl = s.lang.clone();
    let rd = sound_of(&s, &w.front, &w.reading, "");
    let front = w.front.clone();
    let word = move || {
        let html = ctx.saved.with(|s| {
            if s.lang == "ja" && s.furigana {
                crate::ui::tidy_ruby(s, &kotobu_core::lang::japanese::word_ruby(&front, &w.reading))
            } else {
                kotobu_core::lang::japanese::escape_html(&front)
            }
        });
        view! { <p class="big jp" lang=jl.clone() inner_html=html></p> }
    };
    let ex = (!w.ex.is_empty()).then(|| {
        let html = line_html(&s, &kotobu_core::lang::japanese::extract_kanji_kana(&w.ex).0, &w.ex);
        view! { <div class="ex"><p class="jp" lang=s.lang.clone() inner_html=html></p><p>{w.exm.get(&s.ui)}</p></div> }
    });
    let level = w.home.split('.').next().unwrap_or("").to_string();
    view! {
        <div class="step">
            <p class="eyebrow center"><span class="dot"></span>{t("New word")}</p>
            <div class="card-scene deal discover">
                <div class="card3"><div class="face front">
                    <span class="spk"><Say text=w.front.clone()/></span>
                    <span class="ctag"><span class="new">{t("New")}</span><span>{level}</span></span>
                    {word}
                    {(!rd.is_empty()).then(|| view! { <p class="rd">{rd.clone()}</p> })}
                    <p class="mn big">{w.meaning.get(&s.ui)}</p>
                    <div class="rule"></div>
                    {ex}
                </div></div>
            </div>
            <div class="grades two">
                <button class="grade again" on:click=move |_| pick.with_value(|p| p(true))><b>{t("Hard")}</b><span>{t("practise it today")}</span></button>
                <button class="grade good" on:click=move |_| pick.with_value(|p| p(false))><b>{t("Easy")}</b><span>{t("back in 3 days")}</span></button>
            </div>
            <p class="hint">{t("1 Hard · 2/Enter Easy · P = pronounce · Esc = end")}</p>
        </div>
    }
}

/// A kanji's details over the card: meaning, each reading with its sound, and words that use it.
fn kanji_sheet(
    c: String,
    kanji: RwSignal<Option<Result<Arc<HashMap<String, KanjiInfo>>, String>>>,
    deck: Arc<Deck>,
    kopen: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let info = kanji.get_untracked().and_then(|r| r.ok()).and_then(|k| k.get(&c).cloned());
    let said = |label: String, all: &str| {
        all.split(['、', ','])
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .map(|r| {
                let plain: String = r.chars().filter(|ch| !"()（）.-・".contains(*ch)).collect();
                view! { <div class="wotd"><Say text=plain/><div class="tx"><b class="jp" lang="ja">{r.to_string()}</b><span>{label.clone()}</span></div></div> }
            })
            .collect_view()
    };
    let mut ws: Vec<&CardInfo> = deck.values().filter(|w| w.id.contains(':') && w.front.contains(c.as_str())).collect();
    ws.sort_by(|a, b| a.front.chars().count().cmp(&b.front.chars().count()).then(a.id.cmp(&b.id)));
    let words = ws
        .into_iter()
        .take(3)
        .map(|w| {
            view! {
                <div class="wotd"><Say text=w.front.clone()/>
                    <div class="tx"><b class="jp" lang="ja">{w.front.clone()}</b><span class="rd">{sound_of(&s, &w.front, &w.reading, "")}</span><span>{w.meaning.get(&s.ui)}</span></div>
                    {(!w.ex.is_empty()).then(|| { let html = line_html(&s, &kotobu_core::lang::japanese::extract_kanji_kana(&w.ex).0, &w.ex); view! { <p class="jp exs" lang="ja" inner_html=html></p> } })}</div>
            }
        })
        .collect_view();
    let head = info.clone().map(|k| k.0.get(&s.ui)).unwrap_or_default();
    let body = info
        .map(|k| view! { <h3>{t("Readings")}</h3><div class="results">{said(t("On reading"), &k.1)}{said(t("Kun reading"), &k.2)}</div> });
    view! {
        <div class="kback" on:click=move |_| kopen.set(None)></div>
        <div class="ksheet" role="dialog" aria-label=t("Kanji details")>
            <div class="khead"><p class="big jp" lang="ja">{c.clone()}</p><div><b>{head}</b></div>
                <button class="ghostx" aria-label=t("Close") on:click=move |_| kopen.set(None)>{icon("close")}</button></div>
            {body}
            <h3>{t("Words with this kanji")}</h3><div class="results">{words}</div>
        </div>
    }
}
