//! The memory model: FSRS (Free Spaced Repetition Scheduler).
//! Every card has a memory state: `s` = stability, the days until the chance of
//! recall drops to 90%, and `d` = difficulty, 1 (easy) to 10 (hard).
//! Grades: 1 Again, 2 Hard, 3 Good, 4 Easy. Pure functions only.

use crate::scheduler::Memory;

pub const DEFAULT_WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925, 1.9395, 0.11, 0.29605, 2.2698, 0.2315,
    2.9898, 0.51655, 0.6621,
];
pub const DECAY: f64 = -0.5;
pub const FACTOR: f64 = 19.0 / 81.0;
pub const MAX_INTERVAL: u32 = 730;

/// Whole-day intervals for the four answers, indexed by grade (index 0 unused).
pub type Intervals = [u32; 5];

#[derive(Clone, Debug)]
pub struct Model {
    w: [f64; 19],
}

impl Default for Model {
    fn default() -> Self {
        Model { w: DEFAULT_WEIGHTS }
    }
}

impl Model {
    /// A model with custom weights; FSRS needs exactly 19.
    pub fn new(weights: &[f64]) -> Result<Self, String> {
        let w: [f64; 19] = weights.try_into().map_err(|_| format!("FSRS needs 19 weights, got {}", weights.len()))?;
        Ok(Model { w })
    }
    pub fn weights(&self) -> &[f64; 19] {
        &self.w
    }

    /// Chance of recall after `t` days for stability `s`.
    pub fn retrievability(&self, t: f64, s: f64) -> f64 {
        (1.0 + FACTOR * t.max(0.0) / s).powf(DECAY)
    }
    /// Days until the chance of recall falls to `r`.
    pub fn interval_for(&self, s: f64, r: f64) -> f64 {
        s / FACTOR * (r.powf(1.0 / DECAY) - 1.0)
    }
    pub fn initial_difficulty(&self, g: u8) -> f64 {
        (self.w[4] - (self.w[5] * (g as f64 - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
    }
    fn next_difficulty(&self, d: f64, g: u8) -> f64 {
        let d2 = d + (-self.w[6] * (g as f64 - 3.0)) * (10.0 - d) / 9.0;
        (self.w[7] * self.initial_difficulty(4) + (1.0 - self.w[7]) * d2).clamp(1.0, 10.0)
    }
    fn recall_stability(&self, d: f64, s: f64, r: f64, g: u8) -> f64 {
        let w = &self.w;
        let hard = if g == 2 { w[15] } else { 1.0 };
        let easy = if g == 4 { w[16] } else { 1.0 };
        s * (1.0 + w[8].exp() * (11.0 - d) * s.powf(-w[9]) * ((w[10] * (1.0 - r)).exp() - 1.0) * hard * easy)
    }
    fn forget_stability(&self, d: f64, s: f64, r: f64) -> f64 {
        let w = &self.w;
        s.min(w[11] * d.powf(-w[12]) * ((s + 1.0).powf(w[13]) - 1.0) * (w[14] * (1.0 - r)).exp())
    }

    /// One step of the model. `mem` is `None` for a card's first answer.
    pub fn step(&self, mem: Option<Memory>, grade: u8, elapsed_days: f64) -> Memory {
        let Some(m) = mem else {
            return Memory { s: self.w[grade as usize - 1], d: self.initial_difficulty(grade) };
        };
        let r = self.retrievability(elapsed_days, m.s);
        let s = if grade == 1 { self.forget_stability(m.d, m.s, r) } else { self.recall_stability(m.d, m.s, r, grade) };
        Memory { s: s.max(0.1), d: self.next_difficulty(m.d, grade) }
    }

    /// Whole-day intervals for all four answers, kept in order
    /// (Again <= Hard < Good < Easy, except that all of them stop at `max_interval`).
    pub fn intervals(&self, mem: Option<Memory>, elapsed_days: f64, retention: f64, max_interval: u32) -> Intervals {
        let ivl = |g| (self.interval_for(self.step(mem, g, elapsed_days).s, retention).round() as i64).clamp(1, max_interval as i64) as u32;
        let a = ivl(1);
        let mut h = ivl(2);
        let mut gd = ivl(3);
        let mut e = ivl(4);
        h = a.max(h.min(gd));
        gd = gd.max(h + mem.is_some() as u32);
        e = e.max(gd + 1);
        // the ordering above can step past the cap on very old cards
        [0, a, h, gd.min(max_interval), e.min(max_interval)]
    }
}
