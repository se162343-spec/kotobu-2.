//! A lesson in three parts (Beta 16): Learn, Practise, Use it. It opens with the scene you will play at the end.
//! Learn meets each phrase once, with its one-line tip, and checks it straight away. Practise is a ladder: every
//! phrase climbs from recognising (the check in Learn) to recalling to producing (build it from the voice, or
//! say it). A fast right answer skips the recall rung; a miss comes back three screens later one rung lower.
//! Exercise kinds are mixed so the same kind or the same phrase rarely comes twice in a row. Rewind then
//! brings back a few older words just before they would be forgotten, and Use it is the scene.
use std::collections::HashSet;
use std::sync::Arc;

use kotobu_core::lang::japanese;
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, CardInfo, KanjiInfo, LessonFile, Line, Phrase, Strokes};
use crate::draw::{strokes_of, Board};
use crate::icons::icon;
use crate::ui::{failed, line_html, load, loading, shuffled, sound_of, Choice, Dots, Say};
use crate::{Ctx, View};

/// One kind of step. The numbers are phrase indexes in the lesson.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// the opening: the scene you will play at the end
    Hook,
    Meet(usize),
    /// hear it, pick what it means (a script lesson picks the written letters): the recognise rung
    Hear(usize),
    Draw(String),
    /// hear a letter you just wrote, then write it again with no guide (script lessons)
    Memory(String),
    /// Beta 16: the meaning (or the moment), pick the right line among near misses: a recall rung
    Pick(usize),
    Dictation(usize),
    Gap(usize),
    /// hear it, then build it from tiles: the produce rung
    Build(usize),
    SayIt(usize),
    /// Beta 16: a few older words (today's Hard ones first) back just before they'd be forgotten
    Rewind,
    Scene,
}

/// A step in the lesson's plan: its part (0 Learn, 1 Practise, 2 Use it), the group it belongs to inside the
/// part, and whether it is a second try.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    step: Step,
    part: usize,
    group: String,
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

fn part_names() -> [String; 3] {
    [t("Learn"), t("Practise"), t("Use it")]
}

/// The phrase a step practises, and its rung on the ladder: 1 recognise, 2 recall, 3 produce.
fn mastery_of(step: &Step) -> Option<(usize, u8)> {
    match step {
        Step::Hear(k) => Some((*k, 1)),
        Step::Pick(k) | Step::Dictation(k) | Step::Gap(k) => Some((*k, 2)),
        Step::Build(k) | Step::SayIt(k) => Some((*k, 3)),
        _ => None,
    }
}

/// The skill a step trains (0 listening, 1 reading, 2 writing; speaking counts itself in Speak aloud).
fn skill_of(step: &Step) -> Option<usize> {
    match step {
        Step::Hear(_) | Step::Dictation(_) => Some(0),
        Step::Pick(_) | Step::Gap(_) | Step::Scene => Some(1),
        Step::Build(_) => Some(2),
        _ => None,
    }
}

/// What kind of exercise a step is, so two of a kind need not follow each other.
fn kind_of(step: &Step) -> std::mem::Discriminant<Step> {
    std::mem::discriminant(step)
}

/// One rung lower than a missed step: produce falls back to recall, recall to recognise.
fn lower(step: &Step, l: &crate::data::Lesson) -> Option<Step> {
    match step {
        Step::Build(k) | Step::SayIt(k) => Some(if l.phrases[*k].gap.is_some() {
            Step::Gap(*k)
        } else if can_pick(l, *k) {
            Step::Pick(*k)
        } else {
            Step::Hear(*k)
        }),
        Step::Pick(k) | Step::Gap(k) | Step::Dictation(k) | Step::Hear(k) => Some(Step::Hear(*k)),
        _ => None,
    }
}

/// A phrase can be picked among near misses when it has some, or other phrases to stand beside it.
fn can_pick(l: &crate::data::Lesson, k: usize) -> bool {
    !l.phrases[k].wrong_choices.is_empty() || l.phrases.len() >= 2
}

/// Practice in a good order: a phrase's rungs keep their order (recall before produce), and the next step is,
/// when it can be, another phrase and another kind of exercise than the one before. `items` comes in already
/// shuffled; the choice is otherwise deterministic, so it can be tested.
fn interleave(items: Vec<Item>) -> Vec<Item> {
    let phrase = |x: &Item| mastery_of(&x.step).map(|m| m.0);
    let mut left = items;
    let mut out: Vec<Item> = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let ready = (0..left.len()).filter(|&j| phrase(&left[j]).is_none() || !left[..j].iter().any(|x| phrase(x) == phrase(&left[j])));
        let cost = |j: usize| {
            out.last().map_or(0, |prev: &Item| {
                2 * (phrase(prev).is_some() && phrase(prev) == phrase(&left[j])) as u8
                    + (kind_of(&prev.step) == kind_of(&left[j].step)) as u8
            })
        };
        let j = ready.min_by_key(|&j| (cost(j), j)).unwrap_or(0);
        out.push(left.remove(j));
    }
    out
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

/// The lesson's plan (Beta 16). Learn: every phrase met once, then checked once. Practise: each phrase's recall
/// and produce rungs (put in order by `interleave` when the lesson starts), then Rewind. Use it: the scene.
fn plan(f: &LessonFile, drawable: &dyn Fn(&str) -> bool) -> Vec<Item> {
    let l = &f.lesson;
    let script = l.kind == "script";
    let n = l.phrases.len();
    let mut v = Vec::new();
    let push =
        |v: &mut Vec<Item>, step: Step, part: usize, group: &str| v.push(Item { step, part, group: group.to_string(), again: false });
    // Beta 16: a unit review is all produce: each phrase built from the voice (or picked among near misses), and
    // two said out loud
    if l.kind == "review" {
        let pro = t("Produce");
        for k in 0..n {
            let step = if tiles_for(&l.phrases[k]).is_some() {
                Step::Build(k)
            } else if l.phrases[k].gap.is_some() {
                Step::Gap(k)
            } else {
                Step::Pick(k)
            };
            push(&mut v, step, 1, &pro);
        }
        for k in (0..n).rev().take(2) {
            push(&mut v, Step::SayIt(k), 1, &pro);
        }
        return v;
    }
    push(&mut v, Step::Hook, 0, "");
    if n == 0 {
        return v;
    }
    // Learn: meet, check
    let mut drawn = HashSet::new();
    for k in 0..n {
        let g = t(if script { "Letters {n} of {m}" } else { "Phrase {n} of {m}" })
            .replace("{n}", &(k + 1).to_string())
            .replace("{m}", &n.to_string());
        push(&mut v, Step::Meet(k), 0, &g);
        if script {
            // a script lesson writes every new letter right after meeting it (the whole row, お too)
            for c in l.phrases[k].text.chars().map(String::from).filter(|c| drawable(c)) {
                if drawn.insert(c.clone()) {
                    push(&mut v, Step::Draw(c), 0, &g);
                }
            }
        }
        push(&mut v, Step::Hear(k), 0, &g);
    }
    // the writing note: up to two of the new kanji
    if !script {
        let kanji: Vec<String> = l
            .phrases
            .iter()
            .flat_map(|p| p.new_kanji.clone())
            .filter(|c| drawable(c))
            .filter(|c| drawn.insert(c.clone()))
            .take(2)
            .collect();
        for c in kanji {
            push(&mut v, Step::Draw(c), 0, &t("Writing note"));
        }
    }
    // Practise: the ladder
    let (rec, pro) = (t("Recall"), t("Produce"));
    let short = |k: usize| (2..=8).contains(&letters(&l.phrases[k].text).len());
    if script {
        // letters come back from memory (Run picks which two), then the shortest line is spelled and one is said
        let mut written: Vec<&String> = drawn.iter().collect();
        written.sort();
        for c in written.into_iter().take(2) {
            push(&mut v, Step::Memory(c.clone()), 1, &rec);
        }
        if let Some(k) = (0..n).filter(|&k| short(k)).min_by_key(|&k| letters(&l.phrases[k].text).len()) {
            push(&mut v, Step::Dictation(k), 1, &pro);
        }
        push(&mut v, Step::SayIt(0), 1, &pro);
    } else {
        let in_scene = scene_builds(l);
        let (mut spelled, mut says) = (false, 0);
        for k in 0..n {
            let p = &l.phrases[k];
            let recall = if p.gap.is_some() {
                Some(Step::Gap(k))
            } else if !spelled && short(k) {
                spelled = true;
                Some(Step::Dictation(k))
            } else if can_pick(l, k) {
                Some(Step::Pick(k))
            } else {
                None
            };
            if let Some(r) = recall {
                push(&mut v, r, 1, &rec);
            }
            // produce: built from the voice when it comes apart into tiles (and the scene doesn't build it), else said
            if tiles_for(p).is_some() && !in_scene.contains(&p.text) {
                push(&mut v, Step::Build(k), 1, &pro);
            } else if says < 2 {
                says += 1;
                push(&mut v, Step::SayIt(k), 1, &pro);
            }
        }
        // every lesson is said out loud at least once: one phrase (one with its own line to say, if any) is said
        // instead of built
        if says == 0 {
            let k = (0..n).rev().find(|&k| l.phrases[k].say.is_some()).unwrap_or(n - 1);
            match v.iter_mut().find(|x| x.step == Step::Build(k)) {
                Some(x) => x.step = Step::SayIt(k),
                None => push(&mut v, Step::SayIt(k), 1, &pro),
            }
        }
    }
    push(&mut v, Step::Rewind, 1, &t("Rewind"));
    if !l.scene.beats.is_empty() || f.branch.is_some() {
        push(&mut v, Step::Scene, 2, &t("Role-play"));
    }
    v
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
        let rewind = ctx.saved.with_untracked(|s| rewind_words(s, &d, &f.cards));
        let pool: Vec<String> = d.iter().filter(|c| crate::data::is_core_word(&c.id)).take(80).map(|c| c.meaning.get(&ui)).collect();
        view! { <Run f=f strokes=st kanji=kj rewind=rewind pool=pool/> }.into_any()
    }
}

/// A first answer this fast (ms from the screen showing) counts as already known: its recall rung is skipped.
const FAST_MS: f64 = 4500.0;

/// Rewind's words (Beta 16), at most five: today's Hard words from Discover first, then words due in the next two
/// days (the ones about to be forgotten), then other words still being learned. None of this lesson's own.
fn rewind_words(s: &crate::data::Saved, deck: &[CardInfo], own: &[String]) -> Vec<CardInfo> {
    let now = crate::data::now_ms();
    let soon = now + 2 * kotobu_core::dates::DAY;
    let mut ids: Vec<String> = s.disc_today().into_iter().filter(|(_, hard)| *hard).map(|(id, _)| id).take(2).collect();
    let mut due: Vec<(i64, String)> = s
        .mine(&s.lang)
        .into_iter()
        .filter_map(|i| s.cards[i].srs.as_ref().and_then(|x| x.due).filter(|d| *d <= soon).map(|d| (d, s.cards[i].id.clone())))
        .collect();
    due.sort();
    let learning: Vec<String> = shuffled(
        s.mine(&s.lang)
            .into_iter()
            .filter(|&i| (2..=3).contains(&crate::data::strength(s.cards[i].srs.as_ref())))
            .map(|i| s.cards[i].id.clone())
            .collect(),
    );
    for id in due.into_iter().map(|x| x.1).chain(learning) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let out: Vec<CardInfo> = ids
        .iter()
        .filter(|id| !own.contains(id))
        .filter_map(|id| deck.iter().find(|c| &c.id == id))
        .filter(|c| !c.front.is_empty())
        .take(5)
        .cloned()
        .collect();
    // fewer than three is not a round worth stopping for (the first days of the course)
    if out.len() >= 3 {
        out
    } else {
        vec![]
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
    /// Rewind: (right, asked)
    rewind: (u32, u32),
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
    rewind: Vec<CardInfo>,
    pool: Vec<String>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let steps = {
        let st = strokes.clone();
        let v = plan(&f, &move |c| strokes_of(&st, c).is_some());
        // Practise in a fresh order each run: phrases shuffled, then interleaved (Rewind stays last)
        let (mut head, rest): (Vec<Item>, Vec<Item>) = v.into_iter().partition(|x| x.part == 0);
        let (ladder, tail): (Vec<Item>, Vec<Item>) = rest.into_iter().partition(|x| x.part == 1 && x.step != Step::Rewind);
        let order: Vec<usize> = shuffled((0..f.lesson.phrases.len()).collect());
        let rank = |x: &Item| mastery_of(&x.step).and_then(|(k, _)| order.iter().position(|&o| o == k)).unwrap_or(0);
        let mut ladder = shuffled(ladder);
        ladder.sort_by_key(|x| (rank(x), mastery_of(&x.step).map_or(0, |m| m.1)));
        head.extend(interleave(ladder));
        head.extend(tail.into_iter().filter(|x| x.step != Step::Rewind || !rewind.is_empty()));
        // script lessons write from memory any two of the letters met today
        let met: Vec<String> =
            shuffled(head.iter().filter_map(|x| if let Step::Draw(c) = &x.step { Some(c.clone()) } else { None }).collect());
        let mut met = met.into_iter();
        for x in head.iter_mut() {
            if let Step::Memory(c) = &mut x.step {
                if let Some(m) = met.next() {
                    *c = m;
                }
            }
        }
        RwSignal::new(head)
    };
    let rewind = Arc::new(rewind);
    let pool = Arc::new(pool);
    let pos = RwSignal::new(0usize);
    let shown_at = StoredValue::new(0.0f64);
    // the phrase whose recall rung was just skipped, shown on the next screen
    let jumped = RwSignal::new(None::<String>);
    let score = RwSignal::new(Score { mastery: vec![0; f.lesson.phrases.len()], ..Score::default() });
    let l2 = Arc::new(f.lesson.clone());
    // right or wrong, the lesson moves on; a miss comes back three screens later, one rung lower
    let next = Callback::new(move |right: bool| {
        let i = pos.get_untracked();
        let item = steps.with_untracked(|s| s.get(i).cloned());
        jumped.set(None);
        if let Some(item) = item {
            let graded = !matches!(item.step, Step::Hook | Step::Meet(_) | Step::Draw(_) | Step::Memory(_) | Step::Rewind);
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
                    } else {
                        sc.streak = 0;
                        if let Some((k, _)) = mastery_of(&item.step) {
                            sc.missed.insert(k);
                        }
                    }
                });
                if let Some(k) = skill_of(&item.step) {
                    ctx.saved.update(|s| s.skill(k, right));
                }
            }
            // the ladder: a fast right first answer skips the phrase's recall rung
            if let (Step::Hear(k), true, false) = (&item.step, right, item.again) {
                let quick = crate::ui::picked_at() - shown_at.get_value() < FAST_MS;
                let rung = steps.with_untracked(|s| {
                    s.iter().enumerate().skip(i + 1).find(|(_, x)| !x.again && mastery_of(&x.step) == Some((*k, 2))).map(|(j, _)| j)
                });
                if let (true, Some(j)) = (quick, rung) {
                    steps.update(|s| {
                        s.remove(j);
                    });
                    score.update(|sc| {
                        sc.skipped += 1;
                        if let Some(m) = sc.mastery.get_mut(*k) {
                            *m = (*m).max(2);
                        }
                    });
                    jumped.set(l2.phrases.get(*k).map(|p| p.text.clone()));
                }
            }
            let comes_back = graded && !right && !item.again && item.step != Step::Scene;
            if comes_back {
                steps.update(|s| {
                    let stop = s.iter().position(|x| x.part >= 2 || x.step == Step::Rewind).unwrap_or(s.len());
                    let at = (i + 3).min(stop).max(i + 1).min(s.len());
                    let low = lower(&item.step, &l2).unwrap_or(item.step.clone());
                    let climb = mastery_of(&item.step).is_some_and(|m| m.1 == 3);
                    // the lower rung wears its own name (a Learn check stays in its phrase's group)
                    // a Learn check that lands past the end of Learn joins Practise, so the parts never go backwards
                    let part = s.get(at).or(s.get(at.saturating_sub(1))).map_or(item.part, |x| x.part).min(1).max(item.part);
                    let group = match (part, mastery_of(&low).map(|m| m.1)) {
                        (0, _) => item.group.clone(),
                        (_, Some(1)) => t("Recognise"),
                        (_, Some(2)) => t("Recall"),
                        _ => item.group.clone(),
                    };
                    s.insert(at, Item { step: low, again: true, group, part });
                    // a missed produce step is climbed again after its lower rung
                    if climb {
                        let at2 = (at + 2).min(stop + 1).min(s.len());
                        s.insert(at2, Item { again: true, ..item.clone() });
                    }
                });
            }
        }
        audio::hush();
        pos.set(i + 1);
        shown_at.set_value(js_sys::Date::now());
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
                    {(!p.note.is_empty()).then(|| view! { <div class="tip"><b>{t("Notice")}</b><p>{p.note.clone()}</p></div> })}
                    {(!p.examples.is_empty()).then(|| view! { <div class="examples">{examples}</div> })}
                    <button class="btn" on:click=move |_| next.run(true)>{t("Got it")}{icon("arrow")}</button>
                }
                .into_any()
            }
            Step::Draw(c) => {
                let info = kanji.get(&c).map(|k| (k.0.get(&s.ui), k.1.clone(), k.2.clone()));
                let said = if s.lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                let board = strokes_of(&strokes, &c)
                    .map(|st| view! { <Board ch=c.clone() strokes=st on_done=Callback::new(move |_| next.run(true))/> });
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
            Step::Hear(k) => {
                let p = &l.phrases[k];
                let by_text = script;
                let (answer, mut options) = if by_text {
                    (p.text.clone(), others(&l.phrases, k, |p| &p.text))
                } else {
                    (p.meaning.clone(), others(&l.phrases, k, |p| &p.meaning))
                };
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
            Step::Pick(k) => {
                let p = l.phrases[k].clone();
                let mut options: Vec<String> = p.wrong_choices.iter().filter(|w| **w != p.text).take(2).cloned().collect();
                for o in others(&l.phrases, k, |p| &p.text) {
                    if options.len() < 2 && !options.contains(&o) {
                        options.push(o);
                    }
                }
                options.push(p.text.clone());
                view! {
                    <h2 class="ask">{t("How do you say it?")}</h2>
                    <p class="mn center pickq">{p.meaning.clone()}</p>
                    {(!p.situation.is_empty()).then(|| view! { <p class="hint center">{p.situation.clone()}</p> })}
                    <Choice options=options answer=p.text.clone() jp=true why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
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
                view! { <Tiles p=p hear=true on_done=next/> }.into_any()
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
            Step::Rewind => {
                view! { <Rewind words=rewind.as_ref().clone() pool=pool.as_ref().clone() score=score on_done=next/> }.into_any()
            }
            Step::Scene => view! { <SceneChat f=f.clone() on_done=next/> }.into_any(),
        };
        // the group and "n of m" inside the part
        let row = (item.step != Step::Hook).then(|| {
            let (n, m) = steps.with(|s| {
                let same: Vec<usize> =
                    s.iter().enumerate().filter(|(_, x)| x.part == item.part && x.step != Step::Hook).map(|(j, _)| j).collect();
                (same.iter().position(|&j| j == i).map_or(1, |p| p + 1), same.len())
            });
            let jump = jumped.get();
            view! {
                <p class="steprow">
                    <span>{item.group.clone()}{item.again.then(|| format!(" · {}", t("one rung lower")))}</span>
                    {jump.map(|w| view! { <span class="jump" role="status">{t("Skipped ahead: you knew {x}").replace("{x}", &w)}</span> })}
                    <span>{format!("{n} / {m}")}</span>
                </p>
            }
        });
        view! { <div class="step slide">{row}{inner}</div> }.into_any()
    };
    let part = Signal::derive(move || steps.with(|s| s.get(pos.get()).map_or(3, |x| x.part)));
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
    let show_bars = Signal::derive(move || steps.with(|s| s.get(pos.get()).is_some_and(|x| x.step != Step::Hook)));
    let cur_phrase = Signal::derive(move || {
        steps.with(|s| s.get(pos.get()).and_then(|x| if let Step::Meet(k) = x.step { Some(k) } else { mastery_of(&x.step).map(|m| m.0) }))
    });
    view! {
        <section class="page lesson" aria-label=t("Lesson")>
            <PartBar part=part fill=fill streak=Signal::derive(move || score.with(|s| s.streak)) on_close=close/>
            {move || show_bars.get().then(|| {
                let ph = phrases.clone();
                let cols = format!("grid-template-columns: repeat({}, 1fr)", ph.len().clamp(1, 6));
                view! {
                    <div class="mast" aria-label=t("The ladder: recognise, recall, produce") style=cols>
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

/// The lesson's bar: close, three parts (the current one fills as you go), and the streak.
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
            <div class="segs" role="progressbar" aria-valuemin="1" aria-valuemax="3" aria-valuenow=move || part.get().min(2) + 1>{(0..3).map(seg).collect_view()}</div>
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
    /// Beta 16: the produce rung starts from the voice: hear it, then build it
    #[prop(optional)]
    hear: bool,
    on_done: Callback<bool>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let pool = StoredValue::new(shuffled((0..p.tiles.len()).collect::<Vec<_>>()));
    let ask = if hear && ask.is_empty() { t("Hear it, then build it") } else { ask };
    let said = full_text(&p);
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
        {hear.then(|| view! { <div class="hear"><Say text=said.clone() big=true auto=true/><Slow text=said.clone()/></div> })}
        {(!p.meaning.is_empty()).then(|| view! { <p class="mn center">{p.meaning.clone()}</p> })}
        {(!ask.is_empty() && !hear).then(|| view! { <p class="eyebrow center">{t("Put your reply together")}</p> })}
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

/// The line the tiles make, as it is said.
fn full_text(p: &Phrase) -> String {
    if p.text.is_empty() {
        p.tiles.join(if p.tiles_join_with_space { " " } else { "" })
    } else {
        p.text.clone()
    }
}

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

/// Rewind (Beta 16): a few older words, each "what does it mean?", with the word's five dots. Every answer goes
/// to the word's one memory: right moves a word that was nearly due on, a miss puts it first in tomorrow's
/// Discover. At your own pace, no clock.
#[component]
fn Rewind(words: Vec<CardInfo>, pool: Vec<String>, score: RwSignal<Score>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let n = words.len();
    let words = StoredValue::new(words);
    let pool = StoredValue::new(pool);
    let at = RwSignal::new(0usize);
    let got = RwSignal::new(0u32);
    let answer = Callback::new(move |right: bool| {
        let id = words.with_value(|w| w.get(at.get_untracked()).map(|c| c.id.clone())).unwrap_or_default();
        ctx.saved.update(|s| {
            s.touch(&id, right, crate::data::now_ms());
            s.skill(1, right);
        });
        if right {
            got.update(|g| *g += 1);
        }
        at.update(|a| *a += 1);
    });
    move || {
        let i = at.get();
        let Some(w) = words.with_value(|ws| ws.get(i).cloned()) else {
            let g = got.get_untracked();
            score.update(|sc| sc.rewind = (g, n as u32));
            return view! {
                <h2 class="ask">{t("Rewind")}</h2>
                {verdict(
                    g * 2 >= n as u32,
                    t("{a} of {b} older words remembered").replace("{a}", &g.to_string()).replace("{b}", &n.to_string()),
                    Some(t("Remembered words move on; the others come first in tomorrow's Discover.")),
                    on_done,
                )}
            }
            .into_any();
        };
        let meaning = w.meaning.get(&ui);
        let mut options: Vec<String> = pool.with_value(|p| shuffled(p.iter().filter(|m| **m != meaning).cloned().collect()));
        options.truncate(2);
        options.push(meaning.clone());
        let strength =
            ctx.saved.with_untracked(|s| crate::data::strength(s.cards.iter().find(|c| c.id == w.id).and_then(|c| c.srs.as_ref())));
        let html = ctx.saved.with_untracked(|s| line_html(s, &w.front, &japanese::word_ruby(&w.front, &w.reading)));
        view! {
            <h2 class="ask">{t("Rewind · {n} of {m}").replace("{n}", &(i + 1).to_string()).replace("{m}", &n.to_string())}</h2>
            <div class="meet">
                <p class="big jp fit" lang=lang.clone() inner_html=html></p>
                <div class="says"><Say text=w.front.clone() big=true/></div>
                <Dots n=strength label=true/>
            </div>
            <Choice options=options answer=meaning on_done=answer/>
        }
        .into_any()
    }
}

/// Beta 16: the unit review. Up to eight of the unit's phrases (the ones that slipped and the weakest first), all at
/// the produce rung, two of them said out loud. Seven in ten right puts the unit's stamp on the map.
#[component]
pub fn UnitReview(key: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let unit = ctx.levels.get_untracked().and_then(|lv| {
        lv.iter()
            .flat_map(|l| l.units.iter())
            .find(|u| u.lessons.first().and_then(|l| l.id.rsplit_once('.')).is_some_and(|x| x.0 == key))
            .cloned()
    });
    let title = unit.as_ref().map(|u| u.title.get(&ui)).unwrap_or_default();
    let ids: Vec<String> =
        unit.map(|u| u.lessons.iter().filter(|l| l.kind != "script").map(|l| l.id.clone()).collect()).unwrap_or_default();
    let files: Vec<_> = ids.iter().map(|id| load::<LessonFile>(format!("assets/content/{lang}/lessons/{id}.{ui}.json"))).collect();
    let strokes = load::<Strokes>("assets/content/strokes.json".into());
    let kanji = load::<std::collections::HashMap<String, KanjiInfo>>("assets/content/kanji.json".into());
    on_cleanup(audio::hush);
    move || {
        let (Some(Ok(st)), Some(Ok(kj))) = (strokes.get(), kanji.get()) else { return loading() };
        let mut got = vec![];
        for f in &files {
            match f.get() {
                Some(Ok(x)) => got.push(x),
                Some(Err(e)) => return failed(&e),
                None => return loading(),
            }
        }
        // every phrase of the unit with its card, then the ones to review first
        let mut all: Vec<(Phrase, String, (bool, u8, u32))> = vec![];
        let mut furi = std::collections::HashMap::new();
        let mine = |id: &str| {
            ctx.saved.with_untracked(|s| {
                (s.missed.iter().any(|m| m == id), s.cards.iter().find(|c| c.id == id).map(|c| crate::data::strength(c.srs.as_ref())))
            })
        };
        for f in &got {
            furi.extend(f.furi.clone());
            for (k, p) in f.lesson.phrases.iter().enumerate() {
                let id = format!("{}#{k}", f.lesson.id);
                let (missed, strength) = mine(&id);
                let order = (!missed, strength.unwrap_or(1), (js_sys::Math::random() * 1e6) as u32);
                all.push((p.clone(), id, order));
            }
        }
        all.sort_by_key(|x| x.2);
        all.truncate(8);
        let file = LessonFile {
            lesson: crate::data::Lesson {
                id: format!("unit:{key}"),
                title: title.clone(),
                kind: "review".into(),
                phrases: all.iter().map(|x| x.0.clone()).collect(),
                scene: Default::default(),
            },
            furi,
            branch: None,
            cards: all.iter().map(|x| x.1.clone()).collect(),
        };
        view! { <Run f=Arc::new(file) strokes=st kanji=kj rewind=vec![] pool=vec![]/> }.into_any()
    }
}

/// The end of a unit review: the stamp (or how close it was), and each phrase with its five dots.
#[component]
fn UnitDone(f: Arc<LessonFile>, score: Score) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let pct = (score.right * 100).checked_div(score.asked).unwrap_or(100);
    let pass = pct >= 70;
    let key = f.lesson.id.clone();
    let now = crate::data::now_ms();
    ctx.saved.update(|s| {
        for (k, id) in f.cards.iter().enumerate() {
            s.touch(id, !score.missed.contains(&k), now);
        }
        if pass {
            s.passed.entry(key.clone()).or_insert(today());
        }
    });
    let rows = f
        .lesson
        .phrases
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let st = ctx.saved.with_untracked(|s| crate::data::strength(s.cards.iter().find(|c| Some(&c.id) == f.cards.get(k)).and_then(|c| c.srs.as_ref())));
            view! { <div class="mrow"><b class="jp" lang=lang.clone()>{p.text.clone()}</b>{score.missed.contains(&k).then(|| view! { <span class="lv">{t("to fix")}</span> })}<Dots n=st/></div> }
        })
        .collect_view();
    let fix = score.missed.len();
    view! {
        <div class="step finish">
            {if pass {
                view! { <div class="stamp seal" aria-hidden="true"><span class="jp">{if lang == "ko" { "完" } else { "済" }}</span></div> }.into_any()
            } else {
                view! { <div class="stamp ring" aria-hidden="true"><svg viewBox="0 0 88 88"><circle cx="44" cy="44" r="38" class="rg"/></svg></div> }.into_any()
            }}
            <h1 class="t">{if pass { t("Unit stamped") } else { t("Almost there") }}</h1>
            <p class="mn center">{f.lesson.title.clone()}</p>
            <ul class="stats">
                <li><b>{format!("{pct}%")}</b><span>{t("first try")}</span></li>
                <li><b>{f.lesson.phrases.len() - fix}</b><span>{t("solid")}</span></li>
                <li><b>{fix}</b><span>{t("to fix")}</span></li>
            </ul>
            <div class="panel"><p class="eyebrow">{t("The unit's phrases")}</p>{rows}</div>
            <p class="note center">{if pass {
                t("The stamp is on your map. The phrases to fix come first in tomorrow's Discover.")
            } else {
                t("Seven in ten right gets the stamp. The phrases to fix come first in tomorrow's Discover; try again after.")
            }}</p>
            <button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Back to the map")}{icon("arrow")}</button>
        </div>
    }
}

/// The last page: the scene with its translations, how well you know each phrase, and what you earned.
#[component]
fn Finish(f: Arc<LessonFile>, score: Score) -> impl IntoView {
    if f.lesson.kind == "review" {
        return view! { <UnitDone f=f score=score/> }.into_any();
    }
    let ctx = expect_context::<Ctx>();
    let id = f.lesson.id.clone();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let before = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    // Beta 16: the ladder feeds the one memory: phrases produced with no miss start their schedule, missed ones
    // come first in tomorrow's Discover
    let card = |k: usize| Some(format!("{id}#{k}")).filter(|c| f.cards.contains(c));
    let solid: Vec<String> =
        (0..f.lesson.phrases.len()).filter(|k| score.mastery.get(*k) == Some(&3) && !score.missed.contains(k)).filter_map(card).collect();
    let shaky: Vec<String> = score.missed.iter().filter_map(|&k| card(k)).collect();
    ctx.saved.update(|s| {
        s.finish(&id, &f.cards, today());
        s.after_lesson(&solid, &shaky, crate::data::now_ms());
    });
    let strength_of = |k: usize| {
        ctx.saved
            .with_untracked(|s| card(k).and_then(|c| s.cards.iter().find(|x| x.id == c)).map(|c| crate::data::strength(c.srs.as_ref())))
    };
    let after = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    let (cards, xp) = (after.0 - before.0, after.1 - before.1);
    let pct = (score.right * 100).checked_div(score.asked).unwrap_or(100);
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
                <p class="eyebrow">{t("How far each phrase climbed")}</p>
                {f.lesson.phrases.iter().enumerate().map(|(k, p)| {
                    let lv = score.mastery.get(k).copied().unwrap_or(0).min(3);
                    let dots = strength_of(k).map(|n| view! { <Dots n=n/> });
                    view! { <div class="mrow"><b class="jp" lang=lang.clone()>{p.text.clone()}</b><span class="pips">{(1..=3u8).map(|l| view! { <i class:on={lv >= l}></i> }).collect_view()}</span><span class="lv">{levels[lv as usize].clone()}</span>{dots}</div> }
                }).collect_view()}
            </div>
            <ul class="gains">
                {(cards > 0).then(|| view! { <li><b>{format!("+{cards}")}</b><span>{t("new cards for your reviews")}</span></li> })}
                {(after.2 > before.2).then(|| view! { <li><b>{after.2}</b><span>{t("day streak")}</span></li> })}
                {(!missed.is_empty()).then(|| view! { <li><b>{missed.len()}</b><span>{t("back tomorrow in Discover:")}" "<span class="jp">{missed.join("、")}</span></span></li> })}
                {(score.skipped > 0).then(|| view! { <li><b>{score.skipped}</b><span>{t("steps skipped because you already knew them")}</span></li> })}
                {(score.rewind.1 > 0).then(|| view! { <li><b>{format!("{}/{}", score.rewind.0, score.rewind.1)}</b><span>{t("older words refreshed in Rewind")}</span></li> })}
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
    .into_any()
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
    fn a_lesson_runs_learn_practise_use_it_in_order() {
        let f = lesson("phrases", &["おはようございます", "こんにちは", "こんばんは", "おやすみなさい"]);
        let v = plan(&f, &|_| false);
        assert_eq!(v[0].step, Step::Hook);
        // parts never go backwards, and there are three
        assert!(v.windows(2).all(|w| w[0].part <= w[1].part));
        let mut parts: Vec<usize> = v.iter().map(|x| x.part).collect();
        parts.dedup();
        assert_eq!(parts, vec![0, 1, 2]);
        // every phrase is met once and checked right after, nothing else in Learn
        for k in 0..4 {
            let at = v.iter().position(|x| x.step == Step::Meet(k)).unwrap();
            assert_eq!(v[at + 1].step, Step::Hear(k));
            assert_eq!(v.iter().filter(|x| x.step == Step::Hear(k)).count(), 1, "no second listen");
        }
        // the ladder: each phrase has a recall rung and at most one produce rung, and something is said aloud
        for k in 0..4 {
            assert_eq!(v.iter().filter(|x| mastery_of(&x.step) == Some((k, 2))).count(), 1);
            assert!(v.iter().filter(|x| mastery_of(&x.step) == Some((k, 3))).count() <= 1);
        }
        assert!(v.iter().any(|x| matches!(x.step, Step::SayIt(_))));
        // Rewind closes Practise; the scene closes the lesson
        assert_eq!(v.iter().rev().nth(1).map(|x| x.step.clone()), Some(Step::Rewind));
        assert_eq!(v.last().map(|x| x.step.clone()), Some(Step::Scene));
        // short: a 4-phrase lesson is at most 1 + 8 + 8 + 2 screens before any skips
        assert!(v.len() <= 19, "{} steps", v.len());
    }

    #[test]
    fn a_script_lesson_writes_letters_as_they_are_met() {
        let f = lesson("script", &["あいうえお", "かきくけこ", "あかい"]);
        let v = plan(&f, &|c| c != " ");
        let meet = v.iter().position(|x| x.step == Step::Meet(0)).unwrap();
        assert_eq!(v[meet + 1].step, Step::Draw("あ".into()));
        // あ is not written twice
        assert_eq!(v.iter().filter(|x| x.step == Step::Draw("あ".into())).count(), 1);
        // the whole row is written, お included, and two letters come back from memory
        assert!(v.iter().any(|x| x.step == Step::Draw("お".into())));
        assert!(v.iter().any(|x| x.step == Step::Draw("こ".into())));
        assert_eq!(v.iter().filter(|x| matches!(x.step, Step::Memory(_))).count(), 2);
    }

    #[test]
    fn dictation_picks_a_short_line_once() {
        let f = lesson("phrases", &["おはようございます", "こんにちは", "こんばんは", "おやすみなさい"]);
        let v = plan(&f, &|_| false);
        assert_eq!(v.iter().filter(|x| matches!(x.step, Step::Dictation(_))).count(), 1);
    }

    #[test]
    fn practice_mixes_phrases_and_kinds_but_keeps_each_ladder_in_order() {
        let it = |step: Step| Item { step, part: 1, group: String::new(), again: false };
        let items =
            vec![it(Step::Pick(0)), it(Step::Build(0)), it(Step::Pick(1)), it(Step::Build(1)), it(Step::Pick(2)), it(Step::SayIt(2))];
        let out: Vec<Step> = interleave(items).into_iter().map(|x| x.step).collect();
        // recall before produce for every phrase
        for k in 0..3 {
            let r = out.iter().position(|x| mastery_of(x) == Some((k, 2))).unwrap();
            let p = out.iter().position(|x| mastery_of(x) == Some((k, 3))).unwrap();
            assert!(r < p, "{out:?}");
        }
        // never the same phrase twice in a row
        assert!(out.windows(2).all(|w| mastery_of(&w[0]).map(|m| m.0) != mastery_of(&w[1]).map(|m| m.0)), "{out:?}");
    }

    #[test]
    fn a_miss_drops_one_rung() {
        let f = lesson("phrases", &["おはようございます", "こんにちは"]);
        assert_eq!(lower(&Step::Build(0), &f.lesson), Some(Step::Pick(0)));
        assert_eq!(lower(&Step::Pick(1), &f.lesson), Some(Step::Hear(1)));
        assert_eq!(lower(&Step::Scene, &f.lesson), None);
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
                    <button class="btn" on:click=move |_| { ctx.saved.update(|s| s.skill(3, true)); on_done.run(true) }>{t("Continue")}{icon("arrow")}</button>
                </div>
            }
            .into_any()
        }
        3 => view! {
            <div class="speak">
                <p class="note">{t("The microphone isn't available here, so just say it out loud and compare with the voice.")}</p>
                <button class="btn" on:click=move |_| { ctx.saved.update(|s| s.skill(3, true)); on_done.run(true) }>{t("I said it")}{icon("arrow")}</button>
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
