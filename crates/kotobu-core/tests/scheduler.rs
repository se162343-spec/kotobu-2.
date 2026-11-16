mod common;
use common::*;
use kotobu_core::dates::{start_of_day, DAY};
use kotobu_core::fsrs::Model;
use kotobu_core::scheduler::*;
use kotobu_core::{Rng, Srs};

fn no_fuzz() -> Options {
    Options { fuzz: false, ..Default::default() }
}
fn rv(srs: Option<&Srs>, g: u8, now: i64) -> Srs {
    review(srs, g, now, &no_fuzz(), None, &mut Rng::seeded(1)).unwrap().0
}

#[test]
fn a_new_card_has_no_srs_and_counts_as_new() {
    assert!(is_new(None));
    assert!(is_new(Some(&Srs { check: Some("2026-03-02".into()), ..Default::default() })));
    assert!(!is_new(Some(&Srs { level: 1, last_reviewed: Some(t0()), ..Default::default() })));
}

#[test]
fn good_on_a_new_card_is_due_in_3_days_at_local_midnight() {
    let (srs, log) = review(None, 3, t0(), &no_fuzz(), None, &mut Rng::seeded(1)).unwrap();
    assert_eq!(srs.interval, 3);
    assert_eq!(srs.due, Some(start_of_day(t0(), 3)));
    assert_eq!(start_of_day(srs.due.unwrap(), 0), srs.due.unwrap());
    assert_eq!(srs.last_reviewed, Some(t0()));
    assert_eq!(srs.reps, 1);
    assert_eq!(srs.learned_at, Some(t0()));
    assert!(!srs.relearn);
    assert_eq!(srs.lapses, 0);
    assert_eq!(log, (t0(), 3, 0.0, 0.0));
}

#[test]
fn again_on_a_learned_card_counts_a_lapse_and_starts_relearning() {
    let s = rv(None, 3, t0());
    let s = rv(Some(&s), 1, at(3));
    assert_eq!(s.lapses, 1);
    assert!(s.relearn);
    assert_eq!(s.interval, 1);
}

#[test]
fn again_on_a_brand_new_card_is_not_a_lapse() {
    let s = rv(None, 1, t0());
    assert_eq!(s.lapses, 0);
    assert!(s.relearn);
}

#[test]
fn remembering_on_time_grows_the_interval() {
    let mut s = rv(None, 3, t0());
    let (mut day, mut last) = (0, 0);
    for i in 0..6 {
        day += s.interval as i64;
        s = rv(Some(&s), 3, at(day));
        assert!(s.interval > last, "step {i}: {} > {last}", s.interval);
        last = s.interval;
    }
    assert!(s.level >= 5);
}

#[test]
fn review_does_not_change_the_srs_it_was_given() {
    let before = rv(None, 3, t0());
    let copy = before.clone();
    rv(Some(&before), 1, at(3));
    assert_eq!(before, copy);
}

#[test]
fn review_rejects_a_bad_grade() {
    assert!(review(None, 5, t0(), &Options::default(), None, &mut Rng::seeded(1)).is_err());
    assert!(review(None, 0, t0(), &Options::default(), None, &mut Rng::seeded(1)).is_err());
}

#[test]
fn preview_matches_what_review_then_does() {
    let s0 = rv(None, 3, t0());
    let p = preview(Some(&s0), at(3), &no_fuzz());
    for g in 1..=4 {
        assert_eq!(rv(Some(&s0), g, at(3)).interval, p[g as usize]);
    }
}

#[test]
fn a_ladder_only_card_keeps_its_gap() {
    let srs = Srs { level: 4, interval: 14, last_reviewed: Some(t0()), due: Some(start_of_day(t0(), 14)), lapses: 1, ..Default::default() };
    let model = Model::default();
    let mem = memory_of(Some(&srs), &model).unwrap();
    assert_eq!(mem.s, 14.0);
    assert_eq!(mem, seed_from_ladder(4, 14, 1, &model));
    // on time, recall chance is about 90%
    assert!((recall_chance(Some(&srs), t0() + 14 * DAY, &model) - 0.9).abs() < 1e-9);
}

#[test]
fn fuzz_keeps_short_intervals_and_stays_close_to_long_ones() {
    let mut r = Rng::seeded(7);
    assert_eq!(fuzz_interval(1, t0(), None, &mut r, 730), 1);
    assert_eq!(fuzz_interval(2, t0(), None, &mut r, 730), 2);
    for ivl in [3u32, 10, 40, 200] {
        for _ in 0..50 {
            let f = fuzz_interval(ivl, t0(), None, &mut r, 730);
            assert!((f as f64 - ivl as f64).abs() <= (1.0 + 0.05 * ivl as f64 + 2.0).ceil(), "{ivl} -> {f}");
        }
    }
}

#[test]
fn fuzz_prefers_the_lightest_day() {
    let load: DueLoad = [(start_of_day(t0(), 10), 50)].into();
    for i in 0..20 {
        assert_ne!(fuzz_interval(10, t0(), Some(&load), &mut Rng::seeded(i + 1), 730), 10);
    }
}

#[test]
fn progress_survives_a_save_and_load() {
    let s = rv(None, 3, t0());
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<Srs>(&json).unwrap(), s);
    // a card saved without progress loads as new and active
    let c: kotobu_core::Card = serde_json::from_str(r#"{"id":"x"}"#).unwrap();
    assert!(c.active && c.srs.is_none());
}
