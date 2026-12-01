//! A lesson in four parts, always in the same order: Learn, Practise, Challenge, Use it (beta 10).
//! It opens with the scene you will play at the end (translations behind a switch), and each part opens
//! with a title card. Learn meets the phrases in pairs, each checked straight away; Practise goes from
//! recognising to recalling to producing; Challenge is a 30-second speed round; Use it is the scene.
//! The lesson keeps a streak, fills three mastery bars per phrase, skips easy checks on a hot streak,
//! and brings a missed step back a few steps later.
use std::collections::HashSet;
use std::sync::Arc;

use kotobu_core::lang::japanese;
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, CardInfo, KanjiInfo, LessonFile, Line, Phrase, Strokes};
use crate::draw::{strokes_of, Board};
use crate::icons::icon;
use crate::ui::{failed, line_html, load, loading, shuffled, sound_of, Choice, Say};
use crate::{Ctx, View};

/// One kind of step. The numbers are phrase indexes in the lesson.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// the opening: the scene you will play at the end
    Hook,
    /// the title card of part `k`
    Part(usize),
    Meet(usize),
    /// hear it, pick what it means (a script lesson picks the written letters)
    Hear(usize),
    /// which of the pair fits this moment
    Compare(usize, usize),
    Draw(String),
    /// Beta 15: hear a letter you just wrote, then write it again with no guide (script lessons)
    Memory(String),
    /// all the phrases again, side by side, before practice
    Recap,
    Match,
    /// hear it, pick the written line
    Listen(usize),
    /// right or wrong: (shown phrase, meaning of)
    TrueFalse(Vec<(usize, usize)>),
    Dictation(usize),
    Gap(usize),
    Build(usize),
    SayIt(usize),
    /// Beta 14: one of today's Hard words from Discover, met again inside the lesson
    Tricky(usize),
    Speed,
    Scene,
}

/// A step in the lesson's plan: its part (0 Learn, 1 Practise, 2 Challenge, 3 Use it), the group it belongs
/// to inside the part, whether a hot streak may skip it, and whether it is a second try.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    step: Step,
    part: usize,
    group: String,
    easy: bool,
    again: bool,
}

/// Big phrase sizes itself to the card: one line up to 12 letters, then a smaller wrapped size.
fn fit_wraps(text: &str) -> bool {
    text.chars().count() > 12
}

fn fit_style(text: &str) -> String {
    let n = text.chars().count().max(1);
    if n > 12 {
        "font-size: clamp(20px, 7cqw, 28px)".to_string()
    } else {
        format!("font-size: clamp(20px, calc(100cqw / {:.2}), 40px)", n as f32 * 1.06)
    }
}

fn part_names() -> [String; 4] {
    [t("Learn"), t("Practise"), t("Challenge"), t("Use it")]
}

/// The phrase a step practises, and how far it takes it: 1 recognise, 2 recall, 3 produce.
fn mastery_of(step: &Step) -> Option<(usize, u8)> {
    match step {
        Step::Hear(k) | Step::Listen(k) | Step::Compare(_, k) => Some((*k, 1)),
        Step::Dictation(k) | Step::Gap(k) => Some((*k, 2)),
        Step::Build(k) | Step::SayIt(k) => Some((*k, 3)),
        _ => None,
    }
}

/// Up to two other phrases' lines or meanings, to stand next to the right answer.
fn others(ps: &[Phrase], i: usize, pick: fn(&Phrase) -> &String) -> Vec<String> {
    let right = pick(&ps[i]);
    let mut seen = HashSet::new();
    shuffled((0..ps.len()).filter(|&k| k != i).map(|k| pick(&ps[k]).clone()).filter(|x| x != right && seen.insert(x.clone())).collect())
        .into_iter()
        .take(2)
        .collect()
}

/// The letters of a line you can spell from tiles (no spaces or punctuation), when it is short enough.
fn letters(text: &str) -> Vec<String> {
    text.chars().filter(|c| c.is_alphanumeric()).map(String::from).collect()
}

/// The lesson's plan. Every phrase is met, checked at once, compared or recapped, then practised from
/// recognising to producing; the speed round and the scene close it.
fn plan(f: &LessonFile, drawable: &dyn Fn(&str) -> bool) -> Vec<Item> {
    let l = &f.lesson;
    let script = l.kind == "script";
    let n = l.phrases.len();
    let mut v = Vec::new();
    let push = |v: &mut Vec<Item>, step: Step, part: usize, group: &str, easy: bool| {
        v.push(Item { step, part, group: group.to_string(), easy, again: false })
    };
    push(&mut v, Step::Hook, 0, "", false);
    if n == 0 {
        return v;
    }
    // Learn: in pairs
    push(&mut v, Step::Part(0), 0, "", false);
    let mut drawn = HashSet::new();
    let pairs: Vec<Vec<usize>> = (0..n).collect::<Vec<_>>().chunks(2).map(<[usize]>::to_vec).collect();
    let np = pairs.len();
    for (pi, pair) in pairs.iter().enumerate() {
        let g = t("Pair {n} of {m}").replace("{n}", &(pi + 1).to_string()).replace("{m}", &np.to_string());
        for (j, &k) in pair.iter().enumerate() {
            push(&mut v, Step::Meet(k), 0, &g, false);
            if script {
                // a script lesson writes every new letter right after meeting it (Beta 15: the whole row, お too)
                for c in l.phrases[k].text.chars().map(String::from).filter(|c| drawable(c)) {
                    if drawn.insert(c.clone()) {
                        push(&mut v, Step::Draw(c), 0, &g, false);
                    }
                }
            }
            if j == 0 || script {
                push(&mut v, Step::Hear(k), 0, &g, j == 0);
            } else {
                push(&mut v, Step::Compare(pair[0], k), 0, &g, false);
            }
        }
    }
    // the writing note: the new kanji; with none, a recap of all the phrases
    let kanji: Vec<String> = if script {
        vec![]
    } else {
        l.phrases.iter().flat_map(|p| p.new_kanji.clone()).filter(|c| drawable(c)).filter(|c| drawn.insert(c.clone())).take(3).collect()
    };
    if kanji.is_empty() {
        push(&mut v, Step::Recap, 0, &t("Recap"), false);
    } else {
        for c in kanji {
            push(&mut v, Step::Draw(c), 0, &t("Writing note"), false);
        }
    }
    // Practise: recognise, recall, produce
    push(&mut v, Step::Part(1), 1, "", false);
    let (rec, cal, pro) = (t("Recognise"), t("Recall"), t("Produce"));
    if n >= 3 {
        push(&mut v, Step::Match, 1, &rec, false);
    }
    // Beta 15: a script lesson already heard every letter in Learn, so it skips "which did you hear?" here
    if !script {
        push(&mut v, Step::Listen(n / 2), 1, &rec, true);
    }
    if n >= 2 {
        let tf: Vec<(usize, usize)> = vec![(0, 0), (1, 2 % n), (n - 1, n - 1)];
        push(&mut v, Step::TrueFalse(tf), 1, &rec, false);
    }
    // ...and writes two of its new letters from memory instead (Run picks which ones)
    if script {
        let mut written: Vec<&String> = drawn.iter().collect();
        written.sort();
        for c in written.into_iter().take(2) {
            push(&mut v, Step::Memory(c.clone()), 1, &cal, false);
        }
    }
    // dictation: the shortest line that is still a few letters long
    if let Some(k) =
        (0..n).filter(|&k| (2..=8).contains(&letters(&l.phrases[k].text).len())).min_by_key(|&k| letters(&l.phrases[k].text).len())
    {
        push(&mut v, Step::Dictation(k), 1, &cal, false);
    }
    if let Some(k) = (0..n).find(|&k| l.phrases[k].gap.is_some()) {
        push(&mut v, Step::Gap(k), 1, &cal, false);
    }
    // Beta 15: no "spot the mistake" any more; it judged the very same pairs as true or false
    let in_scene = scene_builds(l);
    let builds: Vec<usize> =
        (0..n).filter(|&k| tiles_for(&l.phrases[k]).is_some() && !in_scene.contains(&l.phrases[k].text)).take(2).collect();
    for k in builds {
        push(&mut v, Step::Build(k), 1, &pro, false);
    }
    push(&mut v, Step::SayIt(0), 1, &pro, false);
    // Challenge and Use it
    push(&mut v, Step::Part(2), 2, "", false);
    push(&mut v, Step::Speed, 2, &t("Speed round"), false);
    if !l.scene.beats.is_empty() || f.branch.is_some() {
        push(&mut v, Step::Part(3), 3, "", false);
        push(&mut v, Step::Scene, 3, &t("Role-play"), false);
    }
    // Beta 12: no title card before each part; the bar at the top already names the part
    v.retain(|x| !matches!(x.step, Step::Part(_)));
    v
}

/// What each part's title card says.
fn part_card(k: usize, script: bool) -> (String, Vec<String>, String) {
    match k {
        0 => (
            if script {
                t("Meet the letters in pairs. Each one is checked right away.")
            } else {
                t("Meet the phrases in pairs. Each one is checked right away.")
            },
            vec![t("Learn, check, learn, compare"), t("Then a short note to remember")],
            t("About 3 min"),
        ),
        1 => (
            t("From easiest to hardest: first recognise, then recall, then produce."),
            vec![t("Recognise · match, listen, true or false"), t("Recall · dictation, fill the gap"), t("Produce · build it, say it")],
            t("About 3 min"),
        ),
        2 => (t("Thirty seconds to answer as many as you can."), vec![t("Speed round")], t("30 seconds")),
        _ => (
            if script {
                t("Back to the opening. This time you read every sign.")
            } else {
                t("Back to the opening scene. This time you take part.")
            },
            vec![t("Role-play")],
            t("About 1 min"),
        ),
    }
}

/// Word tiles for a Build step: the lesson's own, else the words of a spaced line, else a short line cut into
/// pieces of two or three letters (shortcut: such pieces are not grammar words; fine for ordering practice).
fn tiles_for(p: &Phrase) -> Option<(Vec<String>, bool)> {
    if p.tiles.len() >= 2 {
        return Some((p.tiles.clone(), p.tiles_join_with_space));
    }
    let words: Vec<String> = p.text.split_whitespace().map(String::from).collect();
    if words.len() >= 2 {
        return Some((words, true));
    }
    let cs: Vec<char> = p.text.chars().collect();
    if cs.len() < 4 {
        return None;
    }
    let size = if cs.len() <= 6 { 2 } else { 3 };
    let mut parts: Vec<String> = cs.chunks(size).map(|c| c.iter().collect()).collect();
    if parts.len() > 2 && parts.last().is_some_and(|l| l.chars().count() == 1) {
        let last = parts.pop().unwrap_or_default();
        if let Some(prev) = parts.last_mut() {
            prev.push_str(&last);
        }
    }
    (parts.len() >= 2).then_some((parts, false))
}

/// What you say in a scene beat: your own line if the beat has one, else the phrase it practises.
fn beat_answer(l: &crate::data::Lesson, b: &crate::data::Beat) -> Phrase {
    let p = l.phrases.get(b.phrase).cloned().unwrap_or_default();
    match &b.your_line {
        Some(y) if y.text != p.text => Phrase { text: y.text.clone(), meaning: y.translation.clone(), ..Phrase::default() },
        _ => p,
    }
}

/// The lines you put together as your replies in the scene. A script lesson's scene is reading signs,
/// so there you pick instead; so do lines that are a single word.
fn scene_builds(l: &crate::data::Lesson) -> HashSet<String> {
    if l.kind == "script" {
        return HashSet::new();
    }
    // only lines that come apart into real words (the lesson's own tiles, or words between spaces);
    // cutting a single word into pieces would make an odd reply
    let words = |p: &Phrase| p.tiles.len() >= 2 || p.text.split_whitespace().count() >= 2;
    l.scene.beats.iter().map(|b| beat_answer(l, b)).filter(|p| words(p)).map(|p| p.text).collect()
}

#[component]
pub fn LessonPlayer(id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let file = load::<LessonFile>(format!("assets/content/{lang}/lessons/{id}.{ui}.json"));
    let strokes = load::<Strokes>("assets/content/strokes.json".into());
    let kanji = load::<std::collections::HashMap<String, KanjiInfo>>("assets/content/kanji.json".into());
    let deck = crate::review::load_deck(&lang);
    on_cleanup(audio::hush);

    move || {
        let (f, st, kj, d) = match (file.get(), strokes.get(), kanji.get(), deck.get()) {
            (Some(Ok(f)), Some(Ok(s)), Some(Ok(k)), Some(d)) => (f, s, k, d.unwrap_or_default()),
            (Some(Err(e)), _, _, _) | (_, Some(Err(e)), _, _) | (_, _, Some(Err(e)), _) => return failed(&e),
            _ => return loading(),
        };
        // today's Hard words from Discover, at most two, practised again inside the lesson
        let tricky: Vec<CardInfo> = ctx.saved.with_untracked(|s| {
            s.disc_today()
                .into_iter()
                .filter(|(_, hard)| *hard)
                .filter_map(|(id, _)| d.iter().find(|c| c.id == id).cloned())
                .take(2)
                .collect()
        });
        let pool: Vec<String> = d.iter().filter(|c| crate::data::is_core_word(&c.id)).take(80).map(|c| c.meaning.get(&ui)).collect();
        // Beta 15: the speed round also mixes in words you already know and today's Discover words, so
        // thirty seconds is not the same three phrases over and over
        let extra: Vec<(String, String)> = ctx.saved.with_untracked(|s| {
            let today: Vec<String> = s.disc_today().into_iter().map(|(id, _)| id).collect();
            let known: Vec<String> =
                shuffled(s.mine(&lang).into_iter().filter(|&i| s.cards[i].srs.is_some()).map(|i| s.cards[i].id.clone()).collect());
            today
                .into_iter()
                .chain(known)
                .filter_map(|id| d.iter().find(|c| c.id == id))
                .map(|c| (c.front.clone(), c.meaning.get(&ui)))
                .filter(|(f, m)| !f.is_empty() && !m.is_empty())
                .take(10)
                .collect()
        });
        view! { <Run f=f strokes=st kanji=kj tricky=tricky pool=pool extra=extra/> }.into_any()
    }
}

/// How the lesson is going, for the header and the last page.
#[derive(Clone, Default)]
struct Score {
    asked: u32,
    right: u32,
    streak: u32,
    best: u32,
    skipped: u32,
    speed: u32,
    mastery: Vec<u8>,
    missed: HashSet<usize>,
}

/// Say a line slowly (the Kotobu clip at 60% speed, same pitch).
fn say_slow(text: &str) {
    let ctx = expect_context::<Ctx>();
    let (s, text) = (ctx.saved.get_untracked(), text.to_string());
    leptos::task::spawn_local(async move { audio::say(&s, &s.lang.clone(), &text, 0.6).await });
}

#[component]
fn Slow(text: String) -> impl IntoView {
    view! { <button class="say slow" aria-label=t("Listen slowly") on:click=move |_| say_slow(&text)>"½×"</button> }
}

#[component]
fn Run(
    f: Arc<LessonFile>,
    strokes: Arc<Strokes>,
    kanji: Arc<std::collections::HashMap<String, KanjiInfo>>,
    tricky: Vec<CardInfo>,
    pool: Vec<String>,
    extra: Vec<(String, String)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let steps = {
        let st = strokes.clone();
        let mut v = plan(&f, &move |c| strokes_of(&st, c).is_some());
        // Beta 15: no two runs of a lesson feel the same. Exercises inside each practice group come in a
        // fresh order, and the letters written from memory are any two of the ones met today.
        let mut i = 0;
        while i < v.len() {
            let j = (i..v.len()).find(|&j| v[j].part != v[i].part || v[j].group != v[i].group).unwrap_or(v.len());
            if v[i].part == 1 && j - i > 1 {
                let run: Vec<Item> = shuffled(v[i..j].to_vec());
                v.splice(i..j, run);
            }
            i = j;
        }
        let met: Vec<String> =
            shuffled(v.iter().filter_map(|x| if let Step::Draw(c) = &x.step { Some(c.clone()) } else { None }).collect());
        let mut met = met.into_iter();
        for x in v.iter_mut() {
            if let Step::Memory(c) = &mut x.step {
                if let Some(m) = met.next() {
                    *c = m;
                }
            }
        }
        // Beta 14: today's Hard words come back at the end of Practise
        let at = v.iter().position(|x| x.part >= 2).unwrap_or(v.len());
        for k in (0..tricky.len()).rev() {
            v.insert(at, Item { step: Step::Tricky(k), part: 1, group: t("Today's tricky words"), easy: false, again: false });
        }
        RwSignal::new(v)
    };
    let tricky = Arc::new(tricky);
    let extra = Arc::new(extra);
    let pool = Arc::new(pool);
    let pos = RwSignal::new(0usize);
    let score = RwSignal::new(Score { mastery: vec![0; f.lesson.phrases.len()], ..Score::default() });
    // right or wrong, the lesson moves on; a miss comes back once, a few steps later (before the Challenge)
    let next = Callback::new(move |right: bool| {
        let i = pos.get_untracked();
        let item = steps.with_untracked(|s| s.get(i).cloned());
        if let Some(item) = item {
            let graded = !matches!(item.step, Step::Hook | Step::Part(_) | Step::Meet(_) | Step::Draw(_) | Step::Memory(_) | Step::Recap);
            if graded {
                score.update(|sc| {
                    sc.asked += 1;
                    if right {
                        sc.right += 1;
                        sc.streak += 1;
                        sc.best = sc.best.max(sc.streak);
                        if let Some((k, lv)) = mastery_of(&item.step) {
                            if let Some(m) = sc.mastery.get_mut(k) {
                                *m = (*m).max(lv);
                            }
                        }
                        if matches!(item.step, Step::Match | Step::TrueFalse(_)) {
                            sc.mastery.iter_mut().for_each(|m| *m = (*m).max(1));
                        }
                    } else {
                        sc.streak = 0;
                        if let Some((k, _)) = mastery_of(&item.step) {
                            sc.missed.insert(k);
                        }
                    }
                });
            }
            let comes_back = graded && !right && !item.again && !matches!(item.step, Step::Scene | Step::Speed);
            if comes_back {
                steps.update(|s| {
                    let stop = s.iter().position(|x| x.part >= 2).unwrap_or(s.len());
                    let at = (i + 3).min(stop).max(i + 1).min(s.len());
                    s.insert(at, Item { again: true, easy: false, ..item.clone() });
                });
            }
        }
        audio::hush();
        // on a hot streak the easy checks are skipped
        let mut p = i + 1;
        while steps.with_untracked(|s| s.get(p).is_some_and(|x| x.easy && !x.again)) && score.with_untracked(|sc| sc.streak >= 4) {
            p += 1;
            score.update(|sc| sc.skipped += 1);
        }
        pos.set(p);
        if let Some(el) = document().query_selector(".page.lesson").ok().flatten() {
            el.scroll_into_view_with_bool(true);
        }
    });
    let close = Callback::new(move |_| ctx.view.set(View::Learn));
    let f2 = f.clone();
    let script = f.lesson.kind == "script";
    let body = move || {
        let i = pos.get();
        let Some(item) = steps.with(|s| s.get(i).cloned()) else {
            return view! { <Finish f=f2.clone() score=score.get_untracked()/> }.into_any();
        };
        let f = f2.clone();
        let l = &f.lesson;
        let s = ctx.saved.get_untracked();
        let jl = s.lang.clone();
        let ruby_of = |p: &Phrase| if p.ruby.is_empty() { f.furi.get(&p.text).cloned().unwrap_or_default() } else { p.ruby.clone() };
        let inner = match item.step.clone() {
            Step::Hook => view! { <Hook f=f.clone() on_done=next/> }.into_any(),
            Step::Part(k) => {
                let (about, items, time) = part_card(k, script);
                let names = part_names();
                view! {
                    <div class="partcard">
                        <p class="pnum">{k + 1}<span>" / 4"</span></p>
                        <h2 class="t">{names[k].clone()}</h2>
                        <p class="about">{about}</p>
                        <ul>{items.into_iter().map(|x| view! { <li>{x}</li> }).collect_view()}</ul>
                        <p class="ptime">{time}</p>
                        <div class="parts">{names.iter().enumerate().map(|(j, n)| view! {
                            <span class:done={j < k} class:now={j == k}><b>{if j < k { "✓".to_string() } else { (j + 1).to_string() }}</b>{n.clone()}</span>
                        }).collect_view()}</div>
                    </div>
                    <button class="btn" on:click=move |_| next.run(true)>{t("Begin")}" · "{names[k].clone()}{icon("arrow")}</button>
                }
                .into_any()
            }
            Step::Meet(k) => {
                let p = &l.phrases[k];
                let ruby = ruby_of(p);
                let sound = sound_of(
                    &s,
                    &p.text,
                    p.card.as_ref().map_or(p.reading.as_str(), |c| if c.reading.is_empty() { &p.reading } else { &c.reading }),
                    &p.romanization,
                );
                let examples = p.examples.iter().map(|e| view! { <LineRow line=e.clone()/> }).collect_view();
                let letters = script.then(|| {
                    p.text
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .map(|c| {
                            let c = c.to_string();
                            let said = if s.lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                            let c2 = c.clone();
                            view! { <button class="kch" on:click=move |_| ctx.saved.with_untracked(|s| audio::speak(s, &c2))><b class="jp" lang=jl.clone()>{c}</b><span>{said}</span></button> }
                        })
                        .collect_view()
                });
                view! {
                    <div class="meet">
                        <p class="big jp fit" class:wrap={fit_wraps(&p.text)} style=fit_style(&p.text) lang=jl.clone() inner_html=line_html(&s, &p.text, &ruby)></p>
                        {(!sound.is_empty()).then(|| view! { <p class="rd">{sound}</p> })}
                        <p class="mn">{p.meaning.clone()}</p>
                        <div class="says"><Say text=p.text.clone() big=true auto=true/><Slow text=p.text.clone()/></div>
                    </div>
                    {letters.map(|l| view! { <div class="krow">{l}</div><p class="hint">{t("Tap a letter to hear it")}</p> })}
                    {(!p.situation.is_empty() && !script).then(|| view! { <p class="sit">{p.situation.clone()}</p> })}
                    {(!p.note.is_empty()).then(|| view! { <p class="tip">{p.note.clone()}</p> })}
                    {(!p.examples.is_empty()).then(|| view! { <div class="examples">{examples}</div> })}
                    <button class="btn" on:click=move |_| next.run(true)>{t("Got it")}{icon("arrow")}</button>
                }
                .into_any()
            }
            Step::Draw(c) => {
                let info = kanji.get(&c).map(|k| (k.0.get(&s.ui), k.1.clone(), k.2.clone()));
                let said = if s.lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                let board = strokes_of(&strokes, &c).map(|st| view! { <Board ch=c.clone() strokes=st on_done=Callback::new(move |_| next.run(true))/> });
                view! {
                    <h2 class="ask">{t("Write it")}</h2>
                    <div class="drawcard">
                        <p class="big jp" lang=jl.clone()>{c.clone()}</p>
                        <div class="tx">
                            {match info {
                                Some((m, on, kun)) => view! { <b>{m}</b><span class="jp">{[on, kun].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")}</span> }.into_any(),
                                None => view! { <b>{said}</b> }.into_any(),
                            }}
                            <span>{t("Trace each stroke along the line. Start at the dot.")}</span>
                        </div>
                        {(info_is_letter(&c)).then(|| view! { <Say text=c.clone()/> })}
                    </div>
                    {board}
                    <button class="btn ghost" on:click=move |_| next.run(true)>{t("Skip")}</button>
                }
                .into_any()
            }
            Step::Memory(c) => {
                let said = if s.lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                let board = strokes_of(&strokes, &c)
                    .map(|st| view! { <Board ch=c.clone() strokes=st memory=true on_done=Callback::new(move |_| next.run(true))/> });
                view! {
                    <h2 class="ask">{t("Write the letter you hear")}</h2>
                    <div class="drawcard">
                        <Say text=c.clone() big=true auto=true/>
                        <div class="tx">
                            <b>{said}</b>
                            <span>{t("From memory this time. A miss shows you the stroke.")}</span>
                        </div>
                    </div>
                    {board}
                    <button class="btn ghost" on:click=move |_| next.run(true)>{t("Skip")}</button>
                }
                .into_any()
            }
            Step::Hear(k) | Step::Listen(k) => {
                let p = &l.phrases[k];
                let by_text = script || matches!(item.step, Step::Listen(_));
                let (answer, mut options) =
                    if by_text { (p.text.clone(), others(&l.phrases, k, |p| &p.text)) } else { (p.meaning.clone(), others(&l.phrases, k, |p| &p.meaning)) };
                if by_text && options.len() < 2 {
                    options.extend(p.wrong_choices.iter().filter(|w| **w != answer).take(2 - options.len()).cloned());
                }
                options.push(answer.clone());
                view! {
                    <h2 class="ask">{if by_text { t("Which one did you hear?") } else { t("What does it mean?") }}</h2>
                    <div class="hear"><Say text=p.text.clone() big=true auto=true/><Slow text=p.text.clone()/></div>
                    <Choice options=options answer=answer jp=by_text why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Compare(a, b) => {
                let p = l.phrases[b].clone();
                let mut options = vec![l.phrases[a].text.clone(), p.text.clone()];
                if let Some(w) = p.wrong_choices.iter().find(|w| !options.contains(w)) {
                    options.push(w.clone());
                }
                view! {
                    <h2 class="ask">{if p.situation.is_empty() { p.meaning.clone() } else { p.situation.clone() }}</h2>
                    <p class="hint">{t("Which one fits?")}</p>
                    <Choice options=options answer=p.text.clone() jp=true why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Recap => view! {
                <h2 class="ask">{t("Everything you just met")}</h2>
                <div class="examples">{l.phrases.iter().map(|p| view! { <LineRow line=Line { text: p.text.clone(), translation: p.meaning.clone(), ruby: ruby_of(p), reading: p.reading.clone(), romanization: p.romanization.clone(), ..Line::default() }/> }).collect_view()}</div>
                <button class="btn" on:click=move |_| next.run(true)>{t("On to practice")}{icon("arrow")}</button>
            }
            .into_any(),
            Step::Match => view! { <MatchPairs phrases=l.phrases.clone() on_done=next/> }.into_any(),
            Step::TrueFalse(items) => view! { <TrueFalse phrases=l.phrases.clone() items=items on_done=next/> }.into_any(),
            Step::Dictation(k) => view! { <Dictation phrases=l.phrases.clone() k=k on_done=next/> }.into_any(),
            Step::Gap(k) => {
                let p = l.phrases[k].clone();
                let Some(g) = p.gap.clone() else { return view! { <div class="step"></div> }.into_any() };
                let mut options = g.wrong_choices.clone();
                options.push(g.answer.clone());
                view! {
                    <h2 class="ask">{t("Fill the gap")}</h2>
                    <p class="gap jp" lang=jl.clone()>{g.before.clone()}<span class="hole">"＿＿"</span>{g.after.clone()}</p>
                    <p class="mn center">{p.meaning.clone()}</p>
                    <Choice options=options answer=g.answer.clone() jp=true why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Build(k) => {
                let mut p = l.phrases[k].clone();
                if let Some((tiles, spaced)) = tiles_for(&p) {
                    (p.tiles, p.tiles_join_with_space) = (tiles, spaced);
                }
                view! { <Tiles p=p on_done=next/> }.into_any()
            }
            Step::SayIt(k) => {
                let p = &l.phrases[k];
                let (text, tr) = match &p.say {
                    Some(sd) if !sd.text.is_empty() => (sd.text.clone(), sd.translation.clone()),
                    _ => (p.text.clone(), p.meaning.clone()),
                };
                let sound = sound_of(&s, &text, "", &p.romanization);
                view! {
                    <h2 class="ask">{t("Listen, then say it out loud")}</h2>
                    <div class="meet">
                        <p class="big jp fit" class:wrap={fit_wraps(&text)} style=fit_style(&text) lang=jl.clone()>{text.clone()}</p>
                        {(!sound.is_empty()).then(|| view! { <p class="rd">{sound}</p> })}
                        <p class="mn">{tr}</p>
                        <div class="says"><Say text=text.clone() big=true auto=true/><Slow text=text.clone()/></div>
                    </div>
                    <SpeakAloud text=text.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Tricky(k) => {
                let w = tricky[k].clone();
                let answer = w.meaning.get(&s.ui);
                let mut options: Vec<String> = shuffled(pool.iter().filter(|m| **m != answer).cloned().collect());
                options.truncate(2);
                options.push(answer.clone());
                let html = line_html(&s, &w.front, &japanese::word_ruby(&w.front, &w.reading));
                view! {
                    <h2 class="ask">{t("You marked this word Hard earlier today. What does it mean?")}</h2>
                    <div class="meet">
                        <p class="big jp fit" lang=jl.clone() inner_html=html></p>
                        <div class="says"><Say text=w.front.clone() big=true/></div>
                    </div>
                    <Choice options=shuffled(options) answer=answer on_done=next/>
                }
                .into_any()
            }
            Step::Speed => view! { <Speed phrases=l.phrases.clone() script=script extra=extra.as_ref().clone() score=score on_done=next/> }.into_any(),
            Step::Scene => view! { <SceneChat f=f.clone() on_done=next/> }.into_any(),
        };
        // the group and "n of m" inside the part
        let row = (!matches!(item.step, Step::Hook | Step::Part(_))).then(|| {
            let (n, m) = steps.with(|s| {
                let same: Vec<usize> = s.iter().enumerate().filter(|(_, x)| x.part == item.part && !matches!(x.step, Step::Part(_) | Step::Hook)).map(|(j, _)| j).collect();
                (same.iter().position(|&j| j == i).map_or(1, |p| p + 1), same.len())
            });
            view! { <p class="steprow"><span>{item.group.clone()}{item.again.then(|| format!(" · {}", t("second try")))}</span><span>{format!("{n} / {m}")}</span></p> }
        });
        view! { <div class="step slide">{row}{inner}</div> }.into_any()
    };
    let part =
        Signal::derive(move || steps.with(|s| s.get(pos.get()).map_or(4, |x| if matches!(x.step, Step::Hook) { 0 } else { x.part })));
    let fill = Signal::derive(move || {
        let (i, pt) = (pos.get(), part.get());
        steps.with(|s| {
            let all = s.iter().filter(|x| x.part == pt).count().max(1);
            let before = s.iter().take(i).filter(|x| x.part == pt).count();
            if i >= s.len() {
                1.0
            } else {
                (before as f64 + 0.5) / all as f64
            }
        })
    });
    let phrases = f.lesson.phrases.clone();
    let show_bars = Signal::derive(move || steps.with(|s| s.get(pos.get()).is_some_and(|x| !matches!(x.step, Step::Hook))));
    let cur_phrase = Signal::derive(move || {
        steps.with(|s| {
            s.get(pos.get()).and_then(|x| match &x.step {
                Step::Meet(k)
                | Step::Hear(k)
                | Step::Listen(k)
                | Step::Compare(_, k)
                | Step::Dictation(k)
                | Step::Gap(k)
                | Step::Build(k)
                | Step::SayIt(k) => Some(*k),
                _ => None,
            })
        })
    });
    view! {
        <section class="page lesson" aria-label=t("Lesson")>
            <PartBar part=part fill=fill streak=Signal::derive(move || score.with(|s| s.streak)) on_close=close/>
            {move || show_bars.get().then(|| {
                let ph = phrases.clone();
                let cols = format!("grid-template-columns: repeat({}, 1fr)", ph.len().clamp(1, 6));
                view! {
                    <div class="mast" aria-label=t("How well you know each phrase") style=cols>
                        {ph.into_iter().enumerate().take(6).map(|(k, p)| {
                            let short: String = p.text.chars().filter(|c| !c.is_whitespace()).take(3).collect();
                            view! {
                                <span class="mp" class:cur=move || cur_phrase.get() == Some(k)>
                                    <span class="jp">{short}</span>
                                    <span class="pips">{(1..=3u8).map(|lv| view! { <i class:on={move || score.with(|s| s.mastery.get(k).copied().unwrap_or(0) >= lv)}></i> }).collect_view()}</span>
                                </span>
                            }
                        }).collect_view()}
                    </div>
                }
            })}
            {body}
        </section>
    }
}

/// The lesson's bar: close, four parts (the current one fills as you go), and the streak.
#[component]
fn PartBar(part: Signal<usize>, fill: Signal<f64>, streak: Signal<u32>, on_close: Callback<()>) -> impl IntoView {
    let names = part_names();
    // Beta 15: a short cheer at 3, 5, 10, 15... right in a row
    let cheer = RwSignal::new(None::<u32>);
    Effect::new(move |_| {
        let n = streak.get();
        if n == 3 || n == 5 || (n >= 10 && n.is_multiple_of(5)) {
            cheer.set(Some(n));
            set_timeout(
                move || {
                    cheer.update(|c| {
                        if *c == Some(n) {
                            *c = None
                        }
                    })
                },
                std::time::Duration::from_millis(1600),
            );
        }
    });
    let seg = move |i: usize| {
        let name = names[i].clone();
        view! {
            <div class="seg" class:done={move || i < part.get()} class:now={move || i == part.get()}>
                <i><b style=move || {
                    let w = if i < part.get() { 100.0 } else if i == part.get() { (fill.get() * 100.0).clamp(6.0, 100.0) } else { 0.0 };
                    format!("width: {w:.0}%")
                }></b></i>
                <span>{name}</span>
            </div>
        }
    };
    view! {
        <div class="topbar partbar">
            <button class="chip round" aria-label=t("Close") on:click=move |_| on_close.run(())>{icon("close")}</button>
            <div class="segs" role="progressbar" aria-valuemin="1" aria-valuemax="4" aria-valuenow=move || part.get().min(3) + 1>{(0..4).map(seg).collect_view()}</div>
            <span class="streak" class:hot={move || streak.get() >= 3} aria-label=t("Streak")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M13 2 4 14h7l-1 8 9-12h-7z"/></svg>
                // drawn afresh each time, so the number pops when it grows
                {move || { let n = streak.get(); view! { <b class:pop={n > 0}>{n}</b> } }}
            </span>
            {move || cheer.get().map(|n| view! { <span class="cheer" role="status">{t("{n} in a row!").replace("{n}", &n.to_string())}</span> })}
        </div>
    }
}

/// The scene's lines in order, as the opening and the last page show them.
fn scene_lines(f: &LessonFile) -> Vec<Line> {
    let l = &f.lesson;
    let mut out = Vec::new();
    for b in &l.scene.beats {
        if let Some(o) = &b.other {
            out.push(o.clone());
        }
        let a = beat_answer(l, b);
        let mine = b.your_line.clone().unwrap_or(Line {
            text: a.text.clone(),
            translation: a.meaning.clone(),
            ruby: a.ruby.clone(),
            ..Line::default()
        });
        out.push(Line { speaker: if b.setting.is_empty() { t("You") } else { b.setting.clone() }, ..mine });
        if let Some(r) = &b.reply {
            out.push(r.clone());
        }
    }
    out
}

/// The opening: the scene you will play at the end. Translations stay hidden until you ask for them.
#[component]
fn Hook(f: Arc<LessonFile>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let script = f.lesson.kind == "script";
    let lines = scene_lines(&f);
    let show = RwSignal::new(false);
    let jl = ctx.saved.with_untracked(|s| s.lang.clone());
    let all: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
    let play_all = move |_| {
        let all = all.clone();
        let s = ctx.saved.get_untracked();
        leptos::task::spawn_local(async move {
            for line in all {
                audio::say(&s, &s.lang.clone(), &line, 1.0).await;
            }
        });
    };
    view! {
        <div class="hook">
            <p class="eyebrow">{f.lesson.scene.title.clone()}</p>
            <h2 class="t">{f.lesson.title.clone()}</h2>
            <p class="about">{if script {
                t("These are the signs you'll read at the end. Right now they're just shapes. By the end of this lesson you'll read every one.")
            } else {
                t("This is the scene you'll be part of at the end. By the end of this lesson you'll understand every line and answer back.")
            }}</p>
            <button class="tg" aria-pressed=move || show.get().to_string() on:click=move |_| show.update(|v| *v = !*v)><i></i>{t("Show translation")}</button>
            {(!lines.is_empty()).then(|| view! {
                <div class="lines">
                    {lines.into_iter().map(|line| view! {
                        <div class="hk">
                            <span class="who">{line.speaker.clone()}</span>
                            <b class="jp" lang=jl.clone()>{line.text.clone()}</b>
                            <Say text=line.text.clone()/>
                            {move || show.get().then(|| view! { <span class="tr">{line.translation.clone()}</span> })}
                        </div>
                    }).collect_view()}
                </div>
                <button class="btn ghost" on:click=play_all.clone()>{icon("sound")}{t("Listen to it all")}</button>
            })}
        </div>
        <button class="btn" on:click=move |_| on_done.run(true)>{t("Start")}{icon("arrow")}</button>
    }
}

/// Kana and hangul have a sound of their own to play; a kanji alone does not.
fn info_is_letter(c: &str) -> bool {
    !japanese::has_kanji(c)
}

/// A line of Japanese or Korean with its meaning and a listen button.
#[component]
pub fn LineRow(line: Line, #[prop(optional)] auto: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let sound = sound_of(&s, &line.text, &line.reading, &line.romanization);
    view! {
        <div class="linerow">
            <Say text=line.text.clone() auto=auto/>
            <div class="tx">
                {(!line.speaker.is_empty()).then(|| view! { <span class="who">{line.speaker.clone()}</span> })}
                <b class="jp" lang=s.lang.clone() inner_html=line_html(&s, &line.text, &line.ruby)></b>
                {(!sound.is_empty()).then(|| view! { <span class="rd">{sound}</span> })}
                <span>{line.translation.clone()}</span>
            </div>
        </div>
    }
}

/// One line in the scene's conversation.
#[derive(Clone)]
enum Msg {
    /// a new moment: the time and place
    Moment(String),
    Them(Line),
    /// your line, and the line you picked if it was not the natural one
    Me(Line, Option<String>),
}

/// What the bottom of the scene asks for now.
#[derive(Clone, Copy, PartialEq)]
enum Turn {
    /// your reply to moment `k`
    Reply(usize),
    /// moment `k` is answered; tap to go on
    Next(usize),
    /// the ending you choose
    Choose,
    /// you chose ending `i`
    Ended(usize),
}

/// The scene as a role-play: a conversation that builds up like a chat. People speak to you and you answer,
/// picking or putting together your reply; they react, and the talk moves on to the next moment of the day.
/// At the end you choose what to say, and each answer takes the talk somewhere else.
#[component]
fn SceneChat(f: Arc<LessonFile>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let jl = StoredValue::new(s.lang.clone());
    let l = StoredValue::new(f.lesson.clone());
    let branch = StoredValue::new(f.branch.clone());
    let n = f.lesson.scene.beats.len();
    let log = RwSignal::new(Vec::<Msg>::new());
    let missed = StoredValue::new(false);
    // Beta 12: lines are never read out on their own; each bubble has its own sound button
    let say = move |_text: &str| {};
    let scroll_down = move || {
        set_timeout(
            || {
                if let Some(el) = document().query_selector(".chat .composer").ok().flatten() {
                    el.scroll_into_view_with_bool(false);
                }
            },
            std::time::Duration::from_millis(60),
        )
    };
    // a moment opens: its place and time if new, then what the other person says
    let open = move |k: usize| {
        l.with_value(|l| {
            let b = &l.scene.beats[k];
            let prev = k.checked_sub(1).map(|j| l.scene.beats[j].setting.clone());
            log.update(|v| {
                if !b.setting.is_empty() && prev.as_ref() != Some(&b.setting) {
                    v.push(Msg::Moment(b.setting.clone()));
                }
                if let Some(o) = &b.other {
                    v.push(Msg::Them(o.clone()));
                }
            });
            if let Some(o) = &b.other {
                say(&o.text);
            }
        });
        scroll_down();
    };
    let first = if n > 0 { Turn::Reply(0) } else { Turn::Choose };
    let turn = RwSignal::new(first);
    if n > 0 {
        open(0);
    }
    // you answered moment k: your line goes in, then their reaction
    let answered = Callback::new(move |(k, picked): (usize, Option<String>)| {
        let (mine, reply) = l.with_value(|l| {
            let b = &l.scene.beats[k];
            let a = beat_answer(l, b);
            let mine = b.your_line.clone().unwrap_or(Line { text: a.text.clone(), translation: a.meaning.clone(), ..Line::default() });
            (mine, b.reply.clone())
        });
        let wrong = picked.filter(|p| p != &mine.text);
        if wrong.is_some() {
            missed.set_value(true);
        }
        say(&mine.text);
        log.update(|v| v.push(Msg::Me(mine.clone(), wrong)));
        turn.set(Turn::Next(k));
        if let Some(r) = reply {
            // they answer once you've finished speaking
            set_timeout(
                move || {
                    say(&r.text);
                    log.update(|v| v.push(Msg::Them(r)));
                    scroll_down();
                },
                std::time::Duration::from_millis(1100),
            );
        }
        scroll_down();
    });
    let go_on = move |k: usize| {
        audio::hush();
        if k + 1 < n {
            turn.set(Turn::Reply(k + 1));
            open(k + 1);
        } else if branch.with_value(Option::is_some) {
            turn.set(Turn::Choose);
            scroll_down();
        } else {
            on_done.run(!missed.get_value());
        }
    };
    // the two endings: the usual last line, and the branch's other one
    let endings = move || {
        let br = branch.get_value().unwrap_or_default();
        let last = l.with_value(|l| l.scene.beats.last().cloned().unwrap_or_default());
        let usual = last.your_line.clone().unwrap_or_else(|| {
            let p = l.with_value(|l| l.phrases.get(last.phrase).cloned().unwrap_or_default());
            Line { text: p.text, translation: p.meaning, reading: p.reading, ruby: p.ruby, ..Line::default() }
        });
        [(usual, last.reply.clone()), (br.line.clone(), Some(br.reply.clone()))]
    };
    let choose = move |i: usize| {
        let (line, reply) = endings()[i].clone();
        say(&line.text);
        log.update(|v| v.push(Msg::Me(line, None)));
        turn.set(Turn::Ended(i));
        if let Some(r) = reply {
            set_timeout(
                move || {
                    say(&r.text);
                    log.update(|v| v.push(Msg::Them(r)));
                    scroll_down();
                },
                std::time::Duration::from_millis(1100),
            );
        }
        scroll_down();
    };

    let bubble = move |line: Line, mine: bool, note: Option<String>| {
        let s = ctx.saved.get_untracked();
        let sound = sound_of(&s, &line.text, &line.reading, &line.romanization);
        let who = if mine {
            t("You")
        } else if line.speaker.is_empty() {
            String::new()
        } else {
            line.speaker.clone()
        };
        let initial = who.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        view! {
            <div class="msg" class:mine=mine>
                {(!mine).then(|| view! { <span class="who-ic" aria-hidden="true">{initial}</span> })}
                <div class="bub">
                    {(!who.is_empty() && !mine).then(|| view! { <span class="who">{who.clone()}</span> })}
                    <b class="jp" lang=jl.get_value() inner_html=line_html(&s, &line.text, &line.ruby)></b>
                    {(!sound.is_empty()).then(|| view! { <span class="rd">{sound}</span> })}
                    <span class="tr">{line.translation.clone()}</span>
                    {note.map(|p| if p.is_empty() {
                        view! { <span class="fix">{t("Not quite. Here is the line:")}</span> }.into_any()
                    } else {
                        view! { <span class="fix">{t("You picked:")}" "<span class="jp">{p}</span>" · "{t("this is the natural reply.")}</span> }.into_any()
                    })}
                </div>
                <Say text=line.text.clone()/>
            </div>
        }
    };

    let composer = move || {
        match turn.get() {
        Turn::Reply(k) => {
            let (prompt, build, options) = l.with_value(|l| {
                let b = l.scene.beats[k].clone();
                let p = l.phrases.get(b.phrase).cloned().unwrap_or_default();
                let answer = b.your_line.as_ref().map_or(p.text.clone(), |y| y.text.clone());
                let mut a = beat_answer(l, &b);
                let build = tiles_for(&a).filter(|_| scene_builds(l).contains(&a.text)).map(|(tiles, spaced)| {
                    (a.tiles, a.tiles_join_with_space) = (tiles, spaced);
                    a
                });
                let mut options = if !b.wrong_choices.is_empty() {
                    b.wrong_choices.clone()
                } else if !p.wrong_choices.is_empty() && b.your_line.is_none() {
                    p.wrong_choices.clone()
                } else {
                    others(&l.phrases, b.phrase.min(l.phrases.len().saturating_sub(1)), |p| &p.text)
                };
                options.retain(|o| o != &answer);
                options.push(answer.clone());
                let prompt = if !b.prompt.is_empty() {
                    b.prompt.clone()
                } else if !p.situation.is_empty() {
                    p.situation.clone()
                } else {
                    p.meaning.clone()
                };
                (prompt, build, shuffled(options))
            });
            let body = match build {
                Some(a) => view! {
                    <Tiles p=a quiet=true ask=String::new() on_done=Callback::new(move |right: bool| answered.run((k, (!right).then(String::new))))/>
                }
                .into_any(),
                None => options
                    .into_iter()
                    .map(|o| {
                        let o2 = o.clone();
                        view! {
                            <button class="reply jp" lang=jl.get_value() on:click=move |_| answered.run((k, Some(o2.clone())))>{o.clone()}</button>
                        }
                    })
                    .collect_view()
                    .into_any(),
            };
            view! {
                <div class="composer">
                    <p class="cue"><span class="dot"></span>{prompt}</p>
                    <div class="replies">{body}</div>
                </div>
            }
            .into_any()
        }
        Turn::Next(k) => view! {
            <div class="composer">
                <button class="btn" on:click=move |_| go_on(k)>{if k + 1 < n || branch.with_value(Option::is_some) { t("Continue") } else { t("Finish the scene") }}{icon("arrow")}</button>
            </div>
        }
        .into_any(),
        Turn::Choose => {
            let opts = endings();
            view! {
                <div class="composer">
                    <p class="cue"><span class="dot"></span>{t("What do you say? Each answer takes the talk somewhere else.")}</p>
                    <div class="replies">
                        {opts.into_iter().enumerate().map(|(i, (line, _))| view! {
                            <button class="reply two" on:click=move |_| choose(i)><b class="jp" lang=jl.get_value()>{line.text.clone()}</b><span>{line.translation.clone()}</span></button>
                        }).collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
        Turn::Ended(i) => view! {
            <div class="composer">
                <button class="btn ghost" on:click=move |_| {
                    // take the other answer: the talk goes back to before your choice
                    log.update(|v| {
                        while matches!(v.last(), Some(Msg::Them(_))) && v.len() > 1 { v.pop(); if matches!(v.last(), Some(Msg::Me(..))) { v.pop(); break; } }
                    });
                    choose(1 - i)
                }>{t("Try the other answer")}</button>
                <button class="btn" on:click=move |_| on_done.run(!missed.get_value())>{t("Finish the scene")}{icon("arrow")}</button>
            </div>
        }
        .into_any(),
    }
    };

    let title = f.lesson.scene.title.clone();
    let blurb = f.lesson.scene.blurb.clone();
    view! {
        <div class="chat">
            <div class="chat-head">
                <p class="eyebrow"><span class="dot"></span>{t("Scene")}</p>
                <h2 class="t">{title}</h2>
                {(!blurb.is_empty()).then(|| view! { <p class="blurb">{blurb.clone()}</p> })}
            </div>
            <div class="thread" role="log" aria-live="polite">
                {move || log.get().into_iter().map(|m| match m {
                    Msg::Moment(t) => view! { <p class="moment"><span>{t}</span></p> }.into_any(),
                    Msg::Them(line) => bubble(line, false, None).into_any(),
                    Msg::Me(line, note) => bubble(line, true, note).into_any(),
                }).collect_view()}
            </div>
            {composer}
        </div>
    }
}

/// Put the pieces of a phrase in order.
#[component]
fn Tiles(
    p: Phrase,
    /// the question above the tiles; by default "Put it in order"
    #[prop(optional)]
    ask: String,
    /// hand the result straight on (a scene shows your line and the reply instead of a verdict)
    #[prop(optional)]
    quiet: bool,
    on_done: Callback<bool>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let pool = StoredValue::new(shuffled((0..p.tiles.len()).collect::<Vec<_>>()));
    let tiles = StoredValue::new(p.tiles.clone());
    let placed = RwSignal::new(Vec::<usize>::new());
    let checked = RwSignal::new(None::<bool>);
    let n = p.tiles.len();
    let sep = if p.tiles_join_with_space { " " } else { "" };
    let full = p.tiles.join(sep);
    let check = move |_| {
        // equal tiles may stand in for each other
        let right = placed.with(|pl| tiles.with_value(|t| pl.iter().map(|&i| &t[i]).eq(t.iter())));
        if quiet {
            on_done.run(right);
        } else {
            checked.set(Some(right));
        }
    };
    let lang = StoredValue::new(lang);
    let tile = move |i: usize, in_answer: bool| {
        let label = tiles.with_value(|t| t[i].clone());
        view! {
            <button class="tilebtn jp" lang=lang.get_value() disabled=move || checked.get().is_some() || (!in_answer && placed.with(|p| p.contains(&i)))
                on:click=move |_| placed.update(|p| if in_answer { p.retain(|&x| x != i) } else { p.push(i) })>{label}</button>
        }
    };
    view! {
        <h2 class="t ask">{if ask.is_empty() { t("Put it in order") } else { ask.clone() }}</h2>
        {(!p.meaning.is_empty()).then(|| view! { <p class="mn center">{p.meaning.clone()}</p> })}
        {(!ask.is_empty()).then(|| view! { <p class="eyebrow center">{t("Put your reply together")}</p> })}
        <div class="answer" aria-label=t("Your answer")>{move || placed.get().into_iter().map(|i| tile(i, true)).collect_view()}</div>
        <div class="pool">{pool.get_value().into_iter().map(|i| tile(i, false)).collect_view()}</div>
        {move || match checked.get() {
            None => view! { <button class="btn" disabled=move || placed.with(Vec::len) < n on:click=check.clone()>{t("Check")}</button> }.into_any(),
            Some(right) => view! {
                <div class=if right { "verdict right" } else { "verdict wrong" } role="status">
                    <b>{if right { praise() } else { t("Not quite") }}</b>
                    {(!right).then(|| view! { <p>{t("The answer:")}" "<span class="jp">{full.clone()}</span></p> })}
                    <button class="btn" on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
                </div>
            }.into_any(),
        }}
    }
}

/// The right-or-wrong box every exercise ends with (its sound comes from the `.verdict` class).
/// Beta 15: a right answer is not always "That's right".
fn praise() -> String {
    let all = [t("That's right"), t("Exactly"), t("Spot on"), t("Nicely done"), t("You've got it"), t("Perfect")];
    all[(js_sys::Math::random() * all.len() as f64) as usize % all.len()].clone()
}

fn verdict(right: bool, title: String, note: Option<String>, on_done: Callback<bool>) -> impl IntoView {
    view! {
        <div class=if right { "verdict right" } else { "verdict wrong" } role="status">
            <b>{title}</b>
            {note.map(|n| view! { <p>{n}</p> })}
            <button class="btn" autofocus on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
        </div>
    }
}

/// Pair each phrase with its meaning, against a gentle 20-second clock.
#[component]
fn MatchPairs(phrases: Vec<Phrase>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let jl = ctx.saved.with_untracked(|s| s.lang.clone());
    let n = phrases.len().min(5);
    let left = StoredValue::new(shuffled((0..n).collect::<Vec<_>>()));
    let right_col = StoredValue::new(shuffled((0..n).collect::<Vec<_>>()));
    let ps = StoredValue::new(phrases);
    let sel = RwSignal::new(None::<(bool, usize)>);
    let done = RwSignal::new(Vec::<usize>::new());
    let bad = RwSignal::new(None::<(usize, usize)>);
    let missed = RwSignal::new(false);
    let started = js_sys::Date::now();
    let secs = RwSignal::new(0.0f64);
    let tap = move |is_left: bool, k: usize| match sel.get_untracked() {
        Some((side, j)) if side != is_left => {
            if j == k {
                done.update(|d| d.push(k));
                sel.set(None);
                if done.with_untracked(Vec::len) == n {
                    secs.set((js_sys::Date::now() - started) / 1000.0);
                }
            } else {
                missed.set(true);
                bad.set(Some(if is_left { (k, j) } else { (j, k) }));
                sel.set(None);
                set_timeout(move || bad.set(None), std::time::Duration::from_millis(450));
            }
        }
        _ => sel.set(Some((is_left, k))),
    };
    let cell = move |is_left: bool, k: usize| {
        let label = ps.with_value(|p| if is_left { p[k].text.clone() } else { p[k].meaning.clone() });
        let jl = jl.clone();
        view! {
            <button class="pair" class:jp=is_left lang=is_left.then(|| jl.clone())
                class:sel=move || sel.get() == Some((is_left, k))
                class:ok=move || done.with(|d| d.contains(&k))
                class:no=move || bad.get().is_some_and(|(a, b)| if is_left { a == k } else { b == k })
                on:click=move |_| tap(is_left, k)>{label}</button>
        }
    };
    view! {
        <h2 class="ask">{t("Pair each one with its meaning")}</h2>
        <div class="clock"><i style="animation-duration: 20s"></i></div>
        <div class="pairs">
            {(0..n).map(|r| view! { {cell(true, left.with_value(|l| l[r]))}{cell(false, right_col.with_value(|l| l[r]))} }).collect_view()}
        </div>
        {move || (done.with(Vec::len) == n).then(|| {
            let ok = !missed.get();
            let s = secs.get();
            verdict(ok, if s < 20.0 { t("All paired in {x} s").replace("{x}", &format!("{s:.1}")) } else { t("All paired") }, (!ok).then(|| t("One pair needed a second try.")), on_done)
        })}
    }
}

/// Swipe (or tap) right or wrong: is this the meaning?
#[component]
fn TrueFalse(phrases: Vec<Phrase>, items: Vec<(usize, usize)>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let jl = ctx.saved.with_untracked(|s| s.lang.clone());
    let k = RwSignal::new(0usize);
    let all_right = RwSignal::new(true);
    let drag = RwSignal::new(None::<f64>);
    let dx = RwSignal::new(0.0f64);
    let gone = RwSignal::new(None::<bool>);
    let items = StoredValue::new(items);
    let ps = StoredValue::new(phrases);
    let n = items.with_value(Vec::len);
    let note = RwSignal::new(None::<String>);
    // a fast double tap used to answer the next card before it was even seen (Beta 11 bug:
    // "こんにちは marked wrong"), so each new card ignores taps for a moment
    let ready_at = StoredValue::new(0.0f64);
    let decide = move |yes: bool| {
        if gone.get_untracked().is_some() || k.get_untracked() >= n || js_sys::Date::now() < ready_at.get_value() {
            return;
        }
        let (a, b) = items.with_value(|v| v[k.get_untracked()]);
        if yes != (a == b) {
            all_right.set(false);
            let (pa, pb) = ps.with_value(|p| (p[a].clone(), p[b].clone()));
            note.set(Some(if a == b {
                t("{x} does mean “{m}”.").replace("{x}", &pa.text).replace("{m}", &pa.meaning)
            } else {
                t("{x} means “{m}”, not “{p}”.").replace("{x}", &pa.text).replace("{m}", &pa.meaning).replace("{p}", &pb.meaning)
            }));
        }
        gone.set(Some(yes));
        set_timeout(
            move || {
                gone.set(None);
                dx.set(0.0);
                k.update(|k| *k += 1);
                ready_at.set_value(js_sys::Date::now() + 450.0);
            },
            std::time::Duration::from_millis(260),
        );
    };
    let card = move || {
        let i = k.get();
        (i < n).then(|| {
            let (a, b) = items.with_value(|v| v[i]);
            let (text, meaning) = ps.with_value(|p| (p[a].text.clone(), p[b].meaning.clone()));
            view! {
                <div class="tfc" style=move || match gone.get() {
                        Some(y) => format!("transform: translateX({}px) rotate({}deg); opacity: 0", if y { 340 } else { -340 }, if y { 16 } else { -16 }),
                        None => format!("transform: translateX({0}px) rotate({1}deg); transition: {2}", dx.get(), dx.get() / 18.0, if drag.get().is_some() { "none" } else { "transform .26s ease, opacity .26s" }),
                    }
                    on:pointerdown=move |e: web_sys::PointerEvent| { drag.set(Some(e.client_x() as f64)); }
                    on:pointermove=move |e: web_sys::PointerEvent| { if let Some(x0) = drag.get_untracked() { dx.set(e.client_x() as f64 - x0); } }
                    on:pointerup=move |_| { drag.set(None); let d = dx.get_untracked(); if d.abs() > 70.0 { decide(d > 0.0) } else { dx.set(0.0) } }
                    on:pointercancel=move |_| { drag.set(None); dx.set(0.0) }>
                    <b class="jp" lang=jl.clone()>{text}</b>
                    <span class="eq">"="</span>
                    <span class="m">{meaning}</span>
                    <small>{format!("{} / {n}", i + 1)}</small>
                </div>
            }
        })
    };
    view! {
        <h2 class="ask">{t("Right or wrong?")}</h2>
        <div class="tfwrap">{card}</div>
        {move || (k.get() < n).then(|| view! {
            <div class="tfbtns">
                <button class="tfb no" aria-label=t("Wrong") on:click=move |_| decide(false)>"✕"</button>
                <span class="hint">{t("Swipe or tap")}</span>
                <button class="tfb yes" aria-label=t("Right") on:click=move |_| decide(true)>"✓"</button>
            </div>
        })}
        {move || (k.get() >= n).then(|| {
            let ok = all_right.get();
            verdict(ok, if ok { t("All correct") } else { t("One slipped") }, note.get(), on_done)
        })}
    }
}

/// Hear a line, spell it letter by letter from tiles.
#[component]
fn Dictation(phrases: Vec<Phrase>, k: usize, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let jl = ctx.saved.with_untracked(|s| s.lang.clone());
    let p = phrases[k].clone();
    let need = letters(&p.text);
    // three letters from the other phrases that are not in this one, as decoys
    let mut decoys: Vec<String> =
        phrases.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, q)| letters(&q.text)).filter(|c| !need.contains(c)).collect();
    decoys.sort();
    decoys.dedup();
    let decoys: Vec<String> = shuffled(decoys).into_iter().take(3).collect();
    let pool = StoredValue::new(shuffled(need.iter().cloned().chain(decoys).collect::<Vec<_>>()));
    let need = StoredValue::new(need);
    let got = RwSignal::new(Vec::<usize>::new());
    let text = p.text.clone();
    let m = need.with_value(Vec::len);
    let result = Memo::new(move |_| {
        (got.with(Vec::len) == m)
            .then(|| got.with(|g| pool.with_value(|pl| g.iter().map(|&i| pl[i].clone()).collect::<Vec<_>>())) == need.get_value())
    });
    view! {
        <h2 class="ask">{t("Spell what you hear")}</h2>
        <p class="hint">{p.meaning.clone()}</p>
        <div class="hear"><Say text=text.clone() big=true auto=true/><Slow text=text.clone()/></div>
        <div class="dslots">{(0..m).map(|j| view! {
            <span class:f=move || got.with(|g| g.len() > j)>{move || got.with(|g| g.get(j).map(|&i| pool.with_value(|pl| pl[i].clone()))).unwrap_or_default()}</span>
        }).collect_view()}</div>
        <div class="pool">{pool.get_value().into_iter().enumerate().map(|(i, c)| view! {
            <button class="tilebtn jp" lang=jl.clone() disabled=move || got.with(|g| g.contains(&i)) || result.get().is_some()
                on:click=move |_| got.update(|g| if g.len() < m { g.push(i) })>{c}</button>
        }).collect_view()}</div>
        {move || match result.get() {
            None => view! { <button class="btn ghost" disabled=move || got.with(Vec::is_empty) on:click=move |_| got.update(|g| { g.pop(); })>{t("Undo")}</button> }.into_any(),
            Some(ok) => {
                verdict(ok, if ok { praise() } else { t("Not quite") }, (!ok).then(|| format!("{} {}", t("The answer:"), text)), on_done).into_any()
            }
        }}
    }
}

/// Thirty seconds: as many right answers as you can (a phrase to its meaning, or a letter to its sound).
#[component]
fn Speed(
    phrases: Vec<Phrase>,
    script: bool,
    extra: Vec<(String, String)>,
    score: RwSignal<Score>,
    on_done: Callback<bool>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    // (question, answer) pairs
    let pairs: Vec<(String, String)> = if script {
        let mut seen = HashSet::new();
        phrases
            .iter()
            .flat_map(|p| letters(&p.text))
            .filter(|c| seen.insert(c.clone()))
            .map(|c| {
                let said = if lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                (c, said)
            })
            .collect()
    } else {
        let mut seen = HashSet::new();
        phrases
            .iter()
            .map(|p| (p.text.clone(), p.meaning.clone()))
            .chain(extra)
            .filter(|(q, a)| seen.insert(q.clone()) && seen.insert(format!("\u{1}{a}")))
            .collect()
    };
    let pairs = StoredValue::new(pairs);
    let running = RwSignal::new(false);
    let over = RwSignal::new(false);
    let left = RwSignal::new(30.0f64);
    let cur = RwSignal::new(0usize);
    let opts = RwSignal::new(Vec::<String>::new());
    let got = RwSignal::new(0u32);
    let flash = RwSignal::new(None::<(usize, bool)>);
    let bag = StoredValue::new(Vec::<usize>::new());
    let deal = move || {
        let n = pairs.with_value(Vec::len);
        if n == 0 {
            return;
        }
        // Beta 15: a shuffled bag, so every item comes once before any comes back, never twice in a row
        let prev = cur.get_untracked();
        let mut b = bag.get_value();
        if b.is_empty() {
            b = shuffled((0..n).collect());
            if n > 1 && b.last() == Some(&prev) {
                b.swap(0, n - 1);
            }
        }
        let i = b.pop().unwrap_or(0);
        bag.set_value(b);
        cur.set(i);
        let mut o: Vec<String> = pairs.with_value(|p| {
            let mut seen = HashSet::new();
            shuffled((0..n).filter(|&j| j != i).map(|j| p[j].1.clone()).filter(|x| *x != p[i].1 && seen.insert(x.clone())).collect())
                .into_iter()
                .take(3)
                .collect()
        });
        o.push(pairs.with_value(|p| p[i].1.clone()));
        opts.set(shuffled(o));
    };
    let t0 = StoredValue::new(0.0f64);
    let handle = StoredValue::new(None::<IntervalHandle>);
    let stop = move || {
        if let Some(h) = handle.get_value() {
            h.clear();
        }
        handle.set_value(None);
    };
    on_cleanup(stop);
    Effect::new(move |_| {
        if running.get() && left.get() <= 0.0 {
            stop();
            running.set(false);
            over.set(true);
            score.update(|s| s.speed = got.get_untracked());
        }
    });
    let start = move |_| {
        t0.set_value(js_sys::Date::now());
        running.set(true);
        deal();
        let h = set_interval_with_handle(
            move || left.set((30.0 - (js_sys::Date::now() - t0.get_value()) / 1000.0).max(0.0)),
            std::time::Duration::from_millis(100),
        )
        .ok();
        handle.set_value(h);
    };
    let pick = move |j: usize| {
        if !running.get_untracked() {
            return;
        }
        let ok = opts.with_untracked(|o| o.get(j).cloned()) == Some(pairs.with_value(|p| p[cur.get_untracked()].1.clone()));
        if ok {
            got.update(|g| *g += 1);
        }
        flash.set(Some((j, ok)));
        set_timeout(move || flash.set(None), std::time::Duration::from_millis(160));
        deal();
    };
    let goal = if script { 12 } else { 8 };
    view! {
        <h2 class="ask">{if script { t("Read each letter, fast") } else { t("Match each one to its meaning, fast") }}</h2>
        <div class="clock live"><i style=move || format!("transform: scaleX({:.3})", left.get() / 30.0)></i></div>
        <div class="spd">
            <p class="spw jp" lang=lang.clone() class:big=script>{move || if running.get() || over.get() { pairs.with_value(|p| p.get(cur.get()).map(|x| x.0.clone()).unwrap_or_default()) } else { t("Ready?") }}</p>
            <div class="spc">{move || opts.get().into_iter().enumerate().map(|(j, o)| view! {
                <button class="tchip" disabled=move || !running.get()
                    class:flash=move || flash.get() == Some((j, true)) class:miss=move || flash.get() == Some((j, false))
                    on:click=move |_| pick(j)>{o}</button>
            }).collect_view()}</div>
            <p class="spsc"><b>{move || got.get()}</b>" "{t("right")}</p>
        </div>
        {move || if over.get() {
            let g = got.get();
            verdict(g >= goal, t("{n} right in 30 seconds").replace("{n}", &g.to_string()),
                Some(if g >= goal { t("That's instant recall.") } else { t("Good start. Aim for {n} next time.").replace("{n}", &goal.to_string()) }), on_done).into_any()
        } else if !running.get() {
            view! { <button class="btn" on:click=start>{t("Start the clock")}</button> }.into_any()
        } else {
            ().into_any()
        }}
    }
}

/// The last page: the scene with its translations, how well you know each phrase, and what you earned.
#[component]
fn Finish(f: Arc<LessonFile>, score: Score) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = f.lesson.id.clone();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let before = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    ctx.saved.update(|s| s.finish(&id, &f.cards, today()));
    let after = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    let (cards, xp) = (after.0 - before.0, after.1 - before.1);
    let pct = if score.asked == 0 { 100 } else { score.right * 100 / score.asked };
    let levels = [t("New"), t("Recognise"), t("Recall"), t("Produce")];
    let lines = scene_lines(&f);
    let missed: Vec<String> = score.missed.iter().filter_map(|&k| f.lesson.phrases.get(k).map(|p| p.text.clone())).collect();
    view! {
        <div class="step finish">
            <div class="stamp ring" aria-hidden="true"><svg viewBox="0 0 88 88"><circle cx="44" cy="44" r="38" class="rg"/><path d="M28 45l11 11 21-23" class="ck"/></svg></div>
            <h1 class="t">{t("Lesson complete")}</h1>
            <p class="mn center">{f.lesson.title.clone()}</p>
            <ul class="stats">
                <li><b>{format!("+{xp}")}</b><span>"XP"</span></li>
                <li><b>{format!("{pct}%")}</b><span>{t("first try")}</span></li>
                <li><b>{score.best}</b><span>{t("best streak")}</span></li>
            </ul>
            {(!lines.is_empty()).then(|| view! {
                <div class="panel">
                    <p class="eyebrow">{if f.lesson.kind == "script" { t("Now you can read every sign") } else { t("Now you understand the whole scene") }}</p>
                    <div class="lines">{lines.into_iter().map(|line| view! {
                        <div class="hk"><span class="who">{line.speaker.clone()}</span><b class="jp" lang=lang.clone()>{line.text.clone()}</b><Say text=line.text.clone()/><span class="tr">{line.translation.clone()}</span></div>
                    }).collect_view()}</div>
                </div>
            })}
            <div class="panel">
                <p class="eyebrow">{t("How well you know each phrase")}</p>
                {f.lesson.phrases.iter().enumerate().map(|(k, p)| {
                    let lv = score.mastery.get(k).copied().unwrap_or(0).min(3);
                    view! { <div class="mrow"><b class="jp" lang=lang.clone()>{p.text.clone()}</b><span class="pips">{(1..=3u8).map(|l| view! { <i class:on={lv >= l}></i> }).collect_view()}</span><span class="lv">{levels[lv as usize].clone()}</span></div> }
                }).collect_view()}
            </div>
            <ul class="gains">
                {(cards > 0).then(|| view! { <li><b>{format!("+{cards}")}</b><span>{t("new cards for your reviews")}</span></li> })}
                {(after.2 > before.2).then(|| view! { <li><b>{after.2}</b><span>{t("day streak")}</span></li> })}
                {(!missed.is_empty()).then(|| view! { <li><b>{missed.len()}</b><span>{t("come first in your next review:")}" "<span class="jp">{missed.join("、")}</span></span></li> })}
                {(score.speed > 0).then(|| view! { <li><b>{score.speed}</b><span>{t("right in the speed round")}</span></li> })}
            </ul>
            {if ctx.flow.get_untracked() {
                view! { <button class="btn" on:click=move |_| ctx.view.set(crate::screens::ride_on(ctx))>{t("On to Use it")}{icon("arrow")}</button> }.into_any()
            } else {
                view! {
                    <button class="btn" on:click=move |_| ctx.view.set(View::Today)>{t("Back to Today")}{icon("arrow")}</button>
                    {(cards > 0).then(|| view! { <button class="btn ghost" on:click=move |_| ctx.view.set(View::Review)>{t("See your flashcards")}</button> })}
                }.into_any()
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Lesson, Scene as SceneData};

    #[test]
    fn a_line_with_no_tiles_still_gets_some() {
        let p = |t: &str| Phrase { text: t.into(), ..Phrase::default() };
        assert_eq!(tiles_for(&p("おはようございます")).map(|t| t.0.concat()), Some("おはようございます".into()));
        assert_eq!(tiles_for(&p("안녕하세요 저는 민수예요")), Some((vec!["안녕하세요".into(), "저는".into(), "민수예요".into()], true)));
        assert_eq!(tiles_for(&p("はい")), None);
    }

    fn lesson(kind: &str, texts: &[&str]) -> LessonFile {
        let phrases = texts.iter().map(|t| Phrase { text: (*t).into(), meaning: format!("m {t}"), ..Phrase::default() }).collect();
        let scene = SceneData { beats: vec![crate::data::Beat::default()], ..SceneData::default() };
        LessonFile {
            lesson: Lesson { id: "X.0.0".into(), title: "T".into(), kind: kind.into(), phrases, scene },
            furi: Default::default(),
            branch: None,
            cards: vec![],
        }
    }

    #[test]
    fn a_lesson_runs_learn_practise_challenge_use_it_in_order() {
        let f = lesson("phrases", &["おはようございます", "こんにちは", "こんばんは", "おやすみなさい"]);
        let v = plan(&f, &|_| false);
        assert_eq!(v[0].step, Step::Hook);
        // parts never go backwards
        assert!(v.windows(2).all(|w| w[0].part <= w[1].part));
        assert!(!v.iter().any(|x| matches!(x.step, Step::Part(_))), "no part title cards");
        let mut parts: Vec<usize> = v.iter().map(|x| x.part).collect();
        parts.dedup();
        assert_eq!(parts, vec![0, 1, 2, 3]);
        // every phrase is met, and checked right after
        for k in 0..4 {
            let at = v.iter().position(|x| x.step == Step::Meet(k)).unwrap();
            assert!(matches!(v[at + 1].step, Step::Hear(_) | Step::Compare(_, _)));
        }
        // practice goes recognise, recall, produce
        let groups: Vec<&str> = v.iter().filter(|x| x.part == 1 && !matches!(x.step, Step::Part(_))).map(|x| x.group.as_str()).collect();
        let first = |g: &str| groups.iter().position(|x| *x == g).unwrap();
        let last = |g: &str| groups.iter().rposition(|x| *x == g).unwrap();
        assert!(last("Recognise") < first("Recall") && last("Recall") < first("Produce"));
        assert_eq!(v.last().map(|x| x.step.clone()), Some(Step::Scene));
    }

    #[test]
    fn a_script_lesson_writes_letters_as_they_are_met() {
        let f = lesson("script", &["あいうえお", "かきくけこ", "あかい"]);
        let v = plan(&f, &|c| c != " ");
        let meet = v.iter().position(|x| x.step == Step::Meet(0)).unwrap();
        assert_eq!(v[meet + 1].step, Step::Draw("あ".into()));
        // あ is not written twice
        assert_eq!(v.iter().filter(|x| x.step == Step::Draw("あ".into())).count(), 1);
        // Beta 15: the whole row is written, お included, and two letters come back from memory
        assert!(v.iter().any(|x| x.step == Step::Draw("お".into())));
        assert!(v.iter().any(|x| x.step == Step::Draw("こ".into())));
        assert_eq!(v.iter().filter(|x| matches!(x.step, Step::Memory(_))).count(), 2);
        // and no doubled "which did you hear?" in Practise
        assert!(!v.iter().any(|x| matches!(x.step, Step::Listen(_))));
    }

    #[test]
    fn dictation_picks_a_short_line() {
        let f = lesson("phrases", &["おはようございます", "こんにちは", "こんばんは", "おやすみなさい"]);
        let v = plan(&f, &|_| false);
        assert!(v.iter().any(|x| x.step == Step::Dictation(1)));
    }
}

/// Speak aloud (Beta 14): record yourself, then hear and see your voice beside the Kotobu voice. For Japanese a
/// pitch line is drawn over both. "Can't speak now" skips it with no loss; with no microphone it falls back to
/// saying it out loud. The recording never leaves the device.
#[component]
fn SpeakAloud(text: String, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let pitch = s.lang == "ja";
    // 0 ready, 1 recording, 2 compare, 3 no microphone
    let state = RwSignal::new(0u8);
    let mine = RwSignal::new(None::<crate::mic::Shape>);
    let theirs = RwSignal::new(None::<crate::mic::Shape>);
    let path = crate::audio::clip_path(&s, &s.lang, &text);
    leptos::task::spawn_local(async move { theirs.set(crate::mic::clip(path).await) });
    on_cleanup(crate::mic::mic_cancel);
    let stop = move || {
        if state.get_untracked() == 1 {
            mine.set(crate::mic::stop());
            state.set(if mine.with_untracked(|m| m.is_some()) { 2 } else { 0 });
        }
    };
    let record = move |_| {
        audio::hush();
        state.set(1);
        leptos::task::spawn_local(async move {
            if !crate::mic::start(move || stop()).await {
                state.set(3);
            }
        });
    };
    let say = {
        let text = text.clone();
        move || ctx.saved.with_untracked(|s| audio::speak(s, &text))
    };
    let both = {
        let text = text.clone();
        move |_| {
            let (s, text) = (ctx.saved.get_untracked(), text.clone());
            let url = mine.with_untracked(|m| m.as_ref().map(|m| m.url.clone()));
            leptos::task::spawn_local(async move {
                audio::say(&s, &s.lang.clone(), &text, 1.0).await;
                if let Some(u) = url {
                    crate::mic::play(u).await;
                }
            });
        }
    };
    let skip = move |_| {
        crate::mic::mic_cancel();
        on_done.run(true)
    };
    move || {
        match state.get() {
        1 => view! {
            <div class="speak">
                <button class="btn rec on" on:click=move |_| stop()><span class="lbl"><span class="dot" aria-hidden="true"></span>{t("Stop")}</span>{icon("stop")}</button>
                <p class="hint">{t("Speak now. It stops by itself after a few seconds.")}</p>
            </div>
        }
        .into_any(),
        2 => {
            let say = say.clone();
            let row_theirs = theirs.get().map(|th| crate::mic::svg(&th, pitch, "kotobu")).unwrap_or_default();
            let row_mine = mine.get().map(|m| crate::mic::svg(&m, pitch, "mine")).unwrap_or_default();
            view! {
                <div class="speak compare">
                    <div class="vrow">
                        <button class="chip round" aria-label=t("Play the Kotobu voice") on:click=move |_| say()>{icon("sound")}</button>
                        <div class="vtx"><b>{t("Kotobu voice")}</b><div inner_html=row_theirs></div></div>
                    </div>
                    <div class="vrow mine">
                        <button class="chip round" aria-label=t("Play your voice") on:click=move |_| { if let Some(u) = mine.with_untracked(|m| m.as_ref().map(|m| m.url.clone())) { leptos::task::spawn_local(crate::mic::play(u)) } }>{icon("sound")}</button>
                        <div class="vtx"><b>{t("You")}</b><div inner_html=row_mine></div></div>
                    </div>
                    {pitch.then(|| view! { <p class="hint">{t("The line shows where the voice rises and falls. Try to match its shape.")}</p> })}
                    <div class="rowbtns">
                        <button class="btn ghost" on:click=both.clone()>{t("Play both")}</button>
                        <button class="btn ghost" on:click=record>{t("Try again")}{icon("mic")}</button>
                    </div>
                    <button class="btn" on:click=move |_| on_done.run(true)>{t("Continue")}{icon("arrow")}</button>
                </div>
            }
            .into_any()
        }
        3 => view! {
            <div class="speak">
                <p class="note">{t("The microphone isn't available here, so just say it out loud and compare with the voice.")}</p>
                <button class="btn" on:click=move |_| on_done.run(true)>{t("I said it")}{icon("arrow")}</button>
            </div>
        }
        .into_any(),
        _ => view! {
            <div class="speak">
                <button class="btn rec" on:click=record>{t("Record yourself")}{icon("mic")}</button>
                <p class="hint">{t("Your recording stays on this device.")}</p>
                <button class="btn ghost" on:click=skip>{t("Can't speak now")}</button>
            </div>
        }
        .into_any(),
    }
    }
}
