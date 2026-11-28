mod solver;
mod term;

pub use solver::{Assertion, Check, Failure, Model, SolveAll, Solver, differs, equiv, valid};
pub use term::{
    Arith, IntoSym, IntoTerm, Join, Operand, Ordered, Prop, Q, Sort, Symbolic, Term, TermError,
};

pub mod prelude {
    pub use crate::{
        Check, Failure, IntoSym, IntoTerm, Model, Operand, Prop, Q, Solver, Symbolic, Term,
        differs, equiv, valid,
    };
}
