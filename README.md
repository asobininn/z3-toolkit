# z3-toolkit

English | [日本語](https://github.com/asobininn/z3-toolkit/blob/main/README.ja.md)

Write constraints the way you would on paper, and let Z3 solve them, in Rust.

## Scope

z3-toolkit is a constraint modeling DSL for puzzles and combinatorial problems.
It favors readability and avoiding timeouts, and deliberately narrows the theories it covers.

- Finite domains: quantifiers range only over finite domains, such as `Bool` and types defined with `Encodable`.
  Integers and rationals are available for arithmetic.
- Finite structures: problems are built from finite structures such as `Map` and `Set`.
- Case splits: nonlinear terms are allowed, but a `match` case split turns them into linear ones.
- Readable macros: variables are written as they are, with no `.clone()`, `&` or `*`.

Theories that tend to be hard to solve, such as reals and uninterpreted functions, are out of scope.

z3-toolkit is not meant to be a general theorem prover. Use a prover such as Lean to prove
mathematical properties in general, and z3-toolkit to model and solve concrete problems.

## Getting started

```shell
cargo add z3-toolkit
```

The Z3 shared library (`libz3`) is required. If it is missing or too old on your system,
enable `vendored` to build Z3 from source (needs CMake and a C++ compiler, and takes a while).

```shell
cargo add z3-toolkit -F vendored
```

```rust
use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Person { Alice, Bob, Carol }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Hand { Rock, Scissors, Paper, }

use {Hand::*, Person::*};

fn beats(p: Term<Hand>, q: Term<Hand>) -> Prop {
    prop!(match p {
        Rock => q == Scissors,
        Scissors => q == Paper,
        Paper => q == Rock,
    })
}

fn main() -> Result<(), Failure> {
    let people = Person::all();
    let hand = people.fresh_map("hand", &Hand::all());
    let mut s = Solver::new();

    // Procedural: loops and conditions, as in plain Rust
    constraints!(s;
        for p in [Alice, Bob] {
            hand[p] != Rock,
        }
    );

    // Mathematical: everyone beats someone
    constraints!(s;
        // ∀p ∃q. beats(hand(p), hand(q))
        forall(p in people)
        exists(q in people)
        { beats(hand[p], hand[q]) },
        beats(hand[Bob], hand[Alice])
    );

    println!("{:?}", s.solve()?.get(&hand)?);
    // {Alice: Scissors, Bob: Paper, Carol: Rock}
    Ok(())
}
```

### More examples

| Example | Description | Shows |
| --- | --- | --- |
| [choose_member](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/choose_member.rs) | The strongest team within a budget and pairing rules | `fresh_set`, `implies`, maximization |
| [crack_safe](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/crack_safe.rs) | One witness in three tells the truth; every 3-digit code that fits | `distinct`, `exists_one`, `solve_all` |
| [find_culprit](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/find_culprit.rs) | The culprit among four suspects, from their statements | an enum variable, `x in [..]` |
| [egyptian_fraction](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/egyptian_fraction.rs) | 1 as a sum of three distinct unit fractions | `/` into ℚ, `increasing`, `solve_all` |
| [group](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/group.rs) | The smallest non-commutative group, from the group axioms alone | stacked `forall` / `exists` |
| [jug](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/jug.rs) | The shortest way to measure 4L with 3L and 5L jugs | state transitions, `match` on an enum variable |
| [knapsack](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/knapsack.rs) | The knapsack problem: the most value under a weight limit | a set of indices, maximization |
| [magic_square](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/magic_square.rs) | A 3×3 magic square with 1 in the top middle | `equiv` between cells and numbers, an array in the inverse |
| [n_queen](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/n_queen.rs) | Eight queens, none attacking another | `fresh_map`, `all_different`, guarded `forall` |
| [order_tasks](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/order_tasks.rs) | Every task order that respects a dependency graph | a graph, dependent generators |
| [race](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/race.rs) | The winner of a race, from clues about the first and the last | `equiv` and its inverse |
| [timetable](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/timetable.rs) | The conflicting timetable rules, from the unsat core | labels, unsat core |
| [watchtowers](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/watchtowers.rs) | The fewest towers to watch over a round island | a user-defined `Domain` and `Finite` |
| [zebra](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/zebra.rs) | The zebra puzzle with five bijections, each clue labeled by number | several `equiv`s, composition `>>` |

Run one with `cargo run -p z3-toolkit --example <name>`.
