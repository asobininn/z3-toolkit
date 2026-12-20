use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Hand {
    Rock,
    Scissors,
    Paper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
struct Spl(usize);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Encodable)]
#[encodable(count = 4)]
struct Slot(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Port {
    In(Spl),
    Out(Spl, Slot),
    Dorain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
struct Edge {
    from: Spl,
    to: Spl,
}

struct Layout {
    splitters: usize,
}
impl Layout {
    fn splitters(&self) -> Dom<z3_toolkit::Elems<Spl>> {
        (0..self.splitters).map(Spl).collect()
    }
    fn ports(&self) -> Dom<z3_toolkit::Elems<Port>> {
        let spl = self.splitters();
        let slots = Slot::all();
        let mut ports: Vec<Port> = spl.iter().map(Port::In).collect();
        ports.extend(
            spl.iter()
                .flat_map(|s| slots.iter().map(move |t| Port::Out(s, t))),
        );
        ports.push(Port::Dorain);
        ports.into_iter().collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Encodable)]
enum Color {
    Red,
    Green,
    White,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Encodable)]
enum Person {
    A,
    B,
    C,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hint(u8);

#[test]
fn numbered_types() -> Result<(), Failure> {
    // decode ∘ encode = Some
    assert_eq!((Port::count(), Edge::count()), (None, None));
    for (p, q) in (0..6).flat_map(|p| (0..6).map(move |q| (p, q))) {
        let edge = Edge {
            from: Spl(p),
            to: Spl(q),
        };
        assert_eq!(Edge::decode(edge.encode()), Some(edge));
    }
    for port in (Layout { splitters: 5 }).ports().iter() {
        assert_eq!(Port::decode(port.encode()), Some(port));
    }
    let onto = [
        ("Slot", Slot::surjective(), true),
        ("Spl", Spl::surjective(), true),
        ("Edge", Edge::surjective(), true),
        ("Port", Port::surjective(), false),
    ];
    for (name, actual, expected) in onto {
        assert_eq!(actual, expected, "{name}");
    }
    let edge = Edge::all().fresh("e");
    assert!(valid(&Prop::from(true), &edge.encode().ge(0)).holds());
    for n in [2, 3] {
        let layout = Layout { splitters: n };
        let mut s = Solver::new();
        let p = layout.ports().fresh(&format!("p{n}"));
        let spl = layout.splitters().fresh(&format!("s{n}"));
        let cond = p.by_cases(|v| match v {
            Port::Out(t, _) => spl.eq(t),
            _ => Prop::from(false),
        });
        s.add(cond);
        assert_eq!(s.solve_all().over(&(p, spl)).count(), n * 4);
    }
    Ok(())
}

#[test]
fn prop_identities() {
    let truth = Prop::from(true);
    let [x, z] = (0..9).domain().power::<2>().fresh("x z");
    let y = Rat.domain().fresh("y");
    let xs: Vec<Term<i64>> = (1..=3).domain().fresh_n("xs", 3);
    let i = (0..=3).domain().fresh("i");
    // let [i, j] = (0..=3).domain().power::<2>().fresh("i j");
    let [p, q] = Bool.domain().power::<2>().fresh("p q");
    let h = Hand::all().fresh("h");
    let m = Hand::all().fresh_map("m", &(0..=2).domain());
    let st = (0..3).domain().fresh_set("st");
    let cases: Vec<(&str, Prop)> = vec![
        ("first", prop!((x + x).eq(x * 2))),
        ("x = x", prop!(x == x)),
        ("x ≠ 1 + x", prop!(x != x + 1)),
        ("5 ≤ x ⇔ x ≥ 5", prop!((5 <= x).iff(x >= 5))),
        ("x < y ⇔ y > x", prop!((x < x + 1).iff(x + 1 > x))),
        ("host-side comp", prop!(1 < 2)),
        (
            "Rock = h ⇔ h = Rock",
            prop!((Hand::Rock == h).iff(h == Hand::Rock)),
        ),
        ("rat < int", prop!((y < x).iff(x > y))),
        ("int ≤ rat", prop!((x <= y).iff(y >= x))),
        ("x > 5 ∨ x ≤ 5", prop!(x > 5 || x <= 5)),
        ("¬(p ∧ q) ⇔ ¬p ∧ ¬q", prop!(!(p && q) == (!p || !q))),
        ("⊤ ∧ p", prop!(true || x > 5)),
        (
            "¬¬S = S, ∣S ∪ ¬S∣ = ∣U∣",
            prop!(!!st == st && (st | !st).len() == 3),
        ),
        ("p ∧ ⊤ ⟺ p", prop!((x > 5 && true) == (x > 5))),
        ("1 < 2 ∧ 2 < 3", prop!(1 < 2 && 2 < 3)),
        (
            "if c {p} else {q}",
            prop!(if x > 5 { x >= 6 } else { x <= 5 }),
        ),
        (
            "`if` statement without an `else` is equivalent to `c → p`",
            prop!(if x > 5 {
                x >= 6
            }),
        ),
        (
            "chain of `else if` stmts",
            prop!(
                (if x < 3 {
                    0
                } else if x < 6 {
                    1
                } else {
                    2
                }) <= 2
            ),
        ),
        ("host-side if", prop!(if 1 < 2 { x == x } else { false })),
        ("host-side idx", prop!(xs[1] == xs[1])),
        ("symbolic idx", prop!(xs[i] >= 1)),
        ("map at symbolic key", prop!(m[h] <= 2)),
        (
            "h = Rock → m[h] = m[Rock]",
            prop!(if h == Hand::Rock {
                m[h] == m[Hand::Rock]
            }),
        ),
        (
            "match on int ranges",
            prop!(match x {
                0..=4 => x < 5,
                5..=9 => x >= 5,
            }),
        ),
        (
            "match on Encodable",
            prop!(match h {
                Hand::Rock => h == Hand::Rock,
                _ => h != Hand::Rock,
            }),
        ),
        (
            "match as value",
            prop!(
                (match h {
                    Hand::Rock => 0,
                    Hand::Scissors => 1,
                    Hand::Paper => 2,
                }) <= 2
            ),
        ),
        (
            "match on Prop",
            prop!(match x > 5 {
                true => x >= 6,
                false => x <= 5,
            }),
        ),
        (
            "∀ v ∈ xs. v ≥ 1",
            prop!(for v in &xs {
                v >= 1
            }),
        ),
        (
            "for with let",
            prop!(for v in &xs {
                let w = v + 1;
                w > v
            }),
        ),
        (
            "nested for",
            prop!(for v in &xs {
                for w in &xs {
                    v + w >= 2
                }
            }),
        ),
        (
            "host-side for",
            prop!(for k in 0..3 {
                k < 3
            }),
        ),
        (
            "empty for is ⊤",
            prop!(for _v in Vec::<Term<i64>>::new() {
                false
            }),
        ),
        (
            "for with symbolic idx",
            prop!(for k in 0..3 {
                xs[k] <= 3
            }),
        ),
        (
            "x > 1 ∧ x < 3 → x = 2",
            prop!({ x > 1, x < 3 } implies { x == 2 }),
        ),
        ("x > 100 → ⊤", prop!({ x > 100 } implies {})),
        ("x ∈ [0, 9]", prop!(x in 0..=9)),
        ("[x, z] ∈ [0, 9]²", prop!([x, z] in 0..=9)),
        (
            "x ∈ [0, 4] → x < 5",
            prop!({ x in 0..=4 } implies { x < 5 }),
        ),
        (
            "condition in an if stmt",
            prop!(if x in 0..=4 { x < 5 } else { x >= 5 }),
        ),
        ("Σ_{i=1}^{4} i = 10", prop!(sum(i in 1..=4) { i } == 10)),
        (
            "Σ_{i=1}^{3} Σ_{j=1}^{i} 1 = 6",
            prop!(sum(i in 1..=3, j in 1..=i) { 1 } == 6),
        ),
        (
            "∀ i, j ∈ [0, 2]. i + j = j + i",
            prop!(forall([i, j] in 0..=2) { i + j == j + i }),
        ),
        (
            "|{i ∈ [1, 4] | 2 ∣ i}| = 2",
            prop!(exactly(2, i in 1..=4, if i % 2 == 0) { true }),
        ),
        (
            "∀ i ∈ [0, 3]. ∃ j ∈ [0, 3]. i + j = 3",
            prop! {
                forall(i in 0..=3)
                exists(j in 0..=3)
                { i + j == 3 }
            },
        ),
        ("3 ∈ [0, 9]", prop!(3 in 0..=9)),
        ("5 ∈ ℕ", prop!(5 in Nat)),
        ("-1 ∉ ℕ", prop!(!(-1 in Nat))),
        (
            "(1, 2) ∈ ℤ × [0, 2]",
            prop!((1, 2) in Int.domain().product(0..=2)),
        ),
    ];
    for (name, prop) in cases {
        assert!(valid(&truth, &prop).holds(), "{name}: {prop}");
    }
}

#[test]
fn constraints_if() -> Result<(), Failure> {
    let x = (0..=9).domain().fresh("x");
    let y = (0..=9).domain().fresh("y");
    let strict = true;
    let mut s = Solver::new();
    constraints!(s;
        x == 7,
        if strict { y != 0 },
        if x > 5 { y == 1 } else { y == 2 },
        let z = x + y;
        z == 8,
    );
    assert_eq!(s.solve()?.get(&[x, y])?, [7, 1]);
    Ok(())
}

#[test]
fn zebra3() -> Result<(), Failure> {
    use Color::*;
    use Person::*;
    let home = Person::all().equiv("home", &(0..3).domain());
    let paint = (0..3).domain().equiv("paint", &Color::all());
    let hints = [
        prop!((home.to >> paint.to)[A] == Green).label(Hint(1)),
        prop!(home.to[B] == 0).label(Hint(2)),
        prop!(paint.inv[Green] == home.to[C] + 1).label(Hint(3)),
        prop!(paint.to[0] != Red).label(Hint(4)),
    ];

    let mut s = Solver::new();
    constraints!(s; for hint in &hints { hint });
    assert_eq!(
        s.solve()?.get(&home.to)?,
        std::collections::BTreeMap::from([(A, 2), (B, 0), (C, 1)])
    );

    let mut s = Solver::new();
    constraints!(s;
        for hint in &hints { hint },
        prop!((home.to >> paint.to)[B] == Green).label(Hint(9)),
    );
    match s.solve() {
        Err(Failure::Unsat(core)) => assert!(core.of::<Hint>().contains(&Hint(9))),
        other => panic!("unsat のはず: {other:?}"),
    }
    Ok(())
}

#[test]
fn label_under_symbolic_if() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let x = (0..5).domain().fresh("x");
    #[allow(clippy::type_complexity)]
    let cases: [(&str, Box<dyn Fn(&mut Solver)>, bool); 4] = [
        (
            "c → \"p\": p",
            Box::new(|s| constraints!(s; if x > 1 { "p": x >= 3 })),
            true,
        ),
        (
            "¬c → \"p\": p",
            Box::new(|s| constraints!(s; if x > 1 { x >= 3 } else { "p": x <= 1 })),
            true,
        ),
        (
            "c → p",
            Box::new(|s| constraints!(s; if x > 1 { x >= 3 })),
            false,
        ),
        (
            "host-side if",
            Box::new(|s| constraints!(s; if 1 < 2 { "p": x >= 3 })),
            false,
        ),
    ];
    for (name, add, panics) in cases {
        let mut s = Solver::new();
        let result = catch_unwind(AssertUnwindSafe(|| add(&mut s)));
        assert_eq!(result.is_err(), panics, "{name}");
    }
}

#[test]
fn index_by_symbolic_shape() {
    let f2 = Map::from_fn((0..2).domain().power::<2>(), |&[p, q]| {
        Term::lit(p * 10 + q)
    });
    let [r, c] = (0..2).domain().power::<2>().fresh("r c");
    let keys = [(0, 0, 1, 1), (1, 0, 1, 0)];
    let f4 = Map::from_fn(keys, |&(p, q, r, t)| Term::lit(p + q + r + t));
    let (p, q, x, t) = keys.domain().fresh("p q x t");
    let rows = [
        (
            "f[[r, c]]",
            valid(&prop!(r == 1, c == 0), &prop!(f2[[r, c]] == 10)),
        ),
        (
            "f[(p, q, x, t)]",
            valid(&prop!(p == 1), &prop!(f4[(p, q, x, t)] == 2)),
        ),
    ];
    for (name, check) in rows {
        assert!(check.holds(), "{name}");
    }
}
