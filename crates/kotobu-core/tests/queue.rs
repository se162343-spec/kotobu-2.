mod common;
use common::*;
use kotobu_core::dates::{date_key, start_of_day};
use kotobu_core::queue::*;
use kotobu_core::scheduler::{review, Options};
use kotobu_core::{Card, Memory, Rng, Srs};

fn learned(id: &str, interval: u32, last_day: i64) -> Card {
    card_with(
        id,
        Srs {
            level: 2,
            interval,
            last_reviewed: Some(at(last_day)),
            due: Some(start_of_day(at(last_day), interval as i64)),
            fs: Some(Memory { s: interval as f64, d: 5.0 }),
            ..Default::default()
        },
    )
}
fn l(id: &str, interval: u32) -> Card {
    learned(id, interval, -(interval as i64))
}
fn ids(cards: &[Card], v: &[usize]) -> Vec<String> {
    v.iter().map(|&i| cards[i].id.clone()).collect()
}
fn lim(new_per_day: u32) -> Limits {
    Limits { new_per_day, ..Default::default() }
}

#[test]
fn today_is_due_reviews_then_up_to_new_per_day_new_cards() {
    let mut cards = vec![l("due1", 3), l("due2", 1), learned("later", 10, 0)];
    cards.extend((0..8).map(|i| card(&format!("new{i}"))));
    let q = build_today(&cards, t0(), &lim(5), None);
    let mut r = ids(&cards, &q.reviews);
    r.sort();
    assert_eq!(r, ["due1", "due2"]);
    assert_eq!(ids(&cards, &q.fresh), ["new0", "new1", "new2", "new3", "new4"]);
    assert_eq!(q.all().len(), 7);
}

#[test]
fn new_cards_already_learned_today_count_against_the_limit() {
    let cards: Vec<Card> = (0..8).map(|i| card(&format!("n{i}"))).collect();
    let stats = DayStats { new_cards: 3, ..DayStats::new(t0()) };
    assert_eq!(build_today(&cards, t0(), &lim(5), Some(&stats)).fresh.len(), 2);
    // yesterday's counter does not
    let old = DayStats { new_cards: 5, ..DayStats::new(at(-1)) };
    assert_eq!(build_today(&cards, t0(), &lim(5), Some(&old)).fresh.len(), 5);
}

#[test]
fn max_reviews_caps_reviews() {
    let cards: Vec<Card> = (0..30).map(|i| l(&format!("c{i}"), 2)).collect();
    assert_eq!(build_today(&cards, t0(), &Limits { max_reviews: 10, ..Default::default() }, None).reviews.len(), 10);
}

#[test]
fn inactive_and_suspended_cards_are_left_out() {
    let cards = vec![l("a", 1), Card { active: false, ..l("b", 1) }, Card { suspended: true, ..l("c", 1) }];
    assert_eq!(ids(&cards, &build_today(&cards, t0(), &Limits::default(), None).all()), ["a"]);
}

#[test]
fn vacation_gives_an_empty_day() {
    let cards = vec![l("a", 1), card("n")];
    assert!(build_today(&cards, t0(), &Limits { paused: true, ..Default::default() }, None).all().is_empty());
}

#[test]
fn a_card_missed_today_is_in_the_relearn_pile_not_reviews() {
    let srs = review(None, 1, at_h(0, 8), &Options::default(), None, &mut Rng::seeded(1)).unwrap().0;
    let cards = vec![card_with("x", srs)];
    let q = build_today(&cards, t0(), &Limits::default(), None);
    assert_eq!(ids(&cards, &q.relearn), ["x"]);
    assert!(q.reviews.is_empty());
    // tomorrow it is an ordinary review
    assert_eq!(ids(&cards, &build_today(&cards, at(1), &Limits::default(), None).reviews), ["x"]);
}

#[test]
fn a_new_card_waiting_for_its_check_comes_first_and_is_not_limited() {
    let cards = vec![card("n1"), card_with("chk", Srs { check: Some(date_key(t0())), ..Default::default() })];
    assert_eq!(ids(&cards, &build_today(&cards, t0(), &lim(1), None).fresh), ["chk", "n1"]);
}

#[test]
fn catch_up_the_most_forgotten_come_first_and_a_big_pile_is_capped() {
    let cards: Vec<Card> = (0..100).map(|i| learned(&format!("c{i}"), 2 + (i % 20) as u32, -(2 + (i % 20)) - (i % 7))).collect();
    let all: Vec<usize> = (0..100).collect();
    let (list, backlog) = order_reviews(&cards, &all, 1000, t0(), 20.0);
    assert_eq!(list.len(), 40);
    assert_eq!(backlog, 100);
    let r = |c: &Card| {
        let s = c.srs.as_ref().unwrap();
        (1.0 + 19.0 / 81.0 * ((t0() - s.last_reviewed.unwrap()) as f64 / 864e5) / s.fs.unwrap().s).powf(-0.5)
    };
    assert!(list.windows(2).all(|w| r(&cards[w[0]]) <= r(&cards[w[1]]) + 1e-12));
}

#[test]
fn extra_gives_more_new_cards_or_the_soonest_reviews_early() {
    let a = vec![card("a"), card("b"), learned("x", 5, 0)];
    assert_eq!(ids(&a, &build_extra(&a, t0(), 1, 10)), ["a"]);
    let b = vec![learned("far", 9, 0), learned("soon", 2, 0)];
    assert_eq!(ids(&b, &build_extra(&b, t0(), 5, 10)), ["soon", "far"]);
}

#[test]
fn forecast_counts_cards_per_day_with_overdue_on_today() {
    let cards = vec![learned("over", 1, -5), learned("d2", 2, 0), learned("d2b", 2, 0), card("new")];
    assert_eq!(forecast(&cards, t0(), 7), [1, 0, 2, 0, 0, 0, 0]);
}

#[test]
fn due_load_counts_cards_per_due_day() {
    let load = due_load_of(&[learned("a", 2, 0), learned("b", 2, 0), learned("c", 3, 0)]);
    assert_eq!(load.get(&start_of_day(t0(), 2)), Some(&2));
    assert_eq!(load.get(&start_of_day(t0(), 3)), Some(&1));
    assert_eq!(load.get(&start_of_day(t0(), 4)), None);
}

#[test]
fn tricky_cards_are_forgotten_4_or_more_times_worst_first() {
    let mk = |id: &str, lapses| card_with(id, Srs { level: 1, last_reviewed: Some(t0()), lapses, ..Default::default() });
    let t = vec![mk("a", 5), mk("b", 2), mk("c", 9)];
    assert_eq!(ids(&t, &tricky_cards(&t, 4, 8)), ["c", "a"]);
}

#[test]
fn ending_a_vacation_moves_due_dates_forward_by_the_days_away() {
    let mut cards = vec![learned("a", 3, 0), card("new")];
    let due = cards[0].srs.as_ref().unwrap().due.unwrap();
    assert_eq!(end_vacation(&mut cards, t0(), at(10)), 10);
    assert_eq!(cards[0].srs.as_ref().unwrap().due, Some(start_of_day(due, 10)));
    assert!(cards[1].srs.is_none());
    assert_eq!(end_vacation(&mut cards, t0(), at_h(0, 20)), 0);
}
