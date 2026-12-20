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
