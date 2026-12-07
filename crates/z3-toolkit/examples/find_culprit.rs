//! Exactly one of four suspects is the culprit. They say:
//!
//! - Alice: "Bob isn't the culprit."
//! - Bob:   "Carol is the culprit."
//! - Carol: "Dave is lying."
//! - Dave:  "Exactly one of Alice and Bob is the culprit."
//!
//! The culprit always lies, and exactly two of the other three tell the truth.

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Suspect {
    Alice,
    Bob,
    Carol,
    Dave,
}
use Suspect::*;

impl Suspect {
    fn says(self, culprit: &Term<Suspect>) -> Prop {
        match self {
            Alice => prop!(culprit != Bob),
            Bob => prop!(culprit == Carol),
            Carol => !Self::says(Dave, culprit),
            Dave => prop!(culprit in [Alice, Bob]),
        }
    }
}

fn main() -> Result<(), Failure> {
    let culprit = Suspect::all().fresh("culprit");

    let mut s = Solver::new();
    constraints!(s;
        !culprit.by_cases(|who| who.says(&culprit)),
        exactly(2, who in Suspect::all()) { who.says(&culprit) },
    );

    let m = s.solve()?;
    let found = m.get(&culprit)?;
    for who in Suspect::all().iter() {
        let role = if who == found { "culprit" } else { "innocent" };
        println!("{who:?}: {role}, says {}", m.get(&who.says(&culprit))?);
    }
    Ok(())
}
