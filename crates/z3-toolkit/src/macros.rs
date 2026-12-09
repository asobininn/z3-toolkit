/// `prop!(φ)`: `Prop`
///
/// Writes a proposition in Rust syntax with a few additions; no `.clone()` is needed inside.
///
/// Rust の構文に少しだけ書き足した形で命題を書く。中では `.clone()` は不要。
///
/// ```text
/// item  ::= ["label":] expr                      separated by `,`
/// expr  ::= Rust expression
///         | x in D                               membership / 所属
///         | {items} implies {items}              p → q
///         | if c {items} [else {items}]          missing else = ⊤
///         | match x { pat => expr, .. }          case split on x / x で場合分け
///         | for p in iter {items}                ⋀ over the host loop
///         | op(args.., p in D.., [if g]) {items} binding; heads may stack
/// op    ::= forall | exists | exists_one | exactly | at_least | at_most
///         | sum | all_different | select
/// ```
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// // ℤ / ℤ is ℚ: x / 2 = 3/2 ⊨ x = 3
/// assert!(valid(&prop!(x / 2 == Q::new(3, 2)), &prop!(x == 3)).holds());
/// assert!(valid(&Prop::from(true), &prop! {
///     forall(i in 0..3)
///     exists(j in 0..3) { (i + j) % 3 == 0 }
/// }).holds());
/// ```
///
/// `break`, `continue`, `return` and `?` are not allowed in a branch. `/` gives ℚ;
/// `%` is Z3's `rem`.
///
/// 枝の中では `break`・`continue`・`return`・`?` は使えない。`/` の結果は ℚ、`%` は Z3 の `rem`。
#[macro_export]
macro_rules! prop {
    ($($tokens:tt)*) => {
        $crate::__private::__prop! { ($crate) $($tokens)* }
    };
}

/// `constraints!(s; φ₁, φ₂, ...)`: s ⊨ φ₁ ∧ φ₂ ∧ ...
///
/// Adds each top-level item to `s` with [`Solver::add`](crate::Solver::add), keeping its
/// label; the syntax is that of [`prop!`].
///
/// 最上位の項目を1つずつ [`Solver::add`](crate::Solver::add) で `s` に加え、ラベルを保つ。
/// 構文は [`prop!`] と同じ。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let d = (0..3).domain();
/// let f = d.fresh_map("f", &d);
/// let mut s = Solver::new();
/// constraints!(s;
///     "onto": forall(i in d) exists(j in d) { f[j] == i },
///     "f(0)": f[0] == 1,
///     { f[1] == 0 } implies { f[2] == 0 },
/// );
/// let f = s.solve()?.get(&f)?;
/// assert_eq!(f.into_values().collect::<Vec<_>>(), [1, 2, 0]);
/// # Ok::<_, Box<dyn std::error::Error>>(())
/// ```
///
/// `"label": φ` can be written only on a top-level item; [`prop!`] takes no labels. The body
/// of a top-level `for`, or of an `if` on a host `bool`, is still top level, so
/// `for k in .. { "label": φ }` labels every iteration.
/// Under an `if` on a symbolic condition c, each p is added as c → p, and labels can't be used.
///
/// `"label": φ` が書けるのは最上位の項目だけで、[`prop!`] には書けない。最上位の `for` と、
/// ホスト側の `bool` で分ける `if` の本体も最上位なので、`for k in .. { "label": φ }` は反復ごとにラベルが付く。
/// 記号の条件 c で分ける `if` の下では、各 p を c → p として加える。ラベルは使えない（panic する）。
#[macro_export]
macro_rules! constraints {
    ($($tokens:tt)*) => {
        $crate::__private::__constraints! { ($crate) $($tokens)* }
    };
}
