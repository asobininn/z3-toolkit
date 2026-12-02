mod domain;
mod solver;
mod term;

pub use domain::{AllDomain, Dom, Domain, IntoDomain, N, Z, contains_by_elems};
pub use solver::{
    Assertion, Check, Core, Failure, Label, Model, SolveAll, Solver, Tag, differs, equiv, valid,
};
pub use term::{
    Arith, Encodable, IntoSym, IntoTerm, Join, Operand, Ordered, Prop, Q, Shape, Sort, Sym,
    Symbolic, Term, TermError,
};

pub mod prelude {
    pub use crate::{
        AllDomain, Check, Dom, Domain, Encodable, Failure, IntoDomain, IntoSym, IntoTerm, Model, N,
        Operand, Prop, Q, Solver, Sym, Symbolic, Term, Z, differs, equiv, valid,
    };
}
