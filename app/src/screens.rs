//! Shared bits (the language switch, the streak chip) and the monthly checkpoint.
use std::sync::Arc;

use chrono::Datelike;
use leptos::prelude::*;

use crate::audio;
use crate::data::{self, t, today, Saved};
use crate::icons::{flame, icon};
use crate::profile::skipped_day;
use crate::ui::{failed, load, loading, Choice, Say, TopBar};
use crate::{Ctx, View};

/// Where a finished stop leads (Beta 18: always back to where it was opened from).
pub fn after_stop(_ctx: Ctx, home: View) -> View {
    home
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
    let close = Callback::new(move |_| ctx.view.set(View::Learn));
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
                    <button class="btn" on:click=move |_| ctx.view.set(View::Learn)>{t("Back to the map")}{icon("arrow")}</button>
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
