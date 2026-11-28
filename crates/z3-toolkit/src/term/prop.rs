use std::{
    fmt::{Debug, Display},
    rc::Rc,
};

use z3::ast::Bool;

use crate::term::{IntoSym, Symbolic, Term};

#[derive(Clone)]
pub struct Prop {
    ast: Rc<Bool>,
}

impl Debug for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&*self.ast, f)
    }
}

impl Display for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&*self.ast, f)
    }
}

impl Prop {
    pub fn from_ast(ast: Bool) -> Self {
        Self { ast: Rc::new(ast) }
    }

    pub fn ast(&self) -> &Bool {
        &self.ast
    }

    pub fn all(props: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        let asts: Vec<Bool> = props.into_iter().map(|p| (*p.into().ast).clone()).collect();
        Prop::from_ast(Bool::and(&asts))
    }

    pub fn any(props: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        let asts: Vec<Bool> = props.into_iter().map(|p| (*p.into().ast).clone()).collect();
        Prop::from_ast(Bool::or(&asts))
    }

    pub fn and(&self, rhs: impl Into<Self>) -> Self {
        Prop::all([self.clone(), rhs.into()])
    }

    pub fn or(&self, rhs: impl Into<Self>) -> Self {
        Prop::any([self.clone(), rhs.into()])
    }

    pub fn implies(&self, rhs: impl Into<Self>) -> Self {
        Prop::from_ast(self.ast.implies(&*rhs.into().ast))
    }

    pub fn iff(&self, rhs: impl Into<Self>) -> Self {
        Self::from_ast(self.ast.iff(&*rhs.into().ast))
    }

    pub fn ite<S: Symbolic>(
        &self,
        on_true: impl IntoSym<Out = S>,
        on_false: impl IntoSym<Out = S>,
    ) -> S {
        S::ite(&self.ast, &on_true.into_sym(), &on_false.into_sym())
    }
}

impl From<bool> for Prop {
    fn from(value: bool) -> Self {
        Prop::from_ast(Bool::from_bool(value))
    }
}

impl From<Term<bool>> for Prop {
    fn from(value: Term<bool>) -> Self {
        Prop { ast: value.ast }
    }
}

impl From<&Prop> for Prop {
    fn from(value: &Prop) -> Self {
        value.clone()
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
