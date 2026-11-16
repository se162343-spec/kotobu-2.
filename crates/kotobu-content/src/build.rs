//! Compiles checked content into one SQLite database (`kotobu-content.db`).
//! The app opens it read-only. Lesson bodies are stored as JSON in the
//! lesson format of `model.rs`, one copy per meaning language.

use std::path::Path;

use rusqlite::{params, Connection};
use serde_json::Value;

use crate::load::{levels, Content, LANGS, UI};

pub const SCHEMA_VERSION: u32 = 1;

const SCHEMA: &str = "
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE level (lang TEXT NOT NULL, id TEXT PRIMARY KEY, ord INTEGER NOT NULL, name TEXT NOT NULL);
CREATE TABLE unit (lang TEXT NOT NULL, level TEXT NOT NULL, id TEXT PRIMARY KEY, ord INTEGER NOT NULL, symbol TEXT NOT NULL,
  title_en TEXT NOT NULL, title_es TEXT NOT NULL, title_pt TEXT NOT NULL);
CREATE TABLE lesson (id TEXT PRIMARY KEY, lang TEXT NOT NULL, level TEXT NOT NULL, unit TEXT NOT NULL, ord INTEGER NOT NULL,
  kind TEXT NOT NULL, minutes INTEGER NOT NULL, story TEXT,
  title_en TEXT NOT NULL, title_es TEXT NOT NULL, title_pt TEXT NOT NULL,
  body_en TEXT NOT NULL, body_es TEXT NOT NULL, body_pt TEXT NOT NULL,
  course TEXT, branches TEXT, words TEXT);
CREATE TABLE furigana (lang TEXT NOT NULL, text TEXT NOT NULL, ruby TEXT NOT NULL, PRIMARY KEY (lang, text));
CREATE TABLE word (lang TEXT NOT NULL, level TEXT NOT NULL, idx INTEGER NOT NULL, front TEXT NOT NULL, reading TEXT NOT NULL,
  meaning TEXT NOT NULL, topic INTEGER, example TEXT, example_meaning TEXT, home_lesson TEXT, PRIMARY KEY (lang, level, idx));
CREATE TABLE story (id TEXT PRIMARY KEY, lang TEXT NOT NULL, level TEXT NOT NULL, title TEXT NOT NULL, title_en TEXT NOT NULL,
  home_lesson TEXT, body TEXT NOT NULL);
CREATE TABLE story_word (lang TEXT NOT NULL, idx INTEGER NOT NULL, word TEXT NOT NULL, reading TEXT NOT NULL, meaning TEXT NOT NULL,
  note TEXT NOT NULL, PRIMARY KEY (lang, idx));
CREATE TABLE grammar (lang TEXT NOT NULL, id TEXT NOT NULL, body TEXT NOT NULL, PRIMARY KEY (lang, id));
CREATE TABLE dictionary (lang TEXT NOT NULL, word TEXT NOT NULL, reading TEXT NOT NULL, meaning TEXT NOT NULL, pos TEXT NOT NULL);
CREATE INDEX dictionary_word ON dictionary (lang, word);
CREATE INDEX dictionary_reading ON dictionary (lang, reading);
CREATE TABLE kanji (ch TEXT PRIMARY KEY, meaning TEXT NOT NULL, onyomi TEXT NOT NULL, kunyomi TEXT NOT NULL, level INTEGER, strokes TEXT);
CREATE TABLE kana_strokes (ch TEXT PRIMARY KEY, strokes TEXT NOT NULL);
CREATE TABLE checkpoint (lang TEXT NOT NULL, id TEXT NOT NULL, body TEXT NOT NULL, PRIMARY KEY (lang, id));
CREATE TABLE translation (ui TEXT NOT NULL, en TEXT NOT NULL, text TEXT NOT NULL, PRIMARY KEY (ui, en));
CREATE TABLE voice_line (lang TEXT NOT NULL, hash TEXT NOT NULL, text TEXT NOT NULL, speak TEXT NOT NULL, slow INTEGER NOT NULL,
  PRIMARY KEY (lang, hash));
CREATE INDEX voice_line_text ON voice_line (lang, text);
";

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn js(v: &impl serde::Serialize) -> String {
    serde_json::to_string(v).unwrap()
}

/// Write the database to `out` (replacing it). The content must have passed `check`.
pub fn build(c: &Content, out: &Path) -> rusqlite::Result<()> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    }
    let tmp = out.with_extension("db.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut db = Connection::open(&tmp)?;
    db.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;")?;
    db.execute_batch(SCHEMA)?;
    let t = db.transaction()?;
    t.execute("INSERT INTO meta VALUES ('schema', ?1)", params![SCHEMA_VERSION.to_string()])?;

    for lang in LANGS {
        let names = &c.index[lang]["names"];
        let spine = &c.spine[lang];
        // (level, index in that level's list) -> home lesson
        let word_home: std::collections::HashMap<(&str, u64), &str> = spine["w"]
            .as_object()
            .into_iter()
            .flatten()
            .flat_map(|(l, ws)| {
                let lv = l.split('.').next().unwrap_or("");
                ws.as_array().into_iter().flatten().filter_map(|w| w.as_u64()).map(move |w| ((lv, w), l.as_str()))
            })
            .collect();
        for (ord, lv) in levels(lang).iter().enumerate() {
            t.execute("INSERT INTO level VALUES (?1, ?2, ?3, ?4)", params![lang, lv, ord as i64, s(&names[*lv])])?;
            let [en, es, pt] = UI.map(|ui| c.pack(lang, lv, ui));
            for (ui, p) in [("en", en), ("es", es), ("pt", pt)] {
                for (text, ruby) in &p.furi {
                    if ui == "en" {
                        t.execute("INSERT OR REPLACE INTO furigana VALUES (?1, ?2, ?3)", params![lang, text, ruby])?;
                    }
                }
            }
            for (ui_ord, ((ue, us), up)) in en.units.iter().zip(&es.units).zip(&pt.units).enumerate() {
                t.execute(
                    "INSERT INTO unit VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![lang, lv, ue.id, ui_ord as i64, ue.symbol, ue.title, us.title, up.title],
                )?;
                for (ord, ((le, ls), lp)) in ue.lessons.iter().zip(&us.lessons).zip(&up.lessons).enumerate() {
                    let course = c.course[lang].get(&le.id).map(js);
                    let branches = c.branches[lang].get(&le.id).map(js);
                    let words = spine["w"].get(&le.id).map(js);
                    t.execute(
                        "INSERT INTO lesson VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                        params![
                            le.id,
                            lang,
                            lv,
                            ue.id,
                            ord as i64,
                            le.kind,
                            le.minutes,
                            le.story.as_ref().map(|s| &s.id),
                            le.title,
                            ls.title,
                            lp.title,
                            js(le),
                            js(ls),
                            js(lp),
                            course,
                            branches,
                            words
                        ],
                    )?;
                }
            }
            for (i, w) in c.core(lang, lv).iter().enumerate() {
                let idx = i as u64;
                t.execute(
                    "INSERT INTO word VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        lang,
                        lv,
                        idx as i64,
                        s(&w[0]),
                        s(&w[1]),
                        s(&w[2]),
                        w[3].as_i64(),
                        s(&w[5]),
                        s(&w[6]),
                        word_home.get(&(*lv, idx))
                    ],
                )?;
            }
        }
        let st = &c.stories[lang];
        for story in st["S"].as_array().into_iter().flatten() {
            let id = s(&story["id"]);
            t.execute(
                "INSERT INTO story VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, lang, s(&story["lv"]), s(&story["tj"]), s(&story["te"]), spine["s"][id].as_str(), js(story)],
            )?;
        }
        for (i, w) in st["L"].as_array().into_iter().flatten().enumerate() {
            t.execute(
                "INSERT INTO story_word VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![lang, i as i64, s(&w[0]), s(&w[1]), s(&w[2]), s(&w[3])],
            )?;
        }
        for (id, g) in st["G"].as_object().into_iter().flatten() {
            t.execute("INSERT INTO grammar VALUES (?1, ?2, ?3)", params![lang, id, js(g)])?;
        }
        for e in &c.dictionary[lang] {
            let (word, reading) = if s(&e[0]).is_empty() { (s(&e[1]), s(&e[1])) } else { (s(&e[0]), s(&e[1])) };
            t.execute("INSERT INTO dictionary VALUES (?1, ?2, ?3, ?4, ?5)", params![lang, word, reading, s(&e[2]), s(&e[3])])?;
        }
        for cp in c.checkpoints[lang].as_array().into_iter().flatten() {
            t.execute("INSERT INTO checkpoint VALUES (?1, ?2, ?3)", params![lang, s(&cp["id"]), js(cp)])?;
        }
    }
    for (k, v) in c.kanji.as_object().into_iter().flatten() {
        t.execute(
            "INSERT INTO kanji VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![k, s(&v[0]), s(&v[1]), s(&v[2]), v[3].as_i64(), c.strokes.get(k).map(js)],
        )?;
    }
    for (k, v) in c.strokes.as_object().into_iter().flatten().filter(|(k, _)| c.kanji.get(k.as_str()).is_none()) {
        t.execute("INSERT INTO kana_strokes VALUES (?1, ?2)", params![k, js(v)])?;
    }
    for (ui, m) in &c.i18n {
        for (en, text) in m["M"].as_object().into_iter().flatten() {
            t.execute("INSERT OR IGNORE INTO translation VALUES (?1, ?2, ?3)", params![ui, en, s(text)])?;
        }
    }
    for v in &c.voices {
        t.execute("INSERT INTO voice_line VALUES (?1, ?2, ?3, ?4, ?5)", params![v.lang, v.hash, v.text, v.speak, v.slow])?;
    }
    t.commit()?;
    db.execute_batch("VACUUM;")?;
    drop(db);
    std::fs::rename(&tmp, out).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    Ok(())
}
