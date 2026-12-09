use std::fmt::Display;

use crate::{TermError, solver::Core};

/// Why no model was returned.
///
/// モデルが返らなかった理由。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let mut s = Solver::new();
/// s.add(false);
/// assert!(matches!(s.solve(), Err(Failure::Unsat(_))));
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Failure {
    /// ⊭ φ, with the labels in the unsat core
    Unsat(Core),
    /// Z3 gave up, with its reason.
    ///
    /// Z3 が判定を諦めた。理由付き。
    Unknown(String),
    /// Reading the model failed. ✅
    ///
    /// モデルの読み戻しに失敗した。
    Term(TermError),
}

impl Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Unsat(core) if core.is_empty() => write!(f, "unsat"),
            Failure::Unsat(core) => write!(f, "unsat: {:?}", core.tags()),
            Failure::Unknown(reason) => write!(f, "unknown: {reason}"),
            Failure::Term(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for Failure {}

impl From<TermError> for Failure {
    fn from(err: TermError) -> Self {
        Failure::Term(err)
    }
}
