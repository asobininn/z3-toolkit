//! Write 1 as a sum of three distinct unit fractions: 1/p + 1/q + 1/r = 1.
//!
//! 1 を相異なる3つの単位分数の和で表す。

use z3_toolkit::prelude::*;

fn main() -> Result<(), Failure> {
    // p < q < r: breaks the symmetry of the sum.
    let [p, q, r] = (2..=30).domain().increasing().fresh("p q r");

    let mut s = Solver::new();
    constraints!(s; 1 / p + 1 / q + 1 / r == 1);

    for m in s.solve_all() {
        let [p, q, r] = m?.get(&[p.clone(), q.clone(), r.clone()])?;
        println!("1 = 1/{p} + 1/{q} + 1/{r}");
    }
    Ok(())
}
