//! A safe has a 3-digit code with no repeated digits, and the code is a multiple of 3.
//! Exactly one of three witnesses is honest:
//!
//! - Alice: "The hundreds digit is even."
//! - Bob:   "The tens digit is greater than 5."
//! - Carol: "The ones digit is 7."
//!
//! How many codes are still possible?

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Witness {
    Alice,
    Bob,
    Carol,
}
use Witness::*;

fn main() -> Result<(), Failure> {
    let [hundreds, tens, ones] = (0..=9).domain().distinct().fresh("hundreds, tens, ones");
    let code = (100..=999).domain().fresh("code");

    let mut s = Solver::new();
    constraints!(s;
        code == 100 * hundreds + 10 * tens + ones,
        code % 3 == 0,
        exists_one(w in Witness::all()) {
            match w {
                Alice => hundreds % 2 == 0,
                Bob => tens > 5,
                Carol => ones == 7,
            }
        },
    );

    let mut codes: Vec<_> = s
        .solve_all()
        .over(&code)
        .flatten()
        .map(|m| m.get(&code).unwrap())
        .collect();
    codes.sort();
    println!("{codes:?}");
    Ok(())
}
