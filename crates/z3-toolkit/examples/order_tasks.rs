//! Order seven project tasks so that every dependency comes first, and list every valid order.
//!
//! ```text
//! spec ─┬─ design ── code ─────┬─ test ── release
//!       └─ parts ─── assembly ─┘
//! ```
//!

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Task {
    Spec,
    Design,
    Parts,
    Code,
    Assembly,
    Test,
    Release,
}
use Task::*;

impl Task {
    /// The tasks that must be done before this one.
    fn needs(self) -> Vec<Task> {
        match self {
            Spec => vec![],
            Design | Parts => vec![Spec],
            Code => vec![Design],
            Assembly => vec![Parts],
            Test => vec![Code, Assembly],
            Release => vec![Test],
        }
    }
}

fn main() -> Result<(), Failure> {
    // Each task gets its own step. `tasks.equiv("step", &(0..7).domain())` would also work(see race.rs);
    // here the order is spelled out to show the graph.
    let tasks = Task::all();
    let step = tasks.fresh_map("step", &(0..7).domain());

    let mut s = Solver::new();
    constraints!(s;
        all_different(task in tasks) { step[task] },
        forall(task in tasks, need in task.needs()) { step[need] < step[task] },
    );

    for m in s.solve_all().over(&step) {
        let mut order: Vec<_> = m?.get(&step)?.into_iter().collect();
        order.sort_by_key(|&(_, at)| at);
        let names: Vec<String> = order
            .iter()
            .map(|(task, _)| format!("{task:?}").to_lowercase())
            .collect();
        println!("{}", names.join(" → "));
    }

    Ok(())
}
