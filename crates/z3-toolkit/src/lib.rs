mod solver;
mod term;

pub use solver::{Assertion, Check, Failure, Model, Solver, valid};
pub use term::{Arith, IntoTerm, Join, Operand, Ordered, Prop, Q, Sort, Term, TermError, ToQ};

pub mod prelude {
    pub use crate::{Check, Failure, IntoTerm, Model, Operand, Prop, Q, Solver, Term, valid};
}
