//! What the screens read: the course (static JSON made by `kotobu-content web`), the map art,
//! and what the learner has done (kept in the browser's storage for now).
use std::collections::{BTreeMap, HashMap};

use chrono::{Local, NaiveDate, Timelike};
use kotobu_core::path::{Progress, Stops};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

// ---------------- the course ----------------

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Tr {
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
    pub lesson: LessonBody,
    #[serde(default)]
    pub furi: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LessonBody {
    #[serde(default)]
    pub phrases: Vec<PhraseView>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct PhraseView {
    pub text: String,
    pub meaning: String,
    pub situation: String,
    pub card: Option<CardView>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CardView {
    pub reading: String,
}

// ---------------- map art (copied from 1.0 by tools/map-art) ----------------

#[derive(Deserialize)]
pub struct Art {
    pub ja: Vec<(String, u32, u32, String)>,
    pub ko: Vec<(String, u32, u32, String)>,
    pub lm: Landmarks,
}

#[derive(Deserialize)]
pub struct Landmarks {
    pub ja: Vec<String>,
    pub ko: Vec<String>,
}

impl Art {
    pub fn load() -> Art {
        serde_json::from_str(include_str!("../assets/map-art.json")).expect("map-art.json is made by tools/map-art")
    }
    pub fn pieces(&self, lang: &str) -> &[(String, u32, u32, String)] {
        if lang == "ko" {
            &self.ko
        } else {
            &self.ja
        }
    }
    /// One of the six district landmarks, as a whole <svg>.
    pub fn landmark(&self, lang: &str, n: usize) -> String {
        let l = if lang == "ko" { &self.lm.ko } else { &self.lm.ja };
        format!(r#"<svg viewBox="0 0 132 96" aria-hidden="true">{}</svg>"#, l[n % l.len()])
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
}

impl Default for Saved {
    fn default() -> Self {
        Saved {
            lang: "ja".into(),
            ui: "en".into(),
            palette: "night".into(),
            theme: "dark".into(),
            done: BTreeMap::new(),
            progress: Progress::default(),
            used_on: None,
        }
    }
}

// shortcut: beta 1 keeps progress in the browser's localStorage; move it to the shell's SQLite store with the 1.0 backup import.
const KEY: &str = "kotobu-2";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

impl Saved {
    pub fn load() -> Saved {
        storage().and_then(|s| s.get_item(KEY).ok()?).and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let (Some(s), Ok(j)) = (storage(), serde_json::to_string(self)) {
            let _ = s.set_item(KEY, &j);
        }
    }

    pub fn stops(&self, today: NaiveDate) -> Stops {
        // No review cards exist until the review screen lands, so the warm-up has nothing due.
        Stops { warmup: true, lesson: self.done.values().any(|d| *d == today), use_it: self.used_on == Some(today) }
    }

    pub fn finish(&mut self, id: &str, today: NaiveDate) {
        self.done.entry(id.to_string()).or_insert(today);
        let stops = self.stops(today);
        self.progress.check_day(stops, today);
    }
}

// ---------------- time ----------------

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// The scenery's time of day, from the clock.
pub fn time_of_day() -> &'static str {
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
        LessonRef { id: id.into(), kind: "phrases".into(), minutes: 10, phrases: 4, story: None, title: Tr::default() }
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
        let d = NaiveDate::from_ymd_opt(2026, 11, 14).unwrap();
        let mut s = Saved::default();
        s.finish("N5.0.0", d);
        s.finish("N5.0.1", d);
        assert_eq!(s.progress.streak.count, 1);
        assert_eq!(s.progress.xp.total, kotobu_core::path::DAY_XP);
    }
}
