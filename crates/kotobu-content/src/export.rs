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
        let mut cards = vec![];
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
                    let branch = c.branches[lang].get(&l.id).and_then(|b| b.get("0")).map(|b| {
                        json!({ "text": b["t"], "reading": b["r"], "ruby": b["ru"], "translation": b["tr"][ui],
                                "reply": { "speaker": b["rp"]["who"][ui], "text": b["rp"]["t"], "reading": b["rp"]["r"], "ruby": b["rp"]["ru"], "translation": b["rp"]["tr"][ui] } })
                    });
                    write(&out.join(format!("{lang}/lessons/{}.{ui}.json", l.id)), &json!({ "lesson": l, "furi": furi, "branch": branch }))?;
                    files += 1;
                }
            }
            let home: BTreeMap<u64, &str> = c.spine[lang]["w"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(l, _)| l.starts_with(&format!("{lv}.")))
                .flat_map(|(l, ws)| ws.as_array().into_iter().flatten().filter_map(Value::as_u64).map(move |w| (w, l.as_str())))
                .collect();
            for (i, w) in c.core(lang, lv).iter().enumerate() {
                let Some(h) = home.get(&(i as u64)) else { continue };
                cards.push(json!({ "id": format!("{lang}:{lv}:{i}"), "home": h, "front": w[0], "reading": w[1], "meaning": tr(c, &w[2]),
                                   "ex": w[5], "exm": tr(c, &w[6]) }));
            }
            // the phrase cards, one per lesson phrase that has one
            for ((_, le), ((_, ls), (_, lp))) in en.lessons().zip(es.lessons().zip(pt.lessons())) {
                for (k, p) in le.phrases.iter().enumerate() {
                    let Some(card) = &p.card else { continue };
                    let m = |l: &crate::model::Lesson| l.phrases[k].card.as_ref().map(|c| c.meaning.clone()).unwrap_or_default();
                    cards.push(json!({ "id": format!("{}#{k}", le.id), "home": le.id, "front": card.front, "reading": card.reading,
                                       "meaning": { "en": card.meaning, "es": m(ls), "pt": m(lp) }, "ex": "", "exm": {} }));
                }
            }
        }
        write(&out.join(format!("{lang}/cards.json")), &Value::Array(cards))?;
        files += 1 + stories(c, lang, out)?;
        write(&out.join(format!("{lang}/dict.json")), &Value::Array(c.dictionary[lang].iter().map(|d| json!([d[0], d[1], tr(c, &d[2]), d[3]])).collect()))?;
        let cps: Vec<Value> = c.checkpoints[lang].as_array().into_iter().flatten().map(|p| {
            let pair = |v: &Value| -> Vec<Value> { v.as_array().into_iter().flatten().map(|l| json!([l[0], tr(c, &l[1])])).collect() };
            let qs: Vec<Value> = p["qs"].as_array().into_iter().flatten().map(|q| json!({ "q": tr(c, &q[0]),
                "a": q[1].as_array().into_iter().flatten().map(|a| tr(c, a)).collect::<Vec<_>>(), "ok": q[2] })).collect();
            json!({ "id": p["id"], "st": p["st"], "kind": p["kind"], "title": tr(c, &p["title"]), "intro": tr(c, &p["intro"]), "lines": pair(&p["lines"]), "qs": qs })
        }).collect();
        write(&out.join(format!("{lang}/checkpoints.json")), &Value::Array(cps))?;
        files += 2;
        write(&out.join(format!("{lang}/levels.json")), &Value::Array(lvs))?;
        files += 1;
    }
    let kanji: serde_json::Map<String, Value> =
        c.kanji.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), json!([tr(c, &v[0]), v[1], v[2], v[3]]))).collect();
    write(&out.join("kanji.json"), &Value::Object(kanji))?;
    write(&out.join("strokes.json"), &c.strokes)?;
    Ok(files + 2)
}

/// English text with its Spanish and Portuguese (the i18n files are keyed by the English).
fn tr(c: &Content, en: &Value) -> Value {
    let m = |ui: &str| c.i18n[ui]["M"].get(en.as_str().unwrap_or("")).cloned().unwrap_or(en.clone());
    json!({ "en": en, "es": m("es"), "pt": m("pt") })
}

/// One file per story with everything the reader needs, and a list of them all.
fn stories(c: &Content, lang: &str, out: &Path) -> std::io::Result<usize> {
    let all = &c.stories[lang];
    let mut index = vec![];
    for s in all["S"].as_array().into_iter().flatten() {
        let id = s["id"].as_str().unwrap_or("");
        let mut words = serde_json::Map::new();
        let pages: Vec<Value> = s["pages"].as_array().into_iter().flatten().map(|p| {
            let lines: Vec<Value> = p["lines"].as_array().into_iter().flatten().map(|l| {
                for t in l["t"].as_array().into_iter().flatten() {
                    if let Some(w) = t[3].as_u64().and_then(|i| all["L"].get(i as usize).map(|w| (i, w))) {
                        words.entry(w.0.to_string()).or_insert_with(|| json!([w.1[0], w.1[1], tr(c, &w.1[2]), w.1[3]]));
                    }
                }
                json!({ "tr": tr(c, &l["en"]), "t": l["t"] })
            }).collect();
            json!({ "pic": p["pic"], "lines": lines })
        }).collect();
        let q: Vec<Value> = s["q"].as_array().into_iter().flatten().map(|q| json!({ "q": tr(c, &q["q"]),
            "a": q["a"].as_array().into_iter().flatten().map(|a| tr(c, a)).collect::<Vec<_>>() })).collect();
        let g: Vec<Value> = s["g"].as_array().into_iter().flatten().filter_map(|g| {
            let n = all["G"].get(g[2].as_str()?)?;
            Some(json!({ "page": g[0], "line": g[1], "t": n["t"], "e": tr(c, &n["e"]) }))
        }).collect();
        let title = tr(c, &s["te"]);
        write(&out.join(format!("{lang}/stories/{id}.json")), &json!({ "id": id, "tj": s["tj"], "te": title, "mode": s["mode"], "pages": pages, "words": words, "q": q, "g": g }))?;
        let pic = s["pages"].as_array().into_iter().flatten().find_map(|p| p["pic"].as_str().filter(|x| !x.is_empty()));
        index.push(json!({ "id": id, "lv": s["lv"], "tj": s["tj"], "te": title, "arc": tr(c, &s["arc"]), "pic": pic, "home": c.spine[lang]["s"][id] }));
    }
    write(&out.join(format!("{lang}/stories.json")), &Value::Array(index.clone()))?;
    Ok(index.len() + 1)
}
