mod domain;
mod map;
mod set;
mod solver;
mod term;

pub use domain::{AllDomain, Dom, Domain, Finite, IntoDomain, N, Quantify, Z, contains_by_elems};
pub use map::{Equiv, Map};
pub use set::Set;
pub use solver::{
    Assertion, Check, Core, Failure, Label, Model, SolveAll, Solver, Tag, differs, equiv, valid,
};
pub use term::{
    Arith, Encodable, IntoSym, IntoTerm, Join, Operand, Ordered, Prop, Q, Shape, Sort, Sym,
    Symbolic, Term, TermError,
};

pub mod prelude {
    pub use crate::{
        AllDomain, Check, Dom, Domain, Encodable, Equiv, Failure, Finite, IntoDomain, IntoSym,
        IntoTerm, Map, Model, N, Prop, Q, Quantify, Set, Solver, Sym, Symbolic, Term, Z, differs,
        equiv, valid,
    };
}
