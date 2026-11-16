//! The content checks. Errors stop the build; warnings are listed for a person to look at.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use kotobu_core::lang::japanese::{extract_kanji_kana, has_kanji, sanitize_ruby};
use serde_json::Value;

use crate::load::{expected_lessons, levels, Content, LANGS};
use crate::model::{Line, Pack};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// short name of the check, e.g. "reading trap"
    pub check: &'static str,
    /// where: a file and an id
    pub at: String,
    pub msg: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub errors: Vec<Finding>,
    pub warnings: Vec<Finding>,
    /// what was checked, for the summary: name -> count
    pub counts: BTreeMap<String, usize>,
}

impl Report {
    fn err(&mut self, check: &'static str, at: impl Into<String>, msg: impl Into<String>) {
        self.errors.push(Finding { check, at: at.into(), msg: msg.into() });
    }
    fn warn(&mut self, check: &'static str, at: impl Into<String>, msg: impl Into<String>) {
        self.warnings.push(Finding { check, at: at.into(), msg: msg.into() });
    }
    fn count(&mut self, what: &str, n: usize) {
        *self.counts.entry(what.to_string()).or_default() += n;
    }
}

pub fn check(c: &Content) -> Report {
    let mut r = Report::default();
    lessons(c, &mut r);
    translations(c, &mut r);
    coverage(c, &mut r);
    words(c, &mut r);
    stories(c, &mut r);
    dictionary(c, &mut r);
    kanji(c, &mut r);
    voices(c, &mut r);
    readings(c, &mut r);
    r
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

// ---------------- lessons ----------------

fn lessons(c: &Content, r: &mut Report) {
    let mut ids = HashSet::new();
    for lang in LANGS {
        let story_ids: HashSet<&str> =
            c.stories[lang]["S"].as_array().into_iter().flatten().map(|s| s["id"].as_str().unwrap_or("")).collect();
        for lv in levels(lang) {
            let p = c.pack(lang, lv, "en");
            let at = |id: &str| format!("lessons/{lang}/{lv}.en.json {id}");
            let n = p.lessons().count();
            r.count(&format!("lessons ({lang})"), n);
            if n != expected_lessons(lv) {
                r.err("lesson count", format!("lessons/{lang}/{lv}.en.json"), format!("{n} lessons, expected {}", expected_lessons(lv)));
            }
            if p.id != *lv {
                r.err("level id", format!("lessons/{lang}/{lv}.en.json"), format!("says it is {}", p.id));
            }
            for (_, l) in p.lessons() {
                if !ids.insert(l.id.clone()) {
                    r.err("lesson id", at(&l.id), "used twice");
                }
                if !l.id.starts_with(&format!("{lv}.")) {
                    r.err("lesson id", at(&l.id), format!("does not start with {lv}."));
                }
                if l.title.trim().is_empty() || l.phrases.is_empty() {
                    r.err("lesson", at(&l.id), "no title or no phrases");
                }
                if let Some(st) = &l.story {
                    if !story_ids.contains(st.id.as_str()) {
                        r.err("lesson story", at(&l.id), format!("story {} does not exist", st.id));
                    }
                }
                for (i, ph) in l.phrases.iter().enumerate() {
                    let pat = format!("{} phrase {}", l.id, i + 1);
                    if ph.text.trim().is_empty() || ph.meaning.trim().is_empty() {
                        r.err("phrase", at(&pat), "no text or no meaning");
                    }
                    if let Some(g) = &ph.gap {
                        if format!("{}{}{}", g.before, g.answer, g.after) != ph.text {
                            r.err("gap", at(&pat), format!("{} + {} + {} is not {}", g.before, g.answer, g.after, ph.text));
                        }
                        if g.wrong_choices.contains(&g.answer) {
                            r.err("gap", at(&pat), format!("the answer {} is also a wrong choice", g.answer));
                        }
                    }
                    if let Some(t) = &ph.tiles {
                        let joined = t.join(if ph.tiles_join_with_space == Some(true) { " " } else { "" });
                        if joined != ph.text {
                            r.err("tiles", at(&pat), format!("tiles make {joined}, not {}", ph.text));
                        }
                    }
                    for (k, ruby) in
                        [ph.ruby.as_deref()].into_iter().chain(ph.examples.iter().map(|e| e.ruby.as_deref())).flatten().enumerate()
                    {
                        if sanitize_ruby(ruby) != ruby {
                            r.err("ruby markup", at(&format!("{pat} ruby {}", k + 1)), format!("unsafe or broken markup: {ruby}"));
                        }
                    }
                }
                for (i, b) in l.scene.beats.iter().enumerate() {
                    if b.phrase.is_some_and(|x| x >= l.phrases.len()) {
                        r.err("scene", at(&format!("{} beat {}", l.id, i + 1)), "points at a phrase that does not exist");
                    }
                }
            }
        }
    }
}

// ---------------- Spanish and Portuguese ----------------

/// The ES and PT packs must be the same course as the English one: same units,
/// lessons and Japanese/Korean lines, with every translation filled in.
fn translations(c: &Content, r: &mut Report) {
    for lang in LANGS {
        for lv in levels(lang) {
            let en = c.pack(lang, lv, "en");
            for ui in ["es", "pt"] {
                let tr = c.pack(lang, lv, ui);
                compare_packs(en, tr, &format!("lessons/{lang}/{lv}.{ui}.json"), &c.same_in_all, r);
            }
        }
    }
}

fn english_looking(s: &str) -> bool {
    // three or more plain English words in a row
    s.split_whitespace().filter(|w| w.chars().all(|c| c.is_ascii_alphabetic() || "',.!?".contains(c))).count() >= 3
}

fn compare_packs(en: &Pack, tr: &Pack, file: &str, same_ok: &HashSet<String>, r: &mut Report) {
    let sounds = matches!(en.id.as_str(), "KANA" | "HANGUL");
    let a: Vec<_> = en.lessons().collect();
    let b: Vec<_> = tr.lessons().collect();
    if a.len() != b.len() || en.units.len() != tr.units.len() {
        r.err("translation", file, format!("{} units/{} lessons, English has {}/{}", tr.units.len(), b.len(), en.units.len(), a.len()));
        return;
    }
    let check_text = |r: &mut Report, at: &str, e: &str, t: &str| {
        if t.trim().is_empty() && !e.trim().is_empty() {
            r.err("translation", format!("{file} {at}"), "missing");
        } else if t == e && !sounds && english_looking(e) && !same_ok.contains(e) {
            r.err("translation", format!("{file} {at}"), format!("still in English: {e}"));
        }
    };
    for ((ue, le), (ut, lt)) in a.iter().zip(&b) {
        if le.id != lt.id || ue.id != ut.id {
            r.err("translation", file, format!("lesson {} is {} here", le.id, lt.id));
            continue;
        }
        check_text(r, &format!("{} title", le.id), &le.title, &lt.title);
        let lines_e = le.lines();
        let lines_t = lt.lines();
        if lines_e.len() != lines_t.len() {
            r.err("translation", format!("{file} {}", le.id), format!("{} lines, English has {}", lines_t.len(), lines_e.len()));
            continue;
        }
        for ((w, x), (_, y)) in lines_e.iter().zip(&lines_t) {
            if x != y {
                r.err("translation", format!("{file} {} {w}", le.id), format!("the line differs from English: {y} vs {x}"));
            }
        }
        for (i, (pe, pt)) in le.phrases.iter().zip(&lt.phrases).enumerate() {
            let at = format!("{} phrase {}", le.id, i + 1);
            check_text(r, &format!("{at} meaning"), &pe.meaning, &pt.meaning);
            check_text(r, &format!("{at} situation"), &pe.situation, &pt.situation);
            if let (Some(ce), Some(ct)) = (&pe.card, &pt.card) {
                check_text(r, &format!("{at} card"), &ce.meaning, &ct.meaning);
            }
            if let (Some(ne), Some(nt)) = (&pe.note, &pt.note) {
                check_text(r, &format!("{at} note"), ne, nt);
            }
            for (j, (ee, et)) in pe.examples.iter().zip(&pt.examples).enumerate() {
                check_text(r, &format!("{at} example {}", j + 1), &ee.translation, &et.translation);
            }
        }
        let tl = |l: &Option<Line>| l.as_ref().map(|x| x.translation.clone()).unwrap_or_default();
        for (i, (be, bt)) in le.scene.beats.iter().zip(&lt.scene.beats).enumerate() {
            for (name, e, t) in [
                ("your line", tl(&be.your_line), tl(&bt.your_line)),
                ("other", tl(&be.other), tl(&bt.other)),
                ("reply", tl(&be.reply), tl(&bt.reply)),
            ] {
                check_text(r, &format!("{} beat {} {name}", le.id, i + 1), &e, &t);
            }
        }
    }
    r.count("translation checks", a.len());
}

/// Content outside the lessons is translated through the i18n tables (English -> ES / PT).
/// Lists, per area, how many English strings have no Spanish or Portuguese yet.
/// (Some are right as they are, like "hotel" or a place name; the app then shows the English.)
fn coverage(c: &Content, r: &mut Report) {
    let mut areas: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut add = |area: &str, v: &Value| {
        if let Some(t) = v.as_str().filter(|t| !t.trim().is_empty()) {
            areas.entry(area.to_string()).or_default().insert(t.to_string());
        }
    };
    for lang in LANGS {
        for lv in levels(lang).iter().skip(1) {
            for w in c.core(lang, lv) {
                add(&format!("{lang} word meanings"), &w[2]);
                add(&format!("{lang} word examples"), &w[6]);
            }
        }
        for e in &c.dictionary[lang] {
            add(&format!("{lang} dictionary"), &e[2]);
        }
        let st = &c.stories[lang];
        for story in st["S"].as_array().into_iter().flatten() {
            add(&format!("{lang} story titles"), &story["te"]);
            for line in story["pages"].as_array().into_iter().flatten().flat_map(|p| p["lines"].as_array().into_iter().flatten()) {
                add(&format!("{lang} story lines"), &line["en"]);
            }
            for q in story["q"].as_array().into_iter().flatten() {
                add(&format!("{lang} story questions"), &q["q"]);
                q["a"].as_array().into_iter().flatten().for_each(|a| add(&format!("{lang} story questions"), a));
            }
        }
        for w in st["L"].as_array().into_iter().flatten() {
            add(&format!("{lang} story words"), &w[2]);
        }
        for g in st["G"].as_object().into_iter().flatten().map(|x| x.1) {
            add(&format!("{lang} grammar notes"), &g["e"]);
        }
        for cp in c.checkpoints[lang].as_array().into_iter().flatten() {
            add(&format!("{lang} checkpoints"), &cp["title"]);
            add(&format!("{lang} checkpoints"), &cp["intro"]);
            for q in cp["qs"].as_array().into_iter().flatten() {
                add(&format!("{lang} checkpoints"), &q[0]);
            }
        }
    }
    for v in c.kanji.as_object().into_iter().flatten().map(|x| x.1) {
        add("kanji meanings", &v[0]);
    }
    for (area, texts) in &areas {
        r.count(&format!("translated strings: {area}"), texts.len());
        for ui in ["es", "pt"] {
            let m = &c.i18n[ui]["M"];
            let missing: Vec<&String> =
                texts.iter().filter(|t| m.get(t.as_str()).and_then(Value::as_str).is_none_or(str::is_empty)).collect();
            if !missing.is_empty() {
                let eg: Vec<&str> = missing.iter().take(4).map(|x| x.as_str()).collect();
                r.warn(
                    "not translated yet",
                    format!("{area} ({ui})"),
                    format!("{} of {}, e.g. {}", missing.len(), texts.len(), eg.join(" · ")),
                );
            }
        }
    }
}

// ---------------- core words ----------------

fn words(c: &Content, r: &mut Report) {
    for lang in LANGS {
        for lv in levels(lang).iter().skip(1) {
            let rows = c.core(lang, lv);
            let file = format!("words/{lang}.json {lv}");
            if rows.is_empty() {
                r.err("words", &file, "no words");
            }
            r.count(&format!("core words ({lang})"), rows.len());
            let mut seen = BTreeMap::new();
            for (i, w) in rows.iter().enumerate() {
                let (front, meaning) = (s(&w[0]), s(&w[2]));
                if front.is_empty() || meaning.is_empty() {
                    r.err("words", format!("{file} #{i}"), "no word or no meaning");
                }
                if let Some(first) = seen.insert((front.to_string(), meaning.to_string()), i) {
                    r.warn("duplicate word", format!("{file} #{i}"), format!("{front} ({meaning}) is also #{first}"));
                }
                let ex = s(&w[5]);
                if lang == "ja" && !ex.is_empty() && sanitize_ruby(ex) != ex {
                    r.err("ruby markup", format!("{file} #{i}"), format!("unsafe or broken markup: {ex}"));
                }
            }
        }
        // every core word has exactly one home lesson in its level (David's rule, Nov 6).
        // The spine lists, per lesson, indices into that level's word list.
        let mut homes: BTreeMap<(&str, u64), Vec<&str>> = BTreeMap::new();
        for (lesson, ws) in c.spine[lang]["w"].as_object().into_iter().flatten() {
            let lv = lesson.split('.').next().unwrap_or("");
            for w in ws.as_array().into_iter().flatten() {
                homes.entry((lv, w.as_u64().unwrap_or(u64::MAX))).or_default().push(lesson);
            }
        }
        for ((lv, w), ls) in &homes {
            let at = format!("path/spine.json {lang} {lv} word #{w}");
            if *w as usize >= c.core(lang, lv).len() {
                r.err("word home", at, format!("does not exist (lessons {})", ls.join(", ")));
            } else if ls.len() > 1 {
                r.err("word home", at, format!("has {} home lessons: {}", ls.len(), ls.join(", ")));
            }
        }
        for lv in levels(lang).iter().skip(1) {
            let homeless = (0..c.core(lang, lv).len() as u64).filter(|w| !homes.contains_key(&(*lv, *w))).count();
            if homeless > 0 {
                r.warn("word home", format!("path/spine.json {lang} {lv}"), format!("{homeless} words have no home lesson"));
            }
        }
        // and every story has one home lesson that exists
        let lessons: HashSet<&str> =
            levels(lang).iter().flat_map(|lv| c.pack(lang, lv, "en").lessons().map(|(_, l)| l.id.as_str())).collect();
        for story in c.stories[lang]["S"].as_array().into_iter().flatten() {
            let id = s(&story["id"]);
            match c.spine[lang]["s"][id].as_str() {
                Some(l) if lessons.contains(l) => {}
                Some(l) => r.err("story home", format!("path/spine.json {lang} {id}"), format!("home lesson {l} does not exist")),
                None => r.warn("story home", format!("path/spine.json {lang} {id}"), "no home lesson"),
            }
        }
    }
}

// ---------------- stories ----------------

fn stories(c: &Content, r: &mut Report) {
    for lang in LANGS {
        let st = &c.stories[lang];
        let words = st["L"].as_array().map_or(0, Vec::len);
        let grammar: HashSet<&str> = st["G"].as_object().map(|g| g.keys().map(String::as_str).collect()).unwrap_or_default();
        let mut ids = HashSet::new();
        for story in st["S"].as_array().into_iter().flatten() {
            let id = s(&story["id"]);
            let at = format!("stories/{lang}.json {id}");
            r.count(&format!("stories ({lang})"), 1);
            if !ids.insert(id) {
                r.err("story id", &at, "used twice");
            }
            if s(&story["tj"]).is_empty() || s(&story["te"]).is_empty() || story["pages"].as_array().is_none_or(Vec::is_empty) {
                r.err("story", &at, "no title, translation or pages");
            }
            for (pi, page) in story["pages"].as_array().into_iter().flatten().enumerate() {
                for (li, line) in page["lines"].as_array().into_iter().flatten().enumerate() {
                    for tok in line["t"].as_array().into_iter().flatten() {
                        if let Some(w) = tok[3].as_i64() {
                            if w >= words as i64 {
                                r.err(
                                    "story word",
                                    format!("{at} page {} line {}", pi + 1, li + 1),
                                    format!("{} points at word #{w}, there are {words}", s(&tok[0])),
                                );
                            }
                        }
                    }
                }
            }
            for g in story["g"].as_array().into_iter().flatten() {
                if !grammar.contains(s(&g[2])) {
                    r.err("story grammar", &at, format!("grammar note {} does not exist", s(&g[2])));
                }
            }
        }
    }
}

// ---------------- dictionary ----------------

fn dictionary(c: &Content, r: &mut Report) {
    for lang in LANGS {
        let d = &c.dictionary[lang];
        r.count(&format!("dictionary entries ({lang})"), d.len());
        for (i, e) in d.iter().enumerate() {
            if (s(&e[0]).is_empty() && s(&e[1]).is_empty()) || s(&e[2]).is_empty() {
                r.err("dictionary", format!("dictionary/{lang}.json #{i}"), "no word or no meaning");
            }
        }
    }
}

// ---------------- kanji ----------------

fn kanji(c: &Content, r: &mut Report) {
    let strokes: HashSet<&str> = c.strokes.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
    let mut no_strokes = 0;
    for (k, v) in c.kanji.as_object().into_iter().flatten() {
        r.count("kanji", 1);
        if s(&v[0]).is_empty() || (s(&v[1]).is_empty() && s(&v[2]).is_empty()) {
            r.err("kanji", format!("kanji/info.json {k}"), "no meaning or no reading");
        }
        if !strokes.contains(k.as_str()) {
            no_strokes += 1;
        }
    }
    if no_strokes > 0 {
        r.warn("kanji strokes", "kanji/strokes.json", format!("{no_strokes} kanji have no stroke order for drawing practice"));
    }
}

// ---------------- voices ----------------

fn voices(c: &Content, r: &mut Report) {
    let mut seen = HashSet::new();
    for v in &c.voices {
        r.count(&format!("spoken lines ({})", v.lang), 1);
        let at = format!("voices/lines.tsv {} {}", v.lang, v.hash);
        let want = &sha1_smol::Sha1::from(format!("{}|{}", v.lang, v.text)).digest().to_string()[..12];
        if v.hash != want {
            r.err("voice line id", &at, format!("the id should be {want} for {}", v.text));
        }
        if !seen.insert((&v.lang, &v.hash)) {
            r.err("voice line id", &at, "used twice");
        }
        if v.lang == "ja" && (has_kanji(&v.speak) || v.speak.chars().any(|c| c.is_ascii_alphanumeric())) {
            r.err("voice reading", &at, format!("the spoken text still has kanji or letters: {}", v.speak));
        }
    }
}

// ---------------- reading traps ----------------

/// Every place a Japanese line comes with its reading: (where, text, kana).
fn readings_of(c: &Content) -> Vec<(String, String, String)> {
    let mut out = vec![];
    for v in c.voices.iter().filter(|v| v.lang == "ja") {
        out.push((format!("voices/lines.tsv {}", v.hash), v.text.clone(), v.speak.clone()));
    }
    // the 1.0 course data keeps readings as [text, reading] pairs
    let pairs = |v: &Value| -> (String, String) {
        let ps = v.as_array().map_or(&[][..], Vec::as_slice);
        (ps.iter().map(|p| s(&p[0])).collect(), ps.iter().map(|p| if s(&p[1]).is_empty() { s(&p[0]) } else { s(&p[1]) }).collect())
    };
    for (key, l) in c.course["ja"].as_object().into_iter().flatten() {
        for (i, p) in l["p"].as_array().into_iter().flatten().enumerate() {
            let (text, kana) = pairs(&p["rb"]);
            out.push((format!("lessons/ja/course.json {key} phrase {}", i + 1), text, kana));
            for (j, e) in p["ex"].as_array().into_iter().flatten().enumerate() {
                let (text, kana) = pairs(&e[3]);
                out.push((format!("lessons/ja/course.json {key} phrase {} example {}", i + 1, j + 1), text, kana));
            }
        }
    }
    let mut ruby = |at: String, html: &str| {
        let (text, kana) = extract_kanji_kana(html);
        out.push((at, text, kana));
    };
    for lv in levels("ja") {
        for (_, l) in c.pack("ja", lv, "en").lessons() {
            for (i, p) in l.phrases.iter().enumerate() {
                for (k, h) in [p.ruby.as_deref()].into_iter().chain(p.examples.iter().map(|e| e.ruby.as_deref())).flatten().enumerate() {
                    ruby(format!("lessons/ja/{lv}.en.json {} phrase {} ruby {}", l.id, i + 1, k + 1), h);
                }
            }
        }
        for (text, h) in &c.pack("ja", lv, "en").furi {
            let _ = text;
            ruby(format!("lessons/ja/{lv}.en.json furigana"), h);
        }
        for (i, w) in c.core("ja", lv).iter().enumerate() {
            if !s(&w[5]).is_empty() {
                ruby(format!("words/ja.json {lv} #{i} example"), s(&w[5]));
            }
        }
    }
    for (key, bs) in c.branches["ja"].as_object().into_iter().flatten() {
        for (bi, b) in bs.as_object().into_iter().flatten() {
            for (who, x) in [("you", b), ("reply", &b["rp"])] {
                if let Some(h) = x["ru"].as_str() {
                    ruby(format!("lessons/ja/branches.json {key} {bi} {who}"), h);
                }
            }
        }
    }
    for story in c.stories["ja"]["S"].as_array().into_iter().flatten() {
        for (pi, page) in story["pages"].as_array().into_iter().flatten().enumerate() {
            for (li, line) in page["lines"].as_array().into_iter().flatten().enumerate() {
                let toks = line["t"].as_array().map_or(&[][..], Vec::as_slice);
                let text: String = toks.iter().map(|t| s(&t[0])).collect();
                let kana: String = toks.iter().map(|t| if s(&t[1]).is_empty() { s(&t[0]) } else { s(&t[1]) }).collect();
                out.push((format!("stories/ja.json {} page {} line {}", s(&story["id"]), pi + 1, li + 1), text, kana));
            }
        }
    }
    out
}

fn readings(c: &Content, r: &mut Report) {
    let all = readings_of(c);
    r.count("readings checked", all.len());
    let mut hit: BTreeSet<(String, String)> = BTreeSet::new();
    for (at, text, kana) in &all {
        for rule in &c.reading_rules {
            if text.contains(&rule.text) && kana.contains(&rule.never) && hit.insert((at.clone(), rule.text.clone())) {
                r.err("reading trap", at, format!("{text} is read {kana}: {}", rule.why));
            }
        }
    }
}
