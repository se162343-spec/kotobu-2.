//! The screens with the journey on them: Today, Learn, and the monthly checkpoint.
use std::sync::Arc;

use chrono::{Datelike, Local};
use kotobu_core::path::BONUS_XP;
use leptos::prelude::*;

use crate::audio;
use crate::data::{self, next_stop, now_ms, sky_of, t, today, Art, At, LessonRef, Level, Saved, StoryRef};
use crate::icons::{flame, icon};
use crate::map::{RailMap, State};
use crate::profile::{just_erased, skipped_day, Notices};
use crate::read::{load_stories, next_story};
use crate::review::{discover_picks, load_deck, WARMUP_CAP};
use crate::ui::{failed, load, loading, Choice, Say, TopBar};
use crate::{Ctx, View};

/// On today's ride: the next stop not done yet (Discover, then the lesson, then Use it), else the day's summary.
pub fn ride_on(ctx: Ctx) -> View {
    let s = ctx.saved.get_untracked();
    let stops = s.stops(today());
    if !stops.warmup {
        return View::Session(true);
    }
    if !stops.lesson {
        if let Some(at) = ctx
            .levels
            .get_untracked()
            .and_then(|lv| next_stop(&lv, &s.done).map(|at| lv[at.level].units[at.unit].lessons[at.lesson].id.clone()))
        {
            return View::Lesson(at);
        }
    }
    if !stops.use_it {
        return ctx.use_it.get_untracked().unwrap_or(View::Game("quiz".into()));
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
    let art = expect_context::<StoredValue<Art>>();
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    let stories = RwSignal::new(load_stories(&lang.get_untracked()));
    let deck = RwSignal::new(load_deck(&lang.get_untracked()));
    let erased = RwSignal::new(just_erased());
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            stories.set(load_stories(&l));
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
    // Beta 16: too many cards waiting makes today a light day (decided once a day)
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
        let flags = [stops.warmup, stops.lesson, stops.use_it];
        let now = flags.iter().position(|d| !d);
        let left = flags.iter().filter(|d| !**d).count();
        let tod = sky_of(&s);
        let late = Local::now().format("%H").to_string().parse::<u32>().is_ok_and(|h| !(5..17).contains(&h));
        let wd =
            t(["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
                [day.weekday().num_days_from_monday() as usize]);
        let when = format!("{wd} · {}", t(data::time_of_day()));
        let head = match (left, late) {
            (0, _) => t("All three stops done"),
            (1, false) => t("One stop left today"),
            (1, true) => t("One stop left tonight"),
            (2, false) => t("Two stops left today"),
            (2, true) => t("Two stops left tonight"),
            (_, false) => t("Three stops today"),
            (_, true) => t("Three stops tonight"),
        };
        let c = city(&s.lang);
        let train = format!("assets/scenery/{c}-train-{tod}.webp");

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
            // a brand-new learner has nothing to discover: the stop is skipped, not ticked
            let inner = if i == 0 && flags[0] && s.cards.is_empty() {
                "–".into_any()
            } else if flags[i] {
                icon("check").into_any()
            } else {
                (i + 1).into_any()
            };
            view! { <span class=format!("stop s{i} {cls}")>{inner}</span> }
        };
        let labels = [t("Discover"), t("Lesson"), t("Use it")];
        let lab =
            |i: usize| view! { <span class=format!("lab l{i}{}", if now == Some(i) { " on" } else { "" })>{labels[i].clone()}</span> };
        let aria = labels
            .iter()
            .zip(flags)
            .map(|(l, d)| format!("{l}: {}", if d { t("done") } else { t("to do") }))
            .collect::<Vec<_>>()
            .join(", ");

        // stop 1: Discover (due reviews, then up to 5 new useful words)
        let next = next_stop(&levels, &s.done);
        let due = s.due(&s.lang, now_ms()).len().min(if light { data::LIGHT_CAP } else { WARMUP_CAP });
        let lesson_id = next.map(|at| levels[at.level].units[at.unit].lessons[at.lesson].id.clone());
        let fresh =
            if light { 0 } else { deck.get().get().and_then(|r| r.ok()).map_or(0, |d| discover_picks(&s, &d, lesson_id.as_deref()).len()) };
        let ride = move |_| {
            ctx.flow.set(true);
            ctx.view.set(ride_on(ctx));
        };
        let disc_head = match (due, fresh) {
            (0, 0) => t("Nothing new today"),
            (0, n) => {
                if n == 1 {
                    t("1 new word")
                } else {
                    t("{n} new words").replace("{n}", &n.to_string())
                }
            }
            (r, 0) => {
                if r == 1 {
                    t("1 card to review")
                } else {
                    t("{n} cards to review").replace("{n}", &r.to_string())
                }
            }
            (r, n) => t("{r} reviews · {n} new words").replace("{r}", &r.to_string()).replace("{n}", &n.to_string()),
        };
        let warm_card = view! {
            <div class="lesson-card review-card">
                <div class="txt">
                    <p class="eyebrow"><span class="dot"></span>{t("Stop 1 · Discover")}</p>
                    <h2 class="t">{disc_head}</h2>
                    <p class="meta">{t("Then the lesson and Use it, one after another · about {n} min").replace("{n}", &((due + fresh * 2) / 6 + 1).to_string())}</p>
                </div>
                <div class="go"><button class="btn" on:click=ride>{t("Start today's ride")}{icon("arrow")}</button></div>
            </div>
        };

        // stop 2: the lesson (on a light day the cards take its place, and it waits for tomorrow)
        let lesson_card = match next {
            Some(at) if light && !stops.lesson => {
                let l = levels[at.level].units[at.unit].lessons[at.lesson].clone();
                let id = l.id.clone();
                let waiting = s.due(&s.lang, now_ms()).len();
                view! {
                    <div class="lesson-card light-day">
                        <div class="txt">
                            <p class="eyebrow"><span class="dot"></span>{t("Light day")}</p>
                            <h2 class="t">{t("{n} cards are waiting, so no new lesson today").replace("{n}", &waiting.to_string())}</h2>
                            <p class="meta">{t("Clearing them first keeps what you know from slipping. Your streak is safe, and {x} is back tomorrow.").replace("{x}", &l.title.get(&s.ui))}</p>
                        </div>
                        <div class="go">
                            <button class="btn ghost" on:click=move |_| { ctx.flow.set(false); ctx.view.set(View::Lesson(id.clone())) }>{t("Do the lesson anyway")}</button>
                        </div>
                    </div>
                }
                .into_any()
            }
            Some(at) => {
                let l = levels[at.level].units[at.unit].lessons[at.lesson].clone();
                let id = l.id.clone();
                let lm = art.with_value(|a| a.landmark(&s.lang, at.unit));
                let again = stops.lesson;
                view! {
                    <div class="lesson-card">
                        <div class="art" aria-hidden="true" inner_html=lm></div>
                        <div class="txt">
                            <p class="eyebrow"><span class="dot"></span>{format!("{} · {}", eyebrow(&levels, at), t("Stop {n}").replace("{n}", &(at.lesson + 1).to_string()))}</p>
                            <h2 class="t">{l.title.get(&s.ui)}</h2>
                            <p class="meta">{lesson_meta(&l)}</p>
                        </div>
                        <div class="go">
                            <button class=if again { "btn ghost" } else { "btn" } on:click=move |_| { ctx.flow.set(!again); ctx.view.set(View::Lesson(id.clone())) }>
                                {if again { t("Ride one more stop") } else { t("Board the train") }}{icon("arrow")}
                            </button>
                        </div>
                    </div>
                }
                .into_any()
            }
            None => view! {
                <div class="lesson-card"><div class="txt" style="padding-bottom: 20px">
                    <h2 class="t">{t("You've reached the end of the line")}</h2>
                    <p class="meta">{t("Every lesson is done. Reviews keep it all fresh.")}</p>
                </div></div>
            }
            .into_any(),
        };

        // stop 3, Beta 16: Use it with a reason. A story made of words you know, or the game for this week's
        // weakest skill on words due soon; on a light day, a round on the cards that slipped.
        let story: Option<StoryRef> = stories.get().get().and_then(|r| r.ok()).and_then(|l| next_story(&l, &s));
        let weak = s.weakest_skill(day);
        let use_row = {
            let done = stops.use_it;
            let game = |k: usize| {
                let id = crate::play::game_for_skill(k);
                let g = crate::play::GAMES.iter().find(|g| g.0 == id).copied().unwrap_or(crate::play::GAMES[5]);
                (
                    t("A game: {x}").replace("{x}", &crate::play::game_name(&g, &s.lang)),
                    t("Picked for you: {x} needs the most work this week").replace("{x}", &data::skill_name(k)),
                    View::Game(id.into()),
                    "play",
                )
            };
            let (title, sub, target, ic) = match (&story, weak) {
                _ if light && s.missed.len() >= 4 => {
                    (t("A catch-up round"), t("On the cards that slipped today"), View::Game("catchup".into()), "review")
                }
                (Some(st), None | Some(1) | Some(3)) => (
                    t("A story: {x}").replace("{x}", &st.te.get(&s.ui)),
                    if weak == Some(3) {
                        t("Made from words you know. Read it out loud: speaking needs the most work this week")
                    } else {
                        t("Made from words you know")
                    },
                    View::Story(st.id.clone()),
                    "book",
                ),
                (_, Some(k)) => game(k),
                (None, None) => (t("A quick game"), t("On the words due soon"), View::Game("quiz".into()), "play"),
            };
            ctx.use_it.set(Some(target.clone()));
            view! {
                <button class="row" class:now=now == Some(2) on:click=move |_| { ctx.flow.set(!done); ctx.view.set(target.clone()) }>
                    <span class="ic">{icon(ic)}</span>
                    <span class="tx"><b>{t("Stop 3 · Use it")}" · "{title}</b><span>{sub}</span></span>
                    {if done { view! { <span class="xp ok">{icon("check")}</span> }.into_any() } else { view! { <span class="xp">{format!("+{BONUS_XP} XP")}</span> }.into_any() }}
                </button>
            }
        };

        // Beta 16: a finished unit not yet reviewed
        let unit_row = unit_to_review(&levels, &s).map(|(key, title)| {
            view! {
                <button class="row unitrev" on:click=move |_| ctx.view.set(View::Game(format!("unit:{key}")))>
                    <span class="ic">{icon("flag")}</span>
                    <span class="tx"><b>{t("Unit review · {x}").replace("{x}", &title)}</b><span>{t("Ten minutes of building and saying the whole unit, then its stamp on the map")}</span></span>
                    {icon("next")}
                </button>
            }
        });

        // Beta 16: the four skills this week; the weakest one is the one the ride leans on
        let skills = {
            let w = s.skill_week(day);
            w.iter().any(|x| x.1 > 0).then(|| {
                view! {
                    <div class="skills" aria-label=t("Your skills this week")>
                        <p class="eyebrow">{t("Your skills this week")}</p>
                        {(0..4).map(|k| {
                            let (r, a) = w[k];
                            // a skill with hardly any answers shows no score yet (it is what the ride leans on)
                            let pct = if a < 3 { 0 } else { r * 100 / a };
                            view! {
                                <div class="sk" class:lo={weak == Some(k)}>
                                    <span>{data::skill_name(k)}</span>
                                    <span class="b"><i style=format!("width: {pct}%")></i></span>
                                    <span class="n">{if a < 3 { t("few") } else { format!("{pct}%") }}</span>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }
            })
        };

        let catchup = (s.missed.len() >= 8).then(|| view! {
            <button class="row" on:click=move |_| ctx.view.set(View::Game("catchup".into()))>
                <span class="ic">{icon("review")}</span>
                <span class="tx"><b>{t("Catch-up")}</b><span>{t("A short round on the {n} cards that keep slipping").replace("{n}", &s.missed.len().to_string())}</span></span>{icon("next")}
            </button>
        });
        let checkpoint = checkpoint_due(&s, day).then(|| {
            let st = next.map_or(4, |a| a.level as u32 + 1);
            view! {
                <button class="row" on:click=move |_| ctx.view.set(View::Checkpoint(st.to_string()))>
                    <span class="ic">{icon("flag")}</span>
                    <span class="tx"><b>{t("Monthly checkpoint")}</b><span>{t("A real-life task to see how far you've come")}</span></span>{icon("next")}
                </button>
            }
        });
        let later = next.map(|at| {
            let unit = &levels[at.level].units[at.unit];
            let items = unit.lessons.iter().enumerate().skip(at.lesson + 1).take(3).map(|(k, x)| view! {
                <li><span class="tile">{k + 1}</span><span class="tx"><b>{x.title.get(&s.ui)}</b><span>{t("Stop {n}").replace("{n}", &(k + 1).to_string())}" · "{x.minutes}" min"</span></span></li>
            }).collect_view();
            view! { <div class="later pc-only"><p class="eyebrow">{t("Later on this line")}" · "{unit.title.get(&s.ui)}</p><ul>{items}</ul></div> }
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
                    <div class="stops" role="img" aria-label=aria>
                        <div class="rail"></div>
                        <div class="ties"></div>
                        <div class="fill" style=format!("width: {fill}")></div>
                        <img class="mini" src=train alt="" style=format!("left: {mini}")/>
                        {stop(0)}{stop(1)}{stop(2)}
                        {lab(0)}{lab(1)}{lab(2)}
                    </div>
                    {move || erased.get().then(|| view! {
                        <div class="notice erased" role="status">
                            <h2 class="t">{t("Progress erased")}</h2>
                            <p class="mn">{t("A fresh start. Your settings are kept.")}</p>
                            <button class="btn" on:click=move |_| erased.set(false)>{t("Got it")}</button>
                        </div>
                    })}
                    <Notices/>
                    {(now == Some(0)).then_some(warm_card)}
                    {lesson_card}
                    {use_row}
                    {unit_row}
                    {skills}
                    {catchup}
                    {checkpoint}
                    {later}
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
                    <h1 class="t">{t("Learn")}</h1>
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
#[component]
pub fn DayDone() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    ctx.flow.set(false);
    let s = ctx.saved.get_untracked();
    let day = today();
    let words = s.disc_today();
    let hard = words.iter().filter(|(_, h)| *h).count();
    let lessons = s.done.iter().filter(|(id, d)| **d == day && data::card_lang(id) == s.lang).count();
    let reviewed = s.log.get(&day).map_or(0, |x| x.0);
    let tomorrow = kotobu_core::dates::start_of_day(now_ms(), 2) - 1;
    let due = s.due(&s.lang, tomorrow).len();
    let streak = s.progress.streak.current(day);
    view! {
        <section class="page lesson" aria-label=t("Today's ride")>
            <div class="step finish">
                <div class="stamp ring" aria-hidden="true"><svg viewBox="0 0 88 88"><circle cx="44" cy="44" r="38" class="rg"/><path d="M28 45l11 11 21-23" class="ck"/></svg></div>
                <h1 class="t">{t("Today's ride is done")}</h1>
                <p class="mn center">{t("Discover, Lesson and Use it, all three stops.")}</p>
                <ul class="stats">
                    <li><b>{words.len()}</b><span>{t("new words")}</span></li>
                    <li><b>{reviewed}</b><span>{t("cards reviewed")}</span></li>
                    <li><b>{due.min(WARMUP_CAP)}</b><span>{t("due tomorrow")}</span></li>
                </ul>
                <ul class="gains">
                    {(lessons > 0).then(|| view! { <li><b>{lessons}</b><span>{if lessons == 1 { t("lesson finished") } else { t("lessons finished") }}</span></li> })}
                    {(hard > 0).then(|| view! { <li><b>{hard}</b><span>{t("tricky words got extra practice today")}</span></li> })}
                    {(due > WARMUP_CAP).then(|| view! { <li><b>{due - WARMUP_CAP}</b><span>{t("more wait for the day after, so no day gets too long")}</span></li> })}
                    {(streak > 0).then(|| view! { <li><b>{streak}</b><span>{t("day streak")}</span></li> })}
                </ul>
                <button class="btn" on:click=move |_| ctx.view.set(View::Today)>{t("Back to Today")}{icon("arrow")}</button>
            </div>
        </section>
    }
}
