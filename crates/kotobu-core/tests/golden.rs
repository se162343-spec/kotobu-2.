//! The Rust engine must schedule exactly like the 1.0 engine. The fixture was
//! recorded from the 1.0 JavaScript (tools/golden/make-golden.mjs): 300 cards,
//! 12 answers each, with and without the interval spread, at three memory goals.

use kotobu_core::scheduler::{review, Options};
use kotobu_core::{Rng, Srs};
use serde_json::Value;

#[test]
fn schedules_exactly_like_kotobu_1_0() {
    // the fixture's times are UTC
    std::env::set_var("TZ", "UTC");
    let chains: Vec<Value> = serde_json::from_str(include_str!("fixtures/js-golden.json")).unwrap();
    assert_eq!(chains.len(), 300);
    let mut checked = 0;
    for (ci, c) in chains.iter().enumerate() {
        let o = Options { fuzz: c["fuzz"].as_bool().unwrap(), retention: c["retention"].as_f64().unwrap(), ..Default::default() };
        let mut rng = Rng::seeded(c["seed"].as_u64().unwrap() as u32);
        let mut srs: Option<Srs> = None;
        for (k, st) in c["steps"].as_array().unwrap().iter().enumerate() {
            let t = st["t"].as_i64().unwrap();
            let (next, log) = review(srs.as_ref(), st["g"].as_u64().unwrap() as u8, t, &o, None, &mut rng).unwrap();
            let at = format!("card {ci} answer {k}");
            assert_eq!(next.interval as u64, st["interval"].as_u64().unwrap(), "{at}: interval");
            assert_eq!(next.due, st["due"].as_i64(), "{at}: due");
            assert_eq!(next.fs.unwrap().s, st["s"].as_f64().unwrap(), "{at}: stability");
            assert_eq!(next.fs.unwrap().d, st["d"].as_f64().unwrap(), "{at}: difficulty");
            assert_eq!(next.level as u64, st["level"].as_u64().unwrap(), "{at}: level");
            assert_eq!(next.lapses as u64, st["lapses"].as_u64().unwrap(), "{at}: lapses");
            assert_eq!(log.2, st["log"][2].as_f64().unwrap(), "{at}: elapsed");
            assert_eq!(log.3, st["log"][3].as_f64().unwrap(), "{at}: stability before");
            srs = Some(next);
            checked += 1;
        }
    }
    assert_eq!(checked, 3600);
}
