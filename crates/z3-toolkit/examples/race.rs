//! Four runners finished a race in 11 to 14 seconds, all at different times. Who won?
//!
//! - The winning time was 11 seconds.
//! - Alice beat Bob.
//! - Carol didn't win, and Dave didn't come last.
//! - Carol finished exactly one second ahead of Dave.

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Runner {
    Alice,
    Bob,
    Carol,
    Dave,
}
use Runner::*;

fn main() -> Result<(), Failure> {
    // runner ≃ time
    let time = Runner::all().equiv("time", &(11..=14).domain());

    let mut s = Solver::new();
    constraints!(s;
        time.to[Alice] < time.to[Bob],
        time.inv[11] != Carol,
        time.inv[14] != Dave,
        time.to[Carol] + 1 == time.to[Dave],
    );

    let m = s.solve()?;
    for (runner, t) in m.get(&time.to)? {
        println!("{runner:?}: {t}s");
    }
    println!("winner: {:?}", m.get(&time.inv[11])?);
    Ok(())
}
