//! The real content must pass every check, and the checks must catch the
//! mistakes they are there for.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kotobu_content::check::check;
use kotobu_content::load::{load, Content, VoiceLine};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
}
fn content() -> &'static Content {
    static C: OnceLock<Content> = OnceLock::new();
    C.get_or_init(|| load(&dir()).expect("content loads"))
}
fn errors_of(c: &Content, check_name: &str) -> usize {
    check(c).errors.iter().filter(|f| f.check == check_name).count()
}

#[test]
fn the_content_passes_every_check() {
    let r = check(content());
    assert!(r.errors.is_empty(), "{} errors, first: {:?}", r.errors.len(), r.errors.first());
    assert_eq!(r.counts["lessons (ja)"], 504);
    assert_eq!(r.counts["lessons (ko)"], 516);
    assert_eq!(r.counts["stories (ja)"], 602);
    // Korean grows from 1.0's 149 toward 602 as new stories are written (tools/stories)
    assert!(r.counts["stories (ko)"] >= 149);
    assert_eq!(r.counts["core words (ja)"], 2134);
    assert_eq!(r.counts["core words (ko)"], 2617);
    assert_eq!(r.counts["kanji"], 1263);
}

#[test]
fn a_reading_trap_is_caught() {
    let mut c = load(&dir()).unwrap();
    let text = "お名前は何ですか。".to_string();
    let hash = sha1_smol::Sha1::from(format!("ja|{text}")).digest().to_string()[..12].to_string();
    c.voices.push(VoiceLine { lang: "ja".into(), hash, slow: false, speak: "おなまえわなにですか。".into(), text });
    assert_eq!(errors_of(&c, "reading trap"), 1);
}

#[test]
fn a_line_left_in_english_is_caught() {
    let mut c = load(&dir()).unwrap();
    let key = ("ko".to_string(), "K2".to_string(), "pt".to_string());
    let en = c.pack("ko", "K2", "en").units[3].lessons[2].phrases[0].meaning.clone();
    c.packs.get_mut(&key).unwrap().units[3].lessons[2].phrases[0].meaning = en;
    assert_eq!(errors_of(&c, "translation"), 1);
}

#[test]
fn broken_lesson_exercises_are_caught() {
    let mut c = load(&dir()).unwrap();
    let key = ("ja".to_string(), "N5".to_string(), "en".to_string());
    let pack = c.packs.get_mut(&key).unwrap();
    let p = pack.units[0].lessons.iter_mut().flat_map(|l| l.phrases.iter_mut()).find(|p| p.gap.is_some()).unwrap();
    p.gap.as_mut().unwrap().answer.push('x');
    let dup = pack.units[0].lessons[0].id.clone();
    pack.units[0].lessons[1].id = dup;
    assert_eq!(errors_of(&c, "gap"), 1);
    assert_eq!(errors_of(&c, "lesson id"), 1);
}

#[test]
fn a_wrong_voice_line_id_is_caught() {
    let mut c = load(&dir()).unwrap();
    c.voices[5].hash = "000000000000".into();
    assert_eq!(errors_of(&c, "voice line id"), 1);
}

#[test]
fn the_database_builds_and_holds_everything() {
    let out = std::env::temp_dir().join(format!("kotobu-content-test-{}.db", std::process::id()));
    kotobu_content::build::build(content(), &out).unwrap();
    let db = rusqlite::Connection::open(&out).unwrap();
    let n = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM lesson"), 1020);
    assert_eq!(n("SELECT count(*) FROM story"), 602 + check(content()).counts["stories (ko)"] as i64);
    assert_eq!(n("SELECT count(*) FROM word WHERE home_lesson IS NULL"), 0);
    assert!(n("SELECT count(*) FROM voice_line") >= 31_664);
    // a lesson body reads back in the lesson format
    let body: String = db.query_row("SELECT body_pt FROM lesson WHERE id = 'K2.14.5'", [], |r| r.get(0)).unwrap();
    let l: kotobu_content::model::Lesson = serde_json::from_str(&body).unwrap();
    assert_eq!(l.phrases[0].meaning, "Peguei o ônibus errado");
    drop(db);
    std::fs::remove_file(out).unwrap();
}
