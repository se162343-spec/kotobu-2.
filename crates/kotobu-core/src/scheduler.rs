//! One answer on one card: the next memory state and due date.
//!
//! The 1.0 "classic" two-button ladder is gone (David removed the scheduler
//! setting), but cards that only have a ladder level still get a memory state
//! seeded from it, so old progress keeps its gaps.

use serde::{Deserialize, Serialize};

use crate::dates::{start_of_day, DAY};
use crate::fsrs::{Intervals, Model, MAX_INTERVAL};
use crate::Rng;

pub const AGAIN: u8 = 1;
pub const HARD: u8 = 2;
pub const GOOD: u8 = 3;
pub const EASY: u8 = 4;

/// The classic ladder: days per level. Levels are still shown as a rough "how well known".
pub const LEVEL_INTERVALS: [u32; 7] = [0, 1, 3, 7, 14, 30, 60];
pub const MAX_LEVEL: u8 = 6;
pub const MASTERED_LEVEL: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub s: f64,
    pub d: f64,
}

/// A card's progress. `None` on a card that was never studied.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Srs {
    /// 0..6, a rough "how well known"
    pub level: u8,
    /// days until the card is due again
    pub interval: u32,
    /// local midnight the card is next due
    pub due: Option<i64>,
    pub last_reviewed: Option<i64>,
    /// FSRS memory state
    pub fs: Option<Memory>,
    /// times the card was forgotten after it was learned
    pub lapses: u32,
    /// answers that changed the schedule
    pub reps: u32,
    /// true after Again: the card loops in today's session until it sticks
    pub relearn: bool,
    pub learned_at: Option<i64>,
    pub last_grade: Option<u8>,
    /// "YYYY-MM-DD" while a new card waits for its second-round check
    pub check: Option<String>,
}

/// What the engine needs to know about a card. Its text lives in the content database.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Card {
    pub id: String,
    pub srs: Option<Srs>,
    pub active: bool,
    pub suspended: bool,
    /// lesson cards skip the new-card second round: the lesson already practised them
    pub skip_check: bool,
}

impl Default for Card {
    fn default() -> Self {
        Card { id: String::new(), srs: None, active: true, suspended: false, skip_check: false }
    }
}

impl Card {
    pub fn new(id: impl Into<String>) -> Self {
        Card { id: id.into(), ..Default::default() }
    }
    pub fn with(id: impl Into<String>, srs: Srs) -> Self {
        Card { id: id.into(), srs: Some(srs), ..Default::default() }
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    /// memory goal: 0.9 (David removed the setting; kept as a parameter for tests)
    pub retention: f64,
    pub max_interval: u32,
    /// spread intervals of 3+ days so cards learned together don't return together
    pub fuzz: bool,
    pub model: Model,
}

impl Default for Options {
    fn default() -> Self {
        Options { retention: 0.9, max_interval: MAX_INTERVAL, fuzz: true, model: Model::default() }
    }
}

/// How many cards are already due on a given day (local midnight -> count).
pub type DueLoad = std::collections::HashMap<i64, u32>;

/// One schedule change, for the review log: (when, grade, elapsed days, stability before).
pub type LogEntry = (i64, u8, f64, f64);

fn round(x: f64, n: f64) -> f64 {
    (x * n).round() / n
}

pub fn is_new(srs: Option<&Srs>) -> bool {
    srs.is_none_or(|s| s.level == 0 && s.last_reviewed.is_none())
}

pub fn level_from_interval(days: f64) -> u8 {
    match days {
        d if d <= 0.0 => 0,
        d if d < 2.0 => 1,
        d if d < 5.0 => 2,
        d if d < 10.0 => 3,
        d if d < 21.0 => 4,
        d if d < 45.0 => 5,
        _ => 6,
    }
}

/// A card studied only with the ladder keeps its current gap.
pub fn seed_from_ladder(level: u8, interval: u32, lapses: u32, model: &Model) -> Memory {
    let gap = if interval > 0 { interval } else { LEVEL_INTERVALS[level.clamp(1, MAX_LEVEL) as usize] };
    Memory { s: gap.max(1) as f64, d: (model.initial_difficulty(3) + 0.7 * lapses as f64).clamp(1.0, 10.0) }
}

/// The card's FSRS state, or one seeded from a ladder-only history.
pub fn memory_of(srs: Option<&Srs>, model: &Model) -> Option<Memory> {
    let s = srs?;
    match s.fs {
        Some(m) if m.s > 0.0 => Some(m),
        _ if s.last_reviewed.is_some() && s.level > 0 => Some(seed_from_ladder(s.level, s.interval, s.lapses, model)),
        _ => None,
    }
}

pub fn elapsed_days(srs: Option<&Srs>, now: i64) -> f64 {
    match srs.and_then(|s| s.last_reviewed) {
        Some(t) => ((now - t) as f64 / DAY as f64).max(0.0),
        None => 0.0,
    }
}

/// Chance (0..1) the card is remembered right now; 1 for a new card.
pub fn recall_chance(srs: Option<&Srs>, now: i64, model: &Model) -> f64 {
    match memory_of(srs, model) {
        Some(m) => model.retrievability(elapsed_days(srs, now), m.s),
        None => 1.0,
    }
}

/// Spread an interval of 3+ days a little, nudged toward the lightest day in the range.
pub fn fuzz_interval(ivl: u32, now: i64, load: Option<&DueLoad>, rng: &mut Rng, max_interval: u32) -> u32 {
    if ivl < 3 {
        return ivl;
    }
    let f = ivl as f64;
    let delta = 1.0 + 0.15 * (f.min(7.0) - 2.5).max(0.0) + 0.1 * (f.min(20.0) - 7.0).max(0.0) + 0.05 * (f - 20.0).max(0.0);
    let lo = ((f - delta).round() as u32).max(2);
    let hi = ((f + delta).round() as u32).min(max_interval);
    let (mut best, mut best_score) = (ivl, f64::INFINITY);
    for d in lo..=hi {
        let n = load.and_then(|l| l.get(&start_of_day(now, d as i64))).copied().unwrap_or(0) as f64;
        let score = n + (d as f64 - f).abs() * 0.6 + rng.float() * 1.2;
        if score < best_score {
            best_score = score;
            best = d;
        }
    }
    best
}

/// Days until the card returns for each answer. Use it to label the buttons.
pub fn preview(srs: Option<&Srs>, now: i64, o: &Options) -> Intervals {
    o.model.intervals(memory_of(srs, &o.model), elapsed_days(srs, now), o.retention, o.max_interval)
}

/// The answer `grade` (1..4) on a card with progress `srs`, at time `now`.
/// Pure: returns the new progress and a log entry, and never touches the clock.
pub fn review(
    srs: Option<&Srs>,
    grade: u8,
    now: i64,
    o: &Options,
    load: Option<&DueLoad>,
    rng: &mut Rng,
) -> Result<(Srs, LogEntry), String> {
    if !(1..=4).contains(&grade) {
        return Err(format!("grade must be 1..4, got {grade}"));
    }
    let was_new = is_new(srs);
    let mut next = srs.cloned().unwrap_or_default();
    next.check = None;
    let el = elapsed_days(srs, now);
    let mem = memory_of(srs, &o.model);
    let stability_before = mem.map_or(0.0, |m| m.s);
    let st = o.model.step(mem, grade, el);
    let mut ivl = o.model.intervals(mem, el, o.retention, o.max_interval)[grade as usize];
    if grade > 1 && o.fuzz {
        ivl = fuzz_interval(ivl, now, load, rng, o.max_interval);
    }
    next.fs = Some(Memory { s: round(st.s, 1000.0), d: round(st.d, 1000.0) });
    next.level = level_from_interval(st.s).clamp(1, MAX_LEVEL);
    next.interval = ivl;
    next.due = Some(start_of_day(now, ivl as i64));
    next.last_reviewed = Some(now);
    next.last_grade = Some(grade);
    next.relearn = grade == 1;
    next.reps += 1;
    if !was_new && grade == 1 {
        next.lapses += 1;
    }
    next.learned_at.get_or_insert(now);
    Ok((next, (now, grade, round(el, 10.0), round(stability_before, 100.0))))
}

/// The least memory strength (days) that still reads as `level` (the inverse of [`level_from_interval`]).
fn level_floor(level: u8) -> f64 {
    [0.0, 0.5, 2.0, 5.0, 10.0, 21.0, 45.0][level.min(MAX_LEVEL) as usize]
}

/// Beta 14's "Don't remember": after the engine's answer, the card waits until tomorrow (it is not asked
/// again in the same session) and its Retention level goes down one step, never back to zero.
pub fn soften_lapse(before: Option<&Srs>, next: &mut Srs, now: i64) {
    let level = before.map_or(1, |b| b.level.saturating_sub(1)).max(1);
    next.level = level;
    if let Some(m) = next.fs.as_mut() {
        m.s = m.s.max(level_floor(level));
    }
    next.interval = 1;
    next.due = Some(start_of_day(now, 1));
}

/// Beta 14's Discover: a new word marked Easy joins the spaced deck and first comes back in 3 days.
pub fn easy_first_seen(next: &mut Srs, now: i64) {
    next.interval = 3;
    next.due = Some(start_of_day(now, 3));
    next.level = next.level.max(level_from_interval(3.0));
    if let Some(m) = next.fs.as_mut() {
        m.s = m.s.max(3.0);
    }
}

#[cfg(test)]
mod beta14_tests {
    use super::*;

    #[test]
    fn dont_remember_drops_one_level_and_waits_a_day() {
        let now = 1_790_000_000_000;
        let mut rng = Rng::seeded(7);
        let before = Srs {
            level: 4,
            interval: 14,
            due: Some(now),
            last_reviewed: Some(now - 14 * DAY),
            fs: Some(Memory { s: 14.0, d: 5.0 }),
            reps: 4,
            ..Srs::default()
        };
        let (mut next, _) = review(Some(&before), AGAIN, now, &Options::default(), None, &mut rng).unwrap();
        soften_lapse(Some(&before), &mut next, now);
        assert_eq!(next.level, 3);
        assert_eq!(next.due, Some(start_of_day(now, 1)));
        assert_eq!(level_from_interval(next.fs.unwrap().s), 3, "the next answer keeps the lowered level, not zero");
        let mut fresh = Srs::default();
        soften_lapse(None, &mut fresh, now);
        assert_eq!(fresh.level, 1);
    }

    #[test]
    fn easy_new_words_return_in_three_days() {
        let now = 1_790_000_000_000;
        let mut rng = Rng::seeded(7);
        let (mut next, _) = review(None, GOOD, now, &Options::default(), None, &mut rng).unwrap();
        easy_first_seen(&mut next, now);
        assert_eq!(next.due, Some(start_of_day(now, 3)));
    }
}
