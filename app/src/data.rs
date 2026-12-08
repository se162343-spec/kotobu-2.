//! What the screens read: the course (static JSON made by `kotobu-content web`), the map art,
//! and what the learner has done (kept in the browser's storage for now).
use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Local, NaiveDate, Timelike};
use kotobu_core::dates::date_of;
use kotobu_core::path::{DayEvents, Progress, Stops};
use kotobu_core::queue::{self, DayStats};
use kotobu_core::scheduler::{self, Card, Options, Srs};
use kotobu_core::Rng;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

// ---------------- the course ----------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tr {
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub es: String,
    #[serde(default)]
    pub pt: String,
}

impl Tr {
    pub fn get(&self, ui: &str) -> String {
        let s = match ui {
            "es" => &self.es,
            "pt" => &self.pt,
            _ => &self.en,
        };
        if s.is_empty() {
            self.en.clone()
        } else {
            s.clone()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Level {
    pub id: String,
    pub units: Vec<Unit>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Unit {
    pub title: Tr,
    pub lessons: Vec<LessonRef>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LessonRef {
    pub id: String,
    pub kind: String,
    pub minutes: u32,
    pub phrases: u32,
    pub story: Option<String>,
    pub title: Tr,
    /// the lesson's scene, and one line on what it is for (Beta 10 map)
    #[serde(default)]
    pub scene: Tr,
    #[serde(default)]
    pub goal: Tr,
}

/// Where a lesson sits: level, unit, lesson (all indices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub level: usize,
    pub unit: usize,
    pub lesson: usize,
}

/// The first lesson on the line not yet done.
pub fn next_stop(levels: &[Level], done: &BTreeMap<String, NaiveDate>) -> Option<At> {
    levels.iter().enumerate().find_map(|(li, l)| {
        l.units
            .iter()
            .enumerate()
            .find_map(|(ui, u)| u.lessons.iter().position(|x| !done.contains_key(&x.id)).map(|k| At { level: li, unit: ui, lesson: k }))
    })
}

#[derive(Clone, Debug, Deserialize)]
pub struct LessonFile {
    pub lesson: Lesson,
    #[serde(default)]
    pub furi: HashMap<String, String>,
    pub branch: Option<Branch>,
    #[serde(default)]
    pub cards: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Branch {
    #[serde(flatten)]
    pub line: Line,
    pub reply: Line,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub phrases: Vec<Phrase>,
    pub scene: Scene,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Phrase {
    pub text: String,
    pub meaning: String,
    pub note: String,
    pub situation: String,
    pub ruby: String,
    pub reading: String,
    pub romanization: String,
    pub gap: Option<Gap>,
    pub wrong_choices: Vec<String>,
    pub tiles: Vec<String>,
    pub tiles_join_with_space: bool,
    pub card: Option<CardFace>,
    pub say: Option<Said>,
    pub new_kanji: Vec<String>,
    pub examples: Vec<Line>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Gap {
    pub before: String,
    pub after: String,
    pub answer: String,
    pub wrong_choices: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CardFace {
    pub front: String,
    pub reading: String,
    pub meaning: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Said {
    pub text: String,
    pub translation: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Line {
    pub speaker: String,
    pub text: String,
    pub translation: String,
    pub reading: String,
    pub ruby: String,
    pub romanization: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub title: String,
    pub blurb: String,
    pub beats: Vec<Beat>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Beat {
    pub setting: String,
    pub phrase: usize,
    pub your_line: Option<Line>,
    pub prompt: String,
    pub wrong_choices: Vec<String>,
    pub other: Option<Line>,
    pub reply: Option<Line>,
}

/// A flashcard's text (assets/content/<lang>/cards.json).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CardInfo {
    pub id: String,
    pub home: String,
    pub front: String,
    pub reading: String,
    pub meaning: Tr,
    pub ex: String,
    pub exm: Tr,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct StoryRef {
    pub id: String,
    pub lv: String,
    pub tj: String,
    pub te: Tr,
    pub arc: Tr,
    pub pic: Option<String>,
    pub home: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Story {
    pub id: String,
    pub tj: String,
    pub te: Tr,
    pub mode: String,
    pub pages: Vec<Page>,
    /// word number -> [word, reading, meaning, part of speech]
    pub words: HashMap<String, (String, String, Tr, String)>,
    pub q: Vec<Question>,
    pub g: Vec<Grammar>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Page {
    pub pic: Option<String>,
    pub lines: Vec<StoryLine>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct StoryLine {
    pub tr: Tr,
    /// [shown, reading, furigana parts or 0, word number or -1, form or 0, kind: 0 word 1 particle 2 mark 3 name]
    pub t: Vec<(String, String, serde_json::Value, i64, serde_json::Value, u8)>,
}

/// A question with its answers; the right one is first unless `ok` says otherwise.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Question {
    pub q: Tr,
    pub a: Vec<Tr>,
    pub ok: usize,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Grammar {
    pub page: usize,
    pub line: usize,
    pub t: String,
    pub e: Tr,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Checkpoint {
    pub id: String,
    pub st: u32,
    pub kind: String,
    pub title: Tr,
    pub intro: Tr,
    pub lines: Vec<(String, Tr)>,
    pub qs: Vec<Question>,
}

/// [kanji or "", word, meaning, part of speech]
pub type DictEntry = (String, String, Tr, String);
/// meaning, on reading, kun reading, level
pub type KanjiInfo = (Tr, String, String, serde_json::Value);
pub type Strokes = HashMap<String, Vec<Vec<(f64, f64)>>>;

/// How much the whole page is zoomed for a text size (see `.app { zoom }` in app.css).
pub fn page_zoom(text: u32) -> f64 {
    match text {
        130 => 1.3,
        115 => 1.15,
        _ => 1.08,
    }
}

// ---------------- what the learner has done ----------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub lang: String,
    pub ui: String,
    pub palette: String,
    pub theme: String,
    /// lesson id -> the day it was finished (ids never repeat across languages)
    pub done: BTreeMap<String, NaiveDate>,
    pub progress: Progress,
    pub used_on: Option<NaiveDate>,
    /// every card the learner has met (cards come only from finished lessons)
    pub cards: Vec<Card>,
    pub day_stats: Option<DayStats>,
    pub warm_on: Option<NaiveDate>,
    /// cards handed out by today's lessons: new cards wait until tomorrow, all others are due at once
    pub fresh: (Option<NaiveDate>, Vec<String>),
    /// cards missed in the last session: they come first next time
    pub missed: Vec<String>,
    /// story id -> the day it was read
    pub read: BTreeMap<String, NaiveDate>,
    /// checkpoint id -> the day it was passed
    pub passed: BTreeMap<String, NaiveDate>,
    /// "f" or "m"
    pub voice: String,
    /// "kotobu" (the clips, offline) or "google" (online); each is the other's backup
    pub engine: String,
    /// the sound effects (clicks, right and wrong, chimes)
    pub sfx: bool,
    /// flashcards: four answer buttons (Again, Hard, Good, Easy) instead of Don't remember and Remember
    pub four: bool,
    /// how loud they are, 10 to 100 (the first beta played at 100; 40 is the new default)
    pub sfx_vol: u32,
    /// 100, 115 or 130
    pub text: u32,
    pub easy_read: bool,
    /// "auto" follows the clock; or morning, afternoon, evening, night
    pub sky: String,
    pub furigana: bool,
    /// Beta 14: furigana only over kanji the learner doesn't know well yet
    pub furi_new: bool,
    pub romaji: bool,
    /// "HH:MM", or empty for no reminder
    pub reminder: String,
    pub reminder_asked: bool,
    /// the Start screen is done
    pub started: bool,
    /// languages whose letters the learner said they can already read
    pub reads: Vec<String>,
    pub seen_version: String,
    /// day -> (cards answered, remembered)
    pub log: BTreeMap<NaiveDate, (u32, u32)>,
    pub games: u32,
    pub name: String,
    /// one of `icons::AVATARS`; empty is the plain person
    pub avatar: String,
    /// the learner's own photo (a small square JPEG as a data URL); empty uses `avatar`
    pub photo: String,
    /// words the learner added in the Library
    pub custom: Vec<CardInfo>,
    /// card schedules from a 1.0 backup, by the card's text, until their deck is opened
    pub pending: Vec<(String, Srs)>,
    /// which look the learner has been moved to: 1 = Sumi (2.0 beta 6) became the default once;
    /// a save from before beta 6 has no such field and reads as 0
    #[serde(default)]
    pub look: u32,
    /// Beta 14's Discover: the day, and each useful word met that day (id, true when marked Hard)
    pub disc: (Option<NaiveDate>, Vec<(String, bool)>),
    /// Beta 16: day -> right and asked for each skill (listening, reading, writing, speaking)
    pub skills: BTreeMap<NaiveDate, [(u32, u32); 4]>,
    /// Beta 16: a light day (too many cards waiting): the cards take the lesson's place, streak safe
    pub light: Option<NaiveDate>,
    /// Beta 18: the daily goal, in lessons (1 Relaxed, 2 Steady, 3 Serious)
    pub goal: u32,
    /// Beta 18: the Monday of the week the free streak pass was last given
    pub free_freeze: Option<NaiveDate>,
}

impl Default for Saved {
    fn default() -> Self {
        Saved {
            lang: "ja".into(),
            ui: "en".into(),
            palette: "sumi".into(),
            theme: "dark".into(),
            done: BTreeMap::new(),
            progress: Progress::default(),
            used_on: None,
            cards: vec![],
            day_stats: None,
            warm_on: None,
            fresh: (None, vec![]),
            missed: vec![],
            read: BTreeMap::new(),
            passed: BTreeMap::new(),
            voice: "f".into(),
            engine: "kotobu".into(),
            sfx: true,
            four: false,
            sfx_vol: 40,
            text: 100,
            easy_read: false,
            sky: "auto".into(),
            furigana: true,
            furi_new: false,
            romaji: true,
            reminder: String::new(),
            reminder_asked: false,
            started: false,
            reads: vec![],
            seen_version: String::new(),
            log: BTreeMap::new(),
            games: 0,
            name: String::new(),
            avatar: String::new(),
            photo: String::new(),
            custom: vec![],
            pending: vec![],
            look: 2,
            disc: (None, vec![]),
            skills: BTreeMap::new(),
            light: None,
            goal: 1,
            free_freeze: None,
        }
    }
}

// shortcut: beta 1 keeps progress in the browser's localStorage; move it to the shell's SQLite store with the 1.0 backup import.
const KEY: &str = "kotobu-2";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

impl Saved {
    /// Beta 6 makes Sumi (ink on paper) the look: anyone still on an older look moves to it once,
    /// on the light side; after that their own choice stands.
    pub fn sumi_once(&mut self) {
        if self.look < 1 {
            self.palette = "sumi".into();
            self.theme = "light".into();
            self.look = 1;
        }
        // Beta 18: Ink (Sumi on the dark side) becomes the default look, once
        if self.look < 2 {
            self.palette = "sumi".into();
            self.theme = "dark".into();
            self.look = 2;
        }
    }

    pub fn load() -> Saved {
        let mut s: Saved = storage().and_then(|s| s.get_item(KEY).ok()?).and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        s.sumi_once();
        s
    }

    pub fn save(&self) {
        if let (Some(s), Ok(j)) = (storage(), serde_json::to_string(self)) {
            let _ = s.set_item(KEY, &j);
        }
    }

    /// This language's cards (card ids start with the lesson id or "ja:" / "ko:").
    pub fn mine(&self, lang: &str) -> Vec<usize> {
        (0..self.cards.len()).filter(|&i| card_lang(&self.cards[i].id) == lang).collect()
    }

    /// Cards waiting today in this language, capped like the warm-up.
    pub fn due(&self, lang: &str, now: i64) -> Vec<usize> {
        let today = chrono::DateTime::from_timestamp_millis(now).map(|t| t.with_timezone(&Local).date_naive());
        let fresh = |id: &String| self.fresh.0 == today && self.fresh.1.contains(id);
        // a card met in a lesson (no schedule yet) is first asked the day after
        let due = |c: &Card| queue::is_due(c, now) || (c.srs.is_none() && !fresh(&c.id));
        let mut d: Vec<usize> = self
            .mine(lang)
            .into_iter()
            .filter(|&i| queue::is_active(&self.cards[i]) && due(&self.cards[i]) && !self.undiscovered(i, today))
            .collect();
        // yesterday's misses first, then the oldest and the weakest
        d.sort_by_key(|&i| {
            let srs = self.cards[i].srs.as_ref();
            (!self.missed.contains(&self.cards[i].id), srs.and_then(|s| s.due), srs.map_or(0, |s| s.level))
        });
        d
    }

    /// What the Review screen offers: the due cards, then today's lesson cards, so the
    /// flashcards are there the moment a lesson ends (the warm-up still waits a day for them).
    pub fn ready(&self, lang: &str, now: i64) -> Vec<usize> {
        let mut d = self.due(lang, now);
        let today = chrono::DateTime::from_timestamp_millis(now).map(|t| t.with_timezone(&Local).date_naive());
        let new = self.mine(lang).into_iter().filter(|&i| {
            self.cards[i].srs.is_none() && queue::is_active(&self.cards[i]) && !d.contains(&i) && !self.undiscovered(i, today)
        });
        let new: Vec<usize> = new.collect();
        d.extend(new);
        d
    }

    /// A useful word (a core word from the word lists, not a lesson phrase) waits for Discover until it is met there.
    pub fn undiscovered(&self, i: usize, today: Option<NaiveDate>) -> bool {
        let c = &self.cards[i];
        c.srs.is_none() && is_core_word(&c.id) && !(self.disc.0 == today && self.disc.1.iter().any(|(id, _)| id == &c.id))
    }

    /// Useful words from earlier days still waiting for Discover.
    pub fn has_backlog(&self, lang: &str, today: NaiveDate) -> bool {
        let fresh = |id: &String| self.fresh.0 == Some(today) && self.fresh.1.contains(id);
        self.mine(lang).into_iter().any(|i| self.undiscovered(i, Some(today)) && !fresh(&self.cards[i].id))
    }

    /// Today's Discover words (id, marked Hard).
    pub fn disc_today(&self) -> Vec<(String, bool)> {
        if self.disc.0 == Some(today()) {
            self.disc.1.clone()
        } else {
            vec![]
        }
    }

    /// Discover: a new useful word met, marked Easy (first review in 3 days) or Hard (back in today's flashcards).
    pub fn discover(&mut self, id: &str, hard: bool, now: i64) {
        let day = date_of(now);
        if self.disc.0 != Some(day) {
            self.disc = (Some(day), vec![]);
        }
        self.disc.1.retain(|(x, _)| x != id);
        self.disc.1.push((id.to_string(), hard));
        let i = match self.cards.iter().position(|c| c.id == id) {
            Some(i) => i,
            None => {
                self.cards.push(Card { id: id.to_string(), skip_check: true, ..Card::default() });
                self.cards.len() - 1
            }
        };
        if !hard {
            self.answer(i, 3, now);
            if let Some(srs) = self.cards[i].srs.as_mut() {
                scheduler::easy_first_seen(srs, now);
            }
        }
    }

    /// Beta 18: a day counts for the streak with one lesson, conversation or unit test done, or a review
    /// session finished. Reviews never hold a lesson back any more.
    pub fn stops(&self, today: NaiveDate) -> Stops {
        let lesson = self.done.values().any(|d| *d == today)
            || self.passed.iter().any(|(k, d)| k.starts_with("unit:") && *d == today)
            || self.warm_on == Some(today);
        Stops { warmup: true, lesson, use_it: self.used_on == Some(today) }
    }

    /// Beta 18: lessons, conversations and unit tests finished today in this language (for the daily goal).
    pub fn lessons_today(&self, lang: &str, today: NaiveDate) -> u32 {
        let stops = self.done.iter().filter(|(id, d)| **d == today && card_lang(id) == lang).count();
        let tests = self.passed.iter().filter(|(k, d)| **d == today && k.strip_prefix("unit:").is_some_and(|u| card_lang(u) == lang)).count();
        (stops + tests) as u32
    }

    /// Beta 18: one free streak pass each week (held one at a time, used by itself on a missed day).
    pub fn weekly_freeze(&mut self, day: NaiveDate) {
        let monday = day - chrono::Duration::days(day.weekday().num_days_from_monday() as i64);
        if self.free_freeze != Some(monday) {
            self.free_freeze = Some(monday);
            self.progress.streak.freeze = self.progress.streak.freeze.max(1);
        }
    }

    pub fn check_day(&mut self) -> DayEvents {
        let day = today();
        self.weekly_freeze(day);
        let stops = self.stops(day);
        self.progress.check_day(stops, day)
    }

    /// A lesson is finished: mark it and hand out its cards (new and due today).
    pub fn finish(&mut self, id: &str, card_ids: &[String], today: NaiveDate) {
        if self.done.insert(id.to_string(), today).is_none() {
            if self.fresh.0 != Some(today) {
                self.fresh = (Some(today), vec![]);
            }
            for c in card_ids {
                self.fresh.1.push(c.clone());
                if !self.cards.iter().any(|x| &x.id == c) {
                    self.cards.push(Card { id: c.clone(), skip_check: true, ..Card::default() });
                }
            }
        }
        self.weekly_freeze(today);
        let stops = self.stops(today);
        self.progress.check_day(stops, today);
    }

    /// Every finished lesson's cards are in the deck (after a restore or a skipped level they may not be yet).
    /// Returns true if anything was added.
    pub fn adopt(&mut self, deck: &[CardInfo]) -> bool {
        let have: std::collections::HashSet<&str> = self.cards.iter().map(|c| c.id.as_str()).collect();
        let new: Vec<Card> = deck
            .iter()
            .filter(|c| self.done.contains_key(&c.home) && !have.contains(c.id.as_str()))
            .map(|c| Card {
                id: c.id.clone(),
                skip_check: true,
                srs: self.pending.iter().find(|p| p.0 == c.front).map(|p| p.1.clone()),
                ..Card::default()
            })
            .collect();
        // saved schedules for this deck's words have had their chance
        let fronts: std::collections::HashSet<&str> = deck.iter().map(|c| c.front.as_str()).collect();
        self.pending.retain(|p| !fronts.contains(p.0.as_str()));
        let any = !new.is_empty();
        self.cards.extend(new);
        any
    }

    /// One answer on a card (grade 1..4), scheduled by the engine.
    pub fn answer(&mut self, i: usize, grade: u8, now: i64) {
        self.schedule(i, grade, now);
        let e = self.log.entry(date_of(now)).or_default();
        e.0 += 1;
        e.1 += (grade > 1) as u32;
    }

    /// The engine's part of an answer, without counting it as a flashcard review.
    fn schedule(&mut self, i: usize, grade: u8, now: i64) {
        let load = queue::due_load_of(&self.cards);
        let mut rng = Rng::seeded(now as u32 ^ i as u32);
        if let Ok((mut srs, _)) = scheduler::review(self.cards[i].srs.as_ref(), grade, now, &Options::default(), Some(&load), &mut rng) {
            if grade == 1 {
                // Beta 14: "Don't remember" moves the card to tomorrow, one Retention level down
                scheduler::soften_lapse(self.cards[i].srs.as_ref(), &mut srs, now);
            }
            self.cards[i].srs = Some(srs);
        }
        let id = self.cards[i].id.clone();
        self.missed.retain(|m| m != &id);
        if grade == 1 {
            self.missed.push(id);
        }
    }

    /// Beta 16: one shared memory. A word met in a game, a story or a lesson's Rewind: a right answer on a word
    /// that is due within two days counts as its review (so it moves on, and is not asked again on the
    /// flashcards); a miss puts it first in the next Discover. A word not yet scheduled is left to its first
    /// flashcard, and an answer far ahead of time changes nothing: games alone never master a word.
    pub fn touch(&mut self, id: &str, right: bool, now: i64) {
        let Some(i) = self.cards.iter().position(|c| c.id == id) else { return };
        let Some(srs) = self.cards[i].srs.as_ref() else { return };
        if right {
            if srs.due.is_none_or(|d| d <= now + 2 * kotobu_core::dates::DAY) {
                self.answer(i, scheduler::GOOD, now);
            }
        } else if !self.missed.iter().any(|m| m == id) {
            self.missed.push(id.to_string());
        }
    }

    /// Beta 16: a lesson phrase built or said with no miss starts its schedule at once (a first review in a
    /// few days, not tomorrow); a missed one stays new and comes first in tomorrow's Discover.
    pub fn after_lesson(&mut self, solid: &[String], shaky: &[String], now: i64) {
        for id in solid {
            if let Some(i) = self.cards.iter().position(|c| &c.id == id && c.srs.is_none()) {
                self.schedule(i, scheduler::GOOD, now);
            }
        }
        for id in shaky {
            if self.cards.iter().any(|c| &c.id == id) && !self.missed.contains(id) {
                self.missed.push(id.clone());
            }
        }
    }

    /// Beta 16: one more answer for a skill (0 listening, 1 reading, 2 writing, 3 speaking).
    pub fn skill(&mut self, k: usize, right: bool) {
        let day = today();
        let e = self.skills.entry(day).or_default();
        e[k.min(3)].1 += 1;
        e[k.min(3)].0 += right as u32;
        // two weeks is all the balance needs
        while self.skills.len() > 14 {
            self.skills.pop_first();
        }
    }

    /// Each skill over the last seven days: (right, asked).
    pub fn skill_week(&self, day: NaiveDate) -> [(u32, u32); 4] {
        let from = day - chrono::Duration::days(6);
        let mut out = [(0, 0); 4];
        for (_, v) in self.skills.range(from..=day) {
            for k in 0..4 {
                out[k].0 += v[k].0;
                out[k].1 += v[k].1;
            }
        }
        out
    }

    /// The skill to lean on today: the weakest one with enough answers this week, else the least practised.
    pub fn weakest_skill(&self, day: NaiveDate) -> Option<usize> {
        let w = self.skill_week(day);
        if w.iter().all(|x| x.1 == 0) {
            return None;
        }
        // a skill hardly practised is the weakest; otherwise the lowest share right
        let score = |k: usize| if w[k].1 < 3 { -1.0 } else { w[k].0 as f64 / w[k].1 as f64 };
        (0..4).min_by(|&a, &b| score(a).total_cmp(&score(b)))
    }

    /// Beta 16: too many cards waiting today makes it a light day (decided once, the first time today).
    pub fn check_light(&mut self, lang: &str, day: NaiveDate, now: i64) -> bool {
        if self.light != Some(day) && !self.done.values().any(|d| *d == day) && self.due(lang, now).len() > LIGHT_DAY {
            self.light = Some(day);
            return true;
        }
        false
    }

    pub fn is_light(&self, day: NaiveDate) -> bool {
        self.light == Some(day)
    }

    pub fn used(&mut self) -> DayEvents {
        self.used_on = Some(today());
        self.check_day()
    }
}

/// Beta 16: more cards than this waiting makes a light day.
pub const LIGHT_DAY: usize = 40;
/// On a light day Discover takes this many cards.
pub const LIGHT_CAP: usize = 40;

/// Beta 16: one strength for every word, the same five dots everywhere: 1 New (met), 2 Learning,
/// 3 Familiar (a few days between reviews), 4 Strong (more than a week), 5 Mastered (three weeks and more).
pub fn strength(srs: Option<&Srs>) -> u8 {
    match srs {
        None => 1,
        Some(x) if x.last_reviewed.is_none() => 1,
        Some(x) => match x.level {
            0 | 1 => 2,
            2 => 3,
            3 | 4 => 4,
            _ => 5,
        },
    }
}

pub fn stage_name(n: u8) -> String {
    t(["New", "Learning", "Familiar", "Strong", "Mastered"][(n.clamp(1, 5) - 1) as usize])
}


/// A core word from the word lists ("ja:N5:12"), not a lesson phrase ("N5.1.2#0") or the learner's own word ("ja:x:3").
pub fn is_core_word(id: &str) -> bool {
    let p: Vec<&str> = id.split(':').collect();
    p.len() == 3 && p[1] != "x"
}

pub fn card_lang(id: &str) -> &'static str {
    if id.starts_with("ko:") || id.starts_with("HANGUL") || (id.starts_with('K') && !id.starts_with("KANA")) {
        "ko"
    } else {
        "ja"
    }
}

pub fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

// ---------------- time ----------------

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}


/// The sky the learner chose, or the clock's.
pub fn sky_of(s: &Saved) -> &'static str {
    match s.sky.as_str() {
        "morning" => "morning",
        "afternoon" => "afternoon",
        "evening" => "evening",
        "night" => "night",
        _ => clock_time_of_day(),
    }
}

fn clock_time_of_day() -> &'static str {
    match Local::now().hour() {
        5..=10 => "morning",
        11..=16 => "afternoon",
        17..=19 => "evening",
        _ => "night",
    }
}

// ---------------- fetching ----------------

pub async fn fetch_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let w = web_sys::window().ok_or("no window")?;
    let resp = JsFuture::from(w.fetch_with_str(url)).await.map_err(|e| format!("{url}: {e:?}"))?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| format!("{url}: not a response"))?;
    if !resp.ok() {
        return Err(format!("{url}: {}", resp.status()));
    }
    let text = JsFuture::from(resp.text().map_err(|e| format!("{e:?}"))?).await.map_err(|e| format!("{e:?}"))?;
    serde_json::from_str(&text.as_string().unwrap_or_default()).map_err(|e| format!("{url}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lesson(id: &str) -> LessonRef {
        LessonRef {
            id: id.into(),
            kind: "phrases".into(),
            minutes: 10,
            phrases: 4,
            story: None,
            title: Tr::default(),
            scene: Tr::default(),
            goal: Tr::default(),
        }
    }

    #[test]
    fn next_stop_skips_what_is_done() {
        let unit = |ids: &[&str]| Unit { title: Tr::default(), lessons: ids.iter().map(|i| lesson(i)).collect() };
        let levels = vec![Level { id: "N5".into(), units: vec![unit(&["a", "b"]), unit(&["c", "d"])] }];
        let mut done = BTreeMap::new();
        assert_eq!(next_stop(&levels, &done), Some(At { level: 0, unit: 0, lesson: 0 }));
        let d = NaiveDate::from_ymd_opt(2026, 11, 14).unwrap();
        done.insert("a".to_string(), d);
        done.insert("b".to_string(), d);
        assert_eq!(next_stop(&levels, &done), Some(At { level: 0, unit: 1, lesson: 0 }));
        done.insert("c".to_string(), d);
        done.insert("d".to_string(), d);
        assert_eq!(next_stop(&levels, &done), None);
    }

    #[test]
    fn finishing_a_lesson_pays_the_day_once() {
        let d = today();
        let mut s = Saved::default();
        s.finish("N5.0.0", &["N5.0.0#0".to_string()], d);
        s.finish("N5.0.1", &[], d);
        assert_eq!(s.cards.len(), 1);
        assert_eq!(s.progress.streak.count, 1);
        assert_eq!(s.progress.xp.total, kotobu_core::path::DAY_XP);
    }

    const NOW: i64 = 1_765_000_000_000;

    fn scheduled(id: &str, due: i64, level: u8) -> Card {
        Card::with(
            id,
            Srs { level, interval: 3, due: Some(due), last_reviewed: Some(NOW - 3 * kotobu_core::dates::DAY), reps: 2, ..Srs::default() },
        )
    }

    #[test]
    fn strength_is_five_steps() {
        assert_eq!(strength(None), 1);
        assert_eq!(strength(Some(&Srs { level: 0, ..Srs::default() })), 1, "never reviewed is new");
        let at = |level| strength(Some(&Srs { level, last_reviewed: Some(NOW), ..Srs::default() }));
        assert_eq!([at(1), at(2), at(3), at(4), at(5), at(6)], [2, 3, 4, 4, 5, 5]);
    }

    #[test]
    fn games_and_stories_share_the_cards_memory() {
        let day = kotobu_core::dates::DAY;
        let mut s = Saved::default();
        s.cards = vec![scheduled("ja:N5:1", NOW + day, 2), scheduled("ja:N5:2", NOW + 20 * day, 4), Card::new("ja:N5:3")];
        // right on a word nearly due: it counts as its review and moves on
        s.touch("ja:N5:1", true, NOW);
        assert!(s.cards[0].srs.as_ref().and_then(|x| x.due).unwrap() > NOW + day);
        // right far ahead of time, or on a word never reviewed: nothing changes
        let before = s.cards[1].clone();
        s.touch("ja:N5:2", true, NOW);
        s.touch("ja:N5:3", true, NOW);
        assert_eq!(s.cards[1], before);
        assert!(s.cards[2].srs.is_none());
        // a miss: first in the next Discover, schedule untouched
        s.touch("ja:N5:2", false, NOW);
        assert_eq!(s.missed, vec!["ja:N5:2".to_string()]);
        assert_eq!(s.cards[1], before);
    }

    #[test]
    fn a_lesson_feeds_the_memory() {
        let mut s = Saved::default();
        s.cards = vec![Card::new("N5.0.0#0"), Card::new("N5.0.0#1")];
        s.after_lesson(&["N5.0.0#0".into()], &["N5.0.0#1".into()], NOW);
        assert!(s.cards[0].srs.is_some(), "a phrase produced with no miss is scheduled");
        assert!(s.cards[1].srs.is_none());
        assert!(s.missed.contains(&"N5.0.0#1".to_string()));
        assert!(s.log.is_empty(), "not counted as a flashcard review");
    }

    #[test]
    fn the_weakest_skill_leads() {
        let mut s = Saved::default();
        assert_eq!(s.weakest_skill(today()), None);
        for _ in 0..5 {
            s.skill(0, false);
            s.skill(1, true);
            s.skill(2, true);
            s.skill(3, true);
        }
        assert_eq!(s.weakest_skill(today()), Some(0));
        s.skill(0, true);
        let w = s.skill_week(today());
        assert_eq!(w[0], (1, 6));
    }

    #[test]
    fn many_cards_waiting_make_a_light_day_that_keeps_the_streak() {
        let day = today();
        let mut s = Saved::default();
        s.cards = (0..LIGHT_DAY + 1).map(|i| scheduled(&format!("ja:N5:{i}"), NOW - kotobu_core::dates::DAY, 2)).collect();
        assert!(s.check_light("ja", day, NOW));
        assert!(!s.check_light("ja", day, NOW), "decided once a day");
        assert!(!s.stops(day).lesson);
        s.warm_on = Some(day);
        assert!(s.stops(day).lesson, "clearing the cards stands in for the lesson");
    }
}

// ---------------- the app's own words, in the learner's language ----------------

thread_local! {
    static WORDS: std::cell::RefCell<HashMap<String, String>> = Default::default();
}

/// Spanish or Portuguese for the app's own text (assets/content/ui.<lang>.json); English is the key.
pub fn set_words(m: HashMap<String, String>) {
    WORDS.with(|w| *w.borrow_mut() = m);
}

pub fn t(en: &str) -> String {
    WORDS.with(|w| w.borrow().get(en).cloned()).unwrap_or_else(|| en.to_string())
}

#[cfg(test)]
mod lang_tests {
    #[test]
    fn kana_lessons_are_japanese() {
        assert_eq!(super::card_lang("KANA.0.0"), "ja");
        assert_eq!(super::card_lang("K1.0.1"), "ko");
        assert_eq!(super::card_lang("HANGUL.0.0"), "ko");
    }

    #[test]
    fn useful_words_wait_for_discover() {
        let mut s = super::Saved::default();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        s.finish("N5.0.0", &["N5.0.0#0".to_string(), "ja:N5:3".to_string(), "ja:N5:4".to_string()], day);
        let at = |d: chrono::NaiveDate| d.and_hms_opt(12, 0, 0).unwrap().and_local_timezone(chrono::Local).unwrap().timestamp_millis();
        let next = day.succ_opt().unwrap();
        assert_eq!(s.due("ja", at(next)).len(), 1, "only the phrase card; the useful words wait for Discover");
        s.discover("ja:N5:3", false, at(next));
        s.discover("ja:N5:4", true, at(next));
        let w3 = s.cards.iter().find(|c| c.id == "ja:N5:3").unwrap();
        assert_eq!(w3.srs.as_ref().unwrap().due, Some(kotobu_core::dates::start_of_day(at(next), 3)), "Easy: back in 3 days");
        assert!(s.disc.1.iter().any(|(id, hard)| id == "ja:N5:4" && *hard));
        assert!(s.cards.iter().any(|c| c.id == "ja:N5:4" && c.srs.is_none()));
    }

    #[test]
    fn lesson_cards_come_back_the_next_day() {
        let mut s = super::Saved::default();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        s.finish("N5.0.0", &["N5.0.0#0".to_string()], day);
        let at = |d: chrono::NaiveDate| d.and_hms_opt(12, 0, 0).unwrap().and_local_timezone(chrono::Local).unwrap().timestamp_millis();
        assert!(s.due("ja", at(day)).is_empty());
        assert_eq!(s.ready("ja", at(day)).len(), 1, "Review offers the lesson's cards the same day");
        assert_eq!(s.due("ja", at(day.succ_opt().unwrap())).len(), 1);
    }
}
