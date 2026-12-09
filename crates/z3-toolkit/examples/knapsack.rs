//! Pack the most valuable items into a knapsack that holds up to 15kg.

use z3_toolkit::prelude::*;

struct Item {
    name: &'static str,
    weight: i64,
    value: i64,
}

impl Item {
    const fn new(name: &'static str, weight: i64, value: i64) -> Item {
        Item {
            name,
            weight,
            value,
        }
    }
}

fn main() -> Result<(), Failure> {
    const CAPACITY: i64 = 15;
    let items = vec![
        Item::new("A", 12, 4),
        Item::new("B", 2, 2),
        Item::new("C", 1, 1),
        Item::new("D", 1, 2),
        Item::new("E", 4, 10),
    ];
    let item = |i: i64| -> &Item { &items[i as usize] };

    let bag = (0..items.len() as i64).domain().fresh_set("bag");
    let weight = bag.sum(|i| item(i).weight);
    let value = bag.sum(|i| item(i).value);

    let mut opt = Solver::optimizer();
    constraints!(opt; weight <= CAPACITY);
    opt.maximize(&value);

    let m = opt.solve()?;
    let names: Vec<&str> = m.get(&bag)?.into_iter().map(|i| item(i).name).collect();
    println!(
        "chosen: {names:?} / value: {}, weight: {}",
        m.get(&value)?,
        m.get(&weight)?
    );
    Ok(())
}
