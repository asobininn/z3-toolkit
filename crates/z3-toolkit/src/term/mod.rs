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

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TermError {
    Undetermined(String),
    Overflow(String),
    Irrational(String),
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

pub trait Sort: Clone + Debug + 'static {
    type Ast: Ast + Clone + Debug + Display;

    fn new_const(name: &str) -> Self::Ast;
    fn lit(&self) -> Self::Ast;
    fn read_ast(ast: &Self::Ast) -> Result<Self, TermError>;

    fn intrinsic(_x: &Self::Ast) -> Option<Bool> {
        None
    }

    fn contains_elems(x: &Term<Self>, elems: &[Self]) -> Prop {
        Prop::any(elems.iter().map(|e| x.eq(Term::lit(e.clone()))))
    }

    fn cases(x: &Term<Self>) -> Vec<Self> {
        registry_cases(x)
    }

    #[doc(hidden)]
    fn whole_type_exact() -> bool {
        true
    }
}

pub(crate) fn registry_cases<T: Sort>(x: &Term<T>) -> Vec<T> {
    registry::elems::<T>(&Dynamic::from_ast(x.ast())).unwrap_or_else(|| {
        panic!("`{x}` has no list of elements (it was not created from a finite domain), so it cannot be split into cases")
    })
}

pub trait Ordered: Sort {
    fn lt(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool;
    fn le(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool;
    /// Host-side order agreeing with `lt`: lhs < rhs ⇔ lit(lhs) < lit(rhs)
    fn host_cmp(lhs: &Self, rhs: &Self) -> std::cmp::Ordering;
}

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
    pub fn from_ast(ast: T::Ast) -> Self {
        Self {
            ast: Rc::new(ast),
            _sort: PhantomData,
        }
    }

    pub fn ast(&self) -> &T::Ast {
        &self.ast
    }

    pub fn lit(value: T) -> Self {
        Term::from_ast(value.lit())
    }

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

    pub fn eq(&self, rhs: impl IntoTerm<T>) -> Prop {
        let rhs = rhs.into_term();
        Prop::from_ast(Ast::eq(&*self.ast, (*rhs.ast).clone()))
    }

    pub fn ne(&self, rhs: impl IntoTerm<T>) -> Prop {
        !self.eq(rhs)
    }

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
    pub fn lt(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::lt(&self.ast, &rhs.into_term().ast))
    }
    pub fn le(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::le(&self.ast, &rhs.into_term().ast))
    }
    pub fn gt(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::lt(&rhs.into_term().ast, &self.ast))
    }
    pub fn ge(&self, rhs: impl IntoTerm<T>) -> Prop {
        Prop::from_ast(T::le(&rhs.into_term().ast, &self.ast))
    }
    // min(x, y) = ite(x ≤ y, x, y)
    pub fn min(&self, rhs: impl IntoTerm<T>) -> Self {
        let rhs = rhs.into_term();
        self.le(rhs.clone()).ite(self.clone(), rhs)
    }
    // max(x, y) = ite(x ≥ y, x, y)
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
