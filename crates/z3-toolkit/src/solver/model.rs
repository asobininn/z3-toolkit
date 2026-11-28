use std::fmt::{Debug, Display};

use z3::ast::{Bool, Dynamic};

use crate::{Prop, TermError, term::Symbolic};

pub struct Model {
    inner: z3::Model,
}

impl Model {
    pub fn new(inner: z3::Model) -> Model {
        Model { inner }
    }

    pub fn get<S: Symbolic>(&self, value: &S) -> Result<S::Value, TermError> {
        value.read(&self.inner)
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

/// Some component differs from the model: ⋁ᵢ xᵢ ≠ m(xᵢ)
pub fn differs<S: Symbolic>(model: &Model, value: &S) -> Prop {
    let mut atoms = Vec::new();
    value.atoms(&mut atoms);
    Prop::any(atoms.iter().filter_map(|atom| {
        let v = model.eval(atom)?;
        Some(Prop::from_ast(Bool::not(&atom.eq(v))))
    }))
}
