use std::time::{SystemTime, UNIX_EPOCH};

// ---------- tiny RNG (xoshiro-ish, seeded from time+pid) ----------
pub(crate) struct Rng(pub(crate) u64);
impl Rng {
    pub(crate) fn new() -> Self {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let mut s = t.as_nanos() as u64 ^ (std::process::id() as u64) << 32 ^ 228;
        if s == 0 { s = 0x9e3779b97f4a7c15; }
        Rng(s)
    }
    pub(crate) fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }
    pub(crate) fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    pub(crate) fn range(&mut self, a: usize, b: usize) -> usize { a + self.below(b.saturating_sub(a).max(1)) }
    pub(crate) fn chance(&mut self, pct: u64) -> bool { self.next() % 100 < pct }
}

