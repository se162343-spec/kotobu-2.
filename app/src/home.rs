//! Beta 18 (Kotobu Simple): Learn is home. The city's landscape, the unit card, and the illustrated map of the
//! unit's stops: its lessons, a Conversation and the Unit test. Tap a stop for a short sheet, then start.
//! On PC a rail on the right keeps the streak, today's goal, what's next, reviews, the week and a story.
use std::sync::Arc;

use chrono::{Datelike, Duration};
use leptos::prelude::*;

use crate::course::{self, Kind, State};
use crate::data::{t, today, LessonFile, Level, Saved};
use crate::icons::icon;
use crate::read::{load_stories, next_story};
use crate::screens::{level_name, LangSwitch};
use crate::ui::{failed, load, loading, Say};
use crate::{Ctx, View};

/// The city's landscape, `h` pixels tall, fading into the page.
#[component]
pub fn Land(h: u32) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let svg = move || crate::scene::landscape(&ctx.saved.with(|s| s.lang.clone()));
    view! { <div class="land" style=format!("height: {h}px") aria-hidden="true"><div class="lart" inner_html=svg></div><div class="fade"></div></div> }
}

/// The streak's seal letter: 続 (continue) in Japanese, 연 in Korean.
pub fn glyph(lang: &str) -> &'static str {
    if lang == "ko" {
        "연"
    } else {
        "続"
    }
}

/// Today's goal as a ring: lessons done of the goal.
pub fn goal_ring(done: u32, goal: u32, size: u32) -> impl IntoView {
    let full = 69.1;
    let dash = full * (done.min(goal) as f64 / goal.max(1) as f64);
    view! {
        <svg class="goalring" width=size height=size viewBox="0 0 26 26" aria-hidden="true">
            <circle cx="13" cy="13" r="11" class="trk"/>
            <circle cx="13" cy="13" r="11" class="fil" stroke-dasharray=format!("{dash:.1} {full}") transform="rotate(-90 13 13)"/>
        </svg>
    }
}

/// This week, Monday to Sunday: a seal on study days, a moon on a day the free pass kept, the ring on today.
pub fn week_strip(s: &Saved) -> impl IntoView {
    let day = today();
    let monday = day - Duration::days(day.weekday().num_days_from_monday() as i64);
    let names = ["M", "T", "W", "T", "F", "S", "S"];
    let studied = |d: chrono::NaiveDate| s.progress.xp.log.contains_key(&d) || s.done.values().any(|x| *x == d) || s.log.contains_key(&d);
    let g = glyph(&s.lang);
    view! {
        <div class="week7">
            {(0..7).map(|i| {
                let d = monday + Duration::days(i);
                let cls = if studied(d) { "day done" } else if s.progress.streak.bridged.contains(&d) { "day free" } else if d == day { "day today" } else { "day" };
                let mark = match cls { "day done" => g.to_string(), _ => String::new() };
                view! { <div class=cls><span>{mark}{(cls == "day free").then(|| icon("moon"))}</span><span>{t(names[i as usize])}</span></div> }
            }).collect_view()}
        </div>
    }
}

/// Where a stop leads.
fn open(key: &str, u: &crate::data::Unit, k: Kind) -> View {
    match k {
        Kind::Lesson(i) => View::Lesson(u.lessons[i].id.clone()),
        Kind::Talk => View::Talk(key.to_string()),
        Kind::Test => View::Test(key.to_string()),
    }
}

#[component]
pub fn Learn() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    // the unit shown (level, unit); None follows the learner
    let sel = RwSignal::new(None::<(usize, usize)>);
    // the stop whose sheet is open
    let sheet = RwSignal::new(None::<usize>);
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    Effect::new(move |_| {
        lang.track();
        sel.set(None);
        sheet.set(None);
    });
    let stories = RwSignal::new(load_stories(&lang.get_untracked()));
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            stories.set(load_stories(&l));
        }
        l
    });

    move || {
        let Some(levels) = ctx.levels.get() else { return loading() };
        if levels.is_empty() {
            return failed("no course");
        }
        let s = ctx.saved.get();
        let here = course::current(&levels, &s);
        let (li, ui) = sel.get().unwrap_or_else(|| match here {
            Some((l, u, _)) => (l, u),
            None => (levels.len() - 1, levels.last().map_or(0, |l| l.units.len().saturating_sub(1))),
        });
        let level = &levels[li];
        let unit = level.units[ui].clone();
        let key = course::unit_key(&unit);
        let kinds = course::stops(&unit);
        let states = course::states(&levels, &s, li, ui);
        let n = kinds.len();
        let test = kinds.last() == Some(&Kind::Test);
        let done_n = states.iter().filter(|x| **x == State::Done).count();
        // how far the track is lit: up to the next stop in the learner's unit, all of a finished one, none ahead
        let lit: i32 = match states.iter().position(|x| *x == State::Now) {
            Some(i) => i as i32,
            None if states.iter().all(|x| *x != State::Lock) => states.iter().rposition(|x| *x == State::Done).map_or(0, |i| i as i32 + 1),
            None => -1,
        };
        let vw = ctx.vw.get() / crate::data::page_zoom(s.text);
        let wide = vw >= 960.0;
        // PC: the map fills the column between the sidebar and the rail
        let w = if wide { (vw - 248.0 - 340.0).clamp(560.0, 980.0) } else { vw.min(520.0) }.floor();
        let ui_lang = s.ui.clone();

        // ---- the map: the drawing, then a button and a label for each stop
        let svg = crate::scene::map_svg(&s.lang, w, n as u32, test, lit, (li * 7 + ui) as u32);
        let h = crate::scene::map_height(n as u32, test);
        let nodes = kinds
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let (x, y) = (crate::scene::node_x(i as u32, n as u32, test, w), crate::scene::node_y(i as u32, n as u32, test));
                let st = states[i];
                let is_test = *k == Kind::Test;
                let z = if is_test { 76.0 } else { 64.0 };
                let r = z / 2.0;
                let cls = match st {
                    State::Done => "node done",
                    State::Now => "node now",
                    State::Open => "node open",
                    State::Lock => "node lock",
                };
                let inner = match (st, k) {
                    (State::Done, _) => icon("check").into_any(),
                    (_, Kind::Talk) => icon("chat").into_any(),
                    (_, Kind::Test) => icon("flag").into_any(),
                    (_, Kind::Lesson(i)) => (i + 1).to_string().into_any(),
                };
                let name = course::title(&unit, *k, &ui_lang);
                let right = x > w / 2.0;
                let pos = if is_test {
                    format!("left: {}px; top: {}px; width: 180px", x - 90.0, y + r + 12.0)
                } else if right {
                    format!("right: {}px; top: {}px", w - x + r + 12.0, y - 24.0)
                } else {
                    format!("left: {}px; top: {}px", x + r + 12.0, y - 24.0)
                };
                let lbl = if is_test { "lbl c" } else if right { "lbl r" } else { "lbl" };
                view! {
                    {(st == State::Now).then(|| view! { <div class="ring" style=format!("left: {}px; top: {}px; width: {z}px; height: {z}px", x - r, y - r)></div> })}
                    <button class=cls class:test=is_test style=format!("left: {}px; top: {}px", x - r, y - r) aria-label=name.clone() on:click=move |_| sheet.set(Some(i))>{inner}</button>
                    <div class=lbl style=pos><b>{name}</b><span class:s={st == State::Now}>{course::sub(*k, st, n)}</span></div>
                }
            })
            .collect_view();
        let map = view! {
            <div class="lmap" style=format!("width: {w}px; height: {h}px")>
                <div inner_html=svg></div>
                {nodes}
            </div>
        };

        // ---- the unit card
        let prev = if ui > 0 { Some((li, ui - 1)) } else if li > 0 { Some((li - 1, levels[li - 1].units.len() - 1)) } else { None };
        let next = if ui + 1 < level.units.len() { Some((li, ui + 1)) } else if li + 1 < levels.len() { Some((li + 1, 0)) } else { None };
        let eb = t("{l} · Unit {n} of {m}")
            .replace("{l}", &level_name(&level.id))
            .replace("{n}", &(ui + 1).to_string())
            .replace("{m}", &level.units.len().to_string());
        let stamped = s.passed.contains_key(&course::test_id(&key));
        let script = course::is_script(&unit);
        let key2 = key.clone();
        let card = view! {
            <div class="ucard">
                <div class="uhead">
                    <div>
                        <p class="eyebrow">{eb}</p>
                        <h2 class="t">{unit.title.get(&ui_lang)}{stamped.then(|| view! { <span class="useal jp" title=t("Unit stamped")>{if s.lang == "ko" { "완" } else { "済" }}</span> })}</h2>
                    </div>
                    {(!script).then(|| view! { <button class="chip" on:click=move |_| ctx.view.set(View::Tips(key2.clone()))>{icon("tips")}{t("Tips")}</button> })}
                </div>
                <div class="ubar">
                    <div class="bar"><i style=format!("width: {}%", done_n * 100 / n.max(1))></i></div>
                    <span>{t("{n} of {m} done").replace("{n}", &done_n.to_string()).replace("{m}", &n.to_string())}</span>
                    <button class="arrow" aria-label=t("Previous unit") disabled=prev.is_none() on:click=move |_| { sheet.set(None); sel.set(prev) }>{icon("prev")}</button>
                    <button class="arrow" aria-label=t("Next unit") disabled=next.is_none() on:click=move |_| { sheet.set(None); sel.set(next) }>{icon("next")}</button>
                </div>
            </div>
        };
        let after = next.map(|(nl, nu)| {
            let nu_t = levels[nl].units[nu].title.get(&ui_lang);
            let open_next = stamped || here.is_some_and(|(cl, cu, _)| (cl, cu) >= (nl, nu));
            view! {
                <button class="nextu" class:open=open_next on:click=move |_| { sheet.set(None); sel.set(Some((nl, nu))) }>
                    <span class="tile-ic">{if open_next { icon("next").into_any() } else { icon("lock").into_any() }}</span>
                    <span class="tx"><span class="eyebrow">{t("Unit {n}").replace("{n}", &(nu + 1).to_string())}</span><b>{nu_t}</b></span>
                    <span class="faint">{if open_next { t("Open") } else { t("After the test") }}</span>
                </button>
            }
        });

        // ---- the sheet for one stop
        let sheet_view = sheet.get().and_then(|i| kinds.get(i).copied().map(|k| (i, k))).map(|(i, k)| {
            let st = states[i];
            let go = open(&key, &unit, k);
            let eb = match k {
                Kind::Test => t("Unit test"),
                Kind::Talk => t("Conversation"),
                Kind::Lesson(j) => t("Lesson {n} of {m}").replace("{n}", &(j + 1).to_string()).replace("{m}", &unit.lessons.len().to_string()),
            };
            let now_title = states.iter().position(|x| *x == State::Now).and_then(|j| kinds.get(j)).map(|k| course::title(&unit, *k, &ui_lang)).unwrap_or_default();
            let meta = match (st, k) {
                (State::Lock, _) => t("Finish “{x}” first.").replace("{x}", &now_title),
                (_, Kind::Test) => t("Questions from the whole unit · about 8 minutes. Pass it to stamp the map and open the next unit."),
                (_, Kind::Talk) => t("A short chat that uses this unit's phrases · about 5 minutes"),
                (_, Kind::Lesson(j)) => {
                    if unit.lessons[j].kind == "script" {
                        t("New letters · about {n} min").replace("{n}", &unit.lessons[j].minutes.min(6).to_string())
                    } else {
                        t("{p} new phrases · about {n} min").replace("{p}", &unit.lessons[j].phrases.to_string()).replace("{n}", "4")
                    }
                }
            };
            let chips = match k {
                Kind::Lesson(j) => {
                    let id = unit.lessons[j].id.clone();
                    let file = load::<LessonFile>(format!("assets/content/{}/lessons/{id}.{}.json", s.lang, s.ui));
                    let jl = s.lang.clone();
                    view! { <div class="pchips">{move || match file.get() {
                        Some(Ok(f)) => f.lesson.phrases.iter().map(|p| view! { <span class="pchip jp" lang=jl.clone()>{p.text.clone()}</span> }).collect_view().into_any(),
                        _ => ().into_any(),
                    }}</div> }.into_any()
                }
                _ => ().into_any(),
            };
            let btn = match (st, k) {
                (State::Done, _) => t("Practise again"),
                (State::Lock, _) => t("Locked"),
                (_, Kind::Test) => t("Start the test"),
                (_, Kind::Talk) => t("Start the conversation"),
                _ => t("Start lesson"),
            };
            let lock = st == State::Lock;
            let jump = (lock && test).then(|| {
                let tv = View::Test(key.clone());
                view! { <button class="btn quiet" on:click=move |_| ctx.view.set(tv.clone())>{t("Or test out of this unit")}</button> }
            });
            view! {
                <button class="scrim" aria-label=t("Close") on:click=move |_| sheet.set(None)></button>
                <div class="lsheet" role="dialog" aria-label=course::title(&unit, k, &ui_lang)>
                    <div class="grab" aria-hidden="true"></div>
                    <p class="eyebrow" class:s={st == State::Now}>{eb}{(st == State::Done).then(|| format!(" · {}", t("done")))}</p>
                    <h2 class="t">{course::title(&unit, k, &ui_lang)}</h2>
                    <p class="dim">{meta}</p>
                    {chips}
                    <button class="btn" disabled=lock autofocus on:click=move |_| ctx.view.set(go.clone())>{btn}{if lock { icon("lock").into_any() } else { icon("arrow").into_any() }}</button>
                    {jump}
                </div>
            }
        });

        // ---- streak and goal
        let day = today();
        let streak = s.progress.streak.current(day);
        let goal = s.goal.clamp(1, 3);
        let did = s.lessons_today(&s.lang, day);
        let g = glyph(&s.lang);

        let body = if !wide {
            view! {
                <div class="lhero">
                    <Land h=300/>
                    <div class="lchips">
                        <div class="glass"><LangSwitch compact=true/></div>
                        <div class="lchips-end">
                            <button class="chip glass" aria-label=t("{n} day streak").replace("{n}", &streak.to_string()) on:click=move |_| ctx.view.set(View::Profile)><span class="sealc">{g}</span>{streak}</button>
                            <button class="chip glass" aria-label=t("Today's goal") on:click=move |_| ctx.view.set(View::Profile)>{goal_ring(did, goal, 20)}{format!("{}/{goal}", did.min(goal))}</button>
                        </div>
                    </div>
                </div>
                <div class="ucwrap">{card}</div>
                <div class="mapwrap">{map}</div>
                <div class="afterwrap">{after}</div>
            }
            .into_any()
        } else {
            let up = here.filter(|(cl, cu, _)| (*cl, *cu) == (li, ui) || sel.get().is_none()).and_then(|(cl, cu, ck)| {
                let u = levels[cl].units[cu].clone();
                let k = *course::stops(&u).get(ck)?;
                Some((course::unit_key(&u), u, k))
            });
            let upnext = up.map(|(ukey, u, k)| {
                let go = open(&ukey, &u, k);
                let name = course::title(&u, k, &s.ui);
                let eb = match k {
                    Kind::Test => t("Unit test"),
                    Kind::Talk => t("Conversation"),
                    Kind::Lesson(j) => t("Lesson {n}").replace("{n}", &(j + 1).to_string()),
                };
                view! {
                    <div class="rcard strong">
                        <p class="eyebrow s">{t("Up next · {x}").replace("{x}", &eb)}</p>
                        <h3 class="t">{name}</h3>
                        <button class="btn" on:click=move |_| ctx.view.set(go.clone())>{t("Start")}{icon("arrow")}</button>
                    </div>
                }
            });
            let due = s.ready(&s.lang, crate::data::now_ms()).len();
            let story = match stories.get().get() {
                Some(Ok(list)) => next_story(&list, &s),
                _ => None,
            };
            let story_view = story.map(|x| {
                let id = x.id.clone();
                view! {
                    <button class="rcard rstory" on:click=move |_| ctx.view.set(View::Story(id.clone()))>
                        {crate::read::pic(&x.pic, "sm")}
                        <span class="tx"><b class="jp">{x.tj.clone()}</b><span>{t("Story")}" · "{x.te.get(&s.ui)}</span></span>
                    </button>
                }
            });
            view! {
                <div class="lmain">
                    <div class="lhero"><Land h=330/></div>
                    <div class="ucwrap">{card}</div>
                    <div class="mapwrap">{map}</div>
                    <div class="afterwrap">{after}</div>
                </div>
                <aside class="lrail" aria-label=t("Today")>
                    <div class="two">
                        <button class="rcard mini" on:click=move |_| ctx.view.set(View::Profile)><span class="sealc big">{g}</span><span><b class="t">{streak}</b><span>{t("day streak")}</span></span></button>
                        <button class="rcard mini" on:click=move |_| ctx.view.set(View::Profile)>{goal_ring(did, goal, 30)}<span><b class="t">{format!("{}/{goal}", did.min(goal))}</b><span>{t("today's goal")}</span></span></button>
                    </div>
                    {upnext}
                    <div class="rcard rrow">
                        <span class="tx"><b>{if due == 0 { t("Reviews done") } else if due == 1 { t("1 word to review") } else { t("{n} words to review").replace("{n}", &due.to_string()) }}</b>
                        <span>{if due == 0 { t("The next ones come back later") } else { t("About {n} min").replace("{n}", &(due.min(100) / 6 + 1).to_string()) }}</span></span>
                        {(due > 0).then(|| view! { <button class="btn ghost sm" on:click=move |_| ctx.view.set(View::Session(false))>{t("Review")}</button> })}
                    </div>
                    <div class="rcard"><p class="eyebrow">{t("This week")}</p>{week_strip(&s)}</div>
                    {story_view}
                </aside>
            }
            .into_any()
        };
        view! {
            <section class="home" class:wide=wide aria-label=t("Learn")>
                {body}
                {sheet_view}
            </section>
        }
        .into_any()
    }
}

/// A unit's tips: each phrase with its voice and its note. Never a test.
#[component]
pub fn Tips(key: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let levels = ctx.levels.get_untracked().unwrap_or_default();
    let unit = course::find_unit(&levels, &key).map(|(l, u)| levels[l].units[u].clone());
    let title = unit.as_ref().map(|u| u.title.get(&ui)).unwrap_or_default();
    let files: Vec<_> = unit
        .map(|u| u.lessons.iter().map(|l| load::<LessonFile>(format!("assets/content/{lang}/lessons/{}.{ui}.json", l.id))).collect())
        .unwrap_or_default();
    move || {
        let mut got: Vec<Arc<LessonFile>> = vec![];
        for f in &files {
            match f.get() {
                Some(Ok(x)) => got.push(x),
                Some(Err(e)) => return failed(&e),
                None => return loading(),
            }
        }
        let jl = lang.clone();
        let groups = got
            .iter()
            .map(|f| {
                let rows = f
                    .lesson
                    .phrases
                    .iter()
                    .map(|p| {
                        view! {
                            <div class="row tiprow">
                                <Say text=p.text.clone()/>
                                <div class="tx"><b class="jp" lang=jl.clone()>{p.text.clone()}</b><span class="mn">{p.meaning.clone()}</span>{(!p.note.is_empty()).then(|| view! { <span class="tnote">{p.note.clone()}</span> })}</div>
                            </div>
                        }
                    })
                    .collect_view();
                view! { <div class="group"><h2>{f.lesson.title.clone()}</h2><div class="rows">{rows}</div></div> }
            })
            .collect_view();
        view! {
            <section class="page tips" aria-label=t("Tips")>
                <div class="head"><button class="chip round" aria-label=t("Back") on:click=move |_| ctx.view.set(View::Learn)>{icon("prev")}</button><h1 class="t">{t("Tips")}</h1></div>
                <p class="eyebrow s">{title.clone()}</p>
                <p class="dim">{t("Read this any time. It is never a test.")}</p>
                {groups}
                <button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Back to the map")}</button>
            </section>
        }
        .into_any()
    }
}

/// The unit's Conversation: the role-play scene of its last lesson, then a stamp.
#[component]
pub fn Talk(key: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let levels: Vec<Level> = ctx.levels.get_untracked().map(|l| l.as_ref().clone()).unwrap_or_default();
    let id = course::find_unit(&levels, &key)
        .and_then(|(l, u)| levels[l].units[u].lessons.iter().rev().find(|x| x.kind != "script").map(|x| x.id.clone()))
        .unwrap_or_default();
    let file = load::<LessonFile>(format!("assets/content/{lang}/lessons/{id}.{ui}.json"));
    let finished = RwSignal::new(false);
    on_cleanup(crate::audio::hush);
    let key2 = key.clone();
    let done = Callback::new(move |_: bool| {
        let k = course::talk_id(&key2);
        ctx.saved.update(|s| {
            s.done.entry(k).or_insert(today());
            s.used_on = Some(today());
            s.check_day();
        });
        finished.set(true);
    });
    move || {
        if finished.get() {
            let g = if ctx.saved.with_untracked(|s| s.lang == "ko") { "완" } else { "済" };
            return view! {
                <section class="page lesson" aria-label=t("Conversation")>
                    <div class="step finish">
                        <div class="stampbox jp" aria-hidden="true">{g}</div>
                        <h1 class="t">{t("Conversation done")}</h1>
                        <p class="mn center">{t("You used the whole unit in a real chat. The unit test is next.")}</p>
                        <button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Back to the map")}{icon("arrow")}</button>
                    </div>
                </section>
            }
            .into_any();
        }
        match file.get() {
            Some(Ok(f)) => view! {
                <section class="page lesson" aria-label=t("Conversation")>
                    <div class="topbar">
                        <button class="chip round" aria-label=t("Close") on:click=move |_| ctx.view.set(View::Learn)>{icon("close")}</button>
                        <p class="eyebrow">{t("Conversation")}</p>
                    </div>
                    <div class="step">{crate::lesson::scene_chat(f, done)}</div>
                </section>
            }
            .into_any(),
            Some(Err(e)) => failed(&e),
            None => loading(),
        }
    }
}
