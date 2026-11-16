/// A small seeded random source (the same LCG the 1.0 tests used), so every
/// shuffle and every interval spread can be replayed in a test.
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn seeded(seed: u32) -> Self {
        Rng(seed)
    }
    /// Seeded from the clock, for real use.
    pub fn from_time() -> Self {
        let ns =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() ^ d.as_secs() as u32).unwrap_or(1);
        Rng(ns)
    }
    /// 0 <= x < 1
    pub fn float(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.float() * (i + 1) as f64) as usize;
            v.swap(i, j);
        }
    }
}
