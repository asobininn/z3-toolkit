use std::fmt::Display;

use crate::{TermError, solver::Core};

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Failure {
    Unsat(Core),
    Unknown(String),
    Term(TermError),
}

impl Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Unsat(core) if core.is_empty() => write!(f, "unsat"),
            Failure::Unsat(core) => write!(f, "unsat: {:?}", core.tags()),
            Failure::Unknown(reason) => write!(f, "unkown: {reason}"),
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
