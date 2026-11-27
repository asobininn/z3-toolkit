use z3_toolkit::{Sort, prelude::*};

type Row<T> = (&'static str, fn(&Term<T>, &Term<T>, T, T) -> Option<Prop>);

fn check<T: Sort + Copy>(values: &[T], rows: &[Row<T>]) {
    let (x, y) = (Term::<T>::unbounded("x"), Term::<T>::unbounded("y"));
    for (name, goal) in rows {
        let mut cases = Vec::new();
        // ∀ x y. ∧_{(a,b)} (x = a ∧ y = b → g(x, y, a, b))
        for &a in values {
            for &b in values {
                if let Some(g) = goal(&x, &y, a, b) {
                    cases.push((x.eq(Term::lit(a)) & y.eq(Term::lit(b))).implies(g));
                }
            }
        }
        assert!(
            valid(&Prop::from(true), &Prop::all(cases)).holds(),
            "{name}"
        );
    }
}

fn p(t: &Term<bool>) -> Prop {
    Prop::from(t.clone())
}

#[test]
fn logic() {
    check(
        &[false, true],
        &[
            ("Term &", |x, y, a, b| {
                Some((x.clone() & y.clone()).eq(a && b))
            }),
            ("Term !", |x, _, a, _| Some((!x.clone()).eq(!a))),
            ("Prop |", |x, y, a, b| Some((p(x) | p(y)).iff(a || b))),
            ("Prop implies", |x, y, a, b| {
                Some(p(x).implies(p(y)).iff(!a || b))
            }),
        ],
    );
}

#[test]
fn arith() {
    check(
        &[-2, -1, 0, 1, 2],
        &[
            ("+", |x, y, a, b| Some((x.clone() + y.clone()).eq(a + b))),
            ("*", |x, y, a, b| Some((x.clone() * y.clone()).eq(a * b))),
            ("%", |x, y, a, b| {
                (b != 0).then(|| (x.clone() % y.clone()).eq(a.rem_euclid(b) * b.signum()))
            }),
            ("/", |x, y, a, b| {
                (b != 0).then(|| (x.clone() / y.clone()).eq(Q::new(a, b)))
            }),
        ],
    );
    check(
        &[Q::new(-3, 2), Q::from(0), Q::new(1, 3)],
        &[
            ("Q +", |x, y, a, b| {
                Some((x.clone() + y.clone()).eq(Q(a.0 + b.0)))
            }),
            ("Q floor", |x, _, a, _| {
                Some(x.floor().eq(a.0.floor().to_integer()))
            }),
        ],
    );
}
