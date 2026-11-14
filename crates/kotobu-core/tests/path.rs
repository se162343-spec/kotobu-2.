use chrono::NaiveDate;
use kotobu_core::path::*;

fn d(n: i64) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 2).unwrap() + chrono::Duration::days(n)
}
const FULL: Stops = Stops { warmup: true, lesson: true, use_it: false };

#[test]
fn levels_follow_the_1_0_curve() {
    assert_eq!(level_xp(1), 0);
    assert_eq!(level_xp(2), 100, "level 2 after one complete day");
    assert_eq!(level_of(0), 1);
    assert_eq!(level_of(99), 1);
    assert_eq!(level_of(100), 2);
    assert_eq!((level_of(75_000), level_of(75_150)), (59, 60), "same as 1.0");
    assert_eq!((title_of(3_499), title_of(3_500), title_of(80_000)), (0, 1, 5));
}

#[test]
fn warm_up_and_lesson_grow_the_streak_and_pay_the_day_once() {
    let mut p = Progress::default();
    let ev = p.check_day(Stops { warmup: true, ..Default::default() }, d(0));
    assert!(ev.day_done.is_none(), "the lesson is still missing");
    let ev = p.check_day(FULL, d(0));
    assert_eq!(ev.day_done.unwrap().xp, DAY_XP);
    assert_eq!(p.streak.current(d(0)), 1);
    assert!(p.check_day(FULL, d(0)).day_done.is_none(), "paid once a day");
    assert_eq!(p.xp.total, DAY_XP);
    p.check_day(FULL, d(1));
    assert_eq!(p.streak.current(d(1)), 2);
    assert_eq!(p.streak.best, 2);
}

#[test]
fn a_story_or_game_pays_the_bonus_once_but_does_not_keep_the_streak() {
    let mut p = Progress::default();
    let ev = p.check_day(Stops { use_it: true, ..Default::default() }, d(0));
    assert_eq!(ev.bonus.unwrap().xp, BONUS_XP);
    assert!(p.check_day(Stops { use_it: true, ..Default::default() }, d(0)).bonus.is_none());
    assert_eq!(p.streak.count, 0);
    assert_eq!(p.xp.total, BONUS_XP);
}

#[test]
fn a_missed_day_breaks_the_streak_and_remembers_it() {
    let mut p = Progress::default();
    for n in 0..5 {
        p.check_day(FULL, d(n));
    }
    assert_eq!(p.streak.current(d(6)), 0, "a day was missed");
    p.check_day(FULL, d(6));
    assert_eq!(p.streak.count, 1);
    assert_eq!(p.streak.best, 5);
    assert_eq!(p.streak.broken.as_ref().unwrap().count, 5);
}

#[test]
fn a_freeze_covers_exactly_one_missed_day() {
    let mut p = Progress::default();
    p.xp.total = 5_000;
    p.check_day(FULL, d(0));
    assert!(p.buy_freeze());
    assert!(!p.buy_freeze(), "one at a time");
    assert_eq!(p.xp.balance(), 5_000 + DAY_XP - FREEZE_COST);
    assert_eq!(p.streak.current(d(2)), 1, "the freeze holds the streak on the morning after");
    let ev = p.check_day(FULL, d(2));
    assert!(ev.freeze_used);
    assert_eq!(p.streak.count, 2);
    assert_eq!(p.streak.bridged, [d(1)]);
    assert_eq!(p.streak.freeze, 0);
    // two missed days are too many
    let mut q = Progress { streak: Streak { count: 4, last_date: Some(d(0)), freeze: 1, ..Default::default() }, ..Default::default() };
    q.check_day(FULL, d(3));
    assert_eq!(q.streak.count, 1);
}

#[test]
fn vacation_days_never_break_the_streak() {
    let mut p = Progress::default();
    p.check_day(FULL, d(0));
    p.check_day(FULL, d(1));
    p.vacation = true;
    p.check_day(Stops::default(), d(9));
    assert_eq!(p.streak.current(d(9)), 2);
    p.vacation = false;
    p.check_day(FULL, d(9));
    assert_eq!(p.streak.count, 3);
    assert_eq!(p.streak.bridged.len(), 7);
}

#[test]
fn a_reviver_brings_back_a_broken_streak_within_48_hours() {
    let mut p = Progress::default();
    for n in 0..6 {
        p.check_day(FULL, d(n));
    }
    // missed day 6; day 7 the streak can still be revived, by day 9 it is too late
    assert!(p.streak.revive_info(d(9)).is_none());
    let r = p.streak.revive_info(d(7)).unwrap();
    assert_eq!((r.count, r.missed.clone(), r.until), (6, vec![d(6)], d(8)));
    assert!(!p.buy_revive(d(7)), "not enough XP");
    p.xp.total += REVIVE_COST;
    assert!(p.buy_revive(d(7)));
    assert_eq!(p.streak.current(d(7)), 6);
    p.check_day(FULL, d(7));
    assert_eq!(p.streak.count, 7);
    // revive after already studying today: both parts count
    let mut q = Progress::default();
    q.xp.total = REVIVE_COST;
    for n in 0..3 {
        q.check_day(FULL, d(n));
    }
    q.check_day(FULL, d(4));
    assert!(q.buy_revive(d(4)));
    assert_eq!(q.streak.count, 4);
}

#[test]
fn game_xp_is_capped_per_day_and_spending_never_lowers_the_level() {
    let mut x = Xp::default();
    assert_eq!(x.add(80, XpReason::Game, d(0)).xp, 80);
    assert_eq!(x.add(80, XpReason::Game, d(0)).xp, 20);
    assert_eq!(x.add(80, XpReason::Game, d(0)).xp, 0);
    assert_eq!(x.add(80, XpReason::Game, d(1)).xp, 80, "a new day, a new cap");
    let g = x.add(3_400, XpReason::Day, d(1));
    assert_eq!(g.new_title, Some(1));
    assert!(g.level_up.is_some());
    let lv = x.level();
    assert!(x.spend(3_000));
    assert!(!x.spend(10_000));
    assert_eq!((x.level(), x.title()), (lv, 1));
    assert_eq!(x.log[&d(0)], 100);
}

#[test]
fn an_old_title_is_kept() {
    let x = Xp { total: 1_000, title_floor: 2, ..Default::default() };
    assert_eq!(x.title(), 2);
}
