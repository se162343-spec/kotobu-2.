//! Beta 18 (Kotobu Simple): a short lesson. Four new phrases, six screens, about four minutes:
//! Meet (each phrase once, with its voice), Choose (what it means), Listen (tap what you hear),
//! Build (put it together), Match (all the pairs) and Say it (record and compare, or skip).
//! Every answer is checked with one button at the bottom; a missed question comes back at the end.
use std::collections::HashSet;
use std::sync::Arc;

use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, LessonFile, Phrase};
use crate::icons::icon;
use crate::lesson::{tiles_for, LineRow, Slow, SpeakAloud};
use crate::ui::{line_html, shuffled, sound_of, Say};
use crate::{Ctx, View};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Q {
    Meet,
    /// the line, pick its meaning
    Choose(usize),
    /// the voice, pick the line
    Listen(usize),
    /// the meaning, put the line together from tiles
    Build(usize),
    /// the meaning, pick the line (a lesson with nothing to build)
    Pick(usize),
    Match,
    Say(usize),
}

impl Q {
    fn graded(self) -> bool {
        matches!(self, Q::Choose(_) | Q::Listen(_) | Q::Build(_) | Q::Pick(_))
    }
    fn phrase(self) -> Option<usize> {
        match self {
            Q::Choose(k) | Q::Listen(k) | Q::Build(k) | Q::Pick(k) | Q::Say(k) => Some(k),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub q: Q,
    pub again: bool,
}

/// The six screens. `order` is the phrases in a fresh order, so each run asks about different ones.
pub fn plan(ps: &[Phrase], order: &[usize]) -> Vec<Item> {
    let n = ps.len();
    let it = |q| Item { q, again: false };
    if n == 0 {
        return vec![];
    }
    let at = |i: usize| order[i % order.len()];
    let mut v = vec![it(Q::Meet), it(Q::Choose(at(0))), it(Q::Listen(at(1)))];
    // build the one that comes apart into tiles (not the two just asked, if there is a choice)
    let build = (2..n + 2).map(at).find(|&k| tiles_for(&ps[k]).is_some());
    v.push(it(match build {
        Some(k) => Q::Build(k),
        None => Q::Pick(at(2)),
    }));
    if n >= 2 {
        v.push(it(Q::Match));
    }
    // say the one with its own line to say, else the last in the order
    let used = build.unwrap_or(usize::MAX);
    let say = (0..n).map(|i| at(n - 1 - i)).find(|&k| ps[k].say.is_some() && k != used).unwrap_or(at(n.max(4) - 1));
    v.push(it(Q::Say(say)));
    v
}

/// The unit test: up to eight of the unit's phrases, each asked once in a different way, then one said aloud.
pub fn test_plan(ps: &[Phrase]) -> Vec<Item> {
    let it = |q| Item { q, again: false };
    let mut v: Vec<Item> = (0..ps.len())
        .map(|k| {
            it(match k % 4 {
                0 => Q::Choose(k),
                1 => Q::Listen(k),
                2 if tiles_for(&ps[k]).is_some() => Q::Build(k),
                _ => Q::Pick(k),
            })
        })
        .collect();
    if let Some(k) = (0..ps.len()).rev().find(|&k| ps[k].say.is_some()).or(ps.len().checked_sub(1)) {
        v.push(it(Q::Say(k)));
    }
    v
}

/// The text a phrase's choices show for it.
fn meaning(p: &Phrase) -> String {
    p.meaning.clone()
}

#[component]
pub fn ShortLesson(f: Arc<LessonFile>, #[prop(optional)] test: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s0 = ctx.saved.get_untracked();
    let lang = s0.lang.clone();
    let ps: Arc<Vec<Phrase>> = Arc::new(f.lesson.phrases.clone());
    let n = ps.len();
    let order = shuffled((0..n).collect::<Vec<_>>());
    let items = RwSignal::new(if test { test_plan(&ps) } else { plan(&ps, &order) });
    let pos = RwSignal::new(0usize);
    let meet = RwSignal::new(0usize);
    // the answer chosen (an option's index), the tiles placed, and the result once checked
    let sel = RwSignal::new(None::<usize>);
    let placed = RwSignal::new(Vec::<usize>::new());
    let checked = RwSignal::new(None::<bool>);
    // match: pairs found, the left and right picked, a wrong pair flashing
    let matched = RwSignal::new(Vec::<usize>::new());
    let pick_l = RwSignal::new(None::<usize>);
    let pick_r = RwSignal::new(None::<usize>);
    let flash = RwSignal::new(false);
    let missed = RwSignal::new(HashSet::<usize>::new());
    let asked = RwSignal::new(0u32);
    let right_n = RwSignal::new(0u32);
    let started = js_sys::Date::now();
    on_cleanup(audio::hush);

    // options for the current question, shuffled once per screen
    let opts = RwSignal::new(Vec::<usize>::new());
    let tiles = RwSignal::new((Vec::<String>::new(), false, Vec::<usize>::new()));
    let match_r = RwSignal::new(Vec::<usize>::new());
    let ps2 = ps.clone();
    let setup = move || {
        let Some(it) = items.with_untracked(|v| v.get(pos.get_untracked()).copied()) else { return };
        sel.set(None);
        placed.set(vec![]);
        checked.set(None);
        let others = |k: usize| shuffled((0..ps2.len()).filter(|&j| j != k).collect::<Vec<_>>()).into_iter().take(3).collect::<Vec<_>>();
        match it.q {
            Q::Choose(k) | Q::Listen(k) | Q::Pick(k) => {
                let mut o = others(k);
                o.push(k);
                opts.set(shuffled(o));
            }
            Q::Build(k) => {
                if let Some((tl, spaced)) = tiles_for(&ps2[k]) {
                    let order = shuffled((0..tl.len()).collect::<Vec<_>>());
                    tiles.set((tl, spaced, order));
                }
            }
            Q::Match => {
                matched.set(vec![]);
                pick_l.set(None);
                pick_r.set(None);
                match_r.set(shuffled((0..ps2.len()).collect()));
            }
            _ => {}
        }
    };
    setup();
    let advance = {
        let setup = setup.clone();
        move || {
            audio::hush();
            pos.update(|p| *p += 1);
            setup();
            window().scroll_to_with_x_and_y(0.0, 0.0);
        }
    };
    let is_right = {
        let ps = ps.clone();
        move |q: Q| -> bool {
            match q {
                Q::Choose(k) | Q::Listen(k) | Q::Pick(k) => sel.get_untracked() == Some(k),
                Q::Build(k) => {
                    let (tl, _, _) = tiles.get_untracked();
                    let _ = &ps[k];
                    placed.with_untracked(|pl| pl.len() == tl.len() && pl.iter().map(|&i| &tl[i]).eq(tl.iter()))
                }
                _ => true,
            }
        }
    };
    // the button at the bottom: Check, then Continue
    let foot = {
        let advance = advance.clone();
        move || {
            let Some(it) = items.with_untracked(|v| v.get(pos.get_untracked()).copied()) else { return };
            match it.q {
                Q::Meet => {
                    if meet.get_untracked() + 1 < n {
                        meet.update(|m| *m += 1);
                    } else {
                        advance();
                    }
                }
                q if q.graded() && checked.get_untracked().is_none() => {
                    let ok = is_right(q);
                    asked.update(|a| *a += 1);
                    if ok {
                        right_n.update(|r| *r += 1);
                    } else if let Some(k) = q.phrase() {
                        missed.update(|m| {
                            m.insert(k);
                        });
                        // it comes back once, at the end (a test asks each phrase once)
                        if !it.again && !test {
                            items.update(|v| v.push(Item { q, again: true }));
                        }
                    }
                    crate::ui::mark_picked();
                    checked.set(Some(ok));
                    ctx.saved.update(|s| s.skill(if matches!(q, Q::Listen(_)) { 0 } else if matches!(q, Q::Build(_)) { 2 } else { 1 }, ok));
                }
                _ => advance(),
            }
        }
    };
    let foot = StoredValue::new(foot);
    let advance = StoredValue::new(advance);
    let close = move |_| ctx.view.set(View::Learn);
    let total = Signal::derive(move || items.with(|v| v.len()));

    let ps3 = ps.clone();
    let f2 = f.clone();
    let body = move || {
        let i = pos.get();
        let Some(it) = items.with(|v| v.get(i).copied()) else {
            if test {
                return view! { <TestDone f=f2.clone() asked=asked.get_untracked() right=right_n.get_untracked() missed=missed.get_untracked()/> }.into_any();
            }
            return view! { <Done f=f2.clone() asked=asked.get_untracked() right=right_n.get_untracked() missed=missed.get_untracked() started=started/> }.into_any();
        };
        let s = ctx.saved.get_untracked();
        let jl = lang.clone();
        let ps = ps3.clone();
        let ruby_of = |p: &Phrase| if p.ruby.is_empty() { f.furi.get(&p.text).cloned().unwrap_or_default() } else { p.ruby.clone() };
        let again = it.again.then(|| view! { <p class="eyebrow s">{t("One more try")}</p> });
        let inner = match it.q {
            Q::Meet => {
                let ps = ps.clone();
                let f = f.clone();
                let jm = jl.clone();
                view! {
                    {move || {
                        let k = meet.get();
                        let p = ps[k].clone();
                        let ruby = if p.ruby.is_empty() { f.furi.get(&p.text).cloned().unwrap_or_default() } else { p.ruby.clone() };
                        let s = ctx.saved.get_untracked();
                        let sound = sound_of(&s, &p.text, p.card.as_ref().map_or(p.reading.as_str(), |c| if c.reading.is_empty() { &p.reading } else { &c.reading }), &p.romanization);
                        let ex = p.examples.first().cloned();
                        view! {
                            <p class="eyebrow s">{t("New phrase · {n} of {m}").replace("{n}", &(k + 1).to_string()).replace("{m}", &n.to_string())}</p>
                            <div class="slcard up">
                                <p class="big jp" lang=jm.clone() inner_html=line_html(&s, &p.text, &ruby)></p>
                                {(!sound.is_empty()).then(|| view! { <p class="rd">{sound}</p> })}
                                <p class="mn t">{p.meaning.clone()}</p>
                                <div class="says"><Say text=p.text.clone() big=true/><Slow text=p.text.clone()/></div>
                            </div>
                            {(!p.note.is_empty()).then(|| view! { <div class="slnote">{icon("tips")}<p>{p.note.clone()}</p></div> })}
                            {ex.map(|e| view! { <div class="examples">{view! { <LineRow line=e/> }}</div> })}
                        }
                    }}
                }
                .into_any()
            }
            Q::Choose(k) => {
                let p = &ps[k];
                let sound = sound_of(&s, &p.text, &p.reading, &p.romanization);
                let ruby = ruby_of(p);
                let ps = ps.clone();
                view! {
                    <p class="eyebrow">{t("Choose the meaning")}</p>
                    <div class="slq"><Say text=p.text.clone()/><div><p class="mid jp" lang=jl.clone() inner_html=line_html(&s, &p.text, &ruby)></p>{(!sound.is_empty()).then(|| view! { <p class="rd">{sound}</p> })}</div></div>
                    <div class="choices slopts">
                        {move || opts.get().into_iter().enumerate().map(|(j, o)| {
                            let txt = meaning(&ps[o]);
                            view! { <button class=move || opt_class(o, k, sel.get(), checked.get()) disabled=move || checked.get().is_some() on:click=move |_| sel.set(Some(o))><span class="key">{j + 1}</span>{txt}</button> }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
            Q::Listen(k) => {
                let p = ps[k].clone();
                let ps = ps.clone();
                let s2 = s.clone();
                view! {
                    <p class="eyebrow">{t("Tap what you hear")}</p>
                    <div class="slhear"><Say text=p.text.clone() big=true/><Slow text=p.text.clone()/></div>
                    <div class="choices slgrid">
                        {move || opts.get().into_iter().map(|o| {
                            let q = &ps[o];
                            let rd = sound_of(&s2, &q.text, &q.reading, &q.romanization);
                            view! { <button class=move || opt_class(o, k, sel.get(), checked.get()) disabled=move || checked.get().is_some() on:click=move |_| sel.set(Some(o))><b class="jp" lang=jl.clone()>{q.text.clone()}</b>{(!rd.is_empty()).then(|| view! { <small>{rd}</small> })}</button> }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
            Q::Pick(k) => {
                let p = ps[k].clone();
                let ps = ps.clone();
                view! {
                    <p class="eyebrow">{t("How do you say it?")}</p>
                    <h2 class="t slask">{p.meaning.clone()}</h2>
                    <div class="choices slopts">
                        {move || opts.get().into_iter().enumerate().map(|(j, o)| {
                            let txt = ps[o].text.clone();
                            view! { <button class=move || opt_class(o, k, sel.get(), checked.get()) disabled=move || checked.get().is_some() on:click=move |_| sel.set(Some(o))><span class="key">{j + 1}</span><span class="jp" lang=jl.clone()>{txt}</span></button> }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
            Q::Build(k) => {
                let p = ps[k].clone();
                let said = p.text.clone();
                let lang2 = jl.clone();
                view! {
                    <p class="eyebrow">{t("Build the sentence")}</p>
                    <div class="slq"><Say text=said.clone()/><h2 class="t slask">{p.meaning.clone()}</h2></div>
                    <div class="answer sllines" aria-label=t("Your answer")>
                        {move || { let (tl, _, _) = tiles.get(); placed.get().into_iter().enumerate().map(|(j, ti)| {
                            let label = tl[ti].clone();
                            view! { <button class="tilebtn jp" lang=lang2.clone() disabled=move || checked.get().is_some() on:click=move |_| placed.update(|p| { p.remove(j); })>{label}</button> }
                        }).collect_view() }}
                    </div>
                    <div class="pool">
                        {move || { let (tl, _, order) = tiles.get(); order.into_iter().map(|ti| {
                            let label = tl[ti].clone();
                            view! { <button class="tilebtn jp" class:used=move || placed.with(|p| p.contains(&ti)) lang=jl.clone() disabled=move || checked.get().is_some() || placed.with(|p| p.contains(&ti)) on:click=move |_| placed.update(|p| p.push(ti))>{label}</button> }
                        }).collect_view() }}
                    </div>
                }
                .into_any()
            }
            Q::Match => {
                let ps = ps.clone();
                let ps_b = ps.clone();
                let try_pair = move |l: Option<usize>, r: Option<usize>| {
                    let (Some(l), Some(r)) = (l, r) else {
                        pick_l.set(l);
                        pick_r.set(r);
                        return;
                    };
                    if l == r {
                        matched.update(|m| m.push(l));
                        pick_l.set(None);
                        pick_r.set(None);
                    } else {
                        pick_l.set(Some(l));
                        pick_r.set(Some(r));
                        flash.set(true);
                        missed.update(|m| {
                            m.insert(l);
                        });
                        set_timeout(
                            move || {
                                flash.set(false);
                                pick_l.set(None);
                                pick_r.set(None);
                            },
                            std::time::Duration::from_millis(520),
                        );
                    }
                };
                let left = shuffled((0..n).collect::<Vec<_>>());
                view! {
                    <p class="eyebrow">{t("Match the pairs")}</p>
                    <div class="slmatch">
                        <div>{left.into_iter().map(|l| {
                            let txt = ps[l].text.clone();
                            let say = txt.clone();
                            view! { <button class=move || pair_class(pick_l.get() == Some(l), matched.with(|m| m.contains(&l)), flash.get()) class:jp=true lang=jl.clone()
                                disabled=move || matched.with(|m| m.contains(&l))
                                on:click=move |_| { if flash.get_untracked() { return } ctx.saved.with_untracked(|s| audio::speak(s, &say)); try_pair(Some(l), pick_r.get_untracked()) }>{txt}</button> }
                        }).collect_view()}</div>
                        <div>{move || match_r.get().into_iter().map(|r| {
                            let txt = meaning(&ps_b[r]);
                            view! { <button class=move || pair_class(pick_r.get() == Some(r), matched.with(|m| m.contains(&r)), flash.get())
                                disabled=move || matched.with(|m| m.contains(&r))
                                on:click=move |_| { if flash.get_untracked() { return } try_pair(pick_l.get_untracked(), Some(r)) }>{txt}</button> }
                        }).collect_view()}</div>
                    </div>
                }
                .into_any()
            }
            Q::Say(k) => {
                let p = &ps[k];
                let (text, tr) = match &p.say {
                    Some(sd) if !sd.text.is_empty() => (sd.text.clone(), sd.translation.clone()),
                    _ => (p.text.clone(), p.meaning.clone()),
                };
                let sound = sound_of(&s, &text, "", &p.romanization);
                let next = Callback::new(move |_: bool| advance.with_value(|a| a()));
                view! {
                    <p class="eyebrow">{t("Say it out loud")}</p>
                    <div class="slcard">
                        <p class="big jp" lang=jl.clone()>{text.clone()}</p>
                        <p class="rd">{[sound, tr].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")}</p>
                        <div class="says"><Say text=text.clone() big=true/><Slow text=text.clone()/></div>
                    </div>
                    <SpeakAloud text=text.clone() on_done=next/>
                }
                .into_any()
            }
        };
        view! { <div class="slbody" class:center={it.q == Q::Meet}>{again}{inner}</div> }.into_any()
    };

    let ps4 = ps.clone();
    let footer = move || {
        let i = pos.get();
        let it = items.with(|v| v.get(i).copied())?;
        if matches!(it.q, Q::Say(_)) {
            return None;
        }
        let (label, enabled) = match it.q {
            Q::Meet => (t("Continue"), Signal::derive(|| true)),
            Q::Match => (t("Continue"), Signal::derive(move || matched.with(|m| m.len()) >= n)),
            Q::Build(_) => (String::new(), Signal::derive(move || checked.get().is_some() || placed.with(|p| !p.is_empty()))),
            _ => (String::new(), Signal::derive(move || checked.get().is_some() || sel.get().is_some())),
        };
        let answer = match it.q {
            Q::Choose(k) => meaning(&ps4[k]),
            Q::Listen(k) | Q::Build(k) | Q::Pick(k) => format!("{} · {}", ps4[k].text, ps4[k].meaning),
            _ => String::new(),
        };
        let graded = it.q.graded();
        let last_try = it.again || test;
        Some(view! {
            <div class="slfoot" class:ok=move || checked.get() == Some(true) class:bad=move || checked.get() == Some(false)>
                <div class="slfoot-in">
                    {move || checked.get().map(|ok| {
                        let a = answer.clone();
                        view! {
                            <div class=if ok { "verdict right fb" } else { "verdict wrong fb" } role="status">
                                <span class="fdot">{if ok { icon("check") } else { icon("close") }}</span>
                                <div><b>{if ok { t("Nice!") } else { t("Not quite") }}</b><span>{if ok { a } else if last_try { format!("{} {a}", t("The answer:")) } else { t("Answer: {x}. It comes back at the end.").replace("{x}", &a) }}</span></div>
                            </div>
                        }
                    })}
                    <button class="btn" disabled=move || !enabled.get() on:click=move |_| foot.with_value(|f| f())>
                        {move || if graded && checked.get().is_none() { t("Check") } else if label.is_empty() { t("Continue") } else { label.clone() }}
                    </button>
                </div>
            </div>
        })
    };
    let pct = move || {
        let (i, n) = (pos.get(), total.get().max(1));
        (i.min(n) * 100 / n) as u32
    };
    let counter = move || {
        let (i, n) = (pos.get(), total.get());
        if i < n {
            format!("{}/{n}", i + 1)
        } else {
            String::new()
        }
    };
    view! {
        <section class="sl" aria-label=if test { t("Unit test") } else { t("Lesson") }>
            <div class="slhead">
                <button class="chip round" aria-label=t("Close lesson") on:click=close>{icon("close")}</button>
                <div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow=pct><i style=move || format!("width: {}%", pct())></i></div>
                <span class="cnt">{counter}</span>
            </div>
            {body}
            {footer}
        </section>
    }
}

fn opt_class(o: usize, right: usize, sel: Option<usize>, checked: Option<bool>) -> &'static str {
    match checked {
        Some(_) if o == right => "opt right",
        Some(_) if sel == Some(o) => "opt wrong",
        Some(_) => "opt off",
        None if sel == Some(o) => "opt sel",
        None => "opt",
    }
}

fn pair_class(picked: bool, done: bool, flash: bool) -> &'static str {
    if done {
        "opt matched"
    } else if picked && flash {
        "opt wrong"
    } else if picked {
        "opt sel"
    } else {
        "opt"
    }
}

/// The end of a lesson: the stamp, what it earned, and today's goal.
#[component]
fn Done(f: Arc<LessonFile>, asked: u32, right: u32, missed: HashSet<usize>, started: f64) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = f.lesson.id.clone();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let day = today();
    let before = ctx.saved.with_untracked(|s| (s.cards.len(), s.progress.xp.total, s.progress.streak.current(day)));
    let card = |k: usize| Some(format!("{id}#{k}")).filter(|c| f.cards.contains(c));
    let solid: Vec<String> = (0..f.lesson.phrases.len()).filter(|k| !missed.contains(k)).filter_map(card).collect();
    let shaky: Vec<String> = missed.iter().filter_map(|&k| card(k)).collect();
    ctx.saved.update(|s| {
        s.finish(&id, &f.cards, day);
        s.after_lesson(&solid, &shaky, crate::data::now_ms());
    });
    let (after, goal, did) = ctx.saved.with_untracked(|s| {
        ((s.cards.len(), s.progress.xp.total, s.progress.streak.current(day)), s.goal.clamp(1, 3), s.lessons_today(&s.lang, day))
    });
    let xp = after.1.saturating_sub(before.1);
    let cards = after.0.saturating_sub(before.0);
    let pct = (right * 100).checked_div(asked).unwrap_or(100);
    let secs = ((js_sys::Date::now() - started) / 1000.0).max(0.0) as u64;
    let time = format!("{}:{:02}", secs / 60, secs % 60);
    let stamp = if lang == "ko" { "완" } else { "済" };
    let g = crate::home::glyph(&lang);
    let met = did >= goal;
    view! {
        <div class="slbody sldone">
            <div class="stamp stampbox jp" aria-hidden="true">{stamp}</div>
            <h1 class="t">{t("Lesson complete")}</h1>
            <p class="dim">{if cards > 0 { t("{n} new phrases are now in your review.").replace("{n}", &f.lesson.phrases.len().to_string()) } else { f.lesson.title.clone() }}</p>
            <div class="stat3">
                <div><b class="t">{format!("+{xp}")}</b><span>"XP"</span></div>
                <div><b class="t">{format!("{pct}%")}</b><span>{t("accuracy")}</span></div>
                <div><b class="t">{time}</b><span>{t("time")}</span></div>
            </div>
            <div class="slgoal">
                <span class="sealc big">{g}</span>
                <span class="tx">
                    <b>{if met { t("Daily goal reached") } else { t("{n} of {m} lessons today").replace("{n}", &did.to_string()).replace("{m}", &goal.to_string()) }}</b>
                    <span>{if after.2 > 0 { t("{n}-day streak.").replace("{n}", &after.2.to_string()) } else { String::new() }}{if met { format!(" {}", t("See you tomorrow.")) } else { String::new() }}</span>
                </span>
            </div>
            <button class="btn" autofocus on:click=move |_| ctx.view.set(View::Learn)>{t("Continue")}{icon("arrow")}</button>
        </div>
    }
}

/// The end of a unit test: seven in ten right stamps the map, tests out of the unit and opens the next one.
#[component]
fn TestDone(f: Arc<LessonFile>, asked: u32, right: u32, missed: HashSet<usize>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let pct = (right * 100).checked_div(asked).unwrap_or(100);
    let pass = asked > 0 && pct >= 70;
    let key = f.lesson.id.clone();
    let now = crate::data::now_ms();
    ctx.saved.update(|s| {
        for (k, id) in f.cards.iter().enumerate() {
            s.touch(id, !missed.contains(&k), now);
        }
        if pass {
            s.passed.entry(key.clone()).or_insert(today());
            // passing tests out of the unit: its lessons and conversation count as done
            if let Some(unit) = key.strip_prefix("unit:") {
                let skip = crate::profile::skipped_day();
                for id in f.cards.iter().filter_map(|c| c.split_once('#').map(|x| x.0.to_string())) {
                    s.done.entry(id).or_insert(skip);
                }
                s.done.entry(crate::course::talk_id(unit)).or_insert(skip);
            }
            s.check_day();
        }
    });
    let fix: Vec<String> = missed.iter().filter_map(|&k| f.lesson.phrases.get(k).map(|p| p.text.clone())).collect();
    let stamp = if lang == "ko" { "완" } else { "済" };
    view! {
        <div class="slbody sldone">
            {if pass {
                view! { <div class="stamp stampbox jp" aria-hidden="true">{stamp}</div> }.into_any()
            } else {
                view! { <div class="stampbox jp ghost" aria-hidden="true">{stamp}</div> }.into_any()
            }}
            <h1 class="t">{if pass { t("Unit stamped") } else { t("Almost there") }}</h1>
            <p class="dim">{if pass {
                t("The stamp is on your map and the next unit is open. The phrases to fix come first in your next review.")
            } else {
                t("Seven in ten right gets the stamp. The phrases to fix come first in your next review; try again after.")
            }}</p>
            <div class="stat3">
                <div><b class="t">{format!("{pct}%")}</b><span>{t("accuracy")}</span></div>
                <div><b class="t">{asked.saturating_sub(fix.len() as u32)}</b><span>{t("solid")}</span></div>
                <div><b class="t">{fix.len()}</b><span>{t("to fix")}</span></div>
            </div>
            {(!fix.is_empty()).then(|| view! { <div class="pchips">{fix.into_iter().map(|x| view! { <span class="pchip jp" lang=lang.clone()>{x}</span> }).collect_view()}</div> })}
            <button class="btn" autofocus on:click=move |_| ctx.view.set(View::Learn)>{t("Back to the map")}{icon("arrow")}</button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ps(texts: &[&str]) -> Vec<Phrase> {
        texts.iter().map(|t| Phrase { text: (*t).into(), meaning: format!("m {t}"), ..Phrase::default() }).collect()
    }

    #[test]
    fn a_short_lesson_is_six_screens() {
        let p = ps(&["おはようございます", "こんにちは", "こんばんは", "おやすみなさい"]);
        let v = plan(&p, &[0, 1, 2, 3]);
        let qs: Vec<Q> = v.iter().map(|x| x.q).collect();
        assert_eq!(v.len(), 6);
        assert_eq!(qs[0], Q::Meet);
        assert!(matches!(qs[1], Q::Choose(_)));
        assert!(matches!(qs[2], Q::Listen(_)));
        assert!(matches!(qs[3], Q::Build(_)));
        assert_eq!(qs[4], Q::Match);
        assert!(matches!(qs[5], Q::Say(_)));
        // different phrases for the different questions
        let asked: HashSet<usize> = qs.iter().filter_map(|q| q.phrase()).collect();
        assert!(asked.len() >= 3, "{qs:?}");
    }

    #[test]
    fn a_unit_test_asks_each_phrase_once_then_one_aloud() {
        let p = ps(&["おはようございます", "こんにちは", "こんばんは", "おやすみなさい", "はい", "いいえ", "ありがとうございます", "すみません"]);
        let v = test_plan(&p);
        assert_eq!(v.len(), 9);
        assert!(!v.iter().any(|x| x.q == Q::Meet || x.q == Q::Match));
        assert!(matches!(v.last().map(|x| x.q), Some(Q::Say(_))));
    }

    #[test]
    fn nothing_to_build_picks_instead() {
        let p = ps(&["はい", "いいえ", "ええ", "うん"]);
        let v = plan(&p, &[0, 1, 2, 3]);
        assert!(v.iter().any(|x| matches!(x.q, Q::Pick(_))));
        assert!(!v.iter().any(|x| matches!(x.q, Q::Build(_))));
    }
}
