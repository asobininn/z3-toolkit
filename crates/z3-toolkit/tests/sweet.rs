use z3_toolkit::{Shape, Sort, prelude::*};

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

fn assert_rows(rows: Vec<(&str, Check, bool)>) {
    for (name, check, expected) in rows {
        assert_eq!(check.holds(), expected, "{name}");
    }
}

fn prop(t: &Term<bool>) -> Prop {
    Prop::from(t.clone())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Hand {
    Rock,
    Scissors,
    Paper,
}
impl Encodable for Hand {
    fn count() -> Option<usize> {
        Some(3)
    }
    fn encode(self) -> usize {
        self as usize
    }
    fn decode(i: usize) -> Option<Self> {
        [Hand::Rock, Hand::Scissors, Hand::Paper].get(i).copied()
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

fn beats_table(p: &Term<Hand>, q: &Term<Hand>) -> Prop {
    use Hand::*;
    p.by_cases(|pv| {
        q.by_cases(|qv| {
            matches!(
                (pv, qv),
                (Rock, Scissors) | (Scissors, Paper) | (Paper, Rock)
            )
        })
    })
}

fn beats(p: &Term<Hand>, q: &Term<Hand>) -> Prop {
    ((q.encode() - p.encode()) % 3).eq(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Port(usize);
impl Encodable for Port {
    fn encode(self) -> usize {
        self.0
    }
    fn decode(n: usize) -> Option<Self> {
        Some(Self(n))
    }
    fn surjective() -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Even(usize);
impl Encodable for Even {
    fn encode(self) -> usize {
        2 * self.0
    }
    fn decode(n: usize) -> Option<Self> {
        n.is_multiple_of(2).then_some(Self(n / 2))
    }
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
    let h = Hand::all().fresh("h");
    let port = Port::all().fresh("port");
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
    // encode(port) = 5 ⇒ port = Port(5)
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

#[test]
fn seq_domains_agree_with_contains() {
    let shuffled = [3, 1, 2].domain();
    let listed: Vec<[i64; 2]> = shuffled.increasing::<2>().elems().collect();
    assert_eq!(listed, [[1, 2], [1, 3], [2, 3]]);

    let xs = shuffled.increasing::<2>().fresh("p q");
    let mut s = Solver::new();
    s.add(xs[0].ne(0)); // ⊤
    let mut solved: Vec<[i64; 2]> = s
        .solve_all()
        .map(|m| m.unwrap().get(&xs).unwrap())
        .collect();
    solved.sort();
    assert_eq!(solved, listed);
}

#[test]
fn send_more_money() -> Result<(), Failure> {
    let vars = (0..=9).domain().distinct().fresh("s e n d m o r y");
    let [s, e, n, d, m, o, r, y] = vars.clone();
    let word = |ds: &[&Term<i64>]| {
        ds.iter()
            .fold(Term::lit(0), |acc, d| acc * 10 + (*d).clone())
    };
    let send = word(&[&s, &e, &n, &d]);
    let more = word(&[&m, &o, &r, &e]);
    let money = word(&[&m, &o, &n, &e, &y]);

    let mut solver = Solver::new();
    solver.add(s.ne(0).label("s"));
    solver.add(m.ne(0).label("m"));
    solver.add((send + more).eq(money));
    let model = solver.solve()?;
    assert_eq!(model.get(&vars)?, [9, 5, 6, 7, 1, 0, 8, 2]);
    assert_eq!(solver.solve_all().over(&vars).count(), 1);
    Ok(())
}

#[test]
fn rock_scissors_paper() {
    let [p, q, r] = Hand::all().power().fresh("p q r");
    let next = |h: &Term<Hand>| h.by_cases(|v| Hand::decode((v.encode() + 1) % 3).unwrap());
    let truth = Prop::from(true);
    let cases: Vec<(&str, Prop)> = vec![
        (
            "talbe(p, q) ⇔ beats(p, q)",
            beats_table(&p, &q).iff(beats(&p, &q)),
        ),
        ("¬beats(p, p)", !beats(&p, &p)),
        (
            "beats(p, q) → ¬beats(q, p)",
            beats(&p, &q).implies(!beats(&q, &p)),
        ),
        (
            "beats(p, q) ⇔ beats(next p, next q)",
            beats(&p, &q).iff(beats(&next(&p), &next(&q))),
        ),
        (
            "beats(p, q) ∧ beats(q, r) → beats(r, p)",
            (beats(&p, &q) & beats(&q, &r)).implies(beats(&r, &p)),
        ),
        (
            "∃! h. beats(p, h)",
            Hand::all().exists_one(|h| beats(&p, &Term::lit(h))),
        ),
    ];
    for (name, prop) in cases {
        assert!(valid(&truth, &prop).holds(), "{name}");
    }
    assert!(equiv(&beats_table(&p, &q), &beats(&p, &q)).holds());
    assert!(!valid(&truth, &beats(&p, &q).implies(beats(&q, &r))).holds());
}

#[test]
fn subsets_summing_to_15() {
    let digits = (1..=9).domain();

    let mut s = Solver::new();
    let k = digits.fresh_set("k");
    s.add(k.len().eq(3));
    s.add(k.sum(|d| d).eq(15));
    assert_eq!(s.solve_all().over(&k).count(), 8);

    let mut s = Solver::new();
    let [a, b, c] = digits.increasing().fresh("a b c");
    s.add((a + b + c).eq(15));
    assert_eq!(s.solve_all().count(), 8);
}

#[test]
fn map() {
    let top = Prop::from(true);
    let digits = (0..=2).domain();
    let f = Hand::all().fresh_map("f", &digits);
    let g = digits.fresh_map("g", &Hand::all());
    let other = Hand::all().fresh_map("f2", &digits);
    let h = Hand::all().fresh("h");
    let composed = f.clone() >> g.clone();
    assert_rows(vec![
        (
            "f(k) ∈ {0,1,2}",
            valid(&top, &Prop::all(f.values().map(|v| v.ge(0) & v.le(2)))),
            true,
        ),
        (
            "h = k → f(h) = f[k]",
            valid(
                &top,
                &Prop::all(
                    f.iter()
                        .map(|(k, v)| h.eq(*k).implies(f.at(&h).eq(v.clone()))),
                ),
            ),
            true,
        ),
        (
            "(f >> g)(a) = g(f(a))",
            valid(
                &top,
                &Prop::all(f.iter().map(|(a, b)| composed[*a].eq(g.at(b)))),
            ),
            true,
        ),
        (
            "g << f == f >> g",
            equiv(&(g.clone() << f.clone()), &composed),
            true,
        ),
        ("f = f2", equiv(&f, &other), false),
    ]);
}

#[test]
fn set() {
    let top = Prop::from(true);
    let universe = (1..=4).domain();
    let s = universe.fresh_set("S");
    let t = universe.fresh_set("T");
    let x = universe.fresh("x");
    assert_rows(vec![
        (
            "S ∪ T = T ∪ S",
            equiv(&(s.clone() | t.clone()), &(t.clone() | s.clone())),
            true,
        ),
        (
            "S \\ T ⊆ S",
            valid(&top, &(s.clone() - t.clone()).is_subset(&s)),
            true,
        ),
        (
            "S △ T = (S \\ T) ∪ (T \\ S)",
            equiv(
                &(s.clone() ^ t.clone()),
                &((s.clone() - t.clone()) | (t.clone() - s.clone())),
            ),
            true,
        ),
        (
            "∣S ∪ T∣ + ∣S ∩ T∣ = ∣S∣ + ∣T∣",
            valid(
                &top,
                &(((s.clone() | t.clone()).len() + (s.clone() & t.clone()).len())
                    .eq(s.len() + t.len())),
            ),
            true,
        ),
        (
            "x ∈ S ⇔ ⋁ₖ (x = k ∧ k ∈ S)",
            (valid(
                &top,
                &s.contains_term(&x)
                    .iff(Prop::any(s.keys().map(|k| x.eq(*k) & s.contains(k)))),
            )),
            true,
        ),
        ("¬¬S = S", equiv(&!!s.clone(), &s), true),
        (
            "S ∩ ¬S = ∅",
            valid(&top, &(s.clone() & !s.clone()).is_empty()),
            true,
        ),
        (
            "¬(S ∪ T) = ¬S ∩ ¬T",
            equiv(&!(s.clone() | t.clone()), &(!s.clone() & !t.clone())),
            true,
        ),
        (
            "S \\ T = S ∩ ¬T",
            equiv(&(s.clone() - t.clone()), &(s.clone() & !t.clone())),
            true,
        ),
        (
            "∣¬S∣ = ∣U∣ − ∣S∣",
            valid(&top, &(!s.clone()).len().eq(4 - s.len())),
            true,
        ),
        ("¬S = S", equiv(&!s.clone(), &s), false),
        ("S ⊆ T", valid(&top, &s.is_subset(&t)), false),
    ]);
}

#[test]
fn bijection() {
    let top = Prop::from(true);
    let digits = (0..=2).domain();
    let e = Hand::all().equiv("e", &digits);
    assert_rows(vec![
        (
            "inv(to(k)) = k",
            valid(
                &top,
                &Prop::all(e.to.iter().map(|(k, u)| e.inv.at(u).eq(*k))),
            ),
            true,
        ),
        (
            "to(inv(u)) = u",
            valid(
                &top,
                &Prop::all(e.inv.iter().map(|(u, k)| e.to.at(k).eq(*u))),
            ),
            true,
        ),
        ("symm.to = inv", equiv(&e.symm().to, &e.inv), true),
    ]);
    let mut s = Solver::new();
    s.add(Prop::all(e.to.values().map(|u| u.ge(0))));
    assert_eq!(s.solve_all().over(&e.to).count(), 6); // 3! pattern
}

#[test]
fn infinite() {
    let top = Prop::from(true);
    let z = Int.domain().fresh("z");
    let n = Nat.domain().fresh("n");
    let x = Rat.domain().fresh("x");
    assert_rows(vec![
        ("0 ≤ n", valid(&top, &n.ge(0)), true),
        ("0 ≤ z", valid(&top, &z.ge(0)), false),
        (
            "z < n + 1 → z ≤ n",
            valid(&z.clone().lt(n.clone() + 1), &z.le(&n)),
            true,
        ),
    ]);
    let mut s = Solver::new();
    s.add(n.le(2));
    assert_eq!(s.solve_all().over(&n).count(), 3);
    let mut s = Solver::new();
    s.add((x.clone() / 2).eq(Q::from(3)));
    assert_eq!(s.solve().unwrap().get(&x).unwrap(), Q::from(6));
}

#[test]
#[should_panic(expected = "cannot be split into case")]
fn infinite_has_no_cases() {
    let z = Int.domain().fresh("z");
    let _ = z.by_cases(|v| v);
}

#[test]
fn truth() {
    let top = Prop::from(true);
    let bools = Bool.domain();
    assert_rows(vec![
        (
            "∀ p q. ¬(p ∧ q) ⇔ ¬p ∨ ¬q",
            valid(
                &top,
                &bools.power::<2>().forall(|[p, q]| !(p && q) == (!p || !q)),
            ),
            true,
        ),
        ("∀ p. p", valid(&top, &bools.forall(|p| p)), false),
    ]);
}

#[test]
fn listing() {
    let top = Prop::from(true);
    let digits = (1..=3).domain();
    let x = digits.fresh("x");
    let y = digits.fresh("y");
    assert!(valid(&top, &x.by_cases(|v| v * 2).eq(x.clone() * 2)).holds());

    let ports = Hand::all().fresh_map("ports", &Port::all());
    let ints = Hand::all().fresh_map("ints", &Int.domain());
    assert!(valid(&top, &ports[Hand::Rock].encode().ge(0)).holds());
    assert!(!valid(&top, &ints[Hand::Rock].ge(0)).holds());

    let mut s = Solver::new();
    s.add(x.eq(1));
    assert_eq!(s.solve_all().over(&(x, y)).take(10).count(), 3);
}

#[test]
#[should_panic(expected = "is not surjective")]
fn non_surjective_has_no_all() {
    let _ = Even::all();
}

#[test]
fn bijection_of_shapes() {
    let top = Prop::from(true);
    // [i, j] ≃ 1..=4 (array keys, array values in inv)
    let e = (0..2)
        .domain()
        .power::<2>()
        .equiv("cell", &(1..=4).domain());
    // (p, q, r, t) ≃ 0..3 (4-tuple)
    let keys = [(0, 0, 0, 1), (0, 1, 0, 0), (1, 1, 1, 1)];
    let e4 = keys.domain().equiv("e4", &(0..3).domain());
    assert_rows(vec![
        (
            "inv(to(k)) = k",
            valid(
                &top,
                &Prop::all(e.to.iter().map(|(k, u)| e.inv.at(u).sym_eq(&k.lit()))),
            ),
            true,
        ),
        (
            "to(inv(u)) = u",
            valid(
                &top,
                &Prop::all(e.inv.iter().map(|(u, k)| e.to.at(k).eq(*u))),
            ),
            true,
        ),
        (
            "inv >> to = id",
            equiv(
                &(e.inv.clone() >> e.to.clone()),
                &Map::from_fn(1..=4, |&u| Term::lit(u)),
            ),
            true,
        ),
        (
            "inv(to(k)) = k, 4-tuple",
            valid(
                &top,
                &Prop::all(e4.to.iter().map(|(k, u)| e4.inv.at(u).sym_eq(&k.lit()))),
            ),
            true,
        ),
    ]);
    let s = Solver::new();
    assert_eq!(s.solve_all().over(&e.to).count(), 24); // 4!
}
