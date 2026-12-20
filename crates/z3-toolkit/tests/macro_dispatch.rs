//! マクロの振り分けの網羅：`__private.rs` の impl をマクロ経由で通す。

use std::collections::HashMap;

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Hand {
    Rock,
    Scissors,
    Paper,
}

/// ⊧ φ
fn check(rows: Vec<(&str, Prop)>) {
    let failed: Vec<String> = rows
        .into_iter()
        .filter(|(_, p)| !valid(&Prop::from(true), p).holds())
        .map(|(name, p)| format!("{name}: {p}"))
        .collect();
    assert!(failed.is_empty(), "成り立たない行:\n{}", failed.join("\n"));
}

// マクロを通らない、ホスト側の判定器
fn lt(p: i64, q: i64) -> bool {
    p < q
}
fn le(p: i64, q: i64) -> bool {
    p <= q
}
fn eq(p: i64, q: i64) -> bool {
    p == q
}
fn and(p: bool, q: bool) -> bool {
    p && q
}
fn or(p: bool, q: bool) -> bool {
    p || q
}
fn implies(p: bool, q: bool) -> bool {
    !p || q
}

// ========================================
// __Eq, __Ord

// ホスト側どうし
#[test]
fn host() {
    check(vec![
        (
            "T × T: =, <, ≤",
            prop!(forall([i, j] in -1..=1) {
                (i == j) == eq(i, j) && (i < j) == lt(i, j) && (i <= j) == le(i, j)
            }),
        ),
        (
            "構文: >, ≥, ≠ → __lt, __le, !__eq",
            prop!(forall([i, j] in -1..=1) {
                (i > j) == lt(j, i) && (i >= j) == le(j, i) && (i != j) == !eq(i, j)
            }),
        ),
    ]);
}

// 記号を含む比較
#[test]
fn compare() {
    let x = (-3..=3).domain().fresh("cmp.x");
    let r = Rat.domain().fresh("cmp.r");
    let p = Bool.domain().fresh("cmp.p");
    let h = Hand::all().fresh("cmp.h");
    let f = Map::from_fn(0..3, |&k| Term::lit(k));
    let s = (0..3).domain().fresh_set("cmp.s");
    let half = Q::new(1, 2);
    check(vec![
        (
            "Term × Term: ℤℤ, ℤℚ, ℚℤ, ℚℚ の =, <, ≤",
            prop!({ x == 1, r == Q::new(3, 2) } implies {
                x == x, x < x + 1, x <= x,
                x == r - half, x < r, x <= r,
                r - half == x, r - 1 < x, r - half <= x,
                r == r, r - half < r, r <= r,
            }),
        ),
        (
            "Term × Term: 𝔹𝔹 の =、EE の =, <, ≤",
            prop!(p == p && h == h && h <= h && !(h < h)),
        ),
        // with_literal / with_literal_ord：Term × ホスト側とホスト側 × Term
        (
            "Term<i64> × i64, i64 × Term<i64>: =, <, ≤",
            prop!((x == 3) == (3 == x) && (3 < x) == !(x <= 3) && (3 <= x) == !(x < 3)),
        ),
        (
            "Term<Q> × Q, Q × Term<Q>: =, <, ≤",
            prop!(
                (r == half) == (half == r)
                    && (half < r) == !(r <= half)
                    && (half <= r) == !(r < half)
            ),
        ),
        (
            "Term<bool> × bool, bool × Term<bool>: =",
            prop!((p == true) == (true == p)),
        ),
        // Encodable：Term<E> × E と E × Term<E>
        (
            "Term<E> × E, E × Term<E>: =, <, ≤",
            prop!(
                (h == Hand::Rock) == (Hand::Rock == h)
                    && (Hand::Rock < h) == !(h <= Hand::Rock)
                    && (Hand::Rock <= h) == !(h < Hand::Rock)
            ),
        ),
        // Prop, Map, Set
        (
            "Prop × Prop, Prop × bool: =",
            prop!(((x > 0) == (0 < x)) == true),
        ),
        ("Map × Map, Set × Set: =", prop!(f == f && s == s)),
        // shape_eq!：[Term<T>; N]
        (
            "[Term<T>; N] × [T; N], [T; N] × [Term<T>; N]: =, ≠",
            prop!({ x == 1, r == half } implies {
                [x, x] == [1, 1], [1, 1] == [x, x], [x, x] != [1, 2],
            }),
        ),
        (
            "(Term, ..) × (T, ..) と逆: 2〜4つ組の =, ≠",
            prop!({ x == 1, p == true, h == Hand::Rock, r == half } implies {
                (x, p) == (1, true), (1, true) == (x, p),
                (x, p, h) == (1, true, Hand::Rock), (1, true, Hand::Rock) == (x, p, h),
                (x, p, h, r) == (1, true, Hand::Rock, half),
                (1, true, Hand::Rock, half) == (x, p, h, r),
                (x, p) != (1, false),
            }),
        ),
    ]);
}

// ========================================
// __And / __Or / implies

#[test]
fn logic() {
    let x = (-3..=3).domain().fresh("log.x");
    let [p, q] = Bool.domain().power::<2>().fresh("log.p log.q");
    check(vec![
        // bool × bool
        (
            "bool × bool: ∧",
            prop!(forall([u, v] in Bool) { (u && v) == and(u, v) }),
        ),
        (
            "bool × bool: ∨",
            prop!(forall([u, v] in Bool) { (u || v) == or(u, v) }),
        ),
        (
            "bool × bool: implies",
            prop!(forall([u, v] in Bool) { ({ u } implies { v }) == implies(u, v) }),
        ),
        // bool × Prop, bool × Term<bool>
        (
            "bool × Prop, bool × Term<bool>: ∧, ∨",
            prop!(forall(u in Bool) {
                (u && x > 0) == Prop::from(u).and(x > 0),
                (u || x > 0) == Prop::from(u).or(x > 0),
                (u && p) == Prop::from(u).and(p),
                (u || p) == Prop::from(u).or(p),
            }),
        ),
        // Prop × Into<Prop>, Term<bool> × Into<Prop>
        (
            "Prop × _, Term<bool> × _: ∧, ∨",
            prop!(
                (x > 0 && p) == (x > 0).and(p)
                    && (x > 0 || q) == (x > 0).or(q)
                    && (p && q) == Prop::from(p).and(q)
                    && (p || x > 0) == Prop::from(p).or(x > 0)
            ),
        ),
        (
            "Prop × Prop: implies",
            prop!(({ x > 1 } implies { x > 0 }) == (x > 1).implies(x > 0)),
        ),
    ]);
}

// ========================================
// __If

#[test]
fn branch() {
    let x = (-3..=3).domain().fresh("if.x");
    let p = Bool.domain().fresh("if.p");
    check(vec![
        (
            "bool（両方の枝, else なし）",
            prop!(forall(u in Bool) { (if u { 1 } else { 0 }) == u as i64 } && if 1 > 2 { false }),
        ),
        (
            "Prop（else あり, なし）",
            prop!(
                (if x > 0 { x } else { -x }) == x.abs()
                    && if x > 0 {
                        x > 0
                    }
            ),
        ),
        (
            "Term<bool>",
            prop!((if p { 1 } else { 0 }) == p.by_cases(|v| if v { 1 } else { 0 })),
        ),
    ]);
}

// ========================================
// Scrut, __match

#[test]
fn scrutinee() {
    let x = (-3..=3).domain().fresh("m.x");
    let [p, q] = Bool.domain().power::<2>().fresh("m.p m.q");
    let h = Hand::all().fresh("m.h");
    check(vec![
        // host_scrut! の全型
        (
            "host_scrut!",
            prop!(
                match 3i8 {
                    3 => true,
                    _ => false,
                } && match 3i16 {
                    3 => true,
                    _ => false,
                } && match 3i32 {
                    3 => true,
                    _ => false,
                } && match 3i64 {
                    3 => true,
                    _ => false,
                } && match 3i128 {
                    3 => true,
                    _ => false,
                } && match 3isize {
                    3 => true,
                    _ => false,
                } && match 3u8 {
                    3 => true,
                    _ => false,
                } && match 3u16 {
                    3 => true,
                    _ => false,
                } && match 3u32 {
                    3 => true,
                    _ => false,
                } && match 3u64 {
                    3 => true,
                    _ => false,
                } && match 3u128 {
                    3 => true,
                    _ => false,
                } && match 3usize {
                    3 => true,
                    _ => false,
                } && match 2 > 1 {
                    true => true,
                    false => false,
                } && match Q::new(1, 2) {
                    _ => true,
                } && match "a" {
                    "a" => true,
                    _ => false,
                } && match String::from("a") {
                    s => s.as_str() == "a",
                }
            ),
        ),
        (
            "E, Option<T>",
            prop!(
                match Hand::Rock {
                    Hand::Rock => true,
                    _ => false,
                } && match Some(3) {
                    Some(3) => true,
                    _ => false,
                }
            ),
        ),
        // Term<T>, Prop
        (
            "Term<i64>, Term<E>, Prop",
            prop!(
                (match x {
                    -3..=0 => x <= 0,
                    1..=3 => x > 0,
                }) && (match h {
                    Hand::Rock => h == Hand::Rock,
                    _ => h != Hand::Rock,
                }) && (match x > 0 {
                    true => x > 0,
                    false => x <= 0,
                })
            ),
        ),
        // 組
        (
            "(Term<E>, int), (Term<bool>, Term<bool>, int)",
            prop!(
                (match (h, 1) {
                    (Hand::Rock, 1) => h == Hand::Rock,
                    (_, 1) => h != Hand::Rock,
                    _ => false,
                }) && (match (p, q, 1) {
                    (true, true, _) => 2,
                    (true, false, _) | (false, true, _) => 1,
                    (false, false, _) => 0,
                }) == (if p { 1 } else { 0 }) + (if q { 1 } else { 0 })
            ),
        ),
    ]);
}

// ========================================
// __Idx

#[test]
fn index() {
    let k = (0..3).domain().fresh("idx.k");
    let v: Vec<i64> = vec![10, 20, 30];
    let arr: [i64; 3] = [10, 20, 30];
    let sl: &[i64] = &v;
    let table: HashMap<i64, i64> = HashMap::from([(1, 10)]);
    let f = Map::from_fn(0..3, |&n| Term::lit(n * 10));
    let xs = (0..=9).domain().fresh_n("idx.xs", 3);
    let b = Bool.domain().fresh("idx.b");
    let h = Hand::all().fresh("idx.h");
    let g = Map::from_fn((0..3).domain().power::<2>(), |&[i, j]| {
        Term::lit(i * 10 + j)
    });
    let hands = [Hand::Rock, Hand::Scissors, Hand::Paper];
    let keys3: Vec<(i64, bool, Hand)> = (0..3)
        .flat_map(|i| {
            [false, true]
                .into_iter()
                .flat_map(move |c| hands.map(|e| (i, c, e)))
        })
        .collect();
    let keys4: Vec<(i64, bool, Hand, i64)> = keys3
        .iter()
        .flat_map(|&(i, c, e)| (0..3).map(move |j| (i, c, e, j)))
        .collect();
    let g2 = Map::from_fn((0..3).domain().product(Bool), |&(i, c)| {
        Term::lit(i * 2 + c as i64)
    });
    let g3 = Map::from_fn(keys3, |&(i, _, _)| Term::lit(i));
    let g4 = Map::from_fn(keys4, |&(i, _, _, j)| Term::lit(i + j));
    check(vec![
        (
            "T: Index<I>（Vec, 配列, HashMap, Map のホスト側の添字）",
            prop!(v[1] == 20 && arr[0] == 10 && table[&1] == 10 && f[2] == 20),
        ),
        (
            "Map × Term<K>, [S] / Vec<S> / [S; N] × Term<i64>",
            prop!(
                f[k] == k * 10
                    && sl[k] == (k + 1) * 10
                    && v[k] == (k + 1) * 10
                    && arr[k] == (k + 1) * 10
                    && xs[k] >= 0
                    && xs[k] <= 9
            ),
        ),
        (
            "Map × [Term<K>; N], Map × 2〜4つ組の Term（tuple_idx!）",
            prop!(
                g[[k, k]] == k * 11
                    && g2[(k, b)] == k * 2 + (if b { 1 } else { 0 })
                    && g3[(k, b, h)] == k
                    && g4[(k, b, h, k)] == k + k
            ),
        ),
    ]);
}

// ========================================
// __Source, Guard

#[test]
fn binding() {
    let x = (0..=3).domain().fresh("bind.x");
    let p = Bool.domain().fresh("bind.p");
    let d = (0..3).domain();
    let s = (0..3).domain().fresh_set("bind.s");
    let v: Vec<i64> = vec![0, 1, 2];
    let arr: [i64; 3] = [0, 1, 2];
    check(vec![
        (
            "__Source: Dom<Interval>, Bool, Dom<All<E>>, Set<T>",
            prop!(sum(i in d) { i } == 3
                && exists(b in Bool) { b }
                && exactly(3, h in Hand::all()) { true }
                && sum(i in s) { 1 } == s.len()),
        ),
        (
            "__Source: Range, RangeInclusive, [T; N], [T], Vec<T>",
            prop!(sum(i in 0..3) { i } == 3
                && sum(i in 0..=2) { i } == 3
                && sum(i in arr) { i } == 3
                && sum(i in v[..]) { i } == 3
                && sum(i in v) { i } == 3),
        ),
        (
            "Guard: bool, Prop, Term<bool>",
            prop!(sum(i in 0..3, if i != 1) { i } == 2
                && sum(i in 0..=3, if i < x) { 1 } == x
                && exists(i in 0..3, if p) { true } == (p || false)),
        ),
        (
            "sigma, power",
            prop!(sum(i in 1..=3, j in 1..=i) { 1 } == 6 && forall([i, j] in d) { i + j == j + i }),
        ),
    ]);
}

// ========================================
// __Member（x in D）

#[test]
fn member() {
    let x = (-3..=3).domain().fresh("in.x");
    let y = (-3..=3).domain().fresh("in.y");
    let xs = (-3..=3).domain().fresh_n("in.xs", 2);
    let k = (0..3).domain().fresh("in.k");
    let s = (0..3).domain().fresh_set("in.s");
    check(vec![
        (
            "Term<T> / [Term<T>; N] / Vec<Term<T>> × Dom",
            prop!(x in -3..=3 && [x, y] in -3..=3 && xs in -3..=3),
        ),
        (
            "Term<T> × Set<T>, T × Set<T>, T × Dom",
            prop!({ s.contains(&1), k == 1 } implies { k in s, 1 in s }
                && 2 in 0..3
                && !(5 in 0..3)),
        ),
    ]);
}

// ========================================
// Sink, AddIf（constraints!）

#[test]
fn sinks() -> Result<(), Failure> {
    let x = (-3..=3).domain().fresh("sink.x");
    let y = (-3..=3).domain().fresh("sink.y");
    let z = (-3..=3).domain().fresh("sink.z");
    let p = Bool.domain().fresh("sink.p");
    // Sink for Solver、AddIf for bool / Prop / Term<bool>（Prop の枝は Collector に集める）
    let mut s = Solver::new();
    constraints!(s;
        if 2 > 1 { x == 2 } else { x == -2 },
        if x > 0 { y == 1 } else { y == -1 },
        p,
        if p { z == 3 } else { z == -3 },
    );
    let m = s.solve()?;
    assert_eq!((m.get(&x)?, m.get(&y)?, m.get(&z)?), (2, 1, 3));
    // Sink for Optimizer
    let mut s = Solver::optimizer();
    constraints!(s; if x < 0 { y == 0 } else { y == x });
    s.maximize(&y);
    assert_eq!(s.solve()?.get(&y)?, 3);
    Ok(())
}
