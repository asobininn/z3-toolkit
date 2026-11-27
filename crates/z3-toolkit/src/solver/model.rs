use std::fmt::{Debug, Display};

use z3::ast::Dynamic;

pub struct Model {
    inner: z3::Model,
}

impl Model {
    pub fn new(inner: z3::Model) -> Model {
        Model { inner }
    }

    pub fn eval(&self, ast: &Dynamic) -> Option<Dynamic> {
        self.inner.eval(ast, true)
    }
}

impl Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.inner, f)
    }
}
