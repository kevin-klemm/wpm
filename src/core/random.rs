//! Random number sources, injectable so generated text is reproducible.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

/// A source of uniformly distributed numbers in `[0, 1)`.
pub trait Random {
    fn next_f64(&mut self) -> f64;
}

/// A small, fast, deterministic generator (mulberry32). It produces the same
/// sequence as the reference JavaScript mulberry32 for the same seed.
#[derive(Debug, Clone)]
pub struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    /// A generator seeded from the operating system's randomness.
    pub fn from_entropy() -> Self {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default(),
        );
        Self::new(hasher.finish() as u32)
    }
}

impl Random for Mulberry32 {
    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// Returns an integer in `[0, n)`. `n` must be positive.
pub fn random_int(rng: &mut dyn Random, n: usize) -> usize {
    debug_assert!(n > 0, "random_int needs a positive bound");
    ((rng.next_f64() * n as f64) as usize).min(n.saturating_sub(1))
}

/// Returns a random element, or `None` for an empty slice.
pub fn pick<'a, T>(rng: &mut dyn Random, items: &'a [T]) -> Option<&'a T> {
    if items.is_empty() {
        None
    } else {
        items.get(random_int(rng, items.len()))
    }
}

/// Derives an independent generator, so a component can own its randomness
/// while staying reproducible from the parent's seed.
pub fn fork(rng: &mut dyn Random) -> Mulberry32 {
    Mulberry32::new((rng.next_f64() * 4_294_967_296.0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_reference_mulberry32_sequence() {
        // First outputs of mulberry32(1) from the reference implementation.
        let mut rng = Mulberry32::new(1);
        let got: Vec<f64> = (0..3).map(|_| rng.next_f64()).collect();
        let want = [
            0.627_073_940_588_161_3,
            0.002_735_721_180_215_478,
            0.527_447_039_959_952_2,
        ];
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-15, "{g} != {w}");
        }
    }

    #[test]
    fn stays_in_the_unit_interval() {
        let mut rng = Mulberry32::new(42);
        for _ in 0..10_000 {
            let x = rng.next_f64();
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn random_int_covers_its_range() {
        let mut rng = Mulberry32::new(7);
        let mut seen = [false; 5];
        for _ in 0..1000 {
            seen[random_int(&mut rng, 5)] = true;
        }
        assert!(seen.iter().all(|&s| s));
    }

    #[test]
    fn pick_handles_empty_and_non_empty() {
        let mut rng = Mulberry32::new(3);
        let empty: [u8; 0] = [];
        assert_eq!(pick(&mut rng, &empty), None);
        assert_eq!(pick(&mut rng, &[9]), Some(&9));
    }

    #[test]
    fn fork_is_deterministic() {
        let a = fork(&mut Mulberry32::new(5)).next_f64();
        let b = fork(&mut Mulberry32::new(5)).next_f64();
        assert_eq!(a, b);
    }

    #[test]
    fn entropy_seeds_differ_between_generators() {
        // Two draws of 32 random bits colliding three times running would
        // take astronomical luck.
        let differs = (0..3).any(|_| {
            Mulberry32::from_entropy().next_f64() != Mulberry32::from_entropy().next_f64()
        });
        assert!(differs);
    }
}
