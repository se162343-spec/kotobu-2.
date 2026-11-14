//! Reads the content folder (see content/README.md).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::model::Pack;

pub const LANGS: [&str; 2] = ["ja", "ko"];
pub const UI: [&str; 3] = ["en", "es", "pt"];

pub fn levels(lang: &str) -> &'static [&'static str] {
    match lang {
        "ja" => &["KANA", "N5", "N4", "N3"],
        _ => &["HANGUL", "K1", "K2", "K3"],
    }
}

/// Lessons each level must have (Kotobu 1.0.3).
pub fn expected_lessons(level: &str) -> usize {
    match level {
        "KANA" | "HANGUL" => 24,
        "N5" | "N4" => 150,
        "N3" => 180,
        "K1" | "K2" => 162,
        "K3" => 168,
        _ => 0,
    }
}

#[derive(Clone, Debug)]
pub struct VoiceLine {
    pub lang: String,
    pub hash: String,
    pub slow: bool,
    pub speak: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct ReadingRule {
    pub text: String,
    pub never: String,
    pub why: String,
}

#[derive(Debug, Default)]
pub struct Content {
    pub dir: PathBuf,
    /// (lang, level, ui) -> pack
    pub packs: BTreeMap<(String, String, String), Pack>,
    /// lang -> lesson id -> Tobu course data (readings, cards, goals)
    pub course: BTreeMap<String, Value>,
    pub branches: BTreeMap<String, Value>,
    pub index: BTreeMap<String, Value>,
    pub stories: BTreeMap<String, Value>,
    pub dictionary: BTreeMap<String, Vec<Value>>,
    pub words: BTreeMap<String, Value>,
    pub kanji: Value,
    pub strokes: Value,
    pub checkpoints: Value,
    pub spine: Value,
    /// ui -> {M: english -> translation, P: ...}
    pub i18n: BTreeMap<String, Value>,
    pub voices: Vec<VoiceLine>,
    pub reading_rules: Vec<ReadingRule>,
    /// English lines that are right as they are in every language (names, places)
    pub same_in_all: std::collections::HashSet<String>,
}

fn json<T: serde::de::DeserializeOwned>(dir: &Path, rel: &str) -> Result<T, String> {
    let p = dir.join(rel);
    let s = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{rel}: {e}"))
}

fn tsv(dir: &Path, rel: &str) -> Result<Vec<Vec<String>>, String> {
    let p = dir.join(rel);
    let s = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(s.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').map(str::to_string).collect()).collect())
}

pub fn load(dir: &Path) -> Result<Content, String> {
    let mut c = Content { dir: dir.to_path_buf(), ..Default::default() };
    for lang in LANGS {
        for lv in levels(lang) {
            for ui in UI {
                c.packs.insert((lang.into(), lv.to_string(), ui.into()), json(dir, &format!("lessons/{lang}/{lv}.{ui}.json"))?);
            }
        }
        c.course.insert(lang.into(), json(dir, &format!("lessons/{lang}/course.json"))?);
        c.branches.insert(lang.into(), json(dir, &format!("lessons/{lang}/branches.json"))?);
        c.index.insert(lang.into(), json(dir, &format!("lessons/{lang}/index.json"))?);
        c.stories.insert(lang.into(), json(dir, &format!("stories/{lang}.json"))?);
        c.dictionary.insert(lang.into(), json(dir, &format!("dictionary/{lang}.json"))?);
        c.words.insert(lang.into(), json(dir, &format!("words/{lang}.json"))?);
    }
    c.kanji = json(dir, "kanji/info.json")?;
    c.strokes = json(dir, "kanji/strokes.json")?;
    c.checkpoints = json(dir, "path/checkpoints.json")?;
    c.spine = json(dir, "path/spine.json")?;
    for ui in ["es", "pt"] {
        c.i18n.insert(ui.into(), json(dir, &format!("i18n/{ui}.json"))?);
    }
    for (n, r) in tsv(dir, "voices/lines.tsv")?.into_iter().enumerate().skip(1) {
        let [lang, hash, slow, speak, text]: [String; 5] =
            r.try_into().map_err(|_| format!("voices/lines.tsv line {}: needs 5 columns", n + 1))?;
        c.voices.push(VoiceLine { lang, hash, slow: slow == "1", speak, text });
    }
    for r in tsv(dir, "checks/readings.tsv")? {
        let mut it = r.into_iter();
        let (text, never, why) = (it.next().unwrap_or_default(), it.next().unwrap_or_default(), it.next().unwrap_or_default());
        c.reading_rules.push(ReadingRule { text, never, why });
    }
    c.same_in_all = tsv(dir, "checks/same-in-all-languages.tsv")?.into_iter().filter_map(|r| r.into_iter().next()).collect();
    Ok(c)
}

impl Content {
    pub fn pack(&self, lang: &str, level: &str, ui: &str) -> &Pack {
        &self.packs[&(lang.to_string(), level.to_string(), ui.to_string())]
    }
    /// Core word rows of a level: [front, reading, meaning, topic, ?, example, example translation]
    pub fn core(&self, lang: &str, level: &str) -> &[Value] {
        self.words[lang].get(format!("{level}_CORE")).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }
}
