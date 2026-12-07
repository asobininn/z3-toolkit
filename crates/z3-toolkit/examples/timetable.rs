//! Fit four meetings into four one-hour slots. The rules conflict,
//! and the unsat core names the ones that can't all hold.

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Meeting {
    Standup,
    Design,
    Review,
    Retro,
}
use Meeting::*;

fn main() -> Result<(), Failure> {
    // meeting ≃ slot
    let slot = Meeting::all().equiv("slot", &(0..4).domain());

    let mut s = Solver::new();
    constraints!(s;
        "standup first": slot.to[Standup] == 0,
        "design in the morning": slot.to[Design] < 2,
        "review after design": slot.to[Review] > slot.to[Design],
        "review before lunch": slot.to[Review] < 2,
        "retro last": slot.to[Retro] == 3,
    );

    match s.solve() {
        Ok(m) => {
            for (meeting, slot) in m.get(&slot.to)? {
                println!("{}:00 {meeting:?}", 9 + slot);
            }
        }
        Err(Failure::Unsat(core)) => {
            println!("conflicting rules: [{}]", core.of::<&str>().join(", "));
        }
        Err(e) => return Err(e),
    }
    Ok(())
}
