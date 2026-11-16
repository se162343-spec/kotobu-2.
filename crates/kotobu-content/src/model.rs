//! The lesson format (Kobu's v8: Meet, Hear it, Scene, Your turn).
//! Unknown fields are refused, so a typo in the content is caught when it loads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One level (Kana, N5... or Hangul, K1...) in one meaning language.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub id: String,
    pub units: Vec<Unit>,
    /// furigana for lines that need it: text -> ruby markup
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub furi: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub symbol: String,
    pub lessons: Vec<Lesson>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub minutes: u32,
    pub kind: String,
    pub phrases: Vec<Phrase>,
    pub scene: Scene,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<StoryRef>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryRef {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Phrase {
    pub text: String,
    pub meaning: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub situation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub romanization: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<Gap>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrong_choices: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tiles: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tiles_join_with_space: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardFace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub say: Option<Said>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_kanji: Option<serde_json::Value>,
    pub examples: Vec<Line>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Gap {
    pub before: String,
    pub after: String,
    pub answer: String,
    pub wrong_choices: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardFace {
    pub front: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    pub meaning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    pub text: String,
    pub translation: String,
}

/// A line of Japanese or Korean with its translation (examples, scene lines).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    pub text: String,
    pub translation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub romanization: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub title: String,
    pub blurb: String,
    pub beats: Vec<Beat>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Beat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setting: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phrase: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub your_line: Option<Line>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrong_choices: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<Line>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<Line>,
}

impl Pack {
    pub fn lessons(&self) -> impl Iterator<Item = (&Unit, &Lesson)> {
        self.units.iter().flat_map(|u| u.lessons.iter().map(move |l| (u, l)))
    }
}

impl Lesson {
    /// Every Japanese or Korean line in the lesson, with where it is.
    pub fn lines(&self) -> Vec<(String, &str)> {
        let mut v = vec![];
        for (i, p) in self.phrases.iter().enumerate() {
            v.push((format!("phrase {}", i + 1), p.text.as_str()));
            for (j, e) in p.examples.iter().enumerate() {
                v.push((format!("phrase {} example {}", i + 1, j + 1), e.text.as_str()));
            }
        }
        for (i, b) in self.scene.beats.iter().enumerate() {
            for (name, l) in [("your line", &b.your_line), ("other", &b.other), ("reply", &b.reply)] {
                if let Some(l) = l {
                    v.push((format!("scene beat {} {name}", i + 1), l.text.as_str()));
                }
            }
        }
        v
    }
}
