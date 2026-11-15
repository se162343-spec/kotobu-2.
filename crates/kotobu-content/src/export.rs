//! The content as small JSON files for the app's screens: one index per study
//! language, one file per lesson and meaning language, one word list per level.
//! The app ships them next to its pages, so they work offline and in a browser preview.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::load::{levels, Content, LANGS, UI};

fn write(path: &Path, v: &Value) -> std::io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, serde_json::to_vec(v)?)
}

pub fn export_web(c: &Content, out: &Path) -> std::io::Result<usize> {
    let mut files = 0;
    for lang in LANGS {
        let mut lvs = vec![];
        for lv in levels(lang) {
            let [en, es, pt] = UI.map(|ui| c.pack(lang, lv, ui));
            let mut units = vec![];
            for ((ue, us), up) in en.units.iter().zip(&es.units).zip(&pt.units) {
                let lessons: Vec<Value> = ue
                    .lessons
                    .iter()
                    .zip(&us.lessons)
                    .zip(&up.lessons)
                    .map(|((le, ls), lp)| {
                        json!({ "id": le.id, "title": { "en": le.title, "es": ls.title, "pt": lp.title },
                                "minutes": le.minutes, "kind": le.kind, "phrases": le.phrases.len(),
                                "story": le.story.as_ref().map(|s| &s.id) })
                    })
                    .collect();
                units.push(json!({ "id": ue.id, "symbol": ue.symbol, "title": { "en": ue.title, "es": us.title, "pt": up.title }, "lessons": lessons }));
            }
            lvs.push(json!({ "id": lv, "name": c.index[lang]["names"][*lv], "units": units }));
            for (ui, p) in [("en", en), ("es", es), ("pt", pt)] {
                for (_, l) in p.lessons() {
                    // the furigana this lesson's lines need
                    let furi: BTreeMap<&str, &str> =
                        l.lines().into_iter().filter_map(|(_, t)| p.furi.get_key_value(t).map(|(k, v)| (k.as_str(), v.as_str()))).collect();
                    write(&out.join(format!("{lang}/lessons/{}.{ui}.json", l.id)), &json!({ "lesson": l, "furi": furi }))?;
                    files += 1;
                }
            }
            if lv != &levels(lang)[0] {
                let home: BTreeMap<u64, &str> = c.spine[lang]["w"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter(|(l, _)| l.starts_with(&format!("{lv}.")))
                    .flat_map(|(l, ws)| ws.as_array().into_iter().flatten().filter_map(Value::as_u64).map(move |w| (w, l.as_str())))
                    .collect();
                let words: Vec<Value> = c
                    .core(lang, lv)
                    .iter()
                    .enumerate()
                    .map(|(i, w)| {
                        let m = |ui: &str| c.i18n[ui]["M"].get(w[2].as_str().unwrap_or("")).cloned().unwrap_or(w[2].clone());
                        json!({ "id": format!("{lang}:{lv}:{i}"), "front": w[0], "reading": w[1],
                                "meaning": { "en": w[2], "es": m("es"), "pt": m("pt") },
                                "example": w[5], "exampleMeaning": w[6], "home": home.get(&(i as u64)) })
                    })
                    .collect();
                write(&out.join(format!("{lang}/words/{lv}.json")), &Value::Array(words))?;
                files += 1;
            }
        }
        write(&out.join(format!("{lang}/levels.json")), &Value::Array(lvs))?;
        files += 1;
    }
    Ok(files)
}
