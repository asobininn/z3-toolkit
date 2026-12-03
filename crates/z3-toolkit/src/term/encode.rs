use std::{fmt::Debug, hash::Hash};

// (0..count())
pub trait Encodable: Debug + Copy + Eq + Hash + 'static {
    fn encode(self) -> usize;
    fn decode(n: usize) -> Option<Self>;

    fn count() -> Option<usize> {
        None
    }

    /// Whether `encode` is onto its codomain (0..n or ℕ)
    fn surjective() -> bool {
        Self::count().is_some()
    }

    fn all_values() -> Option<Vec<Self>> {
        let n = Self::count()?;
        Some((0..n).map(|i| Self::decode(i).expect("The `decode` method of a closed type returns a `Some` in the range 0..count")).collect())
    }
}

/// Cantor pairing, a bijection
/// ℕ² → ℕ: π(p, q) = (p + q)(p + q + 1) / 2 + q
#[allow(unused)]
pub fn pair(p: usize, q: usize) -> usize {
    let w = p + q;
    w * (w + 1) / 2 + q
}

/// Inverse of [`pair`]:
/// w = ⌊(√(8z + 1) − 1) / 2⌋, t = w(w + 1) / 2, q = z − t, p = w − q.
#[allow(unused)]
pub fn unpair(z: usize) -> (usize, usize) {
    let w = ((8 * z + 1).isqrt() - 1) / 2;
    let t = w * (w + 1) / 2;
    let q = z - t;
    (w - q, q)
}
