mod common;
use common::*;
use kotobu_core::queue::{build_today, DayStats, Limits};
use kotobu_core::scheduler::{is_new, Options};
use kotobu_core::session::{ReviewSession, SessionOptions};
use kotobu_core::{Card, Memory, Rng, Srs};

fn opts(new_check: bool) -> SessionOptions {
    SessionOptions { schedule: Options { fuzz: false, ..Default::default() }, new_check, due_load: None }
}
fn make(cards: &mut [Card], new_check: bool) -> ReviewSession<'_> {
    let q = (0..cards.len()).collect();
    ReviewSession::new(cards, q, opts(new_check), None, t0(), Rng::seeded(3))
}
fn new_(c: &Card) -> bool {
    is_new(c.srs.as_ref())
}

#[test]
fn a_new_card_you_remember_needs_a_second_round_before_it_is_learned() {
    let mut cards = vec![card("a"), card("b")];
    let mut s = make(&mut cards, true);
    assert_eq!(s.current(), Some(0));
    s.answer(3, t0()).unwrap();
    assert!(new_(s.card(0)), "still new after the first Good");
    assert_eq!(s.current(), Some(1));
    s.answer(3, t0()).unwrap();
    // second round, shuffled
    assert_eq!(s.round, 2);
    assert_eq!(s.remaining(), 2);
    s.answer(3, t0()).unwrap();
    s.answer(3, t0()).unwrap();
    assert!(s.done());
    assert_eq!(s.stats.new_cards, 2, "the check answer is not counted twice");
    assert!(!new_(&cards[0]) && !new_(&cards[1]));
    assert_eq!(cards[0].srs.as_ref().unwrap().interval, 3);
}

#[test]
fn easy_on_a_new_card_skips_the_second_round() {
    let mut cards = vec![card("a")];
    let mut s = make(&mut cards, true);
    s.answer(4, t0()).unwrap();
    assert!(s.done());
    assert_eq!(cards[0].srs.as_ref().unwrap().interval, 16);
}

#[test]
fn without_new_check_a_new_card_is_learned_on_the_first_good() {
    let mut cards = vec![card("a")];
    let mut s = make(&mut cards, false);
    s.answer(3, t0()).unwrap();
    assert!(s.done());
    assert_eq!(cards[0].srs.as_ref().unwrap().interval, 3);
}

#[test]
fn lesson_cards_skip_the_second_round() {
    let mut cards = vec![Card { skip_check: true, ..card("a") }];
    let mut s = make(&mut cards, true);
    s.answer(3, t0()).unwrap();
    assert!(s.done());
    assert!(!new_(&cards[0]));
}

#[test]
fn again_loops_the_card_until_you_get_it_and_only_the_first_answer_schedules() {
    let mut cards = vec![card("a"), card("b")];
    let mut s = make(&mut cards, false);
    s.answer(1, t0()).unwrap(); // a missed
    assert_eq!(s.current(), Some(1));
    s.answer(3, t0()).unwrap(); // b learned
    assert_eq!(s.current(), Some(0));
    assert!(s.buttons(t0()).unwrap().relearn);
    s.answer(1, t0()).unwrap(); // a missed again: no new schedule change
    s.answer(3, t0()).unwrap(); // a finally remembered
    assert!(s.done());
    let logs: Vec<(String, u8)> = s.log.iter().map(|(id, e)| (id.clone(), e.1)).collect();
    assert_eq!(logs, [("a".to_string(), 1), ("b".to_string(), 3)]);
    assert_eq!((s.stats.forgot, s.stats.remembered), (1, 1));
    assert!(!cards[0].srs.as_ref().unwrap().relearn);
    assert_eq!(cards[0].srs.as_ref().unwrap().interval, 1);
}

#[test]
fn missing_a_new_card_in_its_check_round_sends_it_to_relearn() {
    let mut cards = vec![card("a")];
    let mut s = make(&mut cards, true);
    s.answer(3, t0()).unwrap();
    assert_eq!((s.round, s.current()), (2, Some(0)));
    s.answer(1, t0()).unwrap();
    assert!(!new_(s.card(0)));
    assert!(s.card(0).srs.as_ref().unwrap().relearn);
    assert_eq!(s.current(), Some(0));
    s.answer(3, t0()).unwrap();
    assert!(s.done());
}

#[test]
fn a_due_review_reschedules_with_good_and_the_day_counter_goes_up() {
    let srs = Srs {
        level: 2,
        interval: 3,
        fs: Some(Memory { s: 3.0, d: 5.0 }),
        last_reviewed: Some(at(-3)),
        due: Some(at_h(0, 0)),
        ..Default::default()
    };
    let mut cards = vec![card_with("r", srs)];
    let stats = DayStats::new(t0());
    let mut s = ReviewSession::new(&mut cards, vec![0], opts(true), Some(&stats), t0(), Rng::seeded(3));
    let b = s.buttons(t0()).unwrap();
    assert!(b.hide.is_empty());
    s.answer(3, t0()).unwrap();
    assert_eq!(s.stats.reviews, 1);
    assert_eq!(cards[0].srs.as_ref().unwrap().interval, b.days[3]);
}

#[test]
fn buttons_on_a_first_look_hide_hard_and_show_the_second_round() {
    let mut cards = vec![card("n")];
    let s = make(&mut cards, true);
    let b = s.buttons(t0()).unwrap();
    assert_eq!(b.hide, [2]);
    assert!(b.second_round);
    assert_eq!(b.days[4], 16);
}

#[test]
fn undo_puts_the_card_and_the_session_back() {
    let mut cards = vec![card("a"), card("b")];
    let mut s = make(&mut cards, false);
    s.answer(3, t0()).unwrap();
    let snap = s.card(1).clone();
    s.answer(1, t0()).unwrap();
    assert_eq!(s.undo(), Some(1));
    assert_eq!(s.card(1), &snap);
    assert_eq!(s.current(), Some(1));
    assert_eq!(s.stats.forgot, 0);
    assert_eq!(s.log.len(), 1, "the undone answer leaves the log too");
    assert_eq!(s.undo(), None, "one step of undo");
    s.answer(3, t0()).unwrap();
    assert!(s.done());
}

#[test]
fn answering_after_the_end_is_an_error() {
    let mut cards: Vec<Card> = vec![];
    let mut s = make(&mut cards, true);
    assert!(s.done());
    assert!(s.answer(3, t0()).is_err());
}

#[test]
fn a_month_of_daily_study_with_a_real_queue_stays_sane() {
    let mut cards: Vec<Card> = (0..60).map(|i| card(&format!("w{i}"))).collect();
    let mut r = Rng::seeded(11);
    for day in 0..30 {
        let now = at(day);
        let stats = DayStats::new(now);
        let q = build_today(&cards, now, &Limits { new_per_day: 5, ..Default::default() }, Some(&stats));
        let mut s = ReviewSession::new(&mut cards, q.all(), SessionOptions::default(), Some(&stats), now, r.clone());
        let mut guard = 0;
        while !s.done() && guard < 500 {
            let g = if r.float() < 0.85 { 3 } else { 1 };
            s.answer(g, now).unwrap();
            guard += 1;
        }
        assert!(s.done(), "day {day} finished");
        let stats = s.stats.clone();
        // nothing studied today is due again today
        assert!(build_today(&cards, now, &Limits { new_per_day: 0, ..Default::default() }, Some(&stats)).reviews.is_empty());
    }
    assert_eq!(cards.iter().filter(|c| !new_(c)).count(), 60, "all 60 words introduced at 5 a day");
    assert!(
        cards.iter().all(|c| new_(c) || c.srs.as_ref().unwrap().due.unwrap() > at(29)),
        "every learned card is scheduled in the future"
    );
}
