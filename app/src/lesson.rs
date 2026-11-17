//! A lesson in seven stages: Briefing, Meet, Recognise, Build, Listen, Scene, Completed. Each stage asks
//! something the earlier ones did not, so nothing is asked twice the same way. Letters are written right
//! after they are met; new kanji in Build. A wrong answer explains itself and the step comes back once at the end.
use std::collections::HashSet;
use std::sync::Arc;

use kotobu_core::lang::japanese;
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, KanjiInfo, LessonFile, Line, Phrase, Strokes};
use crate::draw::{strokes_of, Board};
use crate::icons::icon;
use crate::ui::{failed, line_html, load, loading, shuffled, sound_of, Choice, Say};
use crate::{Ctx, View};

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Brief,
    Meet(usize),
    Gap(usize),
    Draw(String),
    Hear(usize),
    /// the whole scene, as one role-play
    Scene,
    Pick(usize),
    Build(usize),
    Listen(usize),
    Read(usize),
    SayIt(usize),
}

/// The seven stages' names; a step's stage is planned with it, and a second try counts as Completed.
fn stage_names() -> [String; 7] {
    [t("Briefing"), t("Meet"), t("Recognise"), t("Build"), t("Listen"), t("Scene"), t("Completed")]
}

/// The lesson's one progress bar: the close button, then seven segments (the current one fills as you go)
/// and "n / 7 · stage".
#[component]
fn StageBar(stage: Signal<usize>, part: Signal<f64>, on_close: Callback<()>) -> impl IntoView {
    let names = stage_names();
    let seg = move |i: usize| {
        view! {
            <i class:done=move || i < stage.get() class:now=move || i == stage.get()>
                <span style=move || {
                    let w = if i < stage.get() { 100.0 } else if i == stage.get() { (part.get() * 100.0).clamp(8.0, 100.0) } else { 0.0 };
                    format!("width: {w:.0}%")
                }></span>
            </i>
        }
    };
    view! {
        <div class="topbar">
            <button class="chip round" aria-label=t("Close") on:click=move |_| on_close.run(())>{icon("close")}</button>
            <div class="stages" role="progressbar" aria-valuemin="1" aria-valuemax="7" aria-valuenow=move || stage.get() + 1
                aria-valuetext=move || format!("{} / 7 · {}", stage.get() + 1, names[stage.get()])>
                {(0..7).map(seg).collect_view()}
            </div>
            <span class="stagen">{move || format!("{} / 7", stage.get() + 1)}</span>
        </div>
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

/// The lesson's steps in order, each with its stage (0 to 5; the Finish screen is stage 6).
/// Every phrase is met, recognised once (reading it for its meaning or picking it for a situation, in turn),
/// put together from tiles once (in Build, or as your reply in the Scene), and heard once the other way round
/// from how it was recognised. Nothing is asked twice the same way.
fn plan(f: &LessonFile, drawable: &dyn Fn(&str) -> bool) -> Vec<(Step, usize)> {
    let l = &f.lesson;
    let script = l.kind == "script";
    let n = l.phrases.len();
    let mut steps = vec![(Step::Brief, 0)];
    let mut drawn = HashSet::new();
    let mut draw = |chars: Vec<String>, stage: usize, steps: &mut Vec<(Step, usize)>| {
        // each character once, at most four per phrase
        for c in chars.into_iter().filter(|c| drawable(c)).take(4) {
            if drawn.insert(c.clone()) {
                steps.push((Step::Draw(c), stage));
            }
        }
    };
    // Meet: see and hear each phrase; in a script lesson its new letters are written right away
    for (i, p) in l.phrases.iter().enumerate() {
        steps.push((Step::Meet(i), 1));
        if script {
            draw(p.text.chars().map(String::from).collect(), 1, &mut steps);
        }
    }
    // Recognise: one choice per phrase, in turn "what does this say?" and "which fits this moment?"
    let reads = |i: usize| !script && i % 2 == 0;
    steps.extend((0..n).map(|i| (if reads(i) { Step::Read(i) } else { Step::Pick(i) }, 2)));
    // Build: put together the phrases the scene won't have you build, write the new kanji, fill gaps, say it
    let scene_builds = scene_builds(l);
    for (i, p) in l.phrases.iter().enumerate() {
        let built = tiles_for(p).is_some() && !scene_builds.contains(&p.text);
        if built {
            steps.push((Step::Build(i), 3));
        }
        if !script {
            draw(p.new_kanji.clone(), 3, &mut steps);
        }
        if p.gap.is_some() && !built {
            steps.push((Step::Gap(i), 3));
        }
    }
    steps.extend(l.phrases.iter().enumerate().filter(|(_, p)| p.say.is_some()).map(|(i, _)| (Step::SayIt(i), 3)));
    // Listen: sound only, the other way round from Recognise (read for meaning -> hear and pick the line, and back)
    steps.extend((0..n).map(|i| (if reads(i) || script { Step::Listen(i) } else { Step::Hear(i) }, 4)));
    // Scene: a short conversation where you put your own replies together
    if !l.scene.beats.is_empty() || f.branch.is_some() {
        steps.push((Step::Scene, 5));
    }
    steps
}

/// Two other phrases' lines or meanings, to stand next to the right answer.
fn others(ps: &[Phrase], i: usize, pick: fn(&Phrase) -> &String) -> Vec<String> {
    let right = pick(&ps[i]);
    let mut seen = HashSet::new();
    shuffled((0..ps.len()).filter(|&k| k != i).map(|k| pick(&ps[k]).clone()).filter(|x| x != right && seen.insert(x.clone())).collect())
        .into_iter()
        .take(2)
        .collect()
}

#[component]
pub fn LessonPlayer(id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let file = load::<LessonFile>(format!("assets/content/{lang}/lessons/{id}.{ui}.json"));
    let strokes = load::<Strokes>("assets/content/strokes.json".into());
    let kanji = load::<std::collections::HashMap<String, KanjiInfo>>("assets/content/kanji.json".into());
    on_cleanup(audio::hush);

    move || {
        let (f, st, kj) = match (file.get(), strokes.get(), kanji.get()) {
            (Some(Ok(f)), Some(Ok(s)), Some(Ok(k))) => (f, s, k),
            (Some(Err(e)), _, _) | (_, Some(Err(e)), _) | (_, _, Some(Err(e))) => return failed(&e),
            _ => return loading(),
        };
        view! { <Run f=f strokes=st kanji=kj/> }.into_any()
    }
}

#[component]
fn Run(f: Arc<LessonFile>, strokes: Arc<Strokes>, kanji: Arc<std::collections::HashMap<String, KanjiInfo>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let steps = {
        let st = strokes.clone();
        RwSignal::new(plan(&f, &move |c| strokes_of(&st, c).is_some()))
    };
    let pos = RwSignal::new(0usize);
    let wrong = RwSignal::new(0u32);
    let retried = StoredValue::new(HashSet::<usize>::new());
    // right or wrong, the lesson moves on; a miss returns once at the end
    let next = Callback::new(move |right: bool| {
        if !right {
            wrong.update(|w| *w += 1);
            let i = pos.get_untracked();
            // the copy that comes back is marked too, so a miss returns only once
            let n = steps.with_untracked(Vec::len);
            // the scene corrects you in the talk itself, so it doesn't come round again
            let scene = steps.with_untracked(|s| matches!(s.get(i), Some((Step::Scene, _))));
            if !scene && retried.try_update_value(|r| r.insert(i) && r.insert(n)).unwrap_or(false) {
                // a second try comes at the end, under Completed
                steps.update(|s| {
                    let again = s[i].0.clone();
                    s.push((again, 6))
                });
            }
        }
        audio::hush();
        pos.update(|p| *p += 1);
    });
    let close = Callback::new(move |_| ctx.view.set(View::Learn));
    let f2 = f.clone();
    let body = move || {
        let i = pos.get();
        let Some((step, _)) = steps.with(|s| s.get(i).cloned()) else {
            return view! { <Finish f=f2.clone() wrong=wrong.get_untracked()/> }.into_any();
        };
        let f = f2.clone();
        let l = &f.lesson;
        let s = ctx.saved.get_untracked();
        let jl = s.lang.clone();
        let inner = match step {
            Step::Brief => {
                let items = l
                    .phrases
                    .iter()
                    .map(|p| view! { <li><b class="jp" lang=jl.clone()>{p.text.clone()}</b><span>{p.meaning.clone()}</span></li> })
                    .collect_view();
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Briefing")}</p>
                    <h2 class="t ask">{t("By the end you will be able to say")}</h2>
                    <ul class="brief">{items}</ul>
                    <button class="btn" on:click=move |_| next.run(true)>{t("Let's start")}{icon("arrow")}</button>
                }
                .into_any()
            }
            Step::Meet(k) => {
                let p = &l.phrases[k];
                let ruby = if p.ruby.is_empty() { f.furi.get(&p.text).cloned().unwrap_or_default() } else { p.ruby.clone() };
                let sound = sound_of(
                    &s,
                    &p.text,
                    p.card.as_ref().map_or(p.reading.as_str(), |c| if c.reading.is_empty() { &p.reading } else { &c.reading }),
                    &p.romanization,
                );
                let examples = p.examples.iter().map(|e| view! { <LineRow line=e.clone()/> }).collect_view();
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Meet")}</p>
                    <div class="meet">
                        <p class="big jp" lang=jl.clone() inner_html=line_html(&s, &p.text, &ruby)></p>
                        {(!sound.is_empty()).then(|| view! { <p class="rd">{sound}</p> })}
                        <p class="mn">{p.meaning.clone()}</p>
                        <Say text=p.text.clone() big=true auto=true/>
                    </div>
                    {(!p.note.is_empty()).then(|| view! { <p class="tip">{p.note.clone()}</p> })}
                    {(!p.examples.is_empty()).then(|| view! { <div class="examples">{examples}</div> })}
                    <button class="btn" on:click=move |_| next.run(true)>{t("Continue")}{icon("arrow")}</button>
                }
                .into_any()
            }
            Step::Draw(c) => {
                let info = kanji.get(&c).map(|k| (k.0.get(&s.ui), k.1.clone(), k.2.clone()));
                let said = if s.lang == "ko" { kotobu_core::lang::korean::romanize(&c) } else { japanese::kana_to_romaji(&c) };
                let board = strokes_of(&strokes, &c)
                    .map(|st| view! { <Board ch=c.clone() strokes=st on_done=Callback::new(move |_| next.run(true))/> });
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Write it")}</p>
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
            Step::Hear(k) | Step::Listen(k) => {
                let p = &l.phrases[k];
                // script lessons and the "which did you hear" turn pick the written phrase
                let by_text = l.kind == "script" || matches!(step, Step::Listen(_));
                let (answer, mut options) = if by_text {
                    (p.text.clone(), others(&l.phrases, k, |p| &p.text))
                } else {
                    (p.meaning.clone(), others(&l.phrases, k, |p| &p.meaning))
                };
                options.push(answer.clone());
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Listen")}</p>
                    <h2 class="t ask">{if by_text { t("Which one did you hear?") } else { t("What does it mean?") }}</h2>
                    <div class="hear"><Say text=p.text.clone() big=true auto=true/></div>
                    <Choice options=options answer=answer jp=by_text why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Read(k) => {
                let p = &l.phrases[k];
                let ruby = if p.ruby.is_empty() { f.furi.get(&p.text).cloned().unwrap_or_default() } else { p.ruby.clone() };
                let (answer, mut options) = (p.meaning.clone(), others(&l.phrases, k, |p| &p.meaning));
                options.push(answer.clone());
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Read it")}</p>
                    <h2 class="t ask">{t("What does this say?")}</h2>
                    <p class="big jp center" lang=jl.clone() inner_html=line_html(&s, &p.text, &ruby)></p>
                    <Choice options=options answer=answer jp=false why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Scene => view! { <SceneChat f=f.clone() on_done=next/> }.into_any(),
            Step::Build(k) => {
                let mut p = l.phrases[k].clone();
                if let Some((tiles, spaced)) = tiles_for(&p) {
                    (p.tiles, p.tiles_join_with_space) = (tiles, spaced);
                }
                view! { <p class="eyebrow"><span class="dot"></span>{t("Build it")}</p><Tiles p=p on_done=next/> }.into_any()
            }
            Step::Pick(k) => {
                let p = l.phrases[k].clone();
                let mut options = if p.wrong_choices.is_empty() { others(&l.phrases, k, |p| &p.text) } else { p.wrong_choices.clone() };
                options.push(p.text.clone());
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Pick it")}</p>
                    <h2 class="t ask">{if p.situation.is_empty() { p.meaning.clone() } else { p.situation.clone() }}</h2>
                    <Choice options=options answer=p.text.clone() jp=true why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::Gap(k) => {
                let p = l.phrases[k].clone();
                let Some(g) = p.gap.clone() else { return view! { <div class="step"></div> }.into_any() };
                let mut options = g.wrong_choices.clone();
                options.push(g.answer.clone());
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Check yourself")}</p>
                    <h2 class="t ask">{t("Fill the gap")}</h2>
                    <p class="gap jp" lang=jl.clone()>{g.before.clone()}<span class="hole">"＿＿"</span>{g.after.clone()}</p>
                    <p class="mn center">{p.meaning.clone()}</p>
                    <Choice options=options answer=g.answer.clone() jp=true why=p.note.clone() on_done=next/>
                }
                .into_any()
            }
            Step::SayIt(k) => {
                let p = &l.phrases[k];
                let say = p.say.clone().unwrap_or_default();
                let shown = RwSignal::new(false);
                let text = say.text.clone();
                view! {
                    <p class="eyebrow"><span class="dot"></span>{t("Say it")}</p>
                    <h2 class="t ask">{t("Say this out loud")}</h2>
                    <p class="mn center big-mn">{say.translation.clone()}</p>
                    {move || shown.get().then(|| view! {
                        <div class="meet"><p class="big jp" lang=jl.clone()>{text.clone()}</p><Say text=text.clone() big=true auto=true/></div>
                    })}
                    {move || if shown.get() {
                        view! { <button class="btn" on:click=move |_| next.run(true)>{t("Continue")}{icon("arrow")}</button> }.into_any()
                    } else {
                        view! { <button class="btn" on:click=move |_| shown.set(true)>{t("I said it. Show me")}</button> }.into_any()
                    }}
                }
                .into_any()
            }
        };
        view! { <div class="step">{inner}</div> }.into_any()
    };
    let stage = Signal::derive(move || steps.with(|s| s.get(pos.get()).map_or(6, |x| x.1)));
    // how far into the current stage you are, for the filling segment
    let part = Signal::derive(move || {
        let (i, st) = (pos.get(), stage.get());
        steps.with(|s| {
            let all = s.iter().filter(|x| x.1 == st).count().max(1);
            let before = s.iter().take(i).filter(|x| x.1 == st).count();
            if st == 6 && i >= s.len() {
                1.0
            } else {
                (before as f64 + 0.5) / all as f64
            }
        })
    });
    view! {
        <section class="page lesson" aria-label=t("Lesson")>
            <StageBar stage=stage part=part on_close=close/>
            {body}
        </section>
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
    let say = move |text: &str| ctx.saved.with_untracked(|s| audio::speak(s, text));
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
        let who = if mine { t("You") } else if line.speaker.is_empty() { String::new() } else { line.speaker.clone() };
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

    let composer = move || match turn.get() {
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
    let text = p.text.clone();
    let check = move |_| {
        // equal tiles may stand in for each other
        let right = placed.with(|pl| tiles.with_value(|t| pl.iter().map(|&i| &t[i]).eq(t.iter())));
        ctx.saved.with_untracked(|s| audio::speak(s, &text));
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
                    <b>{if right { t("That's right") } else { t("Not quite") }}</b>
                    {(!right).then(|| view! { <p>{t("The answer:")}" "<span class="jp">{full.clone()}</span></p> })}
                    <button class="btn" on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
                </div>
            }.into_any(),
        }}
    }
}

/// The last page: the stop is done, cards are handed out, the day may be complete.
#[component]
fn Finish(f: Arc<LessonFile>, wrong: u32) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = f.lesson.id.clone();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let before = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    ctx.saved.update(|s| s.finish(&id, &f.cards, today()));
    let after = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(today())));
    let (cards, xp) = (after.0 - before.0, after.1 - before.1);
    view! {
        <div class="step finish">
            <div class="stamp" aria-hidden="true">{icon("check")}</div>
            <h1 class="t">{t("Stop complete")}</h1>
            <p class="mn center">{f.lesson.title.clone()}</p>
            <ul class="brief">{f.lesson.phrases.iter().map(|p| view! { <li><b class="jp" lang=lang.clone()>{p.text.clone()}</b><span>{p.meaning.clone()}</span></li> }).collect_view()}</ul>
            <ul class="gains">
                {(cards > 0).then(|| view! { <li><b>{format!("+{cards}")}</b><span>{t("new cards for your reviews")}</span></li> })}
                {(xp > 0).then(|| view! { <li><b>{format!("+{xp} XP")}</b><span>{t("today's journey is done")}</span></li> })}
                {(after.2 > before.2).then(|| view! { <li><b>{after.2}</b><span>{t("day streak")}</span></li> })}
                {(wrong > 0).then(|| view! { <li><b>{wrong}</b><span>{t("to look at again; they came back at the end")}</span></li> })}
            </ul>
            <button class="btn" on:click=move |_| ctx.view.set(View::Today)>{t("Back to Today")}{icon("arrow")}</button>
            {(cards > 0).then(|| view! { <button class="btn ghost" on:click=move |_| ctx.view.set(View::Review)>{t("See your flashcards")}</button> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Lesson, Said, Scene as SceneData};

    #[test]
    fn a_line_with_no_tiles_still_gets_some() {
        let p = |t: &str| Phrase { text: t.into(), ..Phrase::default() };
        assert_eq!(tiles_for(&p("おはようございます")).map(|t| t.0.concat()), Some("おはようございます".into()));
        assert_eq!(tiles_for(&p("안녕하세요 저는 민수예요")), Some((vec!["안녕하세요".into(), "저는".into(), "민수예요".into()], true)));
        assert_eq!(tiles_for(&p("はい")), None);
    }

    #[test]
    fn a_lesson_meets_recognises_builds_listens_then_plays_the_scene() {
        let ph = |text: &str, kanji: &[&str], say: bool| Phrase {
            text: text.into(),
            new_kanji: kanji.iter().map(|k| k.to_string()).collect(),
            say: say.then(Said::default),
            ..Phrase::default()
        };
        let f = LessonFile {
            lesson: Lesson {
                kind: "phrases".into(),
                phrases: vec![
                    Phrase { tiles: vec!["また".into(), "明日".into()], ..ph("また明日", &["明", "日"], true) },
                    ph("毎日", &["毎", "日"], false),
                ],
                scene: SceneData { beats: vec![crate::data::Beat::default()], ..SceneData::default() },
                ..Lesson::default()
            },
            furi: Default::default(),
            branch: Some(crate::data::Branch { line: Line::default(), reply: Line::default() }),
            cards: vec![],
        };
        use Step::*;
        let d = |c: &str| Draw(c.to_string());
        // また明日 is built as the scene's reply, so Build doesn't ask it too; 日 is drawn once and
        // 毎 has no stroke data here; each phrase is recognised one way and heard the other way
        assert_eq!(
            plan(&f, &|c| c != "毎"),
            vec![
                (Brief, 0),
                (Meet(0), 1),
                (Meet(1), 1),
                (Read(0), 2),
                (Pick(1), 2),
                (d("明"), 3),
                (d("日"), 3),
                (SayIt(0), 3),
                (Listen(0), 4),
                (Hear(1), 4),
                (Scene, 5)
            ]
        );
    }

    #[test]
    fn a_script_lesson_writes_letters_as_they_are_met() {
        let f = LessonFile {
            lesson: Lesson {
                kind: "script".into(),
                phrases: vec![Phrase { text: "あい".into(), ..Phrase::default() }, Phrase { text: "いう".into(), ..Phrase::default() }],
                ..Lesson::default()
            },
            furi: Default::default(),
            branch: None,
            cards: vec![],
        };
        use Step::*;
        let d = |c: &str| Draw(c.to_string());
        assert_eq!(
            plan(&f, &|_| true),
            vec![
                (Brief, 0),
                (Meet(0), 1),
                (d("あ"), 1),
                (d("い"), 1),
                (Meet(1), 1),
                (d("う"), 1),
                (Pick(0), 2),
                (Pick(1), 2),
                (Listen(0), 4),
                (Listen(1), 4)
            ]
        );
    }
}
