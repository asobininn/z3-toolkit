| Example | Description | Shows |
| --- | --- | --- |
| [choose_member](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/choose_member.rs) | Pick the most skilled team within a budget, with rules on who works with whom. | `fresh_set`, `implies`, maximization |
| [crack_safe](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/crack_safe.rs) | Count every 3-digit code that fits clues from three witnesses, only one honest. | `distinct`, `exactly`, `solve_all` |
| [find_culprit](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/find_culprit.rs) | Find the culprit among four suspects from their statements. | an enum variable, `x in [..]` |
| [group](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/group.rs) | Find the smallest non-commutative group from the group axioms. | stacked `forall` / `exists` |
| [jug](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/jug.rs) | Measure 4L with 3L and 5L jugs in the fewest moves, naming each move. | state transitions, `match` on an enum variable |
| [knapsack](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/knapsack.rs) | Pack the most valuable items under a weight limit. | a set of indices, maximization |
| [n_queen](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/n_queen.rs) | Place 8 queens so that none attack each other. | `fresh_map`, `all_different`, guarded `forall` |
| [order_tasks](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/order_tasks.rs) | List every order of project tasks that respects their dependency graph. | a graph, dependent generators |
| [race](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/race.rs) | Work out who won a race from clues about the winner and the last runner. | `equiv` and its inverse |
| [timetable](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/timetable.rs) | Find which scheduling rules conflict, from the unsat core. | labels, unsat core |
| [watchtowers](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/watchtowers.rs) | Watch a round island with the fewest towers. | a user-defined `Domain` + `Finite` |
| [zebra](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/zebra.rs) | Solve the zebra puzzle with five bijections onto the houses, each clue labeled by its number. | several `equiv`s, composition `>>` |

Run one with `cargo run -p z3-toolkit --example <name>`.
