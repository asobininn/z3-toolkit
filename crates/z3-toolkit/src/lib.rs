mod domain;
mod solver;
mod term;

pub use solver::{
    Assertion, Check, Core, Failure, Label, Model, SolveAll, Solver, Tag, differs, equiv, valid,
};
pub use term::{
    Arith, Encodable, IntoSym, IntoTerm, Join, Operand, Ordered, Prop, Q, Shape, Sort, Sym,
    Symbolic, Term, TermError,
};

pub mod prelude {
    pub use crate::{
        Check, Encodable, Failure, IntoSym, IntoTerm, Model, Operand, Prop, Q, Solver, Sym,
        Symbolic, Term, differs, equiv, valid,
    };
}
