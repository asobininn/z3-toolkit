use z3_toolkit::{Sort, prelude::*};

type Row<T> = (&'static str, fn(&Term<T>, &Term<T>, T, T) -> Option<Prop>);

fn check<T: Sort + Copy>(values: &[T], rows: &[Row<T>]) {
    let (x, y) = (Term::<T>::unbounded("x"), Term::<T>::unbounded("y"));
    for (name, goal) in rows {
        let mut cases = Vec::new();
        // ∀ x y. ∧_{(p,q)} (x = p ∧ y = q → g(x, y, p, q))
        for &p in values {
            for &q in values {
                if let Some(g) = goal(&x, &y, p, q) {
                    cases.push((x.eq(Term::lit(p)) & y.eq(Term::lit(q))).implies(g));
                }
            }
        }
        assert!(
            valid(&Prop::from(true), &Prop::all(cases)).holds(),
            "{name}"
        );
    }
}

fn prop(t: &Term<bool>) -> Prop {
    Prop::from(t.clone())
}

#[test]
fn logic() {
    check(
        &[false, true],
        &[
            ("Term &", |x, y, p, q| {
                Some((x.clone() & y.clone()).eq(p && q))
            }),
            ("Term !", |x, _, p, _| Some((!x.clone()).eq(!p))),
            ("Prop |", |x, y, p, q| Some((prop(x) | prop(y)).iff(p || q))),
            ("Prop implies", |x, y, p, q| {
                Some(prop(x).implies(prop(y)).iff(!p || q))
            }),
        ],
    );
}

#[test]
fn arith() {
    check(
        &[-2, -1, 0, 1, 2],
        &[
            ("+", |x, y, p, q| Some((x.clone() + y.clone()).eq(p + q))),
            ("*", |x, y, p, q| Some((x.clone() * y.clone()).eq(p * q))),
            ("%", |x, y, p, q| {
                (q != 0).then(|| (x.clone() % y.clone()).eq(p.rem_euclid(q) * q.signum()))
            }),
            ("/", |x, y, p, q| {
                (q != 0).then(|| (x.clone() / y.clone()).eq(Q::new(p, q)))
            }),
        ],
    );
    check(
        &[Q::new(-3, 2), Q::from(0), Q::new(1, 3)],
        &[
            ("Q +", |x, y, p, q| {
                Some((x.clone() + y.clone()).eq(Q(p.0 + q.0)))
            }),
            ("Q floor", |x, _, p, _| {
                Some(x.floor().eq(p.0.floor().to_integer()))
            }),
        ],
    );
}

#[test]
fn symbolic() {
    let (x, y) = (Term::<i64>::unbounded("x"), Term::<i64>::unbounded("y"));
    let flag = Term::<bool>::unbounded("c");
    let c = prop(&flag);
    let swap = c.ite((x.clone(), y.clone()), (y.clone(), x.clone()));
    let rows: Vec<(&str, Check, bool)> = vec![
        (
            "s = (ite(c, x, y), ite(c, x, y))",
            equiv(
                &swap,
                &(c.ite(x.clone(), y.clone()), c.ite(y.clone(), x.clone())),
            ),
            true,
        ),
        (
            "by_cases(c, [x, y] | [y, x]) = ite(c, [x, y], [y, x])",
            equiv(
                &flag.by_cases(|v| {
                    if v {
                        [x.clone(), y.clone()]
                    } else {
                        [y.clone(), x.clone()]
                    }
                }),
                &(c.ite([x.clone(), y.clone()], [y.clone(), x.clone()])),
            ),
            true,
        ),
        (
            "s.0 + s.1 = x + y",
            equiv(&(swap.0.clone() + swap.1.clone()), &(x.clone() + y.clone())),
            true,
        ),
        ("s = (x, y)", equiv(&swap, &(x.clone(), y.clone())), false),
        (
            "[x + y, x ⋅ y] = [y + x, y ⋅ x]",
            equiv(
                &vec![x.clone() + y.clone(), x.clone() * y.clone()],
                &vec![y.clone() + x.clone(), y.clone() * x.clone()],
            ),
            true,
        ),
    ];
    for (name, check, expected) in rows {
        assert_eq!(check.holds(), expected, "{name}");
    }
}

#[test]
fn model() {
    // x + y = 3 ∧ x - y = 1 \=> (x, y) = (2, 1)
    let (x, y) = (Term::<i64>::unbounded("x"), Term::<i64>::unbounded("y"));
    let mut s = Solver::new();
    s.add((x.clone() + y.clone()).eq(3));
    s.add((x.clone() - y.clone()).eq(1));
    let m = s.solve().unwrap();
    assert_eq!(
        m.get(&(x.clone(), y.clone(), x.gt(&y))).unwrap(),
        (2, 1, true)
    );
    assert_eq!(
        m.get(&[x.clone() * y.clone(), -x.clone()]).unwrap(),
        [2, -2]
    );
    assert_eq!(
        m.get(&vec![x.clone() / y.clone()]).unwrap(),
        vec![Q::from(2)]
    );
    // (p ∨ q) ∧ (r → p): pattern
    let [p, q, r] = ["p", "q", "r"].map(|name| prop(&Term::unbounded(name)));
    let solver = || {
        let mut s = Solver::new();
        s.add((p.clone() | q.clone()) & r.implies(&p));
        s
    };
    assert_eq!(solver().solve_all().count(), 5);
    assert_eq!(
        solver().solve_all().over(&(p.clone(), q.clone())).count(),
        3
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Hand {
    Rock,
    Scissors,
    Paper,
}
impl Encodable for Hand {
    fn encode(self) -> usize {
        self as usize
    }

    fn decode(n: usize) -> Option<Self> {
        [Hand::Rock, Hand::Scissors, Hand::Paper].get(n).copied()
    }
    fn count() -> Option<usize> {
        Some(3)
    }
}

fn next(h: Hand) -> Hand {
    use Hand::*;
    match h {
        Rock => Scissors,
        Scissors => Paper,
        Paper => Rock,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Port(usize);
impl Encodable for Port {
    fn encode(self) -> usize {
        self.0
    }

    fn decode(n: usize) -> Option<Self> {
        Some(Self(n))
    }
}

#[test]
fn encodable() {
    check(
        &Hand::all_values().unwrap(),
        &[
            ("x = y", |x, y, p, q| Some(x.eq(y).iff(p == q))),
            ("x < y", |x, y, p, q| Some(x.lt(y).iff(p < q))),
            ("encode(x)", |x, _, p, _| {
                Some(x.encode().eq(p.encode() as i64))
            }),
            ("by_cases(x, next)", |x, _, p, _| {
                Some(x.by_cases(next).eq(next(p)))
            }),
        ],
    );
    let h = Term::<Hand>::unbounded("h");
    let port = Term::<Port>::unbounded("port");
    let rows: Vec<(&str, Check, bool)> = vec![
        (
            "0 ≤ encode(h) < 3",
            valid(&Prop::from(true), &(h.encode().ge(0) & h.encode().lt(3))),
            true,
        ),
        (
            "h = Rock ∨ h = Scissors ∨ h = Paper",
            valid(
                &Prop::from(true),
                &Prop::any([Hand::Rock, Hand::Scissors, Hand::Paper].map(|v| h.eq(v))),
            ),
            true,
        ),
        (
            "0 ≤ encode(port)",
            valid(&Prop::from(true), &port.encode().ge(0)),
            true,
        ),
    ];
    for (name, check, expected) in rows {
        assert_eq!(check.holds(), expected, "{name}");
    }
    // encode(port) = 5 ⟹ port = Port(5)
    let mut s = Solver::new();
    s.add(port.encode().eq(5));
    assert_eq!(s.solve().unwrap().get(&port).unwrap(), Port(5));
}

#[test]
fn domain() {
    let digits = (1..=9).domain();
    let cases: Vec<(&str, usize, usize)> = vec![
        ("sub", (digits.clone() - [5]).len(), 8),
        ("sum", (digits.clone() | [0, 10]).len(), 11),
        ("mul", (digits.clone() & [1, 2, 20]).len(), 2),
        ("xor", (digits.clone() ^ [9, 10]).len(), 9),
        ("filter", (digits.filter(|d| d % 2 == 0).len()), 4),
        ("map", (digits.map(|d| d % 3).len()), 3),
        ("sigma", (0..4).domain().sigma(|&i| i + i..4).len(), 6),
        ("off_diag", digits.off_diag().len(), 72),
        ("step_by", digits.step_by(4).len(), 3),
        ("Hand::all", Hand::all().len(), 3),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "{name}");
    }
}