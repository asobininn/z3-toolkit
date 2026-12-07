//! Measure exactly 4L with a 3L and a 5L jug, in as few moves as possible.
//!
//! Each move fills a jug, empties one, or pours one into the other until it is full or empty.

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Move {
    FillSmall,
    FillLarge,
    EmptySmall,
    EmptyLarge,
    SmallToLarge,
    LargeToSmall,
}
use Move::*;

impl Move {
    fn label(self) -> &'static str {
        match self {
            FillSmall => "fill small",
            FillLarge => "fill large",
            EmptySmall => "empty small",
            EmptyLarge => "empty large",
            SmallToLarge => "small -> large",
            LargeToSmall => "large -> small",
        }
    }
}

struct Jugs<T> {
    small: T,
    large: T,
}

type Path = Vec<(&'static str, Jugs<i64>)>;

struct Puzzle {
    small: i64,
    large: i64,
    target: i64,
}

impl Puzzle {
    fn step(&self, mv: &Term<Move>, now: Jugs<&Term<i64>>, next: Jugs<&Term<i64>>) -> Prop {
        prop!(match mv {
            FillSmall => { next.small == self.small, next.large == now.large },
            FillLarge => { next.small == now.small, next.large == self.large },
            EmptySmall => { next.small == 0, next.large == now.large },
            EmptyLarge => { next.small == now.small, next.large == 0 },
            SmallToLarge => {
                let poured = now.small.min(self.large - now.large);
                next.small == now.small - poured,
                next.large == now.large + poured
            },
            LargeToSmall => {
                let poured = now.large.min(self.small - now.small);
                next.small == now.small + poured,
                next.large == now.large - poured
            },
        })
    }

    fn shortest(&self, limit: i64) -> Result<Option<Path>, Failure> {
        let turns = (0..=limit).domain();
        let small = turns.fresh_map("small", &(0..=self.small).domain());
        let large = turns.fresh_map("large", &(0..=self.large).domain());
        let moves = (0..limit).domain().fresh_map("move", &Move::all());
        let goal = turns.fresh("goal");
        let at = |t: i64| Jugs {
            small: &small[t],
            large: &large[t],
        };

        let mut opt = Solver::optimizer();
        constraints!(opt;
            small[0] == 0,
            large[0] == 0,
            forall(t in 0..limit, if t < goal) {
                self.step(&moves[t], at(t), at(t + 1))
            },
            small[goal] == self.target || large[goal] == self.target,
        );
        opt.minimize(&goal);

        let m = match opt.solve() {
            Ok(m) => m,
            Err(Failure::Unsat(..)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let (small, large, moves) = (m.get(&small)?, m.get(&large)?, m.get(&moves)?);
        let at = |t: i64| Jugs {
            small: small[&t],
            large: large[&t],
        };
        let mut path = vec![("start", at(0))];
        for t in 0..m.get(&goal)? {
            path.push((moves[&t].label(), at(t + 1)));
        }
        Ok(Some(path))
    }
}

fn main() -> Result<(), Failure> {
    let puzzle = Puzzle {
        small: 3,
        large: 5,
        target: 4,
    };
    let Some(path) = puzzle.shortest(20)? else {
        println!("no solution");
        return Ok(());
    };
    for (turn, (done, jugs)) in path.iter().enumerate() {
        println!(
            "{turn}: {done:<15} {}L={}, {}L={}",
            puzzle.small, jugs.small, puzzle.large, jugs.large
        );
    }
    Ok(())
}
