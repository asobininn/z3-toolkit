use std::{
    fmt::{Debug, Display},
    rc::Rc,
};

use z3::ast::Bool;

use crate::{
    Label, Tag,
    term::{IntoSym, Symbolic, Term},
};

/// A proposition, with an optional label for unsat cores.
///
/// 命題。unsat core 用のラベルを任意で1つ持つ。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let p = x.gt(0) & x.lt(2);
/// assert!(valid(&p, &x.eq(1)).holds());
/// ```
#[derive(Clone)]
pub struct Prop {
    ast: Rc<Bool>,
    label: Option<Tag>,
}

impl Debug for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.label {
            Some(tag) => write!(f, "{tag:?}: {}", self.ast),
            None => Display::fmt(&*self.ast, f),
        }
    }
}

impl Display for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&*self.ast, f)
    }
}

impl Prop {
    /// Wraps a raw Z3 `Bool`.
    ///
    /// 生の Z3 の `Bool` を包む。
    pub fn from_ast(ast: Bool) -> Self {
        Self {
            ast: Rc::new(ast),
            label: None,
        }
    }

    /// The raw Z3 `Bool`.
    ///
    /// 生の Z3 の `Bool`。
    pub fn ast(&self) -> &Bool {
        &self.ast
    }

    /// The label, if any.
    ///
    /// ラベル（あれば）。
    pub fn label_tag(&self) -> Option<&Tag> {
        self.label.as_ref()
    }

    /// ⋀ pᵢ, where ⋀ ∅ = ⊤
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&Prop::all([x.ge(1), x.le(1)]), &x.eq(1)).holds());
    /// ```
    pub fn all(props: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        let asts: Vec<Bool> = props.into_iter().map(|p| (*p.into().ast).clone()).collect();
        Prop::from_ast(Bool::and(&asts))
    }

    /// ⋁ pᵢ, where ⋁ ∅ = ⊥
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// assert!(valid(&x.eq(1), &Prop::any([x.eq(1), x.eq(2)])).holds());
    /// ```
    pub fn any(props: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        let asts: Vec<Bool> = props.into_iter().map(|p| (*p.into().ast).clone()).collect();
        Prop::from_ast(Bool::or(&asts))
    }

    /// p ∧ q
    pub fn and(&self, rhs: impl Into<Self>) -> Self {
        Prop::all([self.clone(), rhs.into()])
    }

    /// p ∨ q
    pub fn or(&self, rhs: impl Into<Self>) -> Self {
        Prop::any([self.clone(), rhs.into()])
    }

    /// p → q
    pub fn implies(&self, rhs: impl Into<Self>) -> Self {
        Prop::from_ast(self.ast.implies(&*rhs.into().ast))
    }

    /// p ↔ q
    pub fn iff(&self, rhs: impl Into<Self>) -> Self {
        Self::from_ast(self.ast.iff(&*rhs.into().ast))
    }

    /// ite(p, s, t)
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// let sign = x.ge(0).ite(1, -1);
    /// assert!(valid(&x.eq(-5), &sign.eq(-1)).holds());
    /// ```
    pub fn ite<S: Symbolic>(
        &self,
        on_true: impl IntoSym<Out = S>,
        on_false: impl IntoSym<Out = S>,
    ) -> S {
        S::ite(&self.ast, &on_true.into_sym(), &on_false.into_sym())
    }

    /// Attaches a label for unsat cores.
    ///
    /// unsat core 用のラベルを付ける。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let p = Prop::from(true).label("p");
    /// assert_eq!(p.label_tag().and_then(|t| t.get()), Some("p"));
    /// ```
    ///
    /// ## Panics
    /// If `self` already has a label.
    ///
    /// すでにラベルがあるとき。
    pub fn label<L: Label>(self, label: L) -> Self {
        assert!(
            self.label.is_none(),
            "Only one label: {self:?} with {label:?}"
        );
        Self {
            ast: self.ast,
            label: Some(Tag::new(label)),
        }
    }
}

impl From<bool> for Prop {
    fn from(value: bool) -> Self {
        Prop::from_ast(Bool::from_bool(value))
    }
}
impl From<Term<bool>> for Prop {
    fn from(value: Term<bool>) -> Self {
        Prop {
            ast: value.ast,
            label: None,
        }
    }
}
impl From<&Prop> for Prop {
    fn from(value: &Prop) -> Self {
        value.clone()
    }
}
impl From<Bool> for Prop {
    fn from(value: Bool) -> Self {
        Prop {
            ast: value.into(),
            label: None,
        }
    }
}

impl std::ops::Not for Prop {
    type Output = Self;
    fn not(self) -> Self::Output {
        Self::from_ast(Bool::not(&self.ast))
    }
}

impl<R: Into<Prop>> std::ops::BitAnd<R> for Prop {
    type Output = Self;
    fn bitand(self, rhs: R) -> Self::Output {
        self.and(rhs)
    }
}

impl<R: Into<Prop>> std::ops::BitOr<R> for Prop {
    type Output = Self;
    fn bitor(self, rhs: R) -> Self::Output {
        self.or(rhs)
    }
}

impl<R: Into<Prop>> std::ops::BitXor<R> for Prop {
    type Output = Self;
    fn bitxor(self, rhs: R) -> Self::Output {
        Prop::from_ast(self.ast.xor(&*rhs.into().ast))
    }
}
