//! Find the smallest non-commutative group.
//!
//! A group of order n is a table `op[a][b] = a·b` on {0, .., n − 1} with
//!
//! - associativity:  ∀a ∀b ∀c. (a·b)·c = a·(b·c)
//! - identity:       ∃e. (∀a. e·a = a ∧ a·e = a) ∧ (∀a ∃b. a·b = e)
//!
//! and it is non-commutative if ∃a ∃b. a·b ≠ b·a. Trying n = 1, 2, .. shows that every group
//! of order up to 5 is commutative, and finds one of order 6 (the symmetries of a triangle).

use z3_toolkit::prelude::*;

fn non_commutative(n: i64) -> Result<Option<Vec<Vec<i64>>>, Failure> {
    let g = (0..n).domain();
    // op[a][b] = a ⬝ b
    let op = Map::from_fn(&g, |a| g.fresh_map(&format!("op{n}[{a}]"), &g));

    let mut s = Solver::new();
    constraints!(s;
        // associativity
        forall(a in g)
        forall(b in g)
        forall(c in g) 
        { op[op[a][b]][c] == op[a][op[b][c]] },
        // identity
        exists(e in g) {
            forall(a in g) { op[e][a] == a, op[a][e] == a },
            forall(a in g)
            exists(b in g) { op[a][b] == e },
        },
        // non-commutative 
        exists(a in g)
        exists(b in g) 
        { op[a][b] != op[b][a] },
    );

    match s.solve() {
        Ok(m) => {
            let table = m.get(&op)?;
            Ok(Some(
                table
                    .into_values()
                    .map(|row| row.into_values().collect())
                    .collect(),
            ))
        }
        Err(Failure::Unsat(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

fn main() -> Result<(), Failure> {
    for n in 1.. {
        let Some(table) = non_commutative(n)? else {
            println!("order {n}: every group is commutative");
            continue;
        };
        println!("order {n}:");
        for row in table {
            let row: Vec<String> = row.iter().map(i64::to_string).collect();
            println!("  {}", row.join(" "));
        }
        return Ok(());
    }
    unreachable!()
}
