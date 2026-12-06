//! The screens with the journey on them: Today, Learn, and the monthly checkpoint.
use std::sync::Arc;

use chrono::{Datelike, Local};
use leptos::prelude::*;

use crate::audio;
use crate::data::{self, next_stop, now_ms, sky_of, t, today, Art, At, LessonRef, Level, Saved};
use crate::icons::{flame, icon};
use crate::map::{RailMap, State};
use crate::profile::{just_erased, skipped_day, Notices};
use crate::review::{discover_picks, load_deck, WARMUP_CAP};
use crate::ui::{failed, load, loading, Choice, Say, TopBar};
use crate::{Ctx, View};

/// Today's session (Beta 17), one part after another: Review, then New (the next lesson, or a finished unit's
/// review the first time it comes up), whose role-play is Use; then the summary.
pub fn ride_on(ctx: Ctx) -> View {
    let s = ctx.saved.get_untracked();
    let stops = s.stops(today());
    if !stops.warmup {
        return View::Session(true);
    }
    if !stops.lesson {
        if let Some(lv) = ctx.levels.get_untracked() {
            if let Some((key, _)) = unit_to_review(&lv, &s).filter(|(k, _)| !s.tried.contains(&format!("unit:{k}"))) {
                return View::Game(format!("unit:{key}"));
            }
            if let Some(at) = next_stop(&lv, &s.done) {
                return View::Lesson(lv[at.level].units[at.unit].lessons[at.lesson].id.clone());
            }
        }
    }
    View::DayDone
}

/// Where a finished stop leads: the next stop on the ride, or back to `home`.
pub fn after_stop(ctx: Ctx, home: View) -> View {
    if ctx.flow.get_untracked() {
        ride_on(ctx)
    } else {
        home
    }
}

pub fn city(lang: &str) -> &'static str {
    if lang == "ko" {
        "seoul"
    } else {
        "tokyo"
    }
}

pub fn level_name(id: &str) -> String {
    match id {
        "KANA" => "Kana".into(),
        "HANGUL" => "Hangul".into(),
        _ => id.into(),
    }
}

fn lesson_meta(l: &LessonRef) -> String {
    if l.kind == "script" {
        t("New letters · about {n} min").replace("{n}", &l.minutes.to_string())
    } else {
        t("{p} new phrases · about {n} min").replace("{p}", &l.phrases.to_string()).replace("{n}", &l.minutes.to_string())
    }
}

fn eyebrow(levels: &[Level], at: At) -> String {
    let l = &levels[at.level];
    t("{l} · Unit {n} of {m}")
        .replace("{l}", &level_name(&l.id))
        .replace("{n}", &(at.unit + 1).to_string())
        .replace("{m}", &l.units.len().to_string())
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
        <div class=if compact { "switch sm" } else { "switch" } role="radiogroup" aria-label=t("Language you're learning")>
            <button class="ja" role="radio" aria-checked=on("ja") on:click=pick("ja")><span class="dot"></span>{if compact { "JP".to_string() } else { t("Japanese") }}</button>
            <button class="ko" role="radio" aria-checked=on("ko") on:click=pick("ko")><span class="dot"></span>{if compact { "KR".to_string() } else { t("Korean") }}</button>
        </div>
    }
}

#[component]
pub fn Streak() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let n = move || ctx.saved.with(|s| s.progress.streak.current(today()));
    let lit = move || ctx.saved.with(|s| s.progress.streak.last_date == Some(today()));
    view! {
        <button class="chip" aria-label=move || t("{n} day streak").replace("{n}", &n().to_string()) on:click=move |_| ctx.view.set(View::Streak)>{move || flame(lit(), false)}<span class="n">{n}</span></button>
    }
}

#[component]
pub fn ProfileButton() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! { <button class="chip round" aria-label=t("Profile") on:click=move |_| ctx.view.set(View::Profile)><span class="mepic" inner_html=move || ctx.saved.with(|s| crate::avatars::avatar_html(&s.photo, &s.avatar))></span></button> }
}

/// A monthly checkpoint is offered in the first ten days of a month, once, to someone who studied
/// on five days of the month before and has finished three lessons.
pub fn checkpoint_due(s: &Saved, day: chrono::NaiveDate) -> bool {
    let this = (day.year(), day.month());
    let prev = day.with_day(1).and_then(|d| d.pred_opt()).map(|d| (d.year(), d.month()));
    let of = |d: &chrono::NaiveDate| Some((d.year(), d.month()));
    day.day() <= 10
        && !s.passed.values().any(|d| of(d) == Some(this))
        && s.progress.xp.log.keys().filter(|d| of(d) == prev).count() >= 5
        && s.done.values().filter(|d| **d != skipped_day()).count() >= 3
}

/// Beta 16: the last finished unit whose review is not passed yet: (unit key, title).
pub fn unit_to_review(levels: &[Level], s: &Saved) -> Option<(String, String)> {
    levels
        .iter()
        .filter(|l| data::card_lang(&l.units.first().and_then(|u| u.lessons.first()).map(|x| x.id.clone()).unwrap_or_default()) == s.lang)
        .flat_map(|l| l.units.iter())
        .filter(|u| {
            u.lessons.iter().all(|x| s.done.get(&x.id).is_some_and(|d| *d != skipped_day())) && u.lessons.iter().any(|x| x.kind != "script")
        })
        .filter_map(|u| {
            let key = u.lessons.first().and_then(|l| l.id.rsplit_once('.')).map(|x| x.0.to_string())?;
            (!s.passed.contains_key(&format!("unit:{key}"))).then(|| (key, u.title.get(&s.ui)))
        })
        .next_back()
}

// ---------------- Today ----------------

#[component]
pub fn Today() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    let deck = RwSignal::new(load_deck(&lang.get_untracked()));
    let erased = RwSignal::new(just_erased());
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            deck.set(load_deck(&l));
        }
        l
    });
    // finished lessons always have their cards (after a restore, or a level skipped at the start)
    Effect::new(move |_| {
        if let Some(Ok(d)) = deck.get().get() {
            let mut s = ctx.saved.get_untracked();
            if s.adopt(&d) {
                ctx.saved.set(s);
            }
        }
    });
    // too many cards waiting makes today a busy day: the session is reviews only (decided once a day)
    Effect::new(move |_| {
        let mut s = ctx.saved.get_untracked();
        let lang = s.lang.clone();
        if s.check_light(&lang, today(), now_ms()) {
            ctx.saved.set(s);
        }
    });
    move || {
        let Some(levels) = ctx.levels.get() else { return loading() };
        let s: Saved = ctx.saved.get();
        let day = today();
        let light = s.is_light(day);
        let stops = s.stops(day);
        let done = stops.warmup && stops.lesson;
        let tod = sky_of(&s);
        let late = Local::now().format("%H").to_string().parse::<u32>().is_ok_and(|h| !(5..17).contains(&h));
        let wd =
            t(["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
                [day.weekday().num_days_from_monday() as usize]);
        let when = format!("{wd} · {}", t(data::time_of_day()));
        let head = match (done, late) {
            (true, _) => t("Done for today"),
            (false, false) => t("One stop today"),
            (false, true) => t("One stop tonight"),
        };
        let c = city(&s.lang);

        // the unit you are in, and how far along it you are; it opens the map
        let next = next_stop(&levels, &s.done);
        let unit_line = next.map(|at| {
            let u = &levels[at.level].units[at.unit];
            let n = u.lessons.iter().filter(|x| s.done.contains_key(&x.id)).count();
            let pct = n * 100 / u.lessons.len().max(1);
            view! {
                <button class="uline" on:click=move |_| ctx.view.set(View::Learn) aria-label=t("Open the map")>
                    <span class="ut">{format!("{} · {}", eyebrow(&levels, at), u.title.get(&s.ui))}</span>
                    <span class="pb"><i style=format!("width: {pct}%")></i></span>
                    <span class="un">{format!("{n}/{}", u.lessons.len())}</span>{icon("next")}
                </button>
            }
        });

        // the session: Review, New, Use
        let unit_rev = unit_to_review(&levels, &s).filter(|(k, _)| !s.tried.contains(&format!("unit:{k}")));
        let lesson = next.map(|at| levels[at.level].units[at.unit].lessons[at.lesson].clone());
        let due = s.due(&s.lang, now_ms()).len();
        let fresh = if light || stops.warmup {
            0
        } else {
            deck.get().get().and_then(|r| r.ok()).map_or(0, |d| discover_picks(&s, &d, lesson.as_ref().map(|l| l.id.as_str())).len())
        };
        let reviews = if stops.warmup { 0 } else { due.min(if light { data::LIGHT_CAP } else { WARMUP_CAP }) + fresh };
        let count = |n: usize, one: &str, many: &str| if n == 1 { t(one) } else { t(many).replace("{n}", &n.to_string()) };
        let (title, new_txt, use_txt, minutes) = match (&unit_rev, &lesson) {
            _ if light => (t("Reviews only today"), t("skipped today"), t("skipped today"), 0),
            (Some((_, ut)), _) => (t("Unit review · {x}").replace("{x}", ut), t("the whole unit"), t("build and say"), 10),
            (None, Some(l)) if l.kind == "script" => (l.title.get(&s.ui), t("new letters"), t("read signs"), l.minutes),
            (None, Some(l)) => (l.title.get(&s.ui), count(l.phrases as usize, "1 phrase", "{n} phrases"), t("1 chat"), l.minutes),
            (None, None) => (t("Every lesson is done"), t("all done"), t("reviews keep it fresh"), 0),
        };
        let rev_txt = if stops.warmup { t("done") } else { count(reviews, "1 word", "{n} words") };
        let new_txt = if stops.lesson { t("done") } else { new_txt };
        let use_txt = if stops.lesson { t("done") } else { use_txt };
        let minutes = if stops.lesson { 0 } else { minutes } + reviews.div_ceil(6) as u32;
        let part = |name: String, txt: String, ok: bool| view! { <span class="pt" class:ok=ok><b>{name}</b><em>{txt}</em></span> };
        let started = stops.warmup || stops.lesson;
        let ride = move |_| {
            ctx.flow.set(true);
            ctx.view.set(ride_on(ctx));
        };
        let session = view! {
            <div class="sess" class:done=done>
                <p class="eyebrow">{if done { t("Today's session") } else { t("Today's session · {n} min").replace("{n}", &minutes.max(1).to_string()) }}</p>
                <h2 class="t">{if done { t("Session done. See you tomorrow") } else { title }}</h2>
                <div class="parts">
                    {part(t("Review"), rev_txt, stops.warmup)}
                    {part(t("New"), new_txt, stops.lesson)}
                    {part(t("Use"), use_txt, stops.lesson)}
                </div>
                {if done {
                    view! { <button class="btn ghost" on:click=move |_| ctx.view.set(View::Play)>{t("Practice more")}{icon("arrow")}</button> }.into_any()
                } else {
                    view! {
                        <button class="btn" on:click=ride>{if started { t("Continue") } else { t("Start") }}{icon("arrow")}</button>
                        {(!stops.warmup && due > 0).then(|| view! {
                            <button class="qlink" on:click=move |_| { ctx.flow.set(false); ctx.view.set(View::Quick) }>{t("Short on time? 3-minute reviews")}</button>
                        })}
                    }.into_any()
                }}
            </div>
        };

        let checkpoint = checkpoint_due(&s, day).then(|| {
            let st = next.map_or(4, |a| a.level as u32 + 1);
            view! {
                <button class="row" on:click=move |_| ctx.view.set(View::Checkpoint(st.to_string()))>
                    <span class="ic">{icon("flag")}</span>
                    <span class="tx"><b>{t("Monthly checkpoint")}</b><span>{t("A real-life task to see how far you've come")}</span></span>{icon("next")}
                </button>
            }
        });

        view! {
            <section class="today" aria-label=t("Today")>
                <div class="toprow">
                    <LangSwitch/>
                    <div class="end"><Streak/><ProfileButton/></div>
                </div>
                <div class="sky" aria-hidden="true" inner_html=crate::sky::svg(c, tod)></div>
                <div class="body">
                    <p class="when">{when}</p>
                    <h1 class="t">{head}</h1>
                    {unit_line}
                    {move || erased.get().then(|| view! {
                        <div class="notice erased" role="status">
                            <h2 class="t">{t("Progress erased")}</h2>
                            <p class="mn">{t("A fresh start. Your settings are kept.")}</p>
                            <button class="btn" on:click=move |_| erased.set(false)>{t("Got it")}</button>
                        </div>
                    })}
                    {session}
                    <Notices/>
                    {checkpoint}
                </div>
                {week_card(&s, &levels, deck.get().get().and_then(|r| r.ok()), day)}
            </section>
        }
        .into_any()
    }
}

/// The weekly recap: this week's XP day by day, with the lessons, new words, reviews and time behind it.
fn week_card(s: &Saved, levels: &[Level], deck: Option<Arc<Vec<data::CardInfo>>>, day: chrono::NaiveDate) -> impl IntoView {
    let monday = day - chrono::Duration::days(day.weekday().num_days_from_monday() as i64);
    let days: Vec<chrono::NaiveDate> = (0..7).map(|i| monday + chrono::Duration::days(i)).collect();
    let xp: Vec<u32> = days.iter().map(|d| s.progress.xp.log.get(d).copied().unwrap_or(0)).collect();
    let in_week = |d: &chrono::NaiveDate| *d >= monday && *d <= day;
    let lessons: Vec<&String> = s.done.iter().filter(|(id, d)| in_week(d) && data::card_lang(id) == s.lang).map(|(id, _)| id).collect();
    let words = deck.map_or(0, |d| d.iter().filter(|c| lessons.contains(&&c.home) && s.cards.iter().any(|x| x.id == c.id)).count());
    let reviews: u32 = s.log.iter().filter(|(d, _)| in_week(d)).map(|(_, (n, _))| *n).sum();
    let lesson_min: u32 =
        levels.iter().flat_map(|l| &l.units).flat_map(|u| &u.lessons).filter(|x| lessons.contains(&&x.id)).map(|x| x.minutes).sum();
    let minutes = lesson_min + reviews.div_ceil(6);
    let total: u32 = xp.iter().sum();
    let top = xp.iter().copied().max().unwrap_or(0).max(1);
    let names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let bars = days
        .iter()
        .zip(&xp)
        .enumerate()
        .map(|(i, (d, x))| {
            let h = if *x == 0 { 4.0 } else { 8.0 + 56.0 * *x as f64 / top as f64 };
            let cls = if *d == day {
                "bar now"
            } else if *d > day {
                "bar later"
            } else {
                "bar"
            };
            view! {
                <li class=cls title=format!("{} XP", x)>
                    <span class="v">{(*x > 0).then(|| x.to_string())}</span>
                    <span class="b" style=format!("height: {h:.0}px")></span>
                    <span class="d">{t(names[i])}</span>
                </li>
            }
        })
        .collect_view();
    let stat = |n: String, label: String| view! { <div class="ws"><b>{n}</b><span>{label}</span></div> };
    view! {
        <div class="week" aria-label=t("This week")>
            <div class="wk-head">
                <p class="eyebrow">{t("This week")}</p>
                <p class="wk-xp"><b>{total}</b>" XP"</p>
            </div>
            <ol class="wk-bars" aria-hidden="true">{bars}</ol>
            <div class="wk-stats">
                {stat(lessons.len().to_string(), t("lessons"))}
                {stat(words.to_string(), t("new words"))}
                {stat(reviews.to_string(), t("cards reviewed"))}
                {stat(t("{n} min").replace("{n}", &minutes.to_string()), t("about, studying"))}
            </div>
        </div>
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
        // "N5.3" from "N5.3.0"
        let unit_key = unit.lessons.first().and_then(|l| l.id.rsplit_once('.')).map(|x| x.0.to_string()).unwrap_or_default();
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
        // the page is drawn zoomed (text size), so a CSS pixel inside it is wider than the window's
        let vw = vw / crate::data::page_zoom(s.text);
        let width = (if wide { vw - 248.0 - 48.0 } else { vw.min(520.0) }).max(300.0);
        let next_bar = first_open.map(|k| {
            let l = unit.lessons[k].clone();
            let id = l.id.clone();
            let goal = l.goal.get(&s.ui);
            let scene = l.scene.get(&s.ui);
            view! {
                <button class="upnext" on:click=move |_| ctx.view.set(View::Lesson(id.clone()))>
                    <span class="row1"><span class="eyebrow">{t("Up next · Lesson {n}").replace("{n}", &(k + 1).to_string())}</span><span class="tag">{t("{n} min").replace("{n}", &l.minutes.to_string())}</span></span>
                    <b class="t">{l.title.get(&s.ui)}</b>
                    {(!goal.is_empty()).then(|| view! { <span class="goal">{goal}</span> })}
                    <span class="meta">
                        <span class="tag">{lesson_meta(&l)}</span>
                        {(!scene.is_empty()).then(|| view! { <span class="tag">{t("Scene: {x}").replace("{x}", &scene)}</span> })}
                    </span>
                    <span class="btn">{t("Start lesson")}{icon("arrow")}</span>
                </button>
            }
        });
        // every stop in order with what it is for, then the unit's story and its checkpoint
        let stops = {
            let ui_lang = s.ui.clone();
            let rows = unit.lessons.iter().enumerate().map(|(k, l)| {
                let st = states[k];
                let id = l.id.clone();
                let goal = l.goal.get(&ui_lang);
                view! {
                    <button class="st10" class:fin={st == State::Done} class:now={st == State::Now} on:click=move |_| ctx.view.set(View::Lesson(id.clone()))>
                        <span class="sd">{if st == State::Done { icon("check").into_any() } else { (k + 1).to_string().into_any() }}</span>
                        <span class="tx"><span class="nm">{l.title.get(&ui_lang)}</span>{(!goal.is_empty()).then(|| view! { <span class="sub">{goal}</span> })}</span>
                        <span class="kind">{if st == State::Now { t("Now") } else { String::new() }}</span>
                    </button>
                }
            }).collect_view();
            let story = unit.lessons.iter().find_map(|l| l.story.clone().map(|sid| (sid, s.done.contains_key(&l.id))));
            let story_row = story.map(|(sid, open)| view! {
                <button class="st10 extra" class:lock=!open disabled=!open on:click=move |_| ctx.view.set(View::Story(sid.clone()))>
                    <span class="sd">{icon("read")}</span>
                    <span class="tx"><span class="nm">{t("Story")}</span><span class="sub">{t("Read a short story with this unit's words")}</span></span>
                    <span class="kind">{if open { t("Open") } else { String::new() }}</span>
                </button>
            });
            let key = format!("unit:{}", unit_key.clone());
            let all_done = done_n == total;
            let stamped = s.passed.contains_key(&key);
            view! {
                <div class="stops10" aria-label=t("Stops in this unit")>
                    {rows}
                    {story_row}
                    <button class="st10 extra" class:lock=!all_done disabled=!all_done on:click=move |_| ctx.view.set(View::Game(key.clone()))>
                        <span class="sd" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 3.500l2.600 5.300 5.800.800-4.200 4.100 1 5.800L12 16.800 6.800 19.500l1-5.800L3.600 9.600l5.800-.800z"/></svg></span>
                        <span class="tx"><span class="nm">{t("Unit review")}</span><span class="sub">{t("Build and say the whole unit, for its stamp on the map")}</span></span>
                        <span class="kind">{if stamped { t("Stamped") } else if all_done { t("Open") } else { t("{n} of {m} stops").replace("{n}", &done_n.to_string()).replace("{m}", &total.to_string()) }}</span>
                    </button>
                </div>
            }
        };

        view! {
            <section class="learn" aria-label=t("Learn")>
                <div class="top toprow">
                    <button class="chip round back" aria-label=t("Back") on:click=move |_| ctx.view.set(View::Today)>{icon("prev")}</button>
                    <h1 class="t">{t("Map")}</h1>
                    <div class="end phone-only"><LangSwitch compact=true/><ProfileButton/></div>
                    <div class="levels" role="group" aria-label=t("Level")>{chips}</div>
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
                        <h2 class="t">{unit.title.get(&s.ui)}{s.passed.contains_key(&format!("unit:{unit_key}")).then(|| view! { <span class="useal jp" title=t("Unit stamped")>{if s.lang == "ko" { "完" } else { "済" }}</span> })}</h2>
                        <div class="bar">
                            <div aria-hidden="true"><div style=format!("width: {}%", done_n * 100 / total.max(1))></div></div>
                            <span>{t("{n} of {m} stops").replace("{n}", &done_n.to_string()).replace("{m}", &total.to_string())}</span>
                            <div class="unit-nav">
                                <button aria-label=t("Previous unit") disabled=prev.is_none() on:click=move |_| sel.set(prev)>{icon("prev")}</button>
                                <button aria-label=t("Next unit") disabled=next.is_none() on:click=move |_| sel.set(next)>{icon("next")}</button>
                            </div>
                        </div>
                    </div>
                </div>
                <RailMap unit=unit.clone() states=states.clone() lang=s.lang.clone() ui=s.ui.clone() width=width wide=wide on_open=open/>
                {next_bar}
                {stops}
            </section>
        }
        .into_any()
    }
}

// ---------------- the monthly checkpoint ----------------

/// A real-life reading or listening task for the stage the learner is on.
#[component]
pub fn Checkpoint(id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let all = load::<Vec<data::Checkpoint>>(format!("assets/content/{lang}/checkpoints.json"));
    let stage: u32 = id.parse().unwrap_or(1);
    on_cleanup(audio::hush);
    move || {
        let list = match all.get() {
            Some(Ok(l)) => l,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        // a task of this stage not passed yet, else an earlier one, else any of this stage again
        let passed = ctx.saved.with_untracked(|s| s.passed.clone());
        let task = list
            .iter()
            .find(|c| c.st == stage && !passed.contains_key(&c.id))
            .or_else(|| list.iter().rev().find(|c| c.st < stage && !passed.contains_key(&c.id)))
            .or_else(|| list.iter().find(|c| c.st == stage))
            .or(list.first())
            .cloned();
        match task {
            Some(task) => view! { <Task task=Arc::new(task)/> }.into_any(),
            None => failed("no checkpoint"),
        }
    }
}

#[component]
fn Task(task: Arc<data::Checkpoint>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let ui = ctx.saved.with_untracked(|s| s.ui.clone());
    let pos = RwSignal::new(0usize);
    let score = RwSignal::new(0u32);
    let n = task.qs.len();
    let listen = task.kind == "listen";
    let next = Callback::new(move |right: bool| {
        score.update(|s| *s += right as u32);
        pos.update(|p| *p += 1);
    });
    let close = Callback::new(move |_| ctx.view.set(View::Today));
    let body = move || {
        let i = pos.get();
        let Some(q) = task.qs.get(i) else {
            let id = task.id.clone();
            ctx.saved.update(|s| {
                s.passed.insert(id, today());
            });
            return view! {
                <div class="step finish">
                    <div class="stamp" aria-hidden="true">{icon("flag")}</div>
                    <h1 class="t">{t("Checkpoint reached")}</h1>
                    <p class="mn center">{task.title.get(&ui)}</p>
                    <ul class="gains"><li><b>{format!("{}/{n}", score.get_untracked())}</b><span>{t("right")}</span></li></ul>
                    <button class="btn" on:click=move |_| ctx.view.set(View::Today)>{t("Back to Today")}{icon("arrow")}</button>
                </div>
            }
            .into_any();
        };
        let whole: String = task.lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" ");
        // a reading task shows its text; a listening task is heard, and the text stays hidden
        let material = if listen {
            view! { <div class="hear"><Say text=whole big=true auto={i == 0}/></div> }.into_any()
        } else {
            view! { <div class="signs">{task.lines.iter().map(|l| view! { <p class="jp">{l.0.clone()}</p> }).collect_view()}</div> }
                .into_any()
        };
        let options: Vec<String> = q.a.iter().map(|a| a.get(&ui)).collect();
        let answer = options.get(q.ok).cloned().unwrap_or_default();
        view! {
            <div class="step">
                <p class="eyebrow"><span class="dot"></span>{t("Monthly checkpoint")}" · "{task.title.get(&ui)}</p>
                <p class="setting">{task.intro.get(&ui)}</p>
                {material}
                <h2 class="t ask">{q.q.get(&ui)}</h2>
                <Choice options=options answer=answer on_done=next/>
            </div>
        }
        .into_any()
    };
    view! {
        <section class="page lesson" aria-label=t("Monthly checkpoint")>
            <TopBar done=pos.into() total=n.max(1) on_close=close/>
            {body}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn a_checkpoint_comes_once_at_the_start_of_a_month_to_someone_who_studied() {
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        let mut s = Saved::default();
        assert!(!checkpoint_due(&s, d(12, 2)));
        for day in 1..=5 {
            s.progress.xp.log.insert(d(11, day), 100);
            s.done.insert(format!("N5.0.{day}"), d(11, day));
        }
        assert!(checkpoint_due(&s, d(12, 2)));
        assert!(!checkpoint_due(&s, d(12, 11))); // too late in the month
        assert!(!checkpoint_due(&s, d(11, 6))); // October had no study days
        s.passed.insert("ja1a".into(), d(12, 2));
        assert!(!checkpoint_due(&s, d(12, 3))); // never twice in a month
    }
}

/// The end of today's ride (Beta 14): what was learned, what was reviewed, and what is due tomorrow.
/// The end of today's session (Beta 17): what was learned and refreshed, what is due tomorrow, and how strong
/// the lesson's phrases are now (`lines`: text and dots). More practice is offered, never needed.
pub fn day_summary(ctx: Ctx, lines: Vec<(String, u8)>) -> impl IntoView {
    ctx.flow.set(false);
    let s = ctx.saved.get_untracked();
    let day = today();
    let reviewed = s.log.get(&day).map_or(0, |x| x.0);
    let tomorrow = kotobu_core::dates::start_of_day(now_ms(), 2) - 1;
    let due = s.due(&s.lang, tomorrow).len();
    let streak = s.progress.streak.current(day);
    let lang = s.lang.clone();
    view! {
        <div class="step finish">
            <div class="stamp seal" aria-hidden="true"><span class="jp">{if lang == "ko" { "完" } else { "済" }}</span></div>
            <h1 class="t">{t("Session done")}</h1>
            {(streak > 0).then(|| view! { <p class="mn center">{flame(true, false)}" "{if streak == 1 { t("1 day in a row") } else { t("{n} days in a row").replace("{n}", &streak.to_string()) }}</p> })}
            <ul class="stats">
                <li><b>{lines.len()}</b><span>{t("new phrases")}</span></li>
                <li><b>{reviewed}</b><span>{t("refreshed")}</span></li>
                <li><b>{due.min(WARMUP_CAP)}</b><span>{t("due tomorrow")}</span></li>
            </ul>
            {(!lines.is_empty()).then(|| view! {
                <div class="panel">{lines.into_iter().map(|(text, n)| view! {
                    <div class="mrow"><b class="jp" lang=lang.clone()>{text}</b><crate::ui::Dots n=n/></div>
                }).collect_view()}</div>
            })}
            <button class="row" on:click=move |_| ctx.view.set(View::Play)>
                <span class="ic">{icon("play")}</span>
                <span class="tx"><b>{t("Want more? Practice")}</b><span>{t("Optional: games, stories and cards with your words")}</span></span>{icon("next")}
            </button>
            <button class="btn" on:click=move |_| ctx.view.set(View::Today)>{t("Done")}{icon("arrow")}</button>
        </div>
    }
}

#[component]
pub fn DayDone() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! { <section class="page lesson" aria-label=t("Today's session")>{day_summary(ctx, vec![])}</section> }
}
