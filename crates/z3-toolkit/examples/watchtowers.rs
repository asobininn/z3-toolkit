//! A round island is the set of grid cells (x, y) with x² + y² ≤ 3². A watchtower sees its own
//! cell and the eight around it. What is the fewest towers that watch the whole island?

use z3_toolkit::{listing_by_elems, prelude::*};

type Cell = (i64, i64);

/// The grid cells of the dis of radius `r`
#[derive(Clone)]
struct Island {
    r: i64,
}

impl Domain for Island {
    type Elem = Cell;

    fn contains(&self, cell: &Sym<Self::Elem>) -> Prop {
        let (x, y) = cell;
        prop!(x * x + y * y <= self.r * self.r)
    }

    fn listing(&self) -> Option<<Self::Elem as z3_toolkit::Shape>::Columns> {
        listing_by_elems(self)
    }
}

impl Finite for Island {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        let r = self.r;
        let square = (-r..=r).flat_map(move |x| (-r..=r).map(move |y| (x, y)));
        square.filter(move |(x, y)| x * x + y * y <= r * r)
    }
}

/// `tower` sees `cell`: both coordinates differ by at most 1
fn matches(tower: &(Term<i64>, Term<i64>), cell: Cell) -> Prop {
    let (tx, ty) = tower;
    let (x, y) = cell;
    prop!(tx - x in -1..=1 && ty - y in -1..=1)
}

/// The cells of `k` towers that watch the whole `island`, if there are any
fn place(island: &Dom<Island>, k: i64) -> Result<Option<Vec<Cell>>, Failure> {
    let towers = (0..k).domain().fresh_map(&format!("tower{k}"), island);

    let mut s = Solver::new();
    constraints!(s;
        forall(cell in island)
        exists(i in 0..k)
        { matches(&towers[i], cell) }
    );
    match s.solve() {
        Ok(m) => Ok(Some(m.get(&towers)?.into_values().collect())),
        Err(Failure::Unsat(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

fn main() -> Result<(), Failure> {
    const R: i64 = 3;
    let island = Dom::new(Island { r: R });
    for k in 1.. {
        let Some(towers) = place(&island, k)? else {
            continue;
        };
        println!("{k} towers:");
        for y in (-R..=R).rev() {
            let line: String = (-R..=R)
                .map(|x| match (x, y) {
                    cell if towers.contains(&cell) => 'T',
                    cell if island.iter().any(|c| c == cell) => '.',
                    _ => ' ',
                })
                .flat_map(|c| [c, ' '])
                .collect();
            println!("  {}", line.trim_end());
        }
        return Ok(());
    }
    unreachable!()
}
