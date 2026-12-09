//! Write constraints the way you would on paper, and let Z3 solve them, in Rust.
//!
//! 紙に書くように制約を書いて、Z3 に解かせる Rust のクレート。
//!
//! ## Scope
//!
//! A constraint modeling DSL for puzzles and combinatorial problems. It favors readability and
//! avoiding timeouts, and deliberately narrows the theories it covers.
//!
//! パズルや組み合わせ問題のための制約モデリング DSL。読みやすさと、timeout しにくいことを
//! 優先して、扱う理論を意図的に絞っている。
//!
//! - Finite domains: quantifiers range only over finite domains; ℤ and ℚ are for arithmetic.
//! - Finite structures: problems are built from [`Map`], [`Set`] and [`Equiv`].
//! - Case splits: nonlinear terms are allowed, but a `match` turns them into linear ones.
//! - Readable macros: variables are written as they are, with no `.clone()`, `&` or `*`.
//!
//! - 有限の領域：量化子は有限の領域の上だけを動く。ℤ と ℚ は算術のため。
//! - 有限の構造：[`Map`]・[`Set`]・[`Equiv`] を組み合わせて問題を表す。
//! - 場合分け：非線形の式も書けるが、`match` で線形の式に落とせる。
//! - 読みやすいマクロ：変数はそのまま書ける（`.clone()`・`&`・`*` は不要）。
//!
//! Reals and uninterpreted functions are out of scope; for general proofs, use a theorem prover
//! such as Lean.
//!
//! 実数と未解釈関数は対象外。一般的な証明には Lean などの定理証明器を使う。
//!
//! ## Examples:
#![doc = include_str!("../examples.md")]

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
