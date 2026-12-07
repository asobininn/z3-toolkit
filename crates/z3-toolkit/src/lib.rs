extern crate self as z3_toolkit;

#[doc(hidden)]
pub mod __private;
mod domain;
mod macros;
mod map;
mod set;
mod solver;
mod term;

pub use domain::{
    AllDomain, Bool, Dom, Domain, Elems, Finite, Int, IntoDomain, Nat, Quantify, Rat,
    contains_by_elems, listing_by_elems,
};
pub use map::{Equiv, Map};
pub use set::Set;
pub use solver::{
    Assertion, Check, Core, Failure, Label, Model, Optimizer, SolveAll, Solver, Tag, differs,
    equiv, valid,
};
pub use term::{
    Arith, Encodable, IntoSym, IntoTerm, Join, Operand, Ordered, Prop, Q, Shape, Sort, Sym,
    Symbolic, Term, TermError,
};
pub use z3_toolkit_derive::Encodable;

pub mod prelude {
    pub use crate::{
        AllDomain, Bool, Check, Dom, Domain, Encodable, Equiv, Failure, Finite, Int, IntoDomain,
        IntoSym, IntoTerm, Map, Model, Nat, Optimizer, Prop, Q, Quantify, Rat, Set, Solver, Sym,
        Symbolic, Term, constraints, differs, equiv, prop, valid,
    };
}
