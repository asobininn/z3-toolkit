//! Pick 3–4 members with the highest total skill, where
//!
//! - total cost is at most 100,
//! - Chloe joins only if Daniel does,
//! - Alex and Ethan never work together,
//! - and at least one member writes Rust.

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Member {
    Alex,
    Bob,
    Chloe,
    Daniel,
    Ethan,
    Fiona,
}
use Member::*;

struct Profile {
    cost: i64,
    skill: i64,
    is_rustacean: bool,
}

impl Member {
    fn profile(self) -> Profile {
        let (cost, skill, is_rustacean) = match self {
            Alex => (35, 8, false),
            Bob => (20, 2, false),
            Chloe => (45, 6, true),
            Daniel => (40, 2, false),
            Ethan => (35, 6, true),
            Fiona => (50, 6, false),
        };
        Profile {
            cost,
            skill,
            is_rustacean,
        }
    }
}

fn main() -> Result<(), Failure> {
    let team = Member::all().fresh_set("team");
    let skill = team.sum(|m| m.profile().skill);

    let mut opt = Solver::optimizer();
    constraints!(opt;
        sum(m in team) { m.profile().cost } <= 100,
        team.len() in 3..=4,
        { Chloe in team } implies { Daniel in team },
        !(Alex in team && Ethan in team),
        exists(m in team) { m.profile().is_rustacean },
    );
    opt.maximize(&skill);

    for member in opt.solve()?.get(&team)? {
        println!("{member:?}");
    }
    Ok(())
}
