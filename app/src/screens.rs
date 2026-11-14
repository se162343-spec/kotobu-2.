//! The screens: Today, Learn, a lesson's phrases, Settings, and the tabs still to come.
use chrono::Local;
use kotobu_core::lang::{japanese, korean};
use kotobu_core::path::BONUS_XP;
use leptos::prelude::*;

use crate::data::{fetch_json, next_stop, time_of_day, today, Art, At, LessonFile, LessonRef, Level, Saved};
use crate::icons::icon;
use crate::map::{RailMap, State};
use crate::{Ctx, View};

pub fn city(lang: &str) -> &'static str {
    if lang == "ko" {
        "seoul"
    } else {
        "tokyo"
    }
}

fn level_name(id: &str) -> String {
    match id {
        "KANA" => "Kana".into(),
        "HANGUL" => "Hangul".into(),
        _ => id.into(),
    }
}

fn lesson_meta(l: &LessonRef) -> String {
    if l.kind == "script" {
        format!("New letters · about {} min", l.minutes)
    } else {
        format!("{} new phrases · about {} min", l.phrases, l.minutes)
    }
}

fn eyebrow(levels: &[Level], at: At) -> String {
    let l = &levels[at.level];
    format!("{} · Unit {} of {}", level_name(&l.id), at.unit + 1, l.units.len())
}

// ---------------- shared bits ----------------

#[component]
pub fn LangSwitch(#[prop(optional)] compact: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let pick = move |lang: &'static str| {
        move |_| {
            ctx.saved.update(|s| s.lang = lang.into());
        }
    };
    let on = move |lang: &'static str| move || (ctx.saved.with(|s| s.lang == lang)).to_string();
    view! {
        <div class=if compact { "switch sm" } else { "switch" } role="radiogroup" aria-label="Language you're learning">
            <button class="ja" role="radio" aria-checked=on("ja") on:click=pick("ja")><span class="dot"></span>{if compact { "JP" } else { "Japanese" }}</button>
            <button class="ko" role="radio" aria-checked=on("ko") on:click=pick("ko")><span class="dot"></span>{if compact { "KR" } else { "Korean" }}</button>
        </div>
    }
}

#[component]
pub fn Streak() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let n = move || ctx.saved.with(|s| s.progress.streak.current(today()));
    view! {
        <span class="chip" role="img" aria-label=move || format!("{} day streak", n())>{icon("flame")}<span class="n">{n}</span></span>
    }
}

#[component]
pub fn ProfileButton() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! { <button class="chip round" aria-label="Settings" on:click=move |_| ctx.view.set(View::Settings)>{icon("user")}</button> }
}

fn loading() -> AnyView {
    view! { <div class="loading" role="status">"Getting the line ready…"</div> }.into_any()
}

// ---------------- Today ----------------

#[component]
pub fn Today() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let art = expect_context::<StoredValue<Art>>();
    move || {
        let Some(levels) = ctx.levels.get() else { return loading() };
        let s: Saved = ctx.saved.get();
        let day = today();
        let stops = s.stops(day);
        let flags = [stops.warmup, stops.lesson, stops.use_it];
        let now = flags.iter().position(|d| !d);
        let left = flags.iter().filter(|d| !**d).count();
        let tod = time_of_day();
        let late = matches!(tod, "evening" | "night");
        let when = format!("{} {}", Local::now().format("%A"), tod);
        let head = match left {
            0 => "All three stops done".to_string(),
            n => format!(
                "{} stop{} left {}",
                ["One", "Two", "Three"][n - 1],
                if n > 1 { "s" } else { "" },
                if late { "tonight" } else { "today" }
            ),
        };
        let c = city(&s.lang);
        let scene = |part: &str| format!("assets/scenery/{c}-{part}{tod}.webp");
        let train = scene("train-");

        // the three stops on a little line, the train between the last done and the next
        let (fill, mini) = match now {
            Some(0) => ("0px", "-8px"),
            Some(1) => ("calc(50% - 14px)", "calc(25% - 44px)"),
            Some(_) => ("calc(100% - 28px)", "calc(75% - 56px)"),
            None => ("calc(100% - 28px)", "calc(100% - 104px)"),
        };
        let stop = |i: usize| {
            let cls = if flags[i] {
                "done"
            } else if now == Some(i) {
                "now"
            } else {
                ""
            };
            let inner = if flags[i] { icon("check").into_any() } else { (i + 1).into_any() };
            view! { <span class=format!("stop s{i} {cls}")>{inner}</span> }
        };
        let labels = ["Warm-up", "Lesson", "Use it"];
        let lab = |i: usize| view! { <span class=format!("lab l{i}{}", if now == Some(i) { " on" } else { "" })>{labels[i]}</span> };
        let aria =
            labels.iter().zip(flags).map(|(l, d)| format!("{l} {}", if d { "done" } else { "to do" })).collect::<Vec<_>>().join(", ");

        let next = next_stop(&levels, &s.done);
        let card = match next {
            Some(at) => {
                let l = levels[at.level].units[at.unit].lessons[at.lesson].clone();
                let id = l.id.clone();
                let lm = art.with_value(|a| a.landmark(&s.lang, at.unit));
                let story = l.story.is_some();
                let unit = &levels[at.level].units[at.unit];
                let later = unit.lessons.iter().enumerate().skip(at.lesson + 1).take(3).map(|(k, x)| view! {
                    <li><span class="tile">{k + 1}</span><span class="tx"><b>{x.title.get(&s.ui)}</b><span>{format!("Stop {} · {} min", k + 1, x.minutes)}</span></span></li>
                }).collect_view();
                let unit_title = unit.title.get(&s.ui);
                view! {
                    <div class="lesson-card">
                        <div class="art" aria-hidden="true" inner_html=lm></div>
                        <div class="txt">
                            <p class="eyebrow"><span class="dot"></span>{format!("{} · Stop {}", eyebrow(&levels, at), at.lesson + 1)}</p>
                            <h2 class="t">{l.title.get(&s.ui)}</h2>
                            <p class="meta">{lesson_meta(&l)}</p>
                        </div>
                        <div class="go">
                            <button class="btn" on:click=move |_| ctx.view.set(View::Lesson(id.clone()))>"Board the train"{icon("arrow")}</button>
                        </div>
                    </div>
                    <button class="row" on:click=move |_| ctx.view.set(View::Read)>
                        <span class="ic">{icon("book")}</span>
                        <span class="tx">
                            <b>{if story { "Then: a story" } else { "Then: use it" }}</b>
                            <span>{if story { "Made from words you know" } else { "A story or a quick game" }}</span>
                        </span>
                        <span class="xp">{format!("+{BONUS_XP} XP")}</span>
                    </button>
                    <div class="later pc-only">
                        <p class="eyebrow">{format!("Later on this line · {unit_title}")}</p>
                        <ul>{later}</ul>
                    </div>
                }
                .into_any()
            }
            None => view! {
                <div class="lesson-card"><div class="txt" style="padding-bottom: 20px">
                    <h2 class="t">"You've reached the end of the line"</h2>
                    <p class="meta">"Every lesson is done. Reviews keep it all fresh."</p>
                </div></div>
            }
            .into_any(),
        };

        view! {
            <section class="today" aria-label="Today">
                <div class="toprow">
                    <LangSwitch/>
                    <div class="end"><Streak/><ProfileButton/></div>
                </div>
                <div class="sky" aria-hidden="true">
                    <img class="land" src=scene("") alt=""/>
                    <img class="train" src=train.clone() alt=""/>
                    <img class="front" src=scene("front-") alt=""/>
                </div>
                <div class="body">
                    <p class="when">{when}</p>
                    <h1 class="t">{head}</h1>
                    <div class="stops" role="img" aria-label=aria>
                        <div class="rail"></div>
                        <div class="ties"></div>
                        <div class="fill" style=format!("width: {fill}")></div>
                        <img class="mini" src=train alt="" style=format!("left: {mini}")/>
                        {stop(0)}{stop(1)}{stop(2)}
                        {lab(0)}{lab(1)}{lab(2)}
                    </div>
                    {card}
                </div>
            </section>
        }
        .into_any()
    }
}

// ---------------- Learn ----------------

#[component]
pub fn Learn() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let art = expect_context::<StoredValue<Art>>();
    let sel = RwSignal::new(None::<(usize, usize)>);
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    Effect::new(move |_| {
        lang.track();
        sel.set(None);
    });
    let open = Callback::new(move |id: String| ctx.view.set(View::Lesson(id)));

    move || {
        let Some(levels) = ctx.levels.get() else { return loading() };
        let s = ctx.saved.get();
        let vw = ctx.vw.get();
        let wide = vw >= 960.0;
        let (li, ui) = sel.get().unwrap_or_else(|| match next_stop(&levels, &s.done) {
            Some(at) => (at.level, at.unit),
            None => (levels.len() - 1, levels.last().map_or(0, |l| l.units.len() - 1)),
        });
        let level = &levels[li];
        let unit = level.units[ui].clone();
        let is_done = |id: &str| s.done.contains_key(id);
        let first_open = unit.lessons.iter().position(|l| !is_done(&l.id));
        let states: Vec<State> = (0..unit.lessons.len())
            .map(|k| {
                if is_done(&unit.lessons[k].id) {
                    State::Done
                } else if Some(k) == first_open {
                    State::Now
                } else {
                    State::Todo
                }
            })
            .collect();
        let done_n = states.iter().filter(|x| **x == State::Done).count();
        let total = unit.lessons.len();

        let chips = levels
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let first = l.units.iter().position(|u| u.lessons.iter().any(|x| !s.done.contains_key(&x.id))).unwrap_or(0);
                let all = l.units.iter().all(|u| u.lessons.iter().all(|x| s.done.contains_key(&x.id)));
                view! {
                    <button aria-pressed=(i == li).to_string() on:click=move |_| sel.set(Some((i, first)))>
                        {level_name(&l.id)}{all.then(|| icon("check"))}
                    </button>
                }
            })
            .collect_view();

        let prev = if ui > 0 {
            Some((li, ui - 1))
        } else if li > 0 {
            Some((li - 1, levels[li - 1].units.len() - 1))
        } else {
            None
        };
        let next = if ui + 1 < level.units.len() {
            Some((li, ui + 1))
        } else if li + 1 < levels.len() {
            Some((li + 1, 0))
        } else {
            None
        };
        let lm = art.with_value(|a| a.landmark(&s.lang, ui));
        let eb = eyebrow(&levels, At { level: li, unit: ui, lesson: 0 });
        let width = (if wide { vw - 248.0 - 48.0 } else { vw.min(520.0) - 40.0 }).max(280.0);
        let train_src = format!("assets/scenery/{}-train-{}.webp", city(&s.lang), time_of_day());
        let next_bar = first_open.map(|k| {
            let l = unit.lessons[k].clone();
            let id = l.id.clone();
            view! {
                <div class="next-bar">
                    <span class="n t">{k + 1}</span>
                    <div class="tx"><b>{l.title.get(&s.ui)}</b><span>{format!("Next stop · {}", lesson_meta(&l))}</span></div>
                    <button class="btn" on:click=move |_| ctx.view.set(View::Lesson(id.clone()))>"Board the train"{icon("arrow")}</button>
                </div>
            }
        });

        view! {
            <section class="learn" aria-label="Learn">
                <div class="top toprow">
                    <h1 class="t">"Learn"</h1>
                    <div class="end phone-only"><LangSwitch compact=true/><ProfileButton/></div>
                    <div class="levels" role="group" aria-label="Level">{chips}</div>
                </div>
                <div class="unit-card">
                    <div aria-hidden="true">
                        <span class="star" style="left: 52%; top: 18px; opacity: .7"></span>
                        <span class="star" style="left: 62%; top: 40px; opacity: .5"></span>
                        <span class="star" style="left: 84%; top: 14px; opacity: .6"></span>
                        <div class="art" inner_html=lm></div>
                    </div>
                    <div class="txt">
                        <p class="eyebrow">{eb}</p>
                        <h2 class="t">{unit.title.get(&s.ui)}</h2>
                        <div class="bar">
                            <div aria-hidden="true"><div style=format!("width: {}%", done_n * 100 / total.max(1))></div></div>
                            <span>{format!("{done_n} of {total} stops")}</span>
                            <div class="unit-nav">
                                <button aria-label="Previous unit" disabled=prev.is_none() on:click=move |_| sel.set(prev)>{icon("prev")}</button>
                                <button aria-label="Next unit" disabled=next.is_none() on:click=move |_| sel.set(next)>{icon("next")}</button>
                            </div>
                        </div>
                    </div>
                </div>
                <RailMap unit=unit unit_index=ui states=states lang=s.lang.clone() ui=s.ui.clone() width=width wide=wide train_src=train_src on_open=open/>
                {next_bar}
            </section>
        }
        .into_any()
    }
}

// ---------------- a lesson's phrases ----------------

#[component]
pub fn LessonPreview(id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let file = RwSignal::new(None::<Result<LessonFile, String>>);
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let url = format!("assets/content/{lang}/lessons/{id}.{ui}.json");
    leptos::task::spawn_local(async move { file.set(Some(fetch_json(&url).await)) });
    let title = ctx.levels.with_untracked(|l| {
        l.as_ref()
            .and_then(|l| l.iter().flat_map(|v| &v.units).flat_map(|u| &u.lessons).find(|x| x.id == id).map(|x| x.title.get(&ui)))
            .unwrap_or_default()
    });
    let ko = lang == "ko";
    let finish = {
        let id = id.clone();
        move |_| {
            ctx.saved.update(|s| s.finish(&id, today()));
            ctx.view.set(View::Today);
        }
    };
    let body = move || match file.get() {
        None => loading(),
        Some(Err(e)) => view! { <p class="note" role="alert">{format!("This lesson didn't load: {e}")}</p> }.into_any(),
        Some(Ok(f)) => f
            .lesson
            .phrases
            .iter()
            .map(|p| {
                let big = match f.furi.get(&p.text) {
                    Some(html) => japanese::sanitize_ruby(html),
                    None => japanese::escape_html(&p.text),
                };
                let said = if ko {
                    korean::romanize(&p.text)
                } else {
                    let r = p.card.as_ref().map(|c| c.reading.clone()).filter(|r| !r.is_empty()).unwrap_or_else(|| p.text.clone());
                    japanese::kana_to_romaji(&r)
                };
                let sit = (!p.situation.is_empty()).then(|| p.situation.clone());
                view! {
                    <article class="phrase">
                        <p class="big jp" lang=if ko { "ko" } else { "ja" } inner_html=big></p>
                        <p class="rd">{said}</p>
                        <p class="mn">{p.meaning.clone()}</p>
                        {sit.map(|s| view! { <p class="sit">{s}</p> })}
                    </article>
                }
            })
            .collect_view()
            .into_any(),
    };
    view! {
        <section class="page" aria-label="Lesson">
            <div class="head">
                <h1 class="t">{title}</h1>
                <button class="chip round" aria-label="Close" on:click=move |_| ctx.view.set(View::Learn)>{icon("close")}</button>
            </div>
            {body}
            <p class="note">"The full lesson, with voices and practice, arrives in the next build. For now you can read the phrases and move the train along."</p>
            <button class="btn" on:click=finish>"Finish this stop"{icon("check")}</button>
        </section>
    }
}

// ---------------- Settings ----------------

const PALETTES: [(&str, &str, &str, &str); 6] = [
    ("night", "Night", "#0D1222", "#F5B94A"),
    ("sakura", "Sakura", "#18121A", "#F4A6BE"),
    ("matcha", "Matcha", "#0F1411", "#A9CC6E"),
    ("ember", "Ember", "#17110E", "#FF8A5C"),
    ("storm", "Storm", "#0F1418", "#9DB7E8"),
    ("wisteria", "Wisteria", "#14101F", "#B79CF5"),
];

#[component]
pub fn Settings() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved;
    let seg = |opts: &'static [(&'static str, &'static str)], get: fn(&Saved) -> &String, set: fn(&mut Saved, &str)| {
        opts.iter()
            .map(|(k, label)| {
                view! { <button aria-pressed=move || s.with(|v| get(v) == k).to_string() on:click=move |_| s.update(|v| set(v, k))>{*label}</button> }
            })
            .collect_view()
    };
    view! {
        <section class="page" aria-label="Settings">
            <div class="head">
                <h1 class="t">"Settings"</h1>
                <button class="chip round" aria-label="Close" on:click=move |_| ctx.view.set(View::Today)>{icon("close")}</button>
            </div>
            <div class="group">
                <h2>"Palette"</h2>
                <div class="swatches">
                    {PALETTES.iter().map(|(k, name, bg, acc)| view! {
                        <button class="swatch" aria-pressed=move || s.with(|v| v.palette == *k).to_string() on:click=move |_| s.update(|v| v.palette = k.to_string())>
                            <span class="pv" style=format!("background: linear-gradient(135deg, {bg} 50%, {acc} 50%)")></span>{*name}
                        </button>
                    }).collect_view()}
                </div>
            </div>
            <div class="group">
                <h2>"Look"</h2>
                <div class="seg">{seg(&[("dark", "Dark"), ("light", "Light")], |v| &v.theme, |v, k| v.theme = k.into())}</div>
            </div>
            <div class="group">
                <h2>"Explanations in"</h2>
                <div class="seg">{seg(&[("en", "English"), ("es", "Español"), ("pt", "Português")], |v| &v.ui, |v, k| v.ui = k.into())}</div>
            </div>
        </section>
    }
}

// ---------------- the tabs still to come ----------------

#[component]
pub fn Soon(title: &'static str, line: &'static str, art_n: usize) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let art = expect_context::<StoredValue<Art>>();
    let lm = move || art.with_value(|a| a.landmark(&ctx.saved.with(|s| s.lang.clone()), art_n));
    view! {
        <section class="soon" aria-label=title>
            <div class="art" aria-hidden="true" inner_html=lm></div>
            <h1 class="t">{title}</h1>
            <p>{line}</p>
        </section>
    }
}
