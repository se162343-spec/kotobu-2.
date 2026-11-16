//! Which cards to study today, and the numbers around it: catch-up after a
//! break, vacation mode, a 14-day forecast and "tricky" cards.
//! Functions return indices into the card list they were given.

use serde::{Deserialize, Serialize};

use crate::dates::{calendar_days_between, date_key, is_same_day, start_of_day, DAY};
use crate::fsrs::Model;
use crate::scheduler::{is_new, recall_chance, Card, DueLoad};

/// Today's counter. Keep one per day in storage so limits hold across sessions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DayStats {
    pub date: String,
    pub reviews: u32,
    pub new_cards: u32,
    pub remembered: u32,
    pub forgot: u32,
}

impl DayStats {
    pub fn new(now: i64) -> Self {
        DayStats { date: date_key(now), ..Default::default() }
    }
    /// This counter if it is from `now`'s day, otherwise a fresh one.
    pub fn for_today(stats: Option<&DayStats>, now: i64) -> Self {
        match stats {
            Some(s) if s.date == date_key(now) => s.clone(),
            _ => DayStats::new(now),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Limits {
    pub new_per_day: u32,
    pub max_reviews: u32,
    pub paused: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { new_per_day: 5, max_reviews: 100, paused: false }
    }
}

pub fn is_active(c: &Card) -> bool {
    c.active && !c.suspended
}
/// Missed earlier today: its schedule is already updated, it just loops until it sticks.
pub fn is_relearn_today(c: &Card, now: i64) -> bool {
    c.srs.as_ref().is_some_and(|s| s.relearn && is_same_day(s.last_reviewed, now))
}
/// Remembered once today as a new card, waiting for the second round.
pub fn is_check_today(c: &Card, now: i64) -> bool {
    is_new(c.srs.as_ref()) && c.srs.as_ref().and_then(|s| s.check.as_deref()) == Some(date_key(now).as_str())
}
pub fn is_due(c: &Card, until: i64) -> bool {
    !is_new(c.srs.as_ref()) && c.srs.as_ref().and_then(|s| s.due).unwrap_or(0) <= until
}
fn due_of(c: &Card) -> i64 {
    c.srs.as_ref().and_then(|s| s.due).unwrap_or(0)
}

/// Catch-up after a break: the cards most likely forgotten come first, and when
/// the pile is much bigger than a normal day only part of it is shown today.
/// `recent_daily_reviews` = average answers per day over the last two weeks.
/// Returns (cards to show, backlog size; 0 when there is no backlog).
pub fn order_reviews(cards: &[Card], due: &[usize], room: usize, now: i64, recent_daily_reviews: f64) -> (Vec<usize>, usize) {
    let model = Model::default();
    let mut sorted: Vec<(usize, f64)> = due.iter().map(|&i| (i, recall_chance(cards[i].srs.as_ref(), now, &model))).collect();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    let cap = 40.max((recent_daily_reviews * 1.5).round() as usize);
    let lim = if due.len() > cap { room.min(cap) } else { room };
    let backlog = if due.len() > lim { due.len() } else { 0 };
    (sorted.into_iter().take(lim).map(|x| x.0).collect(), backlog)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Today {
    pub reviews: Vec<usize>,
    pub fresh: Vec<usize>,
    pub relearn: Vec<usize>,
    pub backlog: usize,
}

impl Today {
    /// The whole queue in study order: reviews, new cards, then today's misses.
    pub fn all(&self) -> Vec<usize> {
        [&self.reviews[..], &self.fresh, &self.relearn].concat()
    }
}

/// Today's session. `stats` is today's counter, so limits hold across several sessions a day.
pub fn build_today(cards: &[Card], now: i64, limits: &Limits, stats: Option<&DayStats>) -> Today {
    if limits.paused {
        return Today::default();
    }
    let t = DayStats::for_today(stats, now);
    let active: Vec<usize> = (0..cards.len()).filter(|&i| is_active(&cards[i])).collect();
    let relearn: Vec<usize> = active.iter().copied().filter(|&i| is_relearn_today(&cards[i], now)).collect();
    let mut due_all: Vec<usize> = active.iter().copied().filter(|&i| !is_relearn_today(&cards[i], now) && is_due(&cards[i], now)).collect();
    due_all.sort_by_key(|&i| due_of(&cards[i]));
    let room = limits.max_reviews.saturating_sub(t.reviews) as usize;
    let (reviews, backlog) = order_reviews(cards, &due_all, room, now, 0.0);
    let checks = active.iter().copied().filter(|&i| is_check_today(&cards[i], now));
    let new_room = limits.new_per_day.saturating_sub(t.new_cards) as usize;
    let fresh = active.iter().copied().filter(|&i| is_new(cards[i].srs.as_ref()) && !is_check_today(&cards[i], now)).take(new_room);
    Today { reviews, fresh: checks.chain(fresh).collect(), relearn, backlog }
}

/// After today's session: another batch of new cards, or the soonest cards early.
pub fn build_extra(cards: &[Card], now: i64, new_per_day: usize, ahead_count: usize) -> Vec<usize> {
    let active = (0..cards.len()).filter(|&i| is_active(&cards[i]));
    let fresh: Vec<usize> =
        active.clone().filter(|&i| is_new(cards[i].srs.as_ref()) && !is_check_today(&cards[i], now)).take(new_per_day).collect();
    if !fresh.is_empty() {
        return fresh;
    }
    let mut learned: Vec<usize> = active.filter(|&i| !is_new(cards[i].srs.as_ref())).collect();
    learned.sort_by_key(|&i| due_of(&cards[i]));
    learned.truncate(ahead_count);
    learned
}

/// Cards due on each of the next `days` days (index 0 = today, overdue included).
pub fn forecast(cards: &[Card], now: i64, days: usize) -> Vec<u32> {
    let t0 = start_of_day(now, 0);
    let mut n = vec![0; days];
    for c in cards.iter().filter(|c| is_active(c) && !is_new(c.srs.as_ref())) {
        let Some(due) = c.srs.as_ref().and_then(|s| s.due) else { continue };
        let d = (((due - t0) as f64 / DAY as f64).round() as i64).max(0) as usize;
        if d < days {
            n[d] += 1;
        }
    }
    n
}

/// Cards due on each day; pass it to `review` so the spread prefers lighter days.
pub fn due_load_of(cards: &[Card]) -> DueLoad {
    let mut m = DueLoad::new();
    for due in cards.iter().filter(|c| is_active(c)).filter_map(|c| c.srs.as_ref().and_then(|s| s.due)) {
        *m.entry(due).or_default() += 1;
    }
    m
}

/// Cards that keep slipping (forgotten `min_lapses`+ times), worst first.
pub fn tricky_cards(cards: &[Card], min_lapses: u32, limit: usize) -> Vec<usize> {
    let lapses = |i: usize| cards[i].srs.as_ref().map_or(0, |s| s.lapses);
    let mut v: Vec<usize> = (0..cards.len()).filter(|&i| is_active(&cards[i]) && lapses(i) >= min_lapses).collect();
    v.sort_by_key(|&i| std::cmp::Reverse(lapses(i)));
    v.truncate(limit);
    v
}

/// Vacation mode: when it ends, every due date moves forward by the days away.
/// Returns the number of days shifted.
pub fn end_vacation(cards: &mut [Card], paused_at: i64, now: i64) -> i64 {
    let days = calendar_days_between(paused_at, now);
    if days <= 0 {
        return 0;
    }
    for s in cards.iter_mut().filter_map(|c| c.srs.as_mut()) {
        if let (false, Some(due)) = (s.level == 0 && s.last_reviewed.is_none(), s.due) {
            s.due = Some(start_of_day(due, days));
        }
    }
    days
}
