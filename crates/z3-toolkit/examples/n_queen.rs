//! Place 8 queens on a chessboard so that none attack each other.

use z3_toolkit::prelude::*;

const N: i64 = 8;

fn main() -> Result<(), Failure> {
    // The column of the queen in each row.
    let col = (0..N).domain().fresh_map("col", &(0..N).domain());

    let mut s = Solver::new();
    constraints!(s;
        all_different(row in 0..N) { col[row] },
        forall([i, j] in 0..N, if i < j) {
            col[j] - col[i] != j - i,
            col[i] - col[j] != j - i,
        },
    );

    for (_, c) in s.solve()?.get(&col)? {
        let line: String = (0..N).map(|x| if x == c { 'Q' } else { '.' }).collect();
        println!("{line}");
    }
    Ok(())
}
