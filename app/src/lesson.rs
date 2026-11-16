//! A lesson: Meet, Hear it, Scene, Your turn, Say it. Letters and new kanji are drawn along the way.
//! A wrong answer explains itself and the step comes back once at the end.
use std::collections::HashSet;
use std::sync::Arc;

use kotobu_core::lang::japanese;
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, KanjiInfo, LessonFile, Line, Phrase, Strokes};
use crate::draw::{strokes_of, Board};
use crate::icons::icon;
use crate::ui::{failed, line_html, load, loading, shuffled, sound_of, Choice, Say, TopBar};
use crate::{Ctx, View};

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Brief,
    Meet(usize),
    Gap(usize),
    Draw(String),
    Hear(usize),
    Beat(usize),
    Branch,
    Pick(usize),
    Build(usize),
    Listen(usize),
    Read(usize),
    SayIt(usize),
}

/// Which of the seven stages a step belongs to: Briefing, Meet, Prove, Return, Teach and prove, Scene, Completed.
fn stage(s: &Step) -> usize {
    match s {
        Step::Brief => 0,
        Step::Meet(_) => 1,
        Step::Pick(_) | Step::Build(_) => 2,
        Step::Hear(_) | Step::Listen(_) => 3,
        Step::Draw(_) | Step::Read(_) | Step::Gap(_) | Step::SayIt(_) => 4,
        Step::Beat(_) | Step::Branch => 5,
    }
}

/// The seven stages as a strip on top of every step, so you always see where you are in the lesson.
#[component]
fn StageStrip(n: usize) -> impl IntoView {
    let names = [t("Briefing"), t("Meet"), t("Prove"), t("Return"), t("Teach and prove"), t("Scene"), t("Completed")];
    let dots = (0..7).map(|i| view! { <i class:done=i < n class:now=i == n></i> }).collect_view();
    view! {
        <div class="stages" role="group" aria-label=t("Lesson stages")>
            <div class="dots">{dots}</div>
            <p><b>{n + 1}" / 7"</b>" · "{names[n].clone()}</p>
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

/// The lesson's steps in order.
fn plan(f: &LessonFile, drawable: &dyn Fn(&str) -> bool) -> Vec<Step> {
    let l = &f.lesson;
    // Briefing, Meet, Prove, Return, Teach and prove, Scene; the Finish screen is step 6
    let mut steps = vec![Step::Brief];
    let mut drawn = HashSet::new();
    let n = l.phrases.len();
    steps.extend((0..n).map(Step::Meet));
    // Prove: choose each phrase for its situation, then build the ones that have word tiles
    steps.extend((0..n).map(Step::Pick));
    steps.extend(l.phrases.iter().enumerate().filter(|(_, p)| tiles_for(p).is_some()).map(|(i, _)| Step::Build(i)));
    // Return: hear each phrase again from a new angle, alternating "what does it mean" and "which did you hear"
    steps.extend((0..n).map(|i| if i % 2 == 0 { Step::Hear(i) } else { Step::Listen(i) }));
    // Teach and prove: write the letters and kanji, read each phrase back for its meaning, fill gaps, say it
    for p in &l.phrases {
        // letters in a script lesson, new kanji in the others; each once, at most four per phrase
        let chars: Vec<String> = if l.kind == "script" { p.text.chars().map(String::from).collect() } else { p.new_kanji.clone() };
        for c in chars.into_iter().filter(|c| drawable(c)).take(4) {
            if drawn.insert(c.clone()) {
                steps.push(Step::Draw(c));
            }
        }
    }
    if l.kind != "script" {
        steps.extend((0..n).map(Step::Read));
    }
    steps.extend(l.phrases.iter().enumerate().filter(|(_, p)| p.gap.is_some()).map(|(i, _)| Step::Gap(i)));
    steps.extend(l.phrases.iter().enumerate().filter(|(_, p)| p.say.is_some()).map(|(i, _)| Step::SayIt(i)));
    steps.extend((0..l.scene.beats.len()).map(Step::Beat));
    if f.branch.is_some() {
        steps.push(Step::Branch);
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
    let total = Signal::derive(move || steps.with(Vec::len));
    // right or wrong, the lesson moves on; a miss returns once at the end
    let next = Callback::new(move |right: bool| {
        if !right {
            wrong.update(|w| *w += 1);
            let i = pos.get_untracked();
            // the copy that comes back is marked too, so a miss returns only once
            let n = steps.with_untracked(Vec::len);
            if retried.try_update_value(|r| r.insert(i) && r.insert(n)).unwrap_or(false) {
                steps.update(|s| {
                    let again = s[i].clone();
                    s.push(again)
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
        let Some(step) = steps.with(|s| s.get(i).cloned()) else {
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
                    <p class="eyebrow"><span class="dot"></span>{t("Listen again")}</p>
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
            Step::Beat(k) => view! { <BeatStep f=f.clone() k=k on_done=next/> }.into_any(),
            Step::Branch => view! { <BranchStep f=f.clone() on_done=next/> }.into_any(),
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
    view! {
        <section class="page lesson" aria-label=t("Lesson")>
            <TopBar done=pos.into() total=total on_close=close/>
            {move || {
                let n = steps.with(|s| s.get(pos.get()).map_or(6, stage));
                view! { <StageStrip n=n/> }
            }}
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

/// One moment of the scene: someone speaks, you pick your line, they answer.
#[component]
fn BeatStep(f: Arc<LessonFile>, k: usize, on_done: Callback<bool>) -> impl IntoView {
    let l = &f.lesson;
    let b = l.scene.beats[k].clone();
    let p = l.phrases.get(b.phrase).cloned().unwrap_or_default();
    let answer = b.your_line.as_ref().map_or(p.text.clone(), |y| y.text.clone());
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
    let result = RwSignal::new(None::<bool>);
    let reply = b.reply.clone();
    let has_reply = reply.is_some();
    let picked = Callback::new(move |right: bool| if has_reply { result.set(Some(right)) } else { on_done.run(right) });
    view! {
        <p class="eyebrow"><span class="dot"></span>{t("Scene")}" · "{l.scene.title.clone()}</p>
        <p class="setting">{b.setting.clone()}</p>
        {b.other.clone().map(|o| view! { <div class="bubble"><LineRow line=o auto=true/></div> })}
        <h2 class="t ask">{prompt}</h2>
        {move || match result.get() {
            None => view! { <Choice options=options.clone() answer=answer.clone() jp=true why=p.note.clone() on_done=picked/> }.into_any(),
            Some(right) => view! {
                <div class="bubble mine"><p class="jp">{answer.clone()}</p></div>
                {reply.clone().map(|r| view! { <div class="bubble"><LineRow line=r auto=true/></div> })}
                <button class="btn" on:click=move |_| on_done.run(right)>{t("Continue")}{icon("arrow")}</button>
            }.into_any(),
        }}
    }
}

/// The scene's ending depends on what you choose to say.
#[component]
fn BranchStep(f: Arc<LessonFile>, on_done: Callback<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved.get_untracked();
    let l = &f.lesson;
    let br = f.branch.clone().expect("a branch step is only planned when there is one");
    // the usual line is the last one you said in the scene
    let last = l.scene.beats.last().cloned().unwrap_or_default();
    let usual = last.your_line.clone().unwrap_or_else(|| {
        let p = l.phrases.get(last.phrase).cloned().unwrap_or_default();
        Line { text: p.text, translation: p.meaning, reading: p.reading, ruby: p.ruby, ..Line::default() }
    });
    let usual_reply = last.reply.clone();
    let pick = RwSignal::new(None::<usize>);
    let lines = StoredValue::new([(usual, usual_reply), (br.line.clone(), Some(br.reply.clone()))]);
    view! {
        <p class="eyebrow"><span class="dot"></span>{t("Scene")}" · "{t("Your choice")}</p>
        <h2 class="t ask">{t("What do you say? Each answer takes the talk somewhere else.")}</h2>
        {move || match pick.get() {
            None => (0..2).map(|i| {
                let (line, _) = lines.with_value(|l| l[i].clone());
                let text = line.text.clone();
                view! {
                    <button class="opt two" on:click=move |_| { ctx.saved.with_untracked(|s| audio::speak(s, &text)); pick.set(Some(i)) }>
                        <b class="jp" inner_html=line_html(&s, &line.text, &line.ruby)></b><span>{line.translation.clone()}</span>
                    </button>
                }
            }).collect_view().into_any(),
            Some(i) => {
                let (line, reply) = lines.with_value(|l| l[i].clone());
                view! {
                    <div class="bubble mine"><p class="jp">{line.text}</p></div>
                    {reply.map(|r| view! { <div class="bubble"><LineRow line=r auto=true/></div> })}
                    <button class="btn ghost" on:click=move |_| pick.set(None)>{t("Try the other answer")}</button>
                    <button class="btn" on:click=move |_| on_done.run(true)>{t("Continue")}{icon("arrow")}</button>
                }.into_any()
            }
        }}
    }
}

/// Put the pieces of a phrase in order.
#[component]
fn Tiles(p: Phrase, on_done: Callback<bool>) -> impl IntoView {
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
        checked.set(Some(right));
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
        <h2 class="t ask">{t("Put it in order")}</h2>
        <p class="mn center">{p.meaning.clone()}</p>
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
    use crate::data::{Lesson, Said, Scene};

    #[test]
    fn a_line_with_no_tiles_still_gets_some() {
        let p = |t: &str| Phrase { text: t.into(), ..Phrase::default() };
        assert_eq!(tiles_for(&p("おはようございます")).map(|t| t.0.concat()), Some("おはようございます".into()));
        assert_eq!(tiles_for(&p("안녕하세요 저는 민수예요")), Some((vec!["안녕하세요".into(), "저는".into(), "민수예요".into()], true)));
        assert_eq!(tiles_for(&p("はい")), None);
    }

    #[test]
    fn a_lesson_runs_brief_meet_prove_return_teach_scene() {
        let ph = |text: &str, kanji: &[&str], say: bool| Phrase {
            text: text.into(),
            new_kanji: kanji.iter().map(|k| k.to_string()).collect(),
            say: say.then(Said::default),
            ..Phrase::default()
        };
        let f = LessonFile {
            lesson: Lesson {
                kind: "phrases".into(),
                phrases: vec![ph("また明日", &["明", "日"], true), ph("毎日", &["毎", "日"], false)],
                scene: Scene { beats: vec![crate::data::Beat::default()], ..Scene::default() },
                ..Lesson::default()
            },
            furi: Default::default(),
            branch: Some(crate::data::Branch { line: Line::default(), reply: Line::default() }),
            cards: vec![],
        };
        use Step::*;
        let d = |c: &str| Draw(c.to_string());
        // 日 is drawn once; 毎 has no stroke data here, so it is skipped
        assert_eq!(
            plan(&f, &|c| c != "毎"),
            vec![
                Brief,
                Meet(0),
                Meet(1),
                Pick(0),
                Pick(1),
                Build(0),
                Hear(0),
                Listen(1),
                d("明"),
                d("日"),
                Read(0),
                Read(1),
                SayIt(0),
                Beat(0),
                Branch
            ]
        );
    }
}
