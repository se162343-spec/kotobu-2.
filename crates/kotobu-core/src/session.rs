//! A study session: show the first card, take an answer, move on.
//!
//! The rules that make it feel right:
//!  - Again sends the card to the end of the session; it loops until you get it.
//!    Only the first answer of the day changes its schedule.
//!  - A new card you remember waits for a shuffled second round at the end and
//!    needs a second correct answer before it counts as learned (Easy, lesson
//!    cards and `new_check: false` skip it).
//!  - The last answer can be undone.
//!
//! The session borrows the card list and updates cards in place, so save the
//! cards after each answer.

use crate::dates::date_key;
use crate::queue::{is_check_today, is_relearn_today, DayStats};
use crate::scheduler::{is_new, preview, review, Card, DueLoad, LogEntry, Options, Srs};
use crate::Rng;

pub struct SessionOptions {
    pub schedule: Options,
    pub new_check: bool,
    pub due_load: Option<DueLoad>,
}

impl Default for SessionOptions {
    fn default() -> Self {
        SessionOptions { schedule: Options::default(), new_check: true, due_load: None }
    }
}

/// What each button would do for the current card.
#[derive(Clone, Debug, PartialEq)]
pub struct Buttons {
    /// days until the card returns, by grade (index 0 unused)
    pub days: [u32; 5],
    /// grades that make no sense right now
    pub hide: Vec<u8>,
    pub relearn: bool,
    pub second_round: bool,
}

struct Undo {
    card: usize,
    srs: Option<Srs>,
    queue: Vec<usize>,
    held: Vec<usize>,
    round: u32,
    answered: u32,
    stats: DayStats,
    log_len: usize,
}

pub struct ReviewSession<'a> {
    cards: &'a mut [Card],
    pub queue: Vec<usize>,
    held: Vec<usize>,
    pub round: u32,
    pub answered: u32,
    pub stats: DayStats,
    /// every schedule change: (card id, entry)
    pub log: Vec<(String, LogEntry)>,
    opts: SessionOptions,
    rng: Rng,
    undo: Option<Undo>,
}

impl<'a> ReviewSession<'a> {
    /// `queue` holds indices into `cards`, e.g. `build_today(...).all()`.
    pub fn new(cards: &'a mut [Card], queue: Vec<usize>, opts: SessionOptions, stats: Option<&DayStats>, now: i64, rng: Rng) -> Self {
        ReviewSession {
            cards,
            queue,
            held: vec![],
            round: 1,
            answered: 0,
            stats: DayStats::for_today(stats, now),
            log: vec![],
            opts,
            rng,
            undo: None,
        }
    }

    pub fn current(&self) -> Option<usize> {
        self.queue.first().copied()
    }
    pub fn card(&self, i: usize) -> &Card {
        &self.cards[i]
    }
    pub fn remaining(&self) -> usize {
        self.queue.len() + self.held.len()
    }
    pub fn done(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn buttons(&self, now: i64) -> Option<Buttons> {
        let c = &self.cards[self.current()?];
        if is_relearn_today(c, now) {
            let ivl = c.srs.as_ref().map_or(1, |s| s.interval.max(1));
            return Some(Buttons { days: [0, 0, 0, ivl, 0], hide: vec![2, 4], relearn: true, second_round: false });
        }
        let first_look = is_new(c.srs.as_ref()) && !is_check_today(c, now);
        let days = preview(c.srs.as_ref(), now, &self.opts.schedule);
        if first_look && self.opts.new_check {
            return Some(Buttons { days: [0, 0, 0, 0, days[4]], hide: vec![2], relearn: false, second_round: true });
        }
        Some(Buttons { days, hide: if first_look { vec![2] } else { vec![] }, relearn: false, second_round: false })
    }

    fn apply(&mut self, i: usize, grade: u8, now: i64) {
        let (srs, entry) = review(self.cards[i].srs.as_ref(), grade, now, &self.opts.schedule, self.opts.due_load.as_ref(), &mut self.rng)
            .expect("grade checked");
        self.cards[i].srs = Some(srs);
        self.log.push((self.cards[i].id.clone(), entry));
    }

    /// grade: 1 Again, 2 Hard, 3 Good, 4 Easy. Returns the index of the card answered.
    pub fn answer(&mut self, grade: u8, now: i64) -> Result<usize, String> {
        let i = self.current().ok_or("The session is over")?;
        if !(1..=4).contains(&grade) {
            return Err(format!("grade must be 1..4, got {grade}"));
        }
        let remembered = grade > 1;
        self.undo = Some(Undo {
            card: i,
            srs: self.cards[i].srs.clone(),
            queue: self.queue.clone(),
            held: self.held.clone(),
            round: self.round,
            answered: self.answered,
            stats: self.stats.clone(),
            log_len: self.log.len(),
        });

        if is_relearn_today(&self.cards[i], now) {
            // a second look at a card missed earlier today: only the first answer changes the schedule
            let s = self.cards[i].srs.as_mut().unwrap();
            if remembered {
                s.relearn = false;
            } else {
                s.last_reviewed = Some(now);
            }
        } else if is_check_today(&self.cards[i], now) {
            // second round: remembered twice -> learned; missed now -> the usual relearn loop
            self.apply(i, grade, now);
        } else {
            let fresh = is_new(self.cards[i].srs.as_ref());
            let t = &mut self.stats;
            if fresh {
                t.new_cards += 1
            } else {
                t.reviews += 1
            }
            if remembered {
                t.remembered += 1
            } else {
                t.forgot += 1
            }
            if remembered && fresh && self.opts.new_check && grade != 4 && !self.cards[i].skip_check {
                let s = self.cards[i].srs.get_or_insert_with(Srs::default);
                s.check = Some(date_key(now));
                s.learned_at = Some(now);
            } else {
                self.apply(i, grade, now);
            }
        }

        self.queue.remove(0);
        self.answered += 1;
        if !remembered {
            self.queue.push(i);
        } else if is_check_today(&self.cards[i], now) {
            self.held.push(i);
        }
        // first round done: the new cards you remembered come back, shuffled
        if self.queue.is_empty() && !self.held.is_empty() {
            self.queue = std::mem::take(&mut self.held);
            self.rng.shuffle(&mut self.queue);
            self.round += 1;
        }
        Ok(i)
    }

    /// Take back the last answer. Returns the card, or None if there is nothing to undo.
    pub fn undo(&mut self) -> Option<usize> {
        let u = self.undo.take()?;
        self.cards[u.card].srs = u.srs;
        self.log.truncate(u.log_len);
        self.queue = u.queue;
        self.held = u.held;
        self.round = u.round;
        self.answered = u.answered;
        self.stats = u.stats;
        Some(u.card)
    }
}
