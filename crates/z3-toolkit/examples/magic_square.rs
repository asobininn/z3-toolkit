//! Fill a 3×3 grid with 1..=9 so that every row, column and diagonal sums to 15.
//! 1 sits in the top middle.
//!
//! 3×3 のマスに 1..=9 を入れ、縦・横・斜めの和をすべて 15 にする。1 は上段の中央。

use z3_toolkit::prelude::*;

const N: i64 = 3;
const SUM: i64 = 15;

fn main() -> Result<(), Failure> {
    // cell ≃ number; num.inv[n] is the cell [i, j] holding n.
    let num = (0..N)
        .domain()
        .power::<2>()
        .equiv("num", &(1..=N * N).domain());

    let mut s = Solver::new();
    constraints!(s;
        forall(i in 0..N) {
            sum(j in 0..N) { num.to[[i, j]] } == SUM,
            sum(j in 0..N) { num.to[[j, i]] } == SUM,
        },
        sum(i in 0..N) { num.to[[i, i]] } == SUM,
        sum(i in 0..N) { num.to[[i, N - 1 - i]] } == SUM,
        num.inv[1] == [0, 1],
    );

    let m = s.solve()?;
    let grid = m.get(&num.to)?;
    for i in 0..N {
        let row: Vec<String> = (0..N).map(|j| grid[&[i, j]].to_string()).collect();
        println!("{}", row.join(" "));
    }
    println!("9 is at {:?}", m.get(&num.inv[9])?);
    Ok(())
}
