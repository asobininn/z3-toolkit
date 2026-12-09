use std::fmt::Debug;

/// encode: Self ↪ ℕ, decode(encode(e)) = Some(e)
///
/// Types numbered by ℕ; usually derived.
///
/// ℕ で番号付けされる型。通常は derive で作る。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// #[derive(Debug, Clone, Copy, PartialEq, Eq, Encodable)]
/// enum Hand { Rock, Scissors, Paper }
///
/// assert_eq!(Hand::Paper.encode(), 2);
/// assert_eq!(Hand::decode(1), Some(Hand::Scissors));
/// ```
pub trait Encodable: Debug + Copy + Eq + 'static {
    /// e ↦ n
    fn encode(self) -> usize;
    /// decode(encode(e)) = Some(e)
    fn decode(n: usize) -> Option<Self>;

    /// |Self| for a closed type, `None` for an open one.
    ///
    /// 閉じた型の値の個数。開いた型は `None`。
    fn count() -> Option<usize> {
        None
    }

    /// encode(Self) = {0, ..., n − 1} or ℕ
    ///
    /// Whether `encode` is onto.
    ///
    /// `encode` が全射かどうか。
    fn surjective() -> bool {
        Self::count().is_some()
    }

    /// [decode(0), ..., decode(n − 1)] for a closed type.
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
