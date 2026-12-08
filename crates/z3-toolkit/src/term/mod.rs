mod encode;
mod num;
mod ops;
mod prop;
pub(crate) mod registry;
mod shape;
mod sym;

use std::{
    fmt::{Debug, Display, Formatter},
    marker::PhantomData,
    rc::Rc,
};

use z3::ast::{Ast, Bool, Dynamic};

pub use encode::Encodable;
#[doc(hidden)]
pub use encode::{pair, unpair};
pub use num::{Arith, Q};
pub use ops::{Join, Operand};
pub use prop::Prop;
pub use shape::{Shape, Sym};
pub use sym::{IntoSym, Symbolic};

/// Errors when reading a value back from a model.
///
/// モデルから値を読み戻すときのエラー。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TermError {
    /// The model gives no concrete value.
    ///
    /// モデルが具体値を与えない。
    Undetermined(String),
    /// The value doesn't fit in `i64`.
    ///
    /// 値が `i64` に収まらない。
    Overflow(String),
    /// The value is not in ℚ.
    ///
    /// 値が ℚ にない。
    Irrational(String),
    /// m(x) ∉ D: the value is outside the domain of `x`.
    ///
    /// 値が `x` のドメインの外にある。
    OutOfDomain(String),
}

impl Display for TermError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use TermError::*;
        match self {
            Undetermined(err) => write!(f, "The value hasn't been set yet: {err}"),
            Overflow(err) => write!(f, "The number of items exceeds the i64 limit: {err}"),
            Irrational(err) => write!(f, "Can't be expressed as a rational number: {err}"),
            OutOfDomain(err) => write!(f, "Out of Domain: {err}"),
        }
    }
}

impl std::error::Error for TermError {}

/// A host type with a Z3 sort.
///
/// Z3 のソートを持つホスト側の型。
///
/// `bool` ↦ Bool, `i64` ↦ ℤ, `Q` ↦ ℚ, `E: Encodable` ↦ ℤ
///
/// ## Examples
/// ```
/// # use z3_toolkit::Sort;
/// // read_ast(lit(v)) = v
/// assert_eq!(i64::read_ast(&7.lit()), Ok(7));
/// ```
pub trait Sort: Clone + Debug + 'static {
    type Ast: Ast + Clone + Debug + Display;

    /// A fresh constant of this sort.
    ///
    /// このソートの新しい定数。
    fn new_const(name: &str) -> Self::Ast;
    /// lit(v) = ↑v
    fn lit(&self) -> Self::Ast;
    /// read_ast(↑v) = Ok(v)
    fn read_ast(ast: &Self::Ast) -> Result<Self, TermError>;

    /// The range every variable of this sort satisfies; `None` is ⊤.
    ///
    /// このソートの変数が常に満たす範囲。
    ///
    /// E: Encodable ⇒ 0 ≤ x < count()
    fn intrinsic(_x: &Self::Ast) -> Option<Bool> {
        None
    }

    /// x ∈ S ⇔ ⋁_{e ∈ S} x = e
    fn contains_elems(x: &Term<Self>, elems: &[Self]) -> Prop {
        Prop::any(elems.iter().map(|e| x.eq(Term::lit(e.clone()))))
    }

    /// The candidates for a case split on `x`.
    ///
    /// `x` で場合分けするときの候補。
    ///
    /// ## Panics
    /// If `x` was not created from a finite domain.
    ///
    /// `x` が有限ドメインから作られていないとき。
    fn cases(x: &Term<Self>) -> Vec<Self> {
        registry_cases(x)
    }

    #[doc(hidden)]
    fn whole_type_exact() -> bool {
        true
    }
}

/// ```text
/// x ← (1..=3).domain().fresh("x")  ⇒  registry_cases(&x) = [1, 2, 3]
/// ```
pub(crate) fn registry_cases<T: Sort>(x: &Term<T>) -> Vec<T> {
    registry::elems::<T>(&Dynamic::from_ast(x.ast())).unwrap_or_else(|| {
        panic!("`{x}` has no list of elements (it was not created from a finite domain), so it cannot be split into cases")
    })
}

/// host_cmp(p, q) = Less ⇔ lt(↑p, ↑q)
///
/// A sort with a total order.
///
/// 全順序を持つソート。
///
/// # Examples
/// ```
/// # use z3::ast::Ast;
/// # use z3_toolkit::{Ordered, Sort};
/// let lt = <i64 as Ordered>::lt(&1.lit(), &2.lit());
/// assert_eq!(lt.simplify().as_bool(), Some(true));
/// ```
pub trait Ordered: Sort {
    /// lhs < rhs
    fn lt(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool;
    /// lhs ≤ rhs
    fn le(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool;
    /// Host-side order agreeing with `lt`: lhs < rhs ⇔ lit(lhs) < lit(rhs)
    fn host_cmp(lhs: &Self, rhs: &Self) -> std::cmp::Ordering;
}

/// m ⊨ φ ⇒ m(x): T
///
/// A Z3 expression whose value is a `T`.
///
/// 値が `T` になる Z3 の式。
///
/// # Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let mut s = Solver::new();
/// s.add(x.eq(3));
/// assert_eq!(s.solve()?.get(&x)?, 3);
/// # Ok::<_, Box<dyn std::error::Error>>(())
/// ```
pub struct Term<T: Sort> {
    ast: Rc<T::Ast>,
    _sort: PhantomData<T>,
}

impl<T: Sort> Clone for Term<T> {
    fn clone(&self) -> Self {
        Self {
            ast: Rc::clone(&self.ast),
            _sort: PhantomData,
        }
    }
}

impl<T: Sort> Debug for Term<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&*self.ast, f)
    }
}

impl<T: Sort> Display for Term<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&*self.ast, f)
    }
}

impl<T: Sort> Term<T> {
    /// Wraps a raw Z3 AST.
    ///
    /// 生の Z3 の AST を包む。
    pub fn from_ast(ast: T::Ast) -> Self {
        Self {
            ast: Rc::new(ast),
            _sort: PhantomData,
        }
    }

    /// The raw Z3 AST.
    ///
    /// 生の Z3 の AST。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert_eq!(x.ast().to_string(), "x");
    /// ```
    pub fn ast(&self) -> &T::Ast {
        &self.ast
    }

    /// lit(v) = ↑v
    pub fn lit(value: T) -> Self {
        Term::from_ast(value.lit())
    }

    /// x: T with x ∈ intrinsic(T); for generic test helpers.
    ///
    /// ## Panics
    /// If `T` is not surjective.
    #[doc(hidden)]
    pub fn unbounded(name: &str) -> Self {
        assert!(
            T::whole_type_exact(),
            "`{}` is not surjective, so its whole range cannot be stated; create `{name}` from a finite domain",
            std::any::type_name::<T>()
        );
        let ast = T::new_const(name);
        let membership = T::intrinsic(&ast).unwrap_or_else(|| Bool::from_bool(true));
        registry::declare::<T>(&ast, membership, None);
        Term::from_ast(ast)
    }

    /// x = y
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.eq(3)).holds());
    /// ```
    pub fn eq(&self, rhs: impl IntoTerm<T>) -> Prop {
        let rhs = rhs.into_term();
        Prop::from_ast(Ast::eq(&*self.ast, (*rhs.ast).clone()))
    }

    /// x ≠ y
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.ne(4)).holds());
    /// ```
    pub fn ne(&self, rhs: impl IntoTerm<T>) -> Prop {
        !self.eq(rhs)
    }

    /// by_cases(f) = ite(x = v₁, f(v₁), ite(x = v₂, f(v₂), ... f(vₙ)))
    ///
    /// Lifts a host function by a case split on `x`.
    ///
    /// `x` で場合分けして、ホスト側の関数を持ち上げる。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let p = Bool.domain().fresh("p");
    /// let n = p.by_cases(|v| if v { 1 } else { 0 });
    /// assert!(valid(&p.eq(true), &n.eq(1)).holds());
    /// ```
    ///
    /// ## Panics
    /// If `x` was not created from a finite domain.
    ///
    /// `x` が有限ドメインから作られていないとき。
    pub fn by_cases<R: IntoSym>(&self, f: impl Fn(T) -> R) -> R::Out {
        let mut cases = T::cases(self);
        let last = cases
            .pop()
            .expect("The domain of the case analysis is empty");
        cases.into_iter().rev().fold(f(last).into_sym(), |acc, v| {
            let cond = self.eq(Term::lit(v.clone()));
            R::Out::ite(cond.ast(), &f(v).into_sym(), &acc)
        })
    }
}

impl<T: Ordered> Term<T> {
    /// x < y
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.lt(4)).holds());
    /// ```
    pub fn lt(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::lt(&self.ast, &rhs.into_term().ast))
    }
    /// x ≤ y
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.le(3)).holds());
    /// ```
    pub fn le(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::le(&self.ast, &rhs.into_term().ast))
    }
    /// x > y
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.gt(2)).holds());
    /// ```
    pub fn gt(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::lt(&rhs.into_term().ast, &self.ast))
    }
    /// x ≥ y
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.ge(3)).holds());
    /// ```
    pub fn ge(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::le(&rhs.into_term().ast, &self.ast))
    }
    /// min(x, y) = ite(x ≤ y, x, y)
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.min(5).eq(3)).holds());
    /// ```
    pub fn min(&self, rhs: impl IntoTerm<T>) -> Self {
        let rhs = rhs.into_term();
        self.le(rhs.clone()).ite(self.clone(), rhs)
    }
    /// max(x, y) = ite(x ≥ y, x, y)
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(3), &x.max(5).eq(5)).holds());
    pub fn max(&self, rhs: impl IntoTerm<T>) -> Self {
        let rhs = rhs.into_term();
        self.ge(rhs.clone()).ite(self.clone(), rhs)
    }
}

impl<T: Sort> From<T> for Term<T> {
    fn from(value: T) -> Self {
        Term::lit(value)
    }
}

/// into_term(s) = ↑s when ↑v = lit(v), ↑x = x, × = to_q(x) (ℤ ↪ ℚ)
///
/// Values usable as a `Term<T>` operand.
///
/// `Term<T>` の引数として使える値。
///
/// # Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let q: Term<Q> = 3.into_term();
/// assert_eq!(q.to_string(), "3.0");
/// ```
pub trait IntoTerm<T: Sort> {
    fn into_term(self) -> Term<T>;
}
impl<T: Sort> IntoTerm<T> for Term<T> {
    fn into_term(self) -> Term<T> {
        self
    }
}
impl<T: Sort> IntoTerm<T> for &Term<T> {
    fn into_term(self) -> Term<T> {
        self.clone()
    }
}
