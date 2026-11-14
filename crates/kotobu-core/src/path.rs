//! The daily path, the streak and XP (David's rules, Nov 4 and Nov 6 2026).
//!
//! Today has three stops: Warm-up (due cards), Lesson, and Use it (a story or a game).
//! - The streak grows by one on a day with the Warm-up and the Lesson done.
//!   Warm-up counts as done when there were no cards due.
//! - That day pays `DAY_XP`. A story or a game on top pays a once-a-day `BONUS_XP`
//!   but does not keep the streak.
//! - Games pay up to `GAME_CAP` XP a day.
//! - A streak freeze (bought with XP) covers exactly one missed day, the morning after.
//!   A streak reviver brings back a broken streak of 2+ days within 48 hours.
//!   Vacation days never break the streak.
//! - Level and title come from all XP ever earned and never go down; spending XP
//!   in the shop doesn't lower them.

use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};

pub const DAY_XP: u32 = 100;
pub const BONUS_XP: u32 = 30;
pub const GAME_CAP: u32 = 100;
pub const FREEZE_COST: u32 = 4_000;
pub const REVIVE_COST: u32 = 10_000;
/// bridged days kept for the streak calendar
const KEEP_BRIDGED: usize = 60;

fn days(a: NaiveDate, b: NaiveDate) -> i64 {
    (b - a).num_days()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Broken {
    pub count: u32,
    pub last: NaiveDate,
    pub on: NaiveDate,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Streak {
    pub count: u32,
    pub best: u32,
    /// the last day the streak grew
    pub last_date: Option<NaiveDate>,
    /// freezes held (one at a time)
    pub freeze: u32,
    /// days that count as kept without study (freeze, vacation, reviver)
    pub bridged: Vec<NaiveDate>,
    pub broken: Option<Broken>,
}

/// A broken streak that can still be brought back.
#[derive(Clone, Debug, PartialEq)]
pub struct Revive {
    pub count: u32,
    pub missed: Vec<NaiveDate>,
    /// the last day the reviver can be used
    pub until: NaiveDate,
    explicit: bool,
}

impl Streak {
    fn bridge(&mut self, more: impl IntoIterator<Item = NaiveDate>) {
        self.bridged.extend(more);
        let n = self.bridged.len();
        if n > KEEP_BRIDGED {
            self.bridged.drain(..n - KEEP_BRIDGED);
        }
    }

    /// The streak to show today.
    pub fn current(&self, today: NaiveDate) -> u32 {
        match self.last_date.map(|l| days(l, today)) {
            Some(0 | 1) => self.count,
            Some(2) if self.freeze > 0 => self.count,
            _ => 0,
        }
    }

    /// A freeze covers exactly one missed day, by itself, the morning after.
    pub fn apply_freeze(&mut self, today: NaiveDate) -> bool {
        let Some(last) = self.last_date else { return false };
        if self.freeze == 0 || self.count == 0 || days(last, today) != 2 {
            return false;
        }
        let missed = today - Duration::days(1);
        self.freeze = 0;
        self.bridge([missed]);
        self.last_date = Some(missed);
        true
    }

    /// Vacation mode holds the streak: paused days don't break it.
    pub fn hold_for_vacation(&mut self, today: NaiveDate) {
        let Some(last) = self.last_date else { return };
        let gap = days(last, today);
        if self.count == 0 || !(1..=400).contains(&gap) {
            return;
        }
        self.bridge((1..gap).rev().map(|i| today - Duration::days(i)));
        self.last_date = Some(today - Duration::days(1));
    }

    /// A complete day: the streak grows by one. False if today already counted.
    pub fn award_day(&mut self, today: NaiveDate) -> bool {
        if self.last_date == Some(today) {
            return false;
        }
        self.apply_freeze(today);
        match self.last_date {
            Some(last) if days(last, today) == 1 => self.count += 1,
            last => {
                if let Some(last) = last.filter(|_| self.count >= 2) {
                    self.broken = Some(Broken { count: self.count, last, on: today });
                }
                self.count = 1;
            }
        }
        self.last_date = Some(today);
        self.best = self.best.max(self.count);
        true
    }

    /// A streak of 2+ days that broke, if it can still be revived today.
    pub fn revive_info(&self, today: NaiveDate) -> Option<Revive> {
        let (count, last, explicit) = match (&self.broken, self.last_date) {
            (Some(b), _) if b.on == today => (b.count, b.last, true),
            (_, Some(l)) if days(l, today) >= 2 && !(self.freeze > 0 && days(l, today) == 2) => (self.count, l, false),
            _ => return None,
        };
        let gap = days(last, today);
        if count < 2 || !(2..=3).contains(&gap) {
            return None;
        }
        Some(Revive { count, missed: (1..gap).map(|i| last + Duration::days(i)).collect(), until: last + Duration::days(3), explicit })
    }

    /// Use a reviver (the caller has already paid for it).
    pub fn revive(&mut self, r: Revive, today: NaiveDate) {
        if r.explicit {
            self.count = r.count + if self.last_date == Some(today) { self.count.max(1) } else { 0 };
        } else {
            self.count = r.count;
            self.last_date = Some(today - Duration::days(1));
        }
        self.best = self.best.max(self.count);
        self.broken = None;
        self.bridge(r.missed);
    }
}

// ---------------- XP, levels and titles ----------------

/// Total XP needed for level `l`: 100·(l−1)^1.624, rounded to 50.
/// Level 2 after one complete day, level 60 at 75,150 XP.
pub fn level_xp(l: u32) -> u32 {
    if l <= 1 {
        return 0;
    }
    ((100.0 * ((l - 1) as f64).powf(1.624) / 50.0).round() * 50.0) as u32
}

pub fn level_of(xp: u32) -> u32 {
    let mut l = 1;
    while level_xp(l + 1) <= xp {
        l += 1;
    }
    l
}

/// XP where each title starts. Names live in the content (they differ for Japanese and Korean).
pub const TITLE_XP: [u32; 6] = [0, 3_500, 10_000, 22_000, 40_000, 75_000];

pub fn title_of(xp: u32) -> usize {
    TITLE_XP.iter().rposition(|&t| xp >= t).unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XpReason {
    Day,
    Bonus,
    Game,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Xp {
    pub total: u32,
    pub spent: u32,
    /// XP earned per day
    pub log: BTreeMap<NaiveDate, u32>,
    /// game XP earned today
    pub game_day: Option<NaiveDate>,
    pub game_today: u32,
    /// nobody drops below the title they had in an older version
    pub title_floor: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gained {
    pub xp: u32,
    pub level_up: Option<u32>,
    pub new_title: Option<usize>,
}

impl Xp {
    pub fn level(&self) -> u32 {
        level_of(self.total)
    }
    pub fn title(&self) -> usize {
        title_of(self.total).max(self.title_floor)
    }
    pub fn balance(&self) -> u32 {
        self.total.saturating_sub(self.spent)
    }
    pub fn game_xp_today(&self, today: NaiveDate) -> u32 {
        if self.game_day == Some(today) {
            self.game_today
        } else {
            0
        }
    }

    pub fn add(&mut self, n: u32, why: XpReason, today: NaiveDate) -> Gained {
        let mut n = n;
        if why == XpReason::Game {
            n = n.min(GAME_CAP.saturating_sub(self.game_xp_today(today)));
            if n > 0 {
                self.game_today = self.game_xp_today(today) + n;
                self.game_day = Some(today);
            }
        }
        let (lv, ti) = (self.level(), self.title());
        self.total += n;
        if n > 0 {
            *self.log.entry(today).or_default() += n;
        }
        Gained { xp: n, level_up: (self.level() > lv).then(|| self.level()), new_title: (self.title() > ti).then(|| self.title()) }
    }

    /// Pay from the balance; false (and nothing spent) if there isn't enough.
    pub fn spend(&mut self, n: u32) -> bool {
        if n == 0 || self.balance() < n {
            return false;
        }
        self.spent += n;
        true
    }
}

// ---------------- the day ----------------

/// What was done today, as the app sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stops {
    /// Warm-up done, or no cards were due
    pub warmup: bool,
    pub lesson: bool,
    /// a story read or a game played
    pub use_it: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Progress {
    pub streak: Streak,
    pub xp: Xp,
    pub vacation: bool,
    pub day_paid: Option<NaiveDate>,
    pub bonus_paid: Option<NaiveDate>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayEvents {
    pub freeze_used: bool,
    pub bonus: Option<Gained>,
    /// the streak grew today (and the day's XP was paid)
    pub day_done: Option<Gained>,
}

impl Progress {
    /// Look at today's stops and pay what is due. Safe to call as often as you like.
    pub fn check_day(&mut self, stops: Stops, today: NaiveDate) -> DayEvents {
        let mut ev = DayEvents::default();
        if self.vacation {
            self.streak.hold_for_vacation(today);
        }
        ev.freeze_used = self.streak.apply_freeze(today);
        if stops.use_it && self.bonus_paid != Some(today) {
            self.bonus_paid = Some(today);
            ev.bonus = Some(self.xp.add(BONUS_XP, XpReason::Bonus, today));
        }
        if stops.warmup && stops.lesson && self.streak.award_day(today) && self.day_paid != Some(today) {
            self.day_paid = Some(today);
            ev.day_done = Some(self.xp.add(DAY_XP, XpReason::Day, today));
        }
        ev
    }

    pub fn buy_freeze(&mut self) -> bool {
        self.streak.freeze == 0 && self.xp.spend(FREEZE_COST) && {
            self.streak.freeze = 1;
            true
        }
    }

    pub fn buy_revive(&mut self, today: NaiveDate) -> bool {
        let Some(r) = self.streak.revive_info(today) else { return false };
        if !self.xp.spend(REVIVE_COST) {
            return false;
        }
        self.streak.revive(r, today);
        true
    }
}
