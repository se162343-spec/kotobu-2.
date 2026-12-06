//! Read: graded stories, a reader with furigana and tap-to-look-up, and the dictionary.
use std::collections::HashSet;
use std::sync::Arc;

use kotobu_core::lang::{japanese, korean};
use leptos::prelude::*;

use crate::audio;
use crate::data::{t, today, DictEntry, Story, StoryLine, StoryRef};
use crate::icons::icon;
use crate::screens::{LangSwitch, ProfileButton};
use crate::ui::{failed, load, loading, Choice, Dots, Say, TopBar};
use crate::{Ctx, View};

pub fn pic(name: &Option<String>, class: &'static str) -> Option<impl IntoView> {
    // one-ink pictures, tinted by the theme through a mask
    // a few pictures the stories name are drawn under another name
    let alias = |n: &str| -> String {
        match n {
            "film" => "m-film",
            "basketball" => "court-basketball",
            "m-bike" => "m-bike-fast",
            "m-image" | "m-bathtub" | "m-alarm" | "m-ear" | "m-diamond" | "m-magnifying-glass" | "m-palette" | "m-calendar-check" => {
                &n[2..]
            }
            _ => n,
        }
        .to_string()
    };
    name.as_deref()
        .filter(|n| !n.is_empty())
        .map(alias)
        .map(|n| view! { <span class=format!("pic {class}") aria-hidden="true" style=format!("--src: url(assets/pics/{n}.svg)")></span> })
}

pub fn load_stories(lang: &str) -> RwSignal<Option<Result<Arc<Vec<StoryRef>>, String>>> {
    load::<Vec<StoryRef>>(format!("assets/content/{lang}/stories.json"))
}

/// The story Today's third stop offers: unread, its lesson done, the newest lesson first.
pub fn next_story(list: &[StoryRef], s: &crate::data::Saved) -> Option<StoryRef> {
    list.iter()
        .filter(|x| !s.read.contains_key(&x.id))
        .filter_map(|x| x.home.as_ref().and_then(|h| s.done.get(h)).map(|d| (d, x)))
        .max_by_key(|(d, x)| (**d, std::cmp::Reverse(x.id.clone())))
        .map(|(_, x)| x.clone())
}

#[component]
pub fn Read() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = Memo::new(move |_| ctx.saved.with(|s| s.lang.clone()));
    let stories = RwSignal::new(load_stories(&lang.get_untracked()));
    let level = RwSignal::new(None::<String>);
    Effect::new(move |prev: Option<String>| {
        let l = lang.get();
        if prev.is_some_and(|p| p != l) {
            stories.set(load_stories(&l));
            level.set(None);
        }
        l
    });
    move || {
        let list = match stories.get().get() {
            Some(Ok(l)) => l,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        let s = ctx.saved.get();
        let next = next_story(&list, &s);
        let mut levels: Vec<String> = vec![];
        for x in list.iter() {
            if !levels.contains(&x.lv) {
                levels.push(x.lv.clone());
            }
        }
        // easiest first: N5 before N3, K1 before K3
        levels.sort_by_key(|l| match l.strip_prefix('N') {
            Some(n) => -n.parse::<i32>().unwrap_or(0),
            None => l[1..].parse().unwrap_or(0),
        });
        // open on the level the learner is reading in
        let lv = level.get().or_else(|| next.as_ref().map(|n| n.lv.clone())).or_else(|| levels.first().cloned()).unwrap_or_default();
        let chips = levels
            .iter()
            .map(|l| {
                let l2 = l.clone();
                view! { <button aria-pressed=(*l == lv).to_string() on:click=move |_| level.set(Some(l2.clone()))>{l.clone()}</button> }
            })
            .collect_view();
        let read_n = list.iter().filter(|x| x.lv == lv && s.read.contains_key(&x.id)).count();
        let total = list.iter().filter(|x| x.lv == lv).count();
        // grouped by topic, in the course's order
        let mut groups: Vec<(String, Vec<StoryRef>)> = vec![];
        for x in list.iter().filter(|x| x.lv == lv) {
            let arc = x.arc.get(&s.ui);
            match groups.last_mut() {
                Some((a, v)) if *a == arc => v.push(x.clone()),
                _ => groups.push((arc, vec![x.clone()])),
            }
        }
        let jl = s.lang.clone();
        let row = |x: &StoryRef| {
            let id = x.id.clone();
            let read = s.read.contains_key(&x.id);
            let ready = x.home.as_ref().is_some_and(|h| s.done.contains_key(h));
            view! {
                <button class="story" class:read=read on:click=move |_| ctx.view.set(View::Story(id.clone()))>
                    {pic(&x.pic, "sm")}
                    <span class="tx"><b class="jp" lang=jl.clone()>{x.tj.clone()}</b><span>{x.te.get(&s.ui)}</span></span>
                    {if read { Some(view! { <span class="tag ok">{icon("check")}</span> }.into_any()) } else if ready { Some(view! { <span class="tag">{t("Ready")}</span> }.into_any()) } else { None }}
                </button>
            }
        };
        let hero = next.map(|n| {
            let id = n.id.clone();
            view! {
                <div class="lesson-card story-card">
                    {pic(&n.pic, "lg")}
                    <div class="txt">
                        <p class="eyebrow"><span class="dot"></span>{t("Next for you")}" · "{n.lv.clone()}</p>
                        <h2 class="t jp" lang=s.lang.clone()>{n.tj.clone()}</h2>
                        <p class="meta">{n.te.get(&s.ui)}" · "{t("made from words you know")}</p>
                    </div>
                    <div class="go"><button class="btn" on:click=move |_| ctx.view.set(View::Story(id.clone()))>{t("Read the story")}{icon("arrow")}</button></div>
                </div>
            }
        });
        view! {
            <section class="read" aria-label=t("Read")>
                <div class="top toprow">
                    <button class="chip round back" aria-label=t("Back") on:click=move |_| ctx.view.set(View::Play)>{icon("prev")}</button>
                    <h1 class="t">{t("Stories")}</h1>
                    <div class="end">
                        <button class="chip" on:click=move |_| ctx.view.set(View::Dictionary)>{icon("search")}<span class="n">{t("Dictionary")}</span></button>
                        <span class="phone-only" style="display: contents"><LangSwitch compact=true/><ProfileButton/></span>
                    </div>
                    <div class="levels" role="group" aria-label=t("Level")>{chips}</div>
                </div>
                {hero}
                <p class="count">{t("{n} of {m} stories read").replace("{n}", &read_n.to_string()).replace("{m}", &total.to_string())}</p>
                {groups.iter().map(|(arc, v)| view! {
                    <div class="group"><h2>{arc.clone()}</h2><div class="stories">{v.iter().map(row).collect_view()}</div></div>
                }).collect_view()}
            </section>
        }
        .into_any()
    }
}

// ---------------- the reader ----------------

/// The plain text of a line, as the voice list has it.
fn line_text(l: &StoryLine) -> String {
    l.t.iter().map(|t| t.0.as_str()).collect()
}

#[component]
pub fn Reader(id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let lang = ctx.saved.with_untracked(|s| s.lang.clone());
    let story = load::<Story>(format!("assets/content/{lang}/stories/{id}.json"));
    on_cleanup(audio::hush);
    move || match story.get() {
        Some(Ok(st)) => view! { <Pages st=st/> }.into_any(),
        Some(Err(e)) => failed(&e),
        None => loading(),
    }
}

#[component]
fn Pages(st: Arc<Story>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let s0 = ctx.saved.get_untracked();
    let ui = s0.ui.clone();
    let jl = s0.lang.clone();
    // picture books turn page by page; longer reads scroll, then the questions
    let paged = st.mode == "swipe";
    let n_pages = if paged { st.pages.len() } else { 1 };
    let total = n_pages + st.q.len();
    let pos = RwSignal::new(0usize);
    let look = RwSignal::new(None::<(String, String, String, String)>);
    let show_tr = RwSignal::new(false);
    // "listen to this page": which line is being read, and a counter that stops an old reading
    let active = RwSignal::new(None::<(usize, usize)>);
    let reading = RwSignal::new(0u32);
    let wrong = RwSignal::new(0u32);
    let deck = crate::review::load_deck(&jl);
    // Beta 17: the deck's cards for this story's words, and how many of them you already have
    let in_story: Arc<HashSet<String>> = Arc::new(st.words.values().map(|w| w.0.clone()).collect());
    let story_ids = {
        let in_story = in_story.clone();
        move || -> Vec<String> {
            match deck.get() {
                Some(Ok(d)) => d.iter().filter(|c| in_story.contains(&c.front)).map(|c| c.id.clone()).collect(),
                _ => vec![],
            }
        }
    };
    let known_pct = {
        let ids = story_ids.clone();
        let n = in_story.len().max(1);
        move || {
            let ids = ids();
            let have = ctx.saved.with_untracked(|s| ids.iter().filter(|id| s.cards.iter().any(|c| &c.id == *id && c.srs.is_some())).count());
            (!ids.is_empty()).then(|| (have * 100 / n).min(100))
        }
    };
    let close = Callback::new(move |_| ctx.view.set(View::Read));
    on_cleanup(move || reading.update(|r| *r += 1));
    let next = Callback::new(move |right: bool| {
        if !right {
            wrong.update(|w| *w += 1);
        }
        audio::hush();
        reading.update(|r| *r += 1);
        active.set(None);
        look.set(None);
        pos.update(|p| *p += 1);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });

    let ja = jl == "ja";
    let st2 = st.clone();
    let ui_p = ui.clone();
    let page_view = move |pi: usize| {
        let st = st2.clone();
        let ui = ui_p.clone();
        let p = &st.pages[pi];
        let lines = p
            .lines
            .iter()
            .enumerate()
            .map(|(li, l)| {
                let text = line_text(l);
                let (furi, romaji) = ctx.saved.with(|s| (s.furigana, s.romaji));
                let toks = l
                    .t
                    .iter()
                    .map(|(shown, reading, parts, w, form, kind)| {
                        let body = match parts.as_array().filter(|_| furi) {
                            Some(ps) => ps
                                .iter()
                                .map(|p| {
                                    let (k, r) = (p[0].as_str().unwrap_or("").to_string(), p[1].as_str().unwrap_or("").to_string());
                                    let known = ctx.saved.with(|s| s.furi_new)
                                        && k.chars().filter(|c| japanese::is_kanji(*c)).all(crate::ui::is_known_kanji);
                                    if r.is_empty() || known || !k.chars().any(japanese::is_kanji) {
                                        k.into_any()
                                    } else {
                                        view! { <ruby>{k}<rt>{r}</rt></ruby> }.into_any()
                                    }
                                })
                                .collect_view()
                                .into_any(),
                            None => shown.clone().into_any(),
                        };
                        let Some(word) = (*kind != 2).then(|| st.words.get(&w.to_string())).flatten() else {
                            return view! { <span>{body}</span> }.into_any();
                        };
                        let form = form.as_str().unwrap_or("").to_string();
                        let said = if jl == "ko" {
                            korean::romanize(shown)
                        } else {
                            japanese::kana_to_romaji(if reading.is_empty() { shown } else { reading })
                        };
                        let entry =
                            (shown.clone(), if reading.is_empty() { said } else { format!("{reading} · {said}") }, word.2.get(&ui), form);
                        let dict = word.0.clone();
                        let shown = shown.clone();
                        let cls = if *kind == 1 { "w p" } else { "w" };
                        view! {
                            <button class=cls on:click=move |_| {
                                ctx.saved.with_untracked(|s| audio::speak(s, &shown));
                                let mut e = entry.clone();
                                if dict != e.0 { e.3 = if e.3.is_empty() { dict.clone() } else { format!("{dict} · {}", e.3) }; }
                                look.set(Some(e));
                            }>{body}</button>
                        }
                        .into_any()
                    })
                    .collect_view();
                let notes =
                    st.g.iter()
                        .filter(|g| g.page == pi && g.line == li)
                        .map(|g| view! { <details class="gram"><summary class="jp">{g.t.clone()}</summary><p>{g.e.get(&ui)}</p></details> })
                        .collect_view();
                let tr = l.tr.get(&ui);
                // how the whole line sounds, from the readings the line carries
                let said = romaji.then(|| {
                    let all: String =
                        l.t.iter().map(|(shown, reading, ..)| if reading.is_empty() { shown.as_str() } else { reading.as_str() }).collect();
                    if jl == "ko" {
                        korean::romanize(&all)
                    } else {
                        japanese::kana_to_romaji(&all)
                    }
                });
                view! {
                    <div class="sline" class:active=move || active.get() == Some((pi, li))>
                        <Say text=text/>
                        <div class="tx">
                            <p class="jp" lang=jl.clone()>{toks}</p>
                            {said.map(|r| view! { <p class="rm">{r}</p> })}
                            {move || show_tr.get().then(|| view! { <p class="tr">{tr.clone()}</p> })}
                            {notes}
                        </div>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="spage">{pic(&p.pic, "page")}{lines}</div> }
    };

    let st3 = st.clone();
    let body = move || {
        let i = pos.get();
        let st = st3.clone();
        if i < n_pages {
            let pages = if paged { page_view(i).into_any() } else { (0..st.pages.len()).map(&page_view).collect_view().into_any() };
            let last = i + 1 == n_pages;
            // every line on screen, in order, for "listen to this page"
            let shown: Vec<usize> = if paged { vec![i] } else { (0..st.pages.len()).collect() };
            let queue: Vec<(usize, usize, String)> =
                shown.iter().flat_map(|&pi| st.pages[pi].lines.iter().enumerate().map(move |(li, l)| (pi, li, line_text(l)))).collect();
            let listen = move |_| {
                if active.get_untracked().is_some() {
                    audio::hush();
                    reading.update(|r| *r += 1);
                    active.set(None);
                    return;
                }
                let me = reading.get_untracked() + 1;
                reading.set(me);
                let (s, queue) = (ctx.saved.get_untracked(), queue.clone());
                leptos::task::spawn_local(async move {
                    for (pi, li, text) in queue {
                        if reading.get_untracked() != me {
                            return;
                        }
                        active.set(Some((pi, li)));
                        audio::say(&s, &s.lang, &text, 1.0).await;
                    }
                    if reading.get_untracked() == me {
                        active.set(None);
                    }
                });
            };
            let flip = move |pick: fn(&mut crate::data::Saved)| move |_| ctx.saved.update(pick);
            let aids = view! {
                <div class="aids" role="group" aria-label=t("Reading aids")>
                    <button class="aid" class:on=move || active.get().is_some() on:click=listen>{icon("sound")}{move || if active.get().is_some() { t("Stop") } else { t("Listen") }}</button>
                    {ja.then(|| view! {
                        <button class="aid" aria-pressed=move || ctx.saved.with(|s| s.furigana).to_string() class:on=move || ctx.saved.with(|s| s.furigana)
                            on:click=flip(|v| v.furigana = !v.furigana)><span class="jp" lang="ja">"あ"</span>{t("Furigana")}</button>
                    })}
                    <button class="aid" aria-pressed=move || ctx.saved.with(|s| s.romaji).to_string() class:on=move || ctx.saved.with(|s| s.romaji)
                        on:click=flip(|v| v.romaji = !v.romaji)><span>"Aa"</span>{t("Romaji")}</button>
                    <button class="aid" aria-pressed=move || show_tr.get().to_string() class:on=move || show_tr.get()
                        on:click=move |_| show_tr.update(|v| *v = !*v)><span class="jp" lang="ja">"文"</span>{t("Translation")}</button>
                </div>
            };
            return view! {
                <div class="step story-step">
                    {(i == 0).then(|| view! {
                        <h1 class="t jp">{st.tj.clone()}</h1><p class="mn">{st.te.get(&ui)}</p>
                        {known_pct().map(|p| view! { <p class="know">{t("You know {n}% of the words").replace("{n}", &p.to_string())}</p> })}
                    })}
                    {aids}
                    {pages}
                    <div class="rowbtns">
                        <button class="btn" on:click=move |_| next.run(true)>{if last && !st.q.is_empty() { t("To the questions") } else { t("Continue") }}{icon("arrow")}</button>
                    </div>
                </div>
            }
            .into_any();
        }
        if let Some(q) = st.q.get(i - n_pages) {
            let options: Vec<String> = q.a.iter().map(|a| a.get(&ui)).collect();
            let answer = options.get(q.ok).cloned().unwrap_or_default();
            return view! {
                <div class="step">
                    <p class="eyebrow"><span class="dot"></span>{t("Did you get it?")}</p>
                    <h2 class="t ask">{q.q.get(&ui)}</h2>
                    <Choice options=options answer=answer on_done=next/>
                </div>
            }
            .into_any();
        }
        // finished: reading a word you know in a story is a review of it (when it was nearly due)
        let id = st.id.clone();
        let before = ctx.saved.with_untracked(|s| s.progress.xp.total);
        let known: Vec<String> = story_ids();
        let strength = |id: &str| {
            ctx.saved.with_untracked(|s| s.cards.iter().find(|c| c.id == id && c.srs.is_some()).map(|c| crate::data::strength(c.srs.as_ref())))
        };
        let was: Vec<Option<u8>> = known.iter().map(|id| strength(id)).collect();
        let met = was.iter().filter(|x| x.is_some()).count();
        ctx.saved.update(|s| {
            let now = crate::data::now_ms();
            for id in known.iter().take(15) {
                s.touch(id, true, now);
            }
            s.read.entry(id.clone()).or_insert(today());
            s.used();
        });
        let xp = ctx.saved.with_untracked(|s| s.progress.xp.total) - before;
        // Beta 17: the words that got stronger, before and after
        let fronts = deck.get_untracked().and_then(|r| r.ok()).unwrap_or_default();
        let ups: Vec<(String, u8, u8)> = known
            .iter()
            .zip(&was)
            .filter_map(|(id, w)| Some((id, (*w)?, strength(id)?)))
            .filter(|(_, a, b)| b > a)
            .filter_map(|(id, a, b)| fronts.iter().find(|c| &c.id == id).map(|c| (c.front.clone(), a, b)))
            .take(5)
            .collect();
        view! {
            <div class="step finish">
                <div class="stamp" aria-hidden="true">{icon("check")}</div>
                <h1 class="t">{t("Story read")}</h1>
                <p class="mn center jp">{st.tj.clone()}</p>
                <ul class="gains">
                    {(xp > 0).then(|| view! { <li><b>{format!("+{xp} XP")}</b><span>{t("for using what you know")}</span></li> })}
                    {(met > 0).then(|| view! { <li><b>{met}</b><span>{t("of your words met again in context")}</span></li> })}
                    {(!st.q.is_empty()).then(|| view! { <li><b>{format!("{}/{}", st.q.len() as u32 - wrong.get_untracked().min(st.q.len() as u32), st.q.len())}</b><span>{t("questions right")}</span></li> })}
                </ul>
                {(!ups.is_empty()).then(|| view! {
                    <div class="panel">
                        <p class="eyebrow">{t("Words that got stronger")}</p>
                        {ups.into_iter().map(|(w, a, b)| view! {
                            <div class="mrow"><b class="jp">{w}</b><span class="chg"><Dots n=a/>"→"<Dots n=b/></span></div>
                        }).collect_view()}
                    </div>
                })}
                <button class="btn" on:click=move |_| ctx.view.set(crate::screens::after_stop(ctx, View::Read))>{t("Continue")}{icon("arrow")}</button>
            </div>
        }
        .into_any()
    };
    let sheet = move || {
        let Some((w, r, m, form)) = look.get() else {
            // on PC the dictionary waits beside the story; phones show nothing until a word is tapped
            return view! { <div class="sheet idle" aria-hidden="true"><p>{t("Tap a word in the story to see its reading and meaning here.")}</p></div> }.into_any();
        };
        {
            view! {
                <div class="sheet" role="dialog" aria-label=t("Word")>
                    <div class="tx">
                        <b class="jp">{w.clone()}</b>
                        <span class="rd">{r.clone()}</span>
                        <span class="mn">{m.clone()}</span>
                        {(!form.is_empty()).then(|| view! { <span class="form jp">{form}</span> })}
                        {
                            // Beta 17: how strong this word is in your memory
                            let n = match deck.get() {
                                Some(Ok(d)) => d.iter().find(|c| c.front == w).and_then(|c| {
                                    ctx.saved.with(|s| s.cards.iter().find(|x| x.id == c.id).map(|x| crate::data::strength(x.srs.as_ref())))
                                }),
                                _ => None,
                            };
                            n.map(|n| view! { <Dots n=n label=true/> })
                        }
                    </div>
                    <Say text=w.clone()/>
                    {
                        // Beta 16: a new word from a story can join your cards (it comes up in your next review)
                        let have = ctx.saved.with(|s| s.custom.iter().any(|c| c.front == w))
                            || matches!(deck.get(), Some(Ok(d)) if d.iter().any(|c| c.front == w && ctx.saved.with(|s| s.cards.iter().any(|x| x.id == c.id))));
                        // the reading line may carry the romanization after a dot
                        let (w2, r2, m2) = (w.clone(), r.split(" · ").next().unwrap_or("").to_string(), m.clone());
                        view! {
                            <button class="chip addw" disabled=have on:click=move |_| ctx.saved.update(|s| {
                                let id = format!("{}:x:{}", s.lang, s.custom.len());
                                let meaning = crate::data::Tr { en: m2.clone(), es: m2.clone(), pt: m2.clone() };
                                s.cards.push(kotobu_core::scheduler::Card::new(id.clone()));
                                s.custom.push(crate::data::CardInfo { id, front: w2.clone(), reading: r2.clone(), meaning, ..Default::default() });
                            })>{if have { t("In your cards") } else { t("+ Add to my cards") }}</button>
                        }
                    }
                    <button class="chip round" aria-label=t("Close") on:click=move |_| look.set(None)>{icon("close")}</button>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <section class="page lesson reader" aria-label=t("Story")>
            <TopBar done=pos.into() total=total.max(1) on_close=close/>
            {body}
            {sheet}
        </section>
    }
}

// ---------------- the dictionary ----------------

/// Entries that match what was typed: whole-word hits first, then the rest, at most 60.
pub fn search<'a>(d: &'a [DictEntry], q: &str, ui: &str) -> Vec<&'a DictEntry> {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return vec![];
    }
    let hira = japanese::to_hira(&q);
    let mut hits: Vec<(u8, &DictEntry)> = d
        .iter()
        .filter_map(|e| {
            let m = e.2.get(ui).to_lowercase();
            let rank = if e.0 == q || e.1 == q || japanese::to_hira(&e.1) == hira || m == q {
                0
            } else if e.0.starts_with(&q) || e.1.starts_with(&q) || m.split(|c: char| !c.is_alphanumeric()).any(|w| w == q) {
                1
            } else if e.0.contains(&q) || e.1.contains(&q) || m.contains(&q) {
                2
            } else {
                return None;
            };
            Some((rank, e))
        })
        .collect();
    hits.sort_by_key(|(r, e)| (*r, e.1.chars().count()));
    hits.into_iter().take(60).map(|(_, e)| e).collect()
}

#[component]
pub fn Dictionary() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (lang, ui) = ctx.saved.with_untracked(|s| (s.lang.clone(), s.ui.clone()));
    let dict = load::<Vec<DictEntry>>(format!("assets/content/{lang}/dict.json"));
    let q = ctx.query;
    let results = move || {
        let d = match dict.get() {
            Some(Ok(d)) => d,
            Some(Err(e)) => return failed(&e),
            None => return loading(),
        };
        let query = q.get();
        let hits = search(&d, &query, &ui);
        if query.trim().is_empty() {
            return view! { <p class="note">{t("{n} words. Type in English, Spanish, Portuguese, or in the language you're learning.").replace("{n}", &d.len().to_string())}</p> }.into_any();
        }
        if hits.is_empty() {
            return view! { <p class="note">{t("No word found. Try a shorter spelling.")}</p> }.into_any();
        }
        hits.into_iter()
            .map(|e| {
                let word = if e.0.is_empty() { e.1.clone() } else { e.0.clone() };
                let said = if lang == "ko" { korean::romanize(&e.1) } else { japanese::kana_to_romaji(&e.1) };
                let rd = if e.0.is_empty() { said } else { format!("{} · {said}", e.1) };
                view! {
                    <div class="wotd">
                        <Say text=word.clone()/>
                        <div class="tx"><b class="jp" lang=lang.clone()>{word}</b><span class="rd">{rd}</span><span>{e.2.get(&ui)}</span></div>
                        <span class="tag">{t(&e.3)}</span>
                    </div>
                }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <section class="page" aria-label=t("Dictionary")>
            <div class="head">
                <h1 class="t">{t("Dictionary")}</h1>
                <button class="chip round" aria-label=t("Close") on:click=move |_| ctx.view.set(View::Read)>{icon("close")}</button>
            </div>
            <input class="search" type="search" autofocus placeholder=t("Search a word") aria-label=t("Search a word")
                prop:value=move || q.get() on:input=move |e| q.set(event_target_value(&e))/>
            <div class="results">{results}</div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Tr;

    #[test]
    fn the_dictionary_finds_words_from_either_side() {
        let e = |k: &str, r: &str, m: &str| {
            (k.to_string(), r.to_string(), Tr { en: m.into(), es: String::new(), pt: String::new() }, "noun".to_string())
        };
        let d = vec![
            e("水", "みず", "water"),
            e("水曜日", "すいようび", "Wednesday"),
            e("", "ウォーター", "water (loanword)"),
            e("火", "ひ", "fire"),
        ];
        assert_eq!(search(&d, "water", "en").iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["みず", "ウォーター"]);
        assert_eq!(search(&d, "水", "en").iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["みず", "すいようび"]);
        assert_eq!(search(&d, "ミズ", "en").len(), 1); // katakana typed, hiragana stored
        assert!(search(&d, "  ", "en").is_empty());
    }
}
