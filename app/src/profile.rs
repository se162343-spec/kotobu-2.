//! Profile and everything behind it: progress, streak, rewards, library, settings, backup, and the Start screen.
use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use kotobu_core::path::{level_xp, FREEZE_COST, REVIVE_COST, TITLE_XP};
use kotobu_core::scheduler::{Card, MASTERED_LEVEL};
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::data::{card_lang, now_ms, t, today, CardInfo, KanjiInfo, Level, Saved, Strokes, Tr};
use crate::draw::{strokes_of, Board};
use crate::icons::{flame, icon, AVATARS};
use crate::review::load_deck;
use crate::ui::{failed, load, loading, shuffled, sound_of, Choice, Say};
use crate::{Ctx, View};

pub const VERSION: &str = "2.0 beta 18";
/// Lessons skipped on the Start screen carry this date, so they never count as study days.
pub fn skipped_day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()
}

#[wasm_bindgen(inline_js = r#"
export async function save_file(name, text) {
  const t = window.__TAURI_INTERNALS__;
  if (t) return await t.invoke('save_backup', { name, text });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
  a.download = name; a.click();
  return name;
}
export function pick_file() {
  return new Promise(ok => {
    const i = document.createElement('input');
    i.type = 'file'; i.accept = '.json,application/json';
    i.onchange = () => { const f = i.files[0]; if (!f) return ok(''); const r = new FileReader(); r.onload = () => ok(String(r.result)); r.onerror = () => ok(''); r.readAsText(f); };
    i.oncancel = () => ok('');
    i.click();
  });
}
export function pick_photo() {
  // a JPG or PNG from the device, cut to a centred square and shrunk to 256 px so it stays small
  return new Promise(ok => {
    const i = document.createElement('input');
    i.type = 'file'; i.accept = 'image/png,image/jpeg';
    i.onchange = () => {
      const f = i.files[0]; if (!f) return ok('');
      const img = new Image();
      img.onload = () => {
        const n = 256, c = document.createElement('canvas'); c.width = n; c.height = n;
        const s = Math.min(img.naturalWidth, img.naturalHeight);
        const g = c.getContext('2d'); g.imageSmoothingQuality = 'high';
        g.drawImage(img, (img.naturalWidth - s) / 2, (img.naturalHeight - s) / 2, s, s, 0, 0, n, n);
        URL.revokeObjectURL(img.src);
        ok(c.toDataURL('image/jpeg', 0.86));
      };
      img.onerror = () => ok('');
      img.src = URL.createObjectURL(f);
    };
    i.oncancel = () => ok('');
    i.click();
  });
}
export function set_reminder(time, title, body) {
  const t = window.__TAURI_INTERNALS__;
  if (t) t.invoke('set_reminder', { time, title, body }).catch(() => {});
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn save_file(name: String, text: String) -> Result<JsValue, JsValue>;
    async fn pick_file() -> JsValue;
    async fn pick_photo() -> JsValue;
    pub fn set_reminder(time: &str, title: &str, body: &str);
}

/// Reminders exist only in the Android app (Windows has no scheduled notifications in Tauri yet).
pub fn can_remind() -> bool {
    web_sys::window().and_then(|w| w.navigator().user_agent().ok()).is_some_and(|ua| ua.contains("Android"))
}

/// Erase everything learned (settings stay), then start the app afresh so every screen shows it at once.
/// Beta 10 changed the progress in place: on Windows the screens only caught up after a restart.
fn erase_all(v: Saved) {
    let fresh = Saved {
        lang: v.lang.clone(),
        ui: v.ui.clone(),
        palette: v.palette.clone(),
        theme: v.theme.clone(),
        voice: v.voice.clone(),
        engine: v.engine.clone(),
        sfx: v.sfx,
        sfx_vol: v.sfx_vol,
        four: v.four,
        furigana: v.furigana,
        furi_new: v.furi_new,
        romaji: v.romaji,
        reminder: v.reminder.clone(),
        reminder_asked: v.reminder_asked,
        text: v.text,
        easy_read: v.easy_read,
        sky: v.sky.clone(),
        started: true,
        seen_version: v.seen_version.clone(),
        name: v.name.clone(),
        avatar: v.avatar.clone(),
        photo: v.photo.clone(),
        ..Saved::default()
    };
    fresh.save();
    let w = window();
    if let Ok(Some(st)) = w.local_storage() {
        // the games' best scores go too
        let n = st.length().unwrap_or(0);
        let keys: Vec<String> = (0..n).filter_map(|i| st.key(i).ok().flatten()).filter(|k| k.starts_with("kotobu.best.")).collect();
        for k in keys {
            let _ = st.remove_item(&k);
        }
    }
    if let Ok(Some(ss)) = w.session_storage() {
        let _ = ss.set_item("kotobu.erased", "1");
    }
    let loc = w.location();
    let _ = loc.set_hash("");
    let _ = loc.reload();
}

/// The Profile banner: the full living Today picture (back, train, front and overlays), cut to its skyline band
/// and never drawn bigger than its own pixels. Beta 10 blew up only the back layer, so it looked empty and soft.
fn banner_svg(city: &str, tod: &str) -> String {
    let band = if city == "seoul" { "0 380 1170 420" } else { "0 330 1170 420" };
    crate::sky::svg(city, tod).replacen("viewBox=\"0 0 1170 1260\"", &format!("viewBox=\"{band}\""), 1).replacen(
        "preserveAspectRatio=\"xMidYMin slice\"",
        "preserveAspectRatio=\"xMidYMid slice\"",
        1,
    )
}


pub fn apply_reminder(s: &Saved) {
    set_reminder(&s.reminder, &t("Your train is waiting"), &t("A few minutes today keeps your streak going."));
}

// ---------------- titles, seals, can-do ----------------

const TITLES: [[(&str, &str); 6]; 2] = [
    [("入門", "Novice"), ("見習い", "Apprentice"), ("熟練", "Adept"), ("師範", "Master"), ("名人", "Grandmaster"), ("伝説", "Legend")],
    [("새싹", "Sprout"), ("견습", "Apprentice"), ("숙련", "Adept"), ("사범", "Master"), ("명인", "Grandmaster"), ("전설", "Legend")],
];

pub fn title(s: &Saved) -> (&'static str, String) {
    let (jp, en) = TITLES[(s.lang == "ko") as usize][s.progress.xp.title().min(5)];
    (jp, t(en))
}

fn lessons_done(s: &Saved, lang: &str) -> usize {
    s.done.iter().filter(|(id, d)| card_lang(id) == lang && **d != skipped_day()).count()
}

fn mastered(s: &Saved) -> usize {
    s.cards.iter().filter(|c| c.srs.as_ref().is_some_and(|x| x.level >= MASTERED_LEVEL)).count()
}

/// The seal journal: (icon, name, how to earn it, earned, how far along as "n / m").
pub fn seals(s: &Saved) -> Vec<(&'static str, String, String, bool, String)> {
    let lessons = s.done.values().filter(|d| **d != skipped_day()).count();
    let best = s.progress.streak.best.max(s.progress.streak.count) as usize;
    let goals: [(&str, &str, &str, usize, usize); 14] = [
        ("learn", "First stop", "Finish your first lesson", lessons, 1),
        ("learn", "Regular rider", "Finish 25 lessons", lessons, 25),
        ("learn", "Line veteran", "Finish 100 lessons", lessons, 100),
        ("learn", "End of the line", "Finish 300 lessons", lessons, 300),
        ("flame", "Three in a row", "Keep a 3-day streak", best, 3),
        ("flame", "A full week", "Keep a 7-day streak", best, 7),
        ("flame", "A full month", "Keep a 30-day streak", best, 30),
        ("flame", "One hundred days", "Keep a 100-day streak", best, 100),
        ("review", "First fifty", "Collect 50 cards", s.cards.len(), 50),
        ("review", "Well known", "Know 100 cards well", mastered(s), 100),
        ("review", "Word hoard", "Know 1,000 cards well", mastered(s), 1000),
        ("read", "First story", "Read a story", s.read.len(), 1),
        ("read", "Bookworm", "Read 50 stories", s.read.len(), 50),
        ("play", "Game night", "Play 20 rounds of games", s.games as usize, 20),
    ];
    goals.iter().map(|&(ic, name, how, n, m)| (ic, t(name), t(how), n >= m, format!("{} / {m}", n.min(m)))).collect()
}

// ---------------- Profile ----------------

#[component]
fn Head(title: String, back: View) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <div class="head">
            <h1 class="t">{title}</h1>
            <button class="chip round" aria-label=t("Close") on:click=move |_| ctx.view.set(back.clone())>{icon("close")}</button>
        </div>
    }
}

#[component]
pub fn Profile() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let pick = RwSignal::new(false);
    move || {
        let s = ctx.saved.get();
        let xp = &s.progress.xp;
        let lv = xp.level();
        let (lo, hi) = (level_xp(lv), level_xp(lv + 1));
        let pct = (xp.total - lo) * 100 / (hi - lo).max(1);
        let (tj, te) = title(&s);
        let link = |v: View, ic: &'static str, name: String, sub: String| {
            view! {
                <button class="row" on:click=move |_| ctx.view.set(v.clone())>
                    <span class="ic">{icon(ic)}</span><span class="tx"><b>{name}</b><span>{sub}</span></span>{icon("next")}
                </button>
            }
        };
        let streak = s.progress.streak.current(today());
        let got = seals(&s).iter().filter(|x| x.3).count();
        let stops = s.done.values().filter(|d| **d != skipped_day()).count();
        let first = s.done.values().chain(s.log.keys()).filter(|d| **d != skipped_day()).min().copied().unwrap_or_else(today);
        let since = format!("{} {}", t(MONTHS[first.month0() as usize]), first.year());
        view! {
            <section class="page mepage" aria-label=t("Me")>
                <div class="head"><h1 class="t">{t("Me")}</h1><button class="chip round" aria-label=t("Settings") on:click=move |_| ctx.view.set(View::Settings)>{icon("settings")}</button></div>
                <div class="hero103">
                    <div class="banner" aria-hidden="true" inner_html=banner_svg(crate::screens::city(&s.lang), crate::data::sky_of(&s))></div>
                    <div class="top">
                        <button class="avatar" aria-label=t("Change picture") aria-expanded=move || pick.get().to_string() on:click=move |_| pick.update(|p| *p = !*p)>
                            <span class="ring" inner_html=crate::avatars::avatar_html(&s.photo, &s.avatar)></span>
                        </button>
                        <div class="tx">
                            <input class="name t" aria-label=t("Your name") placeholder=t("Add your name") prop:value=s.name.clone()
                                on:change=move |e| ctx.saved.update(|s| s.name = event_target_value(&e).trim().chars().take(24).collect())/>
                            <span>{if s.lang == "ko" { t("Riding the Korean line · since {m}") } else { t("Riding the Japanese line · since {m}") }.replace("{m}", &since)}</span>
                        </div>
                    </div>
                    <ul class="trio">
                        <li><b class:gold=true>{streak}</b><span>{t("day streak")}</span></li>
                        <li><b>{s.cards.len()}</b><span>{t("words learned")}</span></li>
                        <li><b>{stops}</b><span>{t("stops cleared")}</span></li>
                    </ul>
                </div>
                {move || pick.get().then(|| view! {
                    <div class="avpick" role="group" aria-label=t("Choose a picture")>
                        <button class="up" on:click=move |_| leptos::task::spawn_local(async move {
                            let url = pick_photo().await.as_string().unwrap_or_default();
                            if url.starts_with("data:image/") {
                                ctx.saved.update(|s| s.photo = url);
                                pick.set(false);
                            }
                        })>{icon("camera")}<span>{t("Your photo")}</span></button>
                        {AVATARS.iter().map(|a| {
                            let a = *a;
                            view! { <button aria-label=a.trim_start_matches("av-").to_string() aria-pressed=move || ctx.saved.with(|s| s.photo.is_empty() && (s.avatar == a || (a == "user" && s.avatar.is_empty()))).to_string()
                                on:click=move |_| { ctx.saved.update(|s| { s.photo.clear(); s.avatar = if a == "user" { String::new() } else { a.to_string() }; }); pick.set(false); }
                                inner_html=crate::avatars::avatar_svg(a)></button> }
                        }).collect_view()}
                    </div>
                })}
                <div class="rcard mestreak">
                    <div class="pagehead"><span><b class="t big">{streak}</b>" "<span class="lab">{t("day streak")}</span></span>
                    <span class="faint">{if s.progress.streak.freeze > 0 { t("Free pass ready this week") } else { t("1 free pass a week") }}</span></div>
                    {crate::home::week_strip(&s)}
                </div>
                <div class="megoal">
                    <p class="eyebrow">{t("Daily goal")}</p>
                    <div class="goal3">
                        {[(1u32, t("Relaxed"), t("1 lesson")), (2, t("Steady"), t("2 lessons")), (3, t("Serious"), t("3 lessons"))].into_iter().map(|(n, name, sub)| view! {
                            <button class="rcard" aria-pressed=(s.goal.clamp(1, 3) == n).to_string() on:click=move |_| ctx.saved.update(|s| s.goal = n)><b>{name}</b><span>{sub}</span></button>
                        }).collect_view()}
                    </div>
                </div>
                <div class="lvlrow">
                    <span class="jp">{tj}</span>
                    <div class="tx"><span>{te}" · "{t("Level {n}").replace("{n}", &lv.to_string())}</span><div class="prog" aria-hidden="true"><div style=format!("width: {pct}%")></div></div></div>
                    <span class="small">{format!("{} / {hi} XP", xp.total)}</span>
                </div>
                <div class="rows">
                {link(View::Progress, "chart", t("Your progress"), t("What you can do now"))}
                {link(View::Streak, "flame", t("Streak"), if streak == 1 { t("1 day") } else { t("{n} days").replace("{n}", &streak.to_string()) })}
                {link(View::Rewards, "seal", t("Rewards"), t("{n} of {m} seals").replace("{n}", &got.to_string()).replace("{m}", "14"))}
                {link(View::Library, "book", t("Library"), t("Your decks, kanji and your own words"))}
                {link(View::Settings, "settings", t("Settings"), t("Voice, language, colours, backup"))}
                </div>
            </section>
        }
    }
}

// ---------------- Your progress ----------------

#[component]
pub fn Progress() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let s = ctx.saved.get();
        let Some(levels) = ctx.levels.get() else { return loading() };
        let day = today();
        // the last four weeks, oldest first, Monday on top
        let start = day - Duration::days(27 + day.weekday().num_days_from_monday() as i64);
        let cells = (0..35)
            .map(|i| {
                let d = start + Duration::days(i);
                let n = s.log.get(&d).map_or(0, |x| x.0) + s.done.values().filter(|x| **x == d).count() as u32 * 10;
                let lvl = match n {
                    0 => 0,
                    1..=9 => 1,
                    10..=29 => 2,
                    _ => 3,
                };
                view! { <span class=format!("cell l{lvl}") class:future={d > day} title=d.format("%b %e").to_string()></span> }
            })
            .collect_view();
        let (ans, ok) = s.log.values().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
        let recall = (ok * 100).checked_div(ans).map_or("–".into(), |p| format!("{p}%"));
        let lv_rows = levels
            .iter()
            .map(|l| {
                let all: Vec<&crate::data::LessonRef> = l.units.iter().flat_map(|u| &u.lessons).collect();
                let done = all.iter().filter(|x| s.done.contains_key(&x.id)).count();
                view! {
                    <div class="lvrow">
                        <b>{crate::screens::level_name(&l.id)}</b>
                        <div class="prog" aria-hidden="true"><div style=format!("width: {}%", done * 100 / all.len().max(1))></div></div>
                        <span>{format!("{done} / {}", all.len())}</span>
                    </div>
                }
            })
            .collect_view();
        // can-do: every finished unit is something the learner can now do
        let can: Vec<String> = levels
            .iter()
            .flat_map(|l| &l.units)
            .filter(|u| u.lessons.iter().all(|x| s.done.contains_key(&x.id)))
            .map(|u| u.title.get(&s.ui))
            .collect();
        let next_can = levels
            .iter()
            .flat_map(|l| &l.units)
            .find(|u| !u.lessons.iter().all(|x| s.done.contains_key(&x.id)))
            .map(|u| u.title.get(&s.ui));
        // cards answered on each of the last seven days
        let week: Vec<(NaiveDate, u32)> = (0..7)
            .rev()
            .map(|i| {
                let d = day - Duration::days(i);
                (d, s.log.get(&d).map_or(0, |x| x.0))
            })
            .collect();
        let top = week.iter().map(|w| w.1).max().unwrap_or(0).max(1);
        let bars = week
            .into_iter()
            .map(|(d, n)| view! { <li><b>{n}</b><i style=format!("height: {}%", (n * 100 / top).max(4))></i><span>{t(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][d.weekday().num_days_from_monday() as usize])}</span></li> })
            .collect_view();
        let st = &s.progress.streak;
        let totals = [
            (t("Words you know well"), mastered(&s).to_string()),
            (t("Stories read"), s.read.len().to_string()),
            (t("Game rounds"), s.games.to_string()),
            (t("Best streak"), format!("{}", st.best.max(st.current(day)))),
            (t("Days studied"), s.progress.xp.log.values().filter(|x| **x > 0).count().to_string()),
            (t("Total XP"), s.progress.xp.total.to_string()),
        ]
        .into_iter()
        .map(|(k, v)| view! { <li><b>{v}</b><span>{k}</span></li> })
        .collect_view();
        view! {
            <section class="page" aria-label=t("Your progress")>
                <Head title=t("Your progress") back=View::Profile/>
                <ul class="stats3">
                    <li><b>{lessons_done(&s, &s.lang)}</b><span>{t("lessons")}</span></li>
                    <li><b>{s.mine(&s.lang).len()}</b><span>{t("cards")}</span></li>
                    <li><b>{recall}</b><span>{t("remembered")}</span></li>
                </ul>
                <div class="group"><h2>{t("Cards answered this week")}</h2><ul class="wbars" aria-hidden="true">{bars}</ul></div>
                <div class="group"><h2>{t("All time")}</h2><ul class="totals">{totals}</ul></div>
                <div class="group"><h2>{t("The last five weeks")}</h2><div class="heat" aria-hidden="true">{cells}</div></div>
                <div class="group"><h2>{t("Your line")}</h2>{lv_rows}</div>
                <div class="group">
                    <h2>{t("What you can do")}</h2>
                    {can.is_empty().then(|| view! { <p class="note">{t("Finish a unit and it shows up here.")}</p> })}
                    <ul class="cando">
                        {can.into_iter().rev().take(12).map(|c| view! { <li class="done">{icon("check")}{c}</li> }).collect_view()}
                        {next_can.map(|c| view! { <li>{icon("next")}{t("Next:")}" "{c}</li> })}
                    </ul>
                </div>
            </section>
        }
        .into_any()
    }
}

/// What a learner can spend XP on: a streak freeze, and the way back for a streak that just broke.
fn shop_group(ctx: Ctx, s: &Saved) -> impl IntoView {
    let day = today();
    let st = &s.progress.streak;
    let revive = st.revive_info(day);
    let balance = s.progress.xp.balance();
    let (freeze, has_freeze) = (st.freeze, st.freeze > 0);
    view! {
        <div class="group">
            <h2>{t("Streak shop")}" · "{format!("{balance} XP")}</h2>
            <button class="row" disabled={has_freeze || balance < FREEZE_COST} on:click=move |_| ctx.saved.update(|s| { s.progress.buy_freeze(); })>
                <span class="ic">{icon("snow")}</span>
                <span class="tx"><b>{t("Streak freeze")}</b><span>{if freeze > 0 { t("You have one ready. It covers one missed day by itself.") } else { t("Covers one missed day by itself.") }}</span></span>
                <span class="xp">{format!("{FREEZE_COST} XP")}</span>
            </button>
            // the reviver is always on the shelf; it can be bought only in the short while after a streak breaks
            {match revive {
                Some(r) => view! {
                    <button class="row" disabled={balance < REVIVE_COST} on:click=move |_| ctx.saved.update(|s| { s.progress.buy_revive(today()); })>
                        <span class="ic">{icon("flame")}</span>
                        <span class="tx"><b>{t("Bring back my {n}-day streak").replace("{n}", &r.count.to_string())}</b><span>{t("Only possible for a short while after it breaks.")}</span></span>
                        <span class="xp">{format!("{REVIVE_COST} XP")}</span>
                    </button>
                }.into_any(),
                None => view! {
                    <button class="row" disabled=true>
                        <span class="ic">{icon("flame")}</span>
                        <span class="tx"><b>{t("Streak reviver")}</b><span>{t("Brings back a streak of 2 days or more if you buy it within 2 days of it breaking.")}</span></span>
                        <span class="xp">{format!("{REVIVE_COST} XP")}</span>
                    </button>
                }.into_any(),
            }}
        </div>
    }
}

/// The streak shop on its own page: reached from Play and from Settings.
#[component]
pub fn Shop() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let s = ctx.saved.get();
        let n = s.progress.streak.current(today());
        view! {
            <section class="page" aria-label=t("Streak shop")>
                <Head title=t("Streak shop") back=View::Profile/>
                <div class="bigstreak">{flame(s.progress.streak.last_date == Some(today()), true)}<b class="t">{n}</b><span>{if n == 1 { t("day in a row") } else { t("days in a row") }}</span></div>
                {shop_group(ctx, &s)}
                <p class="note">{t("You earn XP from lessons, reviews, stories and games.")}</p>
                <button class="row" on:click=move |_| ctx.view.set(View::Streak)>
                    <span class="ic">{icon("flame")}</span><span class="tx"><b>{t("Streak")}</b><span>{t("Calendar and a break from the streak")}</span></span>{icon("next")}
                </button>
            </section>
        }
    }
}

// ---------------- Streak ----------------

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// The first day of the month `back` months before `day`'s.
fn month_start(day: NaiveDate, back: u32) -> NaiveDate {
    let m = day.year() * 12 + day.month0() as i32 - back as i32;
    NaiveDate::from_ymd_opt(m.div_euclid(12), m.rem_euclid(12) as u32 + 1, 1).unwrap_or(day)
}

/// A month as calendar cells, Monday first: blanks, then every day.
fn month_days(first: NaiveDate) -> Vec<Option<NaiveDate>> {
    let blanks = first.weekday().num_days_from_monday() as usize;
    let days = first.iter_days().take_while(|d| d.month() == first.month()).map(Some);
    std::iter::repeat_n(None, blanks).chain(days).collect()
}

#[component]
pub fn StreakPage() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    // months back from this one, for the calendar
    let back = RwSignal::new(0u32);
    move || {
        let s = ctx.saved.get();
        let day = today();
        let st = &s.progress.streak;
        let n = st.current(day);
        let week = (0..7)
            .rev()
            .map(|i| {
                let d = day - Duration::days(i);
                let on = st.last_date.is_some_and(|l| d <= l && (l - d).num_days() < st.count as i64);
                let held = st.bridged.contains(&d);
                let name = t(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][d.weekday().num_days_from_monday() as usize]);
                view! { <li class:on={on && !held} class:held=held><span class="dotday">{if held { icon("pause").into_any() } else if on { icon("check").into_any() } else { ().into_any() }}</span>{name}</li> }
            })
            .collect_view();
        // the whole month: studied days, days a freeze or break covered, and today
        let first = month_start(day, back.get());
        let cal = month_days(first)
            .into_iter()
            .map(|d| match d {
                None => view! { <li></li> }.into_any(),
                Some(d) => {
                    let on = s.progress.xp.log.get(&d).is_some_and(|x| *x > 0);
                    let held = st.bridged.contains(&d);
                    view! { <li class:on={on && !held} class:held=held class:today={d == day} class:ahead={d > day}>{d.day()}</li> }
                        .into_any()
                }
            })
            .collect_view();
        let month = t(MONTHS[first.month0() as usize]);
        let studied = s.progress.xp.log.iter().filter(|(d, x)| d.year() == first.year() && d.month() == first.month() && **x > 0).count();
        view! {
            <section class="page" aria-label=t("Streak")>
                <Head title=t("Streak") back=View::Profile/>
                <div class="bigstreak">{flame(st.last_date == Some(day), true)}<b class="t">{n}</b><span>{if n == 1 { t("day in a row") } else { t("days in a row") }}</span></div>
                <ul class="week7">{week}</ul>
                <div class="cal">
                    <div class="calhead">
                        <button class="chip round" aria-label=t("Earlier month") on:click=move |_| back.update(|b| *b += 1)>{icon("prev")}</button>
                        <div><b class="t">{format!("{month} {}", first.year())}</b><span>{if studied == 1 { t("1 day studied") } else { t("{n} days studied").replace("{n}", &studied.to_string()) }}</span></div>
                        <button class="chip round" aria-label=t("Later month") disabled={back.get() == 0} on:click=move |_| back.update(|b| *b = b.saturating_sub(1))>{icon("next")}</button>
                    </div>
                    <ul class="calgrid names" aria-hidden="true">{["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(|n| view! { <li>{t(n)}</li> }).collect_view()}</ul>
                    <ul class="calgrid">{cal}</ul>
                </div>
                <p class="note">{t("A day counts when you do Discover and the lesson. Your best: {n} days.").replace("{n}", &st.best.max(n).to_string())}</p>
                <div class="group">
                    <h2>{t("Take a break")}</h2>
                    <button class="row" role="switch" aria-checked=s.progress.vacation.to_string() on:click=move |_| ctx.saved.update(|s| {
                        s.progress.vacation = !s.progress.vacation;
                        s.check_day();
                    })>
                        <span class="ic">{icon("pause")}</span>
                        <span class="tx"><b>{t("Hold my streak")}</b><span>{t("Going away or need rest? Your streak waits for you, and cards don't pile up against it.")}</span></span>
                        <span class="toggle" aria-hidden="true"></span>
                    </button>
                </div>
                {shop_group(ctx, &s)}
            </section>
        }
    }
}

// ---------------- Rewards ----------------

#[component]
pub fn Rewards() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let s = ctx.saved.get();
        let xp = &s.progress.xp;
        let ti = xp.title().min(5);
        let ladder = TITLES[(s.lang == "ko") as usize]
            .iter()
            .enumerate()
            .map(|(i, (jp, en))| view! {
                <li class:got={i <= ti} class:cur={i == ti}><b class="jp">{*jp}</b><span>{t(en)}</span><small>{if TITLE_XP[i] == 0 { "0".to_string() } else { format!("{}k", TITLE_XP[i] as f64 / 1000.0) }}</small></li>
            })
            .collect_view();
        view! {
            <section class="page" aria-label=t("Rewards")>
                <Head title=t("Rewards") back=View::Profile/>
                <ul class="stats3">
                    <li><b>{xp.total}</b><span>"XP"</span></li>
                    <li><b>{xp.level()}</b><span>{t("level")}</span></li>
                    <li><b>{xp.balance()}</b><span>{t("XP to spend")}</span></li>
                </ul>
                <div class="group"><h2>{t("Titles")}</h2><ul class="ladder">{ladder}</ul></div>
                <div class="group">
                    <h2>{t("Seal journal")}</h2>
                    <div class="seals">
                        {seals(&s).into_iter().map(|(ic, name, how, got, far)| view! {
                            <div class="sealcard" class:got=got>
                                <span class="ic">{icon(ic)}</span><b>{name}</b><span>{how}</span><small>{if got { t("Earned") } else { far }}</small>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
                <button class="row" on:click=move |_| ctx.view.set(View::Shop)>
                    <span class="ic">{icon("shop")}</span><span class="tx"><b>{t("Streak shop")}</b><span>{t("Spend XP on a streak freeze or reviver")}</span></span>{icon("next")}
                </button>
            </section>
        }
    }
}

// ---------------- Library ----------------

/// The text of every card: the course's and the learner's own.
pub fn with_custom(list: &[CardInfo], s: &Saved) -> Vec<CardInfo> {
    list.iter().chain(s.custom.iter().filter(|c| card_lang(&c.id) == s.lang)).cloned().collect()
}

/// Lines of "word, reading, meaning" (or "word, meaning") become cards. Returns the cards and the lines that didn't fit.
pub fn parse_import(text: &str, lang: &str, from: usize) -> (Vec<CardInfo>, Vec<String>) {
    let (mut cards, mut bad) = (vec![], vec![]);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let parts: Vec<&str> = line.split(['\t', ',', ';', '、', '，']).map(str::trim).filter(|p| !p.is_empty()).collect();
        let (front, reading, meaning) = match parts[..] {
            [f, m] => (f, "", m.to_string()),
            [f, r, ref m @ ..] if !m.is_empty() => (f, r, m.join(", ")),
            _ => {
                bad.push(line.to_string());
                continue;
            }
        };
        cards.push(CardInfo {
            id: format!("{lang}:x:{}", from + cards.len()),
            home: String::new(),
            front: front.into(),
            reading: reading.into(),
            meaning: Tr { en: meaning, es: String::new(), pt: String::new() },
            ex: String::new(),
            exm: Tr::default(),
        });
    }
    (cards, bad)
}

#[component]
pub fn Library() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let deck = load_deck(&lang);
    let kanji = load::<HashMap<String, KanjiInfo>>("assets/content/kanji.json".into());
    let strokes = load::<Strokes>("assets/content/strokes.json".into());
    let tab = RwSignal::new(0usize);
    let q = RwSignal::new(String::new());
    let draft = RwSignal::new(String::new());
    let added = RwSignal::new(None::<(usize, usize)>);
    let open = RwSignal::new(None::<String>);
    let quiz = RwSignal::new(None::<(Vec<String>, usize, u32)>);
    let ja = lang == "ja";
    let tabs = move || {
        let names = [t("Decks"), if ja { t("Kanji") } else { t("Letters") }, t("Add words"), t("Deck health")];
        names
            .into_iter()
            .enumerate()
            .map(|(i, n)| view! { <button aria-pressed=move || (tab.get() == i).to_string() on:click=move |_| tab.set(i)>{n}</button> })
            .collect_view()
    };
    let lang2 = lang.clone();
    let body = move || {
        let (list, kj, st) = match (deck.get(), kanji.get(), strokes.get()) {
            (Some(Ok(d)), Some(Ok(k)), Some(Ok(s))) => (d, k, s),
            (Some(Err(e)), _, _) | (_, Some(Err(e)), _) | (_, _, Some(Err(e))) => return failed(&e),
            _ => return loading(),
        };
        let s = ctx.saved.get();
        let all = with_custom(&list, &s);
        let state: HashMap<&str, &Card> = s.cards.iter().map(|c| (c.id.as_str(), c)).collect();
        let lang = lang2.clone();
        match tab.get() {
            0 => {
                let query = q.get().trim().to_lowercase();
                let mine: Vec<&CardInfo> = all.iter().filter(|c| state.contains_key(c.id.as_str())).collect();
                let hits: Vec<&CardInfo> = mine
                    .iter()
                    .copied()
                    .filter(|c| {
                        query.is_empty()
                            || c.front.contains(&query)
                            || c.reading.contains(&query)
                            || c.meaning.get(&s.ui).to_lowercase().contains(&query)
                    })
                    .take(80)
                    .collect();
                // level decks: how much of each level's words the learner holds
                let decks = ctx.levels.get().map(|lv: std::sync::Arc<Vec<Level>>| {
                    lv.iter()
                        .map(|l| {
                            let total = list.iter().filter(|c| c.home.starts_with(&format!("{}.", l.id))).count();
                            let have = mine.iter().filter(|c| c.home.starts_with(&format!("{}.", l.id))).count();
                            view! {
                                <div class="lvrow"><b>{crate::screens::level_name(&l.id)}</b>
                                    <div class="prog" aria-hidden="true"><div style=format!("width: {}%", have * 100 / total.max(1))></div></div>
                                    <span>{format!("{have} / {total}")}</span></div>
                            }
                        })
                        .collect_view()
                });
                view! {
                    <div class="group"><h2>{t("Level decks")}</h2>{decks}
                        <p class="note">{t("Cards join your deck when you finish their lesson.")}</p></div>
                    <input class="search" type="search" placeholder=t("Search your cards") aria-label=t("Search your cards") prop:value=query.clone() on:input=move |e| q.set(event_target_value(&e))/>
                    <div class="results">
                        {hits.is_empty().then(|| view! { <p class="note">{if mine.is_empty() { t("No cards yet") } else { t("No word found. Try a shorter spelling.") }}</p> })}
                        {hits.into_iter().map(|c| {
                            let srs = state.get(c.id.as_str()).and_then(|x| x.srs.as_ref());
                            // Beta 16: the same five dots as everywhere else
                            let st = crate::data::strength(srs);
                            view! {
                                <div class="wotd"><Say text=c.front.clone()/>
                                    <div class="tx"><b class="jp" lang=lang.clone()>{c.front.clone()}</b><span class="rd">{sound_of(&s, &c.front, &c.reading, "")}</span><span>{c.meaning.get(&s.ui)}</span></div>
                                    <span class="lvl"><crate::ui::Dots n=st label=true/></span></div>
                            }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
            1 => {
                if let Some((order, i, score)) = quiz.get() {
                    // a ten-question round on the kanji met so far
                    let Some(k) = order.get(i) else {
                        return view! {
                            <div class="step finish"><h1 class="t">{format!("{score} / {}", order.len())}</h1><p class="mn center">{t("kanji right")}</p>
                                <button class="btn" on:click=move |_| quiz.set(None)>{t("Continue")}</button></div>
                        }.into_any();
                    };
                    let answer = kj.get(k).map(|x| x.0.get(&s.ui)).unwrap_or_default();
                    let mut options: Vec<String> = shuffled(
                        order
                            .iter()
                            .filter(|x| *x != k)
                            .filter_map(|x| kj.get(x).map(|v| v.0.get(&s.ui)))
                            .filter(|m| *m != answer)
                            .collect(),
                    )
                    .into_iter()
                    .take(3)
                    .collect();
                    options.push(answer.clone());
                    let order2 = order.clone();
                    let done = Callback::new(move |right: bool| quiz.set(Some((order2.clone(), i + 1, score + right as u32))));
                    return view! { <div class="step"><div class="meet"><p class="big jp">{k.clone()}</p></div><Choice options=options answer=answer on_done=done/></div> }.into_any();
                }
                if let Some(c) = open.get() {
                    let info = kj.get(&c).cloned();
                    let board = strokes_of(&st, &c)
                        .map(|sv| view! { <Board ch=c.clone() strokes=sv on_done=Callback::new(move |_| open.set(None))/> });
                    // how it is said: each reading with its own sound, then words that use it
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
                    let words = list
                        .iter()
                        .filter(|w| w.id.contains(':') && w.front.contains(c.as_str()))
                        .take(4)
                        .map(|w| view! {
                            <div class="wotd"><Say text=w.front.clone()/>
                                <div class="tx"><b class="jp" lang="ja">{w.front.clone()}</b><span class="rd">{sound_of(&s, &w.front, &w.reading, "")}</span><span>{w.meaning.get(&s.ui)}</span></div></div>
                        })
                        .collect_view();
                    let readings = info.clone().map(|k| {
                        view! {
                            <div class="results">{said(t("On reading"), &k.1)}{said(t("Kun reading"), &k.2)}</div>
                            <div class="group"><h2>{t("Words with this kanji")}</h2><div class="results">{words}</div></div>
                        }
                    });
                    return view! {
                        <div class="drawcard">
                            <p class="big jp">{c.clone()}</p>
                            <div class="tx">{info.map(|k| view! { <b>{k.0.get(&s.ui)}</b><span class="jp">{[k.1, k.2].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")}</span> })}</div>
                        </div>
                        {readings}
                        {board}
                        <button class="btn ghost" on:click=move |_| open.set(None)>{t("Back")}</button>
                    }.into_any();
                }
                // kanji the learner's cards contain are lit; hangul and kana show as a plain chart
                let chars: Vec<String> = if ja {
                    let mut v: Vec<(String, i64)> = kj.iter().map(|(k, i)| (k.clone(), i.3.as_i64().unwrap_or(9))).collect();
                    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                    v.into_iter().map(|x| x.0).collect()
                } else {
                    "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎㄲㄸㅃㅆㅉㅏㅑㅓㅕㅗㅛㅜㅠㅡㅣㅐㅒㅔㅖㅘㅙㅚㅝㅞㅟㅢ".chars().map(String::from).collect()
                };
                let seen: String = all.iter().filter(|c| state.contains_key(c.id.as_str())).map(|c| c.front.as_str()).collect();
                let met: Vec<String> = chars.iter().filter(|c| seen.contains(c.as_str())).cloned().collect();
                let n_met = met.len();
                view! {
                    <p class="count">{if ja { t("{n} of {m} kanji met. Tap one to see it and draw it.") } else { t("Tap a letter to draw it.") }.replace("{n}", &n_met.to_string()).replace("{m}", &chars.len().to_string())}</p>
                    {(ja && n_met >= 4).then(|| view! { <button class="btn" on:click=move |_| quiz.set(Some((shuffled(met.clone()).into_iter().take(10).collect(), 0, 0)))>{t("Kanji quiz")}{icon("arrow")}</button> })}
                    <div class="kgrid">
                        {chars.into_iter().map(|c| {
                            let on = !ja || seen.contains(c.as_str());
                            let c2 = c.clone();
                            view! { <button class="jp" class:on=on on:click=move |_| open.set(Some(c2.clone()))>{c}</button> }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
            2 => {
                let lang = lang.clone();
                view! {
                    <p class="note">{t("One word per line: word, reading, meaning. The reading is optional. Example:")}<br/><span class="jp">{if ja { "猫, ねこ, cat" } else { "고양이, cat" }}</span></p>
                    <textarea class="import jp" rows="8" aria-label=t("Add words") prop:value=move || draft.get() on:input=move |e| draft.set(event_target_value(&e))></textarea>
                    <button class="btn" disabled=move || draft.with(|d| d.trim().is_empty()) on:click=move |_| {
                        let from = ctx.saved.with_untracked(|s| s.custom.len());
                        let (cards, bad) = parse_import(&draft.get_untracked(), &lang, from);
                        added.set(Some((cards.len(), bad.len())));
                        draft.set(bad.join("\n"));
                        ctx.saved.update(|s| {
                            for c in cards {
                                s.cards.push(Card::new(c.id.clone()));
                                s.custom.push(c);
                            }
                        });
                    }>{t("Add to my cards")}</button>
                    {move || added.get().map(|(ok, bad)| view! {
                        <p class="note" role="status">{t("{n} cards added.").replace("{n}", &ok.to_string())}" "{(bad > 0).then(|| t("{n} lines need a word and a meaning; they are still in the box.").replace("{n}", &bad.to_string()))}</p>
                    })}
                    <p class="count">{t("Your own words: {n}").replace("{n}", &s.custom.iter().filter(|c| card_lang(&c.id) == s.lang).count().to_string())}</p>
                }
                .into_any()
            }
            _ => {
                let mine = s.mine(&s.lang);
                let new = mine.iter().filter(|&&i| s.cards[i].srs.is_none()).count();
                let known = mine.iter().filter(|&&i| s.cards[i].srs.as_ref().is_some_and(|x| x.level >= MASTERED_LEVEL)).count();
                let due = s.due(&s.lang, now_ms()).len();
                let mut tricky: Vec<(u32, &CardInfo)> = all
                    .iter()
                    .filter_map(|c| state.get(c.id.as_str()).and_then(|x| x.srs.as_ref()).filter(|x| x.lapses >= 3).map(|x| (x.lapses, c)))
                    .collect();
                tricky.sort_by_key(|x| std::cmp::Reverse(x.0));
                view! {
                    <ul class="stats3">
                        <li><b>{new}</b><span>{t("New")}</span></li>
                        <li><b>{mine.len() - new - known}</b><span>{t("learning")}</span></li>
                        <li><b>{known}</b><span>{t("well known")}</span></li>
                    </ul>
                    <p class="note">{if due > 60 { t("{n} cards are waiting. A few short reviews will clear them; Discover never gives you more than 20 at once.").replace("{n}", &due.to_string()) } else { t("Your deck is in good shape.") }}</p>
                    <div class="group">
                        <h2>{t("Tricky cards")}</h2>
                        {tricky.is_empty().then(|| view! { <p class="note">{t("None. Cards you forget three times or more show up here.")}</p> })}
                        {tricky.into_iter().take(30).map(|(n, c)| view! {
                            <div class="wotd"><Say text=c.front.clone()/>
                                <div class="tx"><b class="jp">{c.front.clone()}</b><span>{c.meaning.get(&s.ui)}</span></div>
                                <span class="tag">{t("forgotten {n} times").replace("{n}", &n.to_string())}</span></div>
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
        }
    };
    view! {
        <section class="page" aria-label=t("Library")>
            <Head title=t("Library") back=View::Profile/>
            <div class="seg wrap">{tabs}</div>
            {body}
        </section>
    }
}

// ---------------- Settings ----------------

const PALETTES: [(&str, &str, &str, &str); 8] = [
    ("sumi", "Sumi", "#F7F6F2", "#17171A"),
    ("hinoki", "Hinoki", "#F3ECE0", "#3A2C1F"),
    ("night", "Night", "#0D1222", "#F5B94A"),
    ("sakura", "Sakura", "#18121A", "#F4A6BE"),
    ("matcha", "Matcha", "#0F1411", "#A9CC6E"),
    ("ember", "Ember", "#17110E", "#FF8A5C"),
    ("storm", "Storm", "#0F1418", "#9DB7E8"),
    ("wisteria", "Wisteria", "#14101F", "#B79CF5"),
];

type Opts = &'static [(&'static str, &'static str)];

/// A row of choices bound to one text setting.
fn seg(s: RwSignal<Saved>, opts: Opts, get: fn(&Saved) -> String, set: fn(&mut Saved, &str)) -> impl IntoView {
    opts.iter()
        .map(|(k, label)| view! { <button aria-pressed=move || s.with(|v| get(v) == *k).to_string() on:click=move |_| s.update(|v| set(v, k))>{t(label)}</button> })
        .collect_view()
}

/// Read a backup file: Kotobu 2.0's own, or one made by Kotobu 1.0 (lessons, streak and XP carry over).
pub fn restore(text: &str, now: &Saved) -> Result<Saved, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| t("That file isn't a Kotobu backup."))?;
    if v["app"] == "kotobu-2" {
        return serde_json::from_value(v["saved"].clone()).map_err(|_| t("That file isn't a Kotobu backup."));
    }
    if v["app"] != "dobu-flashcards" {
        return Err(t("That file isn't a Kotobu backup."));
    }
    // 1.0 keeps each language in its own block; the other language rides along under "other"
    let mut s = now.clone();
    let day = |x: &serde_json::Value| x.as_str().and_then(|d| NaiveDate::parse_from_str(d.get(..10)?, "%Y-%m-%d").ok());
    for part in [&v, &v["other"]] {
        let data = &part["tobu15"];
        for (id, when) in data["course"]["done"].as_object().into_iter().flatten() {
            s.done.entry(id.clone()).or_insert(day(when).or_else(|| day(&when["d"])).unwrap_or_else(skipped_day));
        }
        for (id, st) in data["stories"].as_object().into_iter().flatten() {
            if let Some(d) = day(&st["done"]) {
                s.read.entry(id.clone()).or_insert(d);
            }
        }
        // card schedules travel by the card's text; they are matched when the deck is next opened
        for c in part["cards"].as_array().into_iter().flatten() {
            let front = ["kanji", "jp", "front", "word", "kana"].iter().find_map(|k| c[*k].as_str().filter(|x| !x.is_empty()));
            if let (Some(f), Ok(srs)) = (front, serde_json::from_value::<kotobu_core::Srs>(c["srs"].clone())) {
                if srs.reps > 0 {
                    s.pending.push((f.to_string(), srs));
                }
            }
        }
        let xp = data["xp"].as_u64().unwrap_or(0) as u32;
        if xp > s.progress.xp.total {
            s.progress.xp.total = xp;
            s.progress.xp.spent = data["spent"].as_u64().unwrap_or(0) as u32;
        }
        let st = &part["streak"];
        let n = st["count"].as_u64().unwrap_or(0) as u32;
        if n > s.progress.streak.count {
            s.progress.streak.count = n;
            s.progress.streak.best = s.progress.streak.best.max(st["best"].as_u64().unwrap_or(n as u64) as u32);
            s.progress.streak.last_date = day(&st["lastDate"]).or(s.progress.streak.last_date);
        }
    }
    s.started = true;
    Ok(s)
}

#[component]
pub fn Settings() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved;
    let note = RwSignal::new(None::<String>);
    let page = RwSignal::new(None::<&'static str>);
    let backup = move |_| {
        let json = s.with_untracked(|v| serde_json::json!({ "app": "kotobu-2", "version": VERSION, "saved": v }).to_string());
        leptos::task::spawn_local(async move {
            let r = save_file(format!("kotobu-backup-{}.json", today()), json).await;
            note.set(Some(match r {
                Ok(p) => match p.as_string().filter(|p| !p.is_empty()) {
                    Some(p) => t("Backup saved: {x}").replace("{x}", &p),
                    None => t("Backup not saved."),
                },
                Err(_) => t("Backup not saved."),
            }));
        });
    };
    let restore_it = move |_| {
        leptos::task::spawn_local(async move {
            let text = pick_file().await.as_string().unwrap_or_default();
            if text.is_empty() {
                return;
            }
            match restore(&text, &s.get_untracked()) {
                Ok(v) => {
                    s.set(v);
                    note.set(Some(t("Your progress is back.")));
                }
                Err(e) => note.set(Some(e)),
            }
        });
    };
    let toggle = move |label: String, sub: String, get: fn(&Saved) -> bool, set: fn(&mut Saved)| {
        view! {
            <button class="row" role="switch" aria-checked=move || s.with(get).to_string() on:click=move |_| s.update(set)>
                <span class="tx"><b>{label}</b><span>{sub}</span></span><span class="toggle" aria-hidden="true"></span>
            </button>
        }
    };
    move || {
        let sheet = move |title: String, body: AnyView| -> AnyView {
            view! {
                <section class="page" aria-label=title.clone()>
                    <div class="head"><h1 class="t">{title.clone()}</h1><button class="chip round" aria-label=t("Close") on:click=move |_| page.set(None)>{icon("close")}</button></div>
                    {body}
                </section>
            }
            .into_any()
        };
        if let Some(p) = page.get() {
            return match p {
                "privacy" | "help" => {
                    let (title, paras): (String, Vec<String>) = if p == "privacy" {
                        (t("Privacy"), vec![
                            t("Kotobu has no account and no ads. Your progress stays on this device; nothing is sent to us."),
                            t("The Kotobu voices are inside the app and work offline. If you choose the Google voice, or a line has no Kotobu clip, the text of that line is sent to Google to be read aloud."),
                            t("A backup is a file you save yourself. Keep it somewhere safe if you change device."),
                            t("The voices are made with AI (Qwen3-TTS) and may not be used to imitate real people."),
                        ])
                    } else {
                        (t("Help"), vec![
                            t("Every day is one ride with three stops: Discover (the cards that are due, then up to 5 new useful words), one new lesson, and a story or a game to use what you learned."),
                            t("The streak grows when you finish Discover and the lesson. A story or a game gives bonus XP once a day."),
                            t("Cards come only from lessons you finished. Rate each card honestly: Again brings it back today, Good and Easy send it further away."),
                            t("In stories, tap any word to hear it and see what it means."),
                            t("When you draw a letter, start at the dot and follow the arrow. It never has to be perfect."),
                        ])
                    };
                    sheet(title, view! {
                        {paras.into_iter().map(|p| view! { <p class="para">{p}</p> }).collect_view()}
                        <p class="small">{format!("Kotobu {VERSION}")}</p>
                        <p class="small">"Kana stroke order: KanjiVG, Ulrich Apel, CC BY-SA 3.0"</p>
                    }.into_any())
                }
                "reminder" => sheet(t("Daily reminder"), view! {
                    <div class="group">
                        <div class="rowline">
                            <input type="time" aria-label=t("Daily reminder") prop:value=move || s.with(|v| v.reminder.clone())
                                on:change=move |e| { s.update(|v| { v.reminder = event_target_value(&e); v.reminder_asked = true; }); s.with_untracked(apply_reminder) }/>
                            {move || s.with(|v| !v.reminder.is_empty()).then(|| view! { <button class="btn ghost fit" on:click=move |_| { s.update(|v| v.reminder.clear()); s.with_untracked(apply_reminder) }>{t("Turn off")}</button> })}
                        </div>
                    </div>
                }.into_any()),
                "voice" => sheet(t("Voice"), view! {
                    <div class="group">
                        <div class="seg">{seg(s, &[("f", "Female"), ("m", "Male")], |v| v.voice.clone(), |v, k| v.voice = k.into())}</div>
                        <div class="seg">{seg(s, &[("kotobu", "Kotobu voices"), ("google", "Google voice")], |v| v.engine.clone(), |v, k| v.engine = k.into())}</div>
                        <p class="note">{t("Kotobu voices work offline. The Google voice needs the internet. If one can't play, the other steps in.")}</p>
                    </div>
                }.into_any()),
                "language" => sheet(t("App language"), view! {
                    <div class="group"><div class="seg">{seg(s, &[("en", "English"), ("es", "Español"), ("pt", "Português")], |v| v.ui.clone(), |v, k| v.ui = k.into())}</div></div>
                }.into_any()),
                "cards" => sheet(t("Flashcards"), view! {
                    <div class="group">
                        <div class="seg">{seg(s, &[("2", "Two buttons"), ("4", "Four buttons")], |v| if v.four { "4".into() } else { "2".into() }, |v, k| v.four = k == "4")}</div>
                        <p class="note">{t("Two buttons: Don't remember or Remember. Four buttons: Again, Hard, Good, Easy.")}</p>
                        <p class="note">{t("Keys: Space turns the card, 1 and 2 answer, P says the word, Esc ends.")}</p>
                    </div>
                }.into_any()),
                "sound" => sheet(t("Sound effects"), view! {
                    <div class="group">
                        {toggle(t("Sound effects"), t("Taps, right and wrong, finish chimes"), |v| v.sfx, |v| v.sfx = !v.sfx)}
                        <h2>{t("Sound effects volume")}</h2>
                        <div class="seg">{seg(s, &[("15", "15%"), ("40", "40%"), ("70", "70%"), ("100", "100%")], |v| v.sfx_vol.to_string(), |v, k| v.sfx_vol = k.parse().unwrap_or(40))}</div>
                    </div>
                }.into_any()),
                "look" => sheet(t("Appearance"), view! {
                    <div class="group">
                        <h2>{t("Theme and colours")}</h2>
                        <div class="seg">{seg(s, &[("dark", "Dark"), ("light", "Light")], |v| v.theme.clone(), |v, k| v.theme = k.into())}</div>
                        <div class="swatches">
                            {PALETTES.iter().map(|(k, name, bg, acc)| view! {
                                <button class="swatch" aria-pressed=move || s.with(|v| v.palette == *k).to_string() on:click=move |_| s.update(|v| v.palette = k.to_string())>
                                    <span class="pv" style=format!("background: linear-gradient(135deg, {bg} 50%, {acc} 50%)")></span>{t(name)}
                                </button>
                            }).collect_view()}
                        </div>
                    </div>
                    <div class="group">
                        <h2>{t("Sky")}</h2>
                        <div class="seg wrap">{seg(s, &[("auto", "Follows the clock"), ("morning", "Morning"), ("afternoon", "Afternoon"), ("evening", "Evening"), ("night", "Night")], |v| v.sky.clone(), |v, k| v.sky = k.into())}</div>
                    </div>
                }.into_any()),
                "reading" => sheet(t("Text and reading"), view! {
                    <div class="group">
                        <h2>{t("Text size")}</h2>
                        <div class="seg">{seg(s, &[("100", "100%"), ("115", "115%"), ("130", "130%")], |v| v.text.to_string(), |v, k| v.text = k.parse().unwrap_or(100))}</div>
                        {toggle(t("Easier-to-read text"), t("Wider spacing and a plainer letter shape"), |v| v.easy_read, |v| v.easy_read = !v.easy_read)}
                        {toggle(t("Reading help"), t("Small kana above kanji"), |v| v.furigana, |v| v.furigana = !v.furigana)}
                        {toggle(t("Furigana only on new kanji"), t("Hide the small kana over kanji you already know well, so your reading keeps growing"), |v| v.furi_new, |v| v.furi_new = !v.furi_new)}
                        {toggle(t("Latin letters"), t("Show how a line sounds in a, b, c"), |v| v.romaji, |v| v.romaji = !v.romaji)}
                    </div>
                }.into_any()),
                "backup" => sheet(t("Backup and restore"), view! {
                    <div class="group">
                        <div class="rowline">
                            <button class="btn ghost" on:click=backup>{t("Save a backup file")}</button>
                            <button class="btn ghost" on:click=restore_it>{t("Restore from a file")}</button>
                        </div>
                        <p class="note">{t("A backup from Kotobu 1.0 works too: your lessons, streak and XP come along.")}</p>
                        {move || note.get().map(|n| view! { <p class="note" role="status"><b>{n}</b></p> })}
                    </div>
                }.into_any()),
                _ => sheet(t("Reset progress"), view! {
                    <div class="group">
                        <p class="note" role="alert">{t("This erases your lessons, cards, streak and XP in both languages. It cannot be undone.")}</p>
                        <div class="rowline">
                            <button class="btn ghost" on:click=move |_| page.set(None)>{t("Keep my progress")}</button>
                            <button class="btn danger" on:click=move |_| erase_all(s.get_untracked())>{t("Erase everything")}</button>
                        </div>
                    </div>
                }.into_any()),
            };
        }
        // the list: sections of rows with an icon, a title and what is set now
        let v = s.get();
        let on = |b: bool| if b { t("On") } else { t("Off") };
        let row = move |p: &'static str, ic: &'static str, name: String, sub: String, danger: bool| {
            view! {
                <button class="row" class:danger=danger on:click=move |_| page.set(Some(p))>
                    <span class="ic">{icon(ic)}</span><span class="tx"><b>{name}</b><span>{sub}</span></span>{icon("next")}
                </button>
            }
        };
        let theme = format!(
            "{} · {}",
            t(if v.theme == "light" { "Light" } else { "Dark" }),
            t(PALETTES.iter().find(|p| p.0 == v.palette).map_or("Sumi", |p| p.1))
        );
        view! {
            <section class="page" aria-label=t("Settings")>
                <Head title=t("Settings") back=View::Profile/>
                <p class="note">{t("This is the whole list. How much you learn each day is set by the line.")}</p>
                <div class="group">
                    <h2>{t("You")}</h2>
                    <div class="rows">
                    {can_remind().then(|| row("reminder", "bell", t("Daily reminder"), if v.reminder.is_empty() { t("Off") } else { v.reminder.clone() }, false))}
                    {row("voice", "sound", t("Voice"), format!("{} · {}", t(if v.engine == "google" { "Google voice" } else { "Kotobu voices" }), t(if v.voice == "m" { "Male" } else { "Female" })), false)}
                    {row("language", "globe", t("App language"), match v.ui.as_str() { "es" => "Español", "pt" => "Português", _ => "English" }.to_string(), false)}
                    {row("cards", "cards", t("Flashcards"), if v.four { t("Four buttons") } else { t("Two buttons") }, false)}
                    {row("sound", "sound", t("Sound effects"), if v.sfx { format!("{} · {}%", t("On"), v.sfx_vol) } else { on(false) }, false)}
                    </div>
                </div>
                <div class="group">
                    <h2>{t("Look")}</h2>
                    <div class="rows">
                    {row("look", "moon", t("Appearance"), theme, false)}
                    {row("reading", "text", t("Text and reading"), format!("{}%", v.text), false)}
                    </div>
                </div>
                <div class="group">
                    <h2>{t("More")}</h2>
                    <div class="rows">
                    <button class="row" on:click=move |_| ctx.view.set(View::Shop)>
                        <span class="ic">{icon("shop")}</span><span class="tx"><b>{t("Streak shop")}</b><span>{t("Spend XP on a streak freeze or reviver")}</span></span>{icon("next")}
                    </button>
                    </div>
                </div>
                <div class="group">
                    <h2>{t("Data")}</h2>
                    <div class="rows">
                    {row("backup", "download", t("Backup and restore"), t("Save a backup file"), false)}
                    {row("privacy", "shield", t("Privacy"), t("What stays on this device"), false)}
                    {row("help", "help", t("Help"), format!("Kotobu {VERSION}"), false)}
                    <button class="row" on:click=move |_| { s.update(|v| v.started = false); ctx.view.set(View::Learn) }>
                        <span class="ic">{icon("flag")}</span><span class="tx"><b>{t("Start over")}</b><span>{t("See the welcome screens again. Your progress stays.")}</span></span>{icon("next")}
                    </button>
                    {row("reset", "reset", t("Reset progress"), t("Back to zero"), true)}
                    </div>
                </div>
            </section>
        }
        .into_any()
    }
}

// ---------------- Start ----------------

#[component]
pub fn Start() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved;
    let step = RwSignal::new(0u8);
    let skip = move |yes: bool| {
        let (lang, levels) = (s.with_untracked(|v| v.lang.clone()), ctx.levels.get_untracked());
        s.update(|v| {
            if yes {
                // the letters level is marked as known; the journey starts at the first real lesson
                if let Some(first) = levels.as_ref().and_then(|l| l.first()) {
                    for l in first.units.iter().flat_map(|u| &u.lessons) {
                        v.done.entry(l.id.clone()).or_insert_with(skipped_day);
                    }
                }
                if !v.reads.contains(&lang) {
                    v.reads.push(lang.clone());
                }
            }
            v.started = true;
            v.seen_version = VERSION.into();
        });
        ctx.view.set(View::Learn);
    };
    move || {
        let ko = s.with(|v| v.lang == "ko");
        let inner = match step.get() {
            0 => view! {
                <h1 class="t">{t("Welcome aboard")}</h1>
                <p class="mn">{t("Kotobu takes you from zero to real conversations, one short stop a day.")}</p>
                <div class="group"><h2>{t("App language")}</h2>
                    <div class="seg">{seg(s, &[("en", "English"), ("es", "Español"), ("pt", "Português")], |v| v.ui.clone(), |v, k| v.ui = k.into())}</div></div>
                <button class="btn" on:click=move |_| step.set(1)>{t("Continue")}{icon("arrow")}</button>
            }.into_any(),
            1 => view! {
                <h1 class="t">{t("Which line do you want to ride?")}</h1>
                <p class="mn">{t("You can switch any time; each language keeps its own progress.")}</p>
                <div class="lines">
                    <button class="linepick ja" aria-pressed=(!ko).to_string() on:click=move |_| s.update(|v| v.lang = "ja".into())><b class="jp">"日本語"</b><span>{t("Japanese")}</span></button>
                    <button class="linepick ko" aria-pressed=ko.to_string() on:click=move |_| s.update(|v| v.lang = "ko".into())><b class="jp">"한국어"</b><span>{t("Korean")}</span></button>
                </div>
                <button class="btn" on:click=move |_| step.set(2)>{t("Continue")}{icon("arrow")}</button>
            }.into_any(),
            _ => view! {
                <h1 class="t">{if ko { t("Can you already read hangul?") } else { t("Can you already read hiragana and katakana?") }}</h1>
                <p class="mn">{t("If not, the first stops teach you the letters, one small group at a time.")}</p>
                <p class="sample jp">{if ko { "안녕하세요" } else { "こんにちは　コーヒー" }}</p>
                <button class="btn" on:click=move |_| skip(false)>{t("Not yet. Start with the letters")}{icon("arrow")}</button>
                <button class="btn ghost" on:click=move |_| skip(true)>{t("Yes, I can read them")}</button>
            }.into_any(),
        };
        view! { <section class="page start" aria-label=t("Start")>{inner}</section> }
    }
}

/// The cards Today shows above the journey: what's new after an update, and the reminder question after day one.
#[component]
pub fn Notices() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s = ctx.saved;
    move || {
        let v = s.get();
        if v.seen_version != VERSION {
            return view! {
                <div class="notice">
                    <p class="eyebrow"><span class="dot"></span>{t("What's new")}</p>
                    <h2 class="t">{t("Kotobu 2.0 beta")}</h2>
                    <ul>
                        <li>{t("Lessons are shorter: meet each phrase once, then climb from recognising it to saying it. Answer fast and the app skips ahead.")}</li>
                        <li>{t("Every word has one strength, five dots, and lessons, cards, games and stories all move it.")}</li>
                        <li>{t("Rewind brings back a few older words just before you'd forget them.")}</li>
                        <li>{t("Use it now picks a story or the game for the skill that needs the most work.")}</li>
                        <li>{t("Each unit ends with a review for its stamp, and on a light day the cards come first with your streak safe.")}</li>
                    </ul>
                    <button class="btn" on:click=move |_| s.update(|v| v.seen_version = VERSION.into())>{t("Got it")}</button>
                </div>
            }
            .into_any();
        }
        if can_remind() && !v.reminder_asked && v.progress.day_paid.is_some() {
            return view! {
                <div class="notice">
                    <h2 class="t">{t("Want a daily reminder?")}</h2>
                    <p class="mn">{t("One quiet nudge at a time you choose. You can change it in Settings.")}</p>
                    <div class="rowline">
                        <button class="btn" on:click=move |_| { s.update(|v| { v.reminder = "19:00".into(); v.reminder_asked = true; }); s.with_untracked(apply_reminder) }>{t("Yes, at 7 pm")}</button>
                        <button class="btn ghost" on:click=move |_| s.update(|v| v.reminder_asked = true)>{t("No thanks")}</button>
                    </div>
                </div>
            }.into_any();
        }
        ().into_any()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_streak_calendar_lays_out_a_month() {
        let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();
        assert_eq!(month_start(d(2026, 11, 16), 0), d(2026, 11, 1));
        assert_eq!(month_start(d(2026, 1, 16), 2), d(2025, 11, 1));
        // November 2026 starts on a Sunday: six blanks, then 30 days
        let cells = month_days(d(2026, 11, 1));
        assert_eq!((cells.len(), cells[6]), (36, Some(d(2026, 11, 1))));
        // February of a leap year
        assert_eq!(month_days(d(2028, 2, 1)).iter().flatten().count(), 29);
    }

    use super::*;

    #[test]
    fn pasted_words_become_cards() {
        let (cards, bad) = parse_import("猫, ねこ, cat\n犬\tdog\n\nうーん\n水、みず、water, cold water", "ja", 5);
        assert_eq!(cards.len(), 3);
        assert_eq!((cards[0].id.as_str(), cards[0].reading.as_str(), cards[0].meaning.en.as_str()), ("ja:x:5", "ねこ", "cat"));
        assert_eq!((cards[1].reading.as_str(), cards[1].meaning.en.as_str()), ("", "dog"));
        assert_eq!(cards[2].meaning.en, "water, cold water");
        assert_eq!(bad, ["うーん"]);
    }

    #[test]
    fn a_backup_comes_back_and_a_1_0_backup_carries_over() {
        let mut s = Saved::default();
        s.done.insert("N5.0.0".into(), today());
        s.progress.xp.total = 130;
        let file = serde_json::json!({ "app": "kotobu-2", "version": VERSION, "saved": s }).to_string();
        assert_eq!(restore(&file, &Saved::default()).unwrap(), s);

        let old = r#"{"app":"dobu-flashcards","version":2,"study":"ja","streak":{"count":12,"best":20,"lastDate":"2026-11-14"},
            "cards":[{"kanji":"水","kana":"みず","srs":{"level":3,"interval":7,"due":1794700000000,"reps":4}},{"kanji":"火","srs":null}],
            "tobu15":{"xp":4200,"spent":0,"course":{"done":{"N5.0.0":"2026-11-01","N5.0.1":"2026-11-02"}},"stories":{"n5-01":{"done":"2026-11-02","n":1}}},
            "other":{"study":"ko","tobu15":{"xp":300,"course":{"done":{"K1.0.0":"2026-10-30"}}}}}"#;
        let r = restore(old, &Saved::default()).unwrap();
        assert_eq!(
            (r.done.len(), r.read.len(), r.progress.xp.total, r.progress.streak.count, r.progress.streak.best),
            (3, 1, 4200, 12, 20)
        );
        assert!(r.started);
        // the schedule of 水 waits for the deck; then the finished lessons' cards appear, 水 with its history
        assert_eq!(r.pending.len(), 1);
        let card =
            |id: &str, home: &str, front: &str| CardInfo { id: id.into(), home: home.into(), front: front.into(), ..CardInfo::default() };
        let mut r = r;
        r.adopt(&[card("ja:N5:0", "N5.0.0", "水"), card("ja:N5:1", "N5.0.1", "木"), card("ja:N5:2", "N5.9.9", "金")]);
        assert_eq!(r.cards.len(), 2);
        assert_eq!(r.cards[0].srs.as_ref().map(|x| x.interval), Some(7));
        assert!(r.cards[1].srs.is_none() && r.pending.is_empty());
        assert!(restore("{}", &Saved::default()).is_err());
        assert!(restore("not json", &Saved::default()).is_err());
    }
}
