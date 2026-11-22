//! The content as small JSON files for the app's screens: one index per study
//! language, one file per lesson and meaning language, one word list per level.
//! The app ships them next to its pages, so they work offline and in a browser preview.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::load::{levels, Content, LANGS, UI};

/// Empty (null) fields are left out, so the app reads every missing field as its default.
fn no_nulls(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.retain(|_, x| !x.is_null());
            m.values_mut().for_each(no_nulls);
        }
        Value::Array(a) => a.iter_mut().for_each(no_nulls),
        _ => {}
    }
}

fn write(path: &Path, v: &Value) -> std::io::Result<()> {
    let mut v = v.clone();
    no_nulls(&mut v);
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, serde_json::to_vec(&v)?)
}

#[test]
fn nulls_are_left_out() {
    let mut v = json!({ "a": null, "b": [{ "c": null, "d": 1 }, null] });
    no_nulls(&mut v);
    assert_eq!(v, json!({ "b": [{ "d": 1 }, null] }));
}

/// The app's own text for Spanish and Portuguese: every `t("...")` in the app's source, translated by
/// `i18n/app.tsv` (English, Spanish, Portuguese) or, failing that, by the 1.0 translations.
/// Returns the English strings that still have no translation.
pub fn export_ui(c: &Content, app_src: &Path, out: &Path) -> std::io::Result<Vec<String>> {
    let lit = regex::Regex::new(r#"\bt\(\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    let mut keys = std::collections::BTreeSet::new();
    for f in fs::read_dir(app_src)? {
        let src = fs::read_to_string(f?.path())?;
        keys.extend(lit.captures_iter(&src).map(|m| m[1].replace("\\\"", "\"").replace("\\\\", "\\")));
    }
    let own = fs::read_to_string(c.dir.join("i18n/app.tsv")).unwrap_or_default();
    let rows: Vec<Vec<&str>> = own.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    keys.extend(rows.iter().map(|r| r[0].to_string()));
    let mut missing = vec![];
    for (col, ui) in [(1, "es"), (2, "pt")] {
        let mut m = serde_json::Map::new();
        for k in &keys {
            let hit = rows.iter().find(|r| r[0] == k).and_then(|r| r.get(col)).filter(|x| !x.is_empty()).map(|x| x.to_string());
            match hit.or_else(|| c.i18n[ui]["M"][k.as_str()].as_str().map(String::from)) {
                Some(v) => {
                    m.insert(k.clone(), Value::String(v));
                }
                None if !missing.contains(k) => missing.push(k.clone()),
                None => {}
            }
        }
        write(&out.join(format!("ui.{ui}.json")), &Value::Object(m))?;
    }
    Ok(missing)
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
                                "story": le.story.as_ref().map(|s| &s.id),
                                // Beta 10: the map shows what each lesson is for (its scene)
                                "scene": { "en": le.scene.title, "es": ls.scene.title, "pt": lp.scene.title },
                                "goal": { "en": le.scene.blurb, "es": ls.scene.blurb, "pt": lp.scene.blurb } })
                    })
                    .collect();
                units.push(json!({ "id": ue.id, "symbol": ue.symbol, "title": { "en": ue.title, "es": us.title, "pt": up.title }, "lessons": lessons }));
            }
            lvs.push(json!({ "id": lv, "name": c.index[lang]["names"][*lv], "units": units }));
            let home: BTreeMap<u64, &str> = c.spine[lang]["w"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(l, _)| l.starts_with(&format!("{lv}.")))
                .flat_map(|(l, ws)| ws.as_array().into_iter().flatten().filter_map(Value::as_u64).map(move |w| (w, l.as_str())))
                .collect();
            for (ui, p) in [("en", en), ("es", es), ("pt", pt)] {
                // the cards a lesson hands out: its phrase cards and the core words that live there
                let cards_of = |l: &crate::model::Lesson| -> Vec<String> {
                    let phrase = l.phrases.iter().enumerate().filter(|(_, p)| p.card.is_some()).map(|(k, _)| format!("{}#{k}", l.id));
                    phrase.chain(home.iter().filter(|(_, h)| **h == l.id).map(|(i, _)| format!("{lang}:{lv}:{i}"))).collect()
                };
                for (_, l) in p.lessons() {
                    // the furigana this lesson's lines need
                    let furi: BTreeMap<&str, &str> =
                        l.lines().into_iter().filter_map(|(_, t)| p.furi.get_key_value(t).map(|(k, v)| (k.as_str(), v.as_str()))).collect();
                    let branch = c.branches[lang].get(&l.id).and_then(|b| b.get("0")).map(|b| {
                        json!({ "text": b["t"], "reading": b["r"], "ruby": b["ru"], "translation": b["tr"][ui],
                                "reply": { "speaker": b["rp"]["who"][ui], "text": b["rp"]["t"], "reading": b["rp"]["r"], "ruby": b["rp"]["ru"], "translation": b["rp"]["tr"][ui] } })
                    });
                    write(
                        &out.join(format!("{lang}/lessons/{}.{ui}.json", l.id)),
                        &json!({ "lesson": l, "furi": furi, "branch": branch, "cards": cards_of(l) }),
                    )?;
                    files += 1;
                }
            }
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
        write(
            &out.join(format!("{lang}/dict.json")),
            &Value::Array(c.dictionary[lang].iter().map(|d| json!([d[0], d[1], tr(c, &d[2]), d[3]])).collect()),
        )?;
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
        let pages: Vec<Value> = s["pages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| {
                let lines: Vec<Value> = p["lines"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|l| {
                        for t in l["t"].as_array().into_iter().flatten() {
                            if let Some(w) = t[3].as_u64().and_then(|i| all["L"].get(i as usize).map(|w| (i, w))) {
                                words.entry(w.0.to_string()).or_insert_with(|| json!([w.1[0], w.1[1], tr(c, &w.1[2]), w.1[3]]));
                            }
                        }
                        json!({ "tr": tr(c, &l["en"]), "t": l["t"] })
                    })
                    .collect();
                json!({ "pic": p["pic"], "lines": lines })
            })
            .collect();
        let q: Vec<Value> = s["q"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|q| {
                json!({ "q": tr(c, &q["q"]),
            "a": q["a"].as_array().into_iter().flatten().map(|a| tr(c, a)).collect::<Vec<_>>() })
            })
            .collect();
        let g: Vec<Value> = s["g"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|g| {
                let n = all["G"].get(g[2].as_str()?)?;
                Some(json!({ "page": g[0], "line": g[1], "t": n["t"], "e": tr(c, &n["e"]) }))
            })
            .collect();
        let title = tr(c, &s["te"]);
        write(
            &out.join(format!("{lang}/stories/{id}.json")),
            &json!({ "id": id, "tj": s["tj"], "te": title, "mode": s["mode"], "pages": pages, "words": words, "q": q, "g": g }),
        )?;
        let pic = s["pages"].as_array().into_iter().flatten().find_map(|p| p["pic"].as_str().filter(|x| !x.is_empty()));
        index.push(json!({ "id": id, "lv": s["lv"], "tj": s["tj"], "te": title, "arc": tr(c, &s["arc"]), "pic": pic, "home": c.spine[lang]["s"][id] }));
    }
    write(&out.join(format!("{lang}/stories.json")), &Value::Array(index.clone()))?;
    Ok(index.len() + 1)
}
