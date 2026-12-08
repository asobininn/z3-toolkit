use std::fmt::{Debug, Display};

use z3::ast::{Bool, Dynamic};

use crate::{Prop, TermError, term::Symbolic};

/// m ⊨ φ
///
/// A satisfying assignment.
///
/// 制約を満たす割り当て。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let mut s = Solver::new();
/// s.add(x.eq(3));
/// assert_eq!(s.solve()?.get(&x)?, 3);
/// # Ok::<_, Box<dyn std::error::Error>>(())
/// ```
pub struct Model {
    inner: z3::Model,
}

impl Model {
    /// Wraps a raw Z3 model.
    ///
    /// 生の Z3 のモデルを包む。
    pub fn new(inner: z3::Model) -> Model {
        Model { inner }
    }

    /// x ↦ m(x), componentwise
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let [x, y] = (1..=3).domain().increasing::<2>().fresh("x y");
    /// let mut s = Solver::new();
    /// s.add(x.eq(2));
    /// assert_eq!(s.solve()?.get(&[x, y])?, [2, 3]);
    /// # Ok::<_, Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// ## Errors
    /// [`TermError::OutOfDomain`] if m(x) ∉ D. This also happens when `x` never appeared in
    /// anything given to the solver, since its range is added only then.
    ///
    /// m(x) ∉ D のとき [`TermError::OutOfDomain`]。`x` をソルバに渡す式に一度も書いていない
    /// ときにも起こる。範囲はそのとき初めて加わるため。
    ///
    /// Other [`TermError`]s if the value can't be read back.
    ///
    /// 値を読み戻せないときは、ほかの [`TermError`]。
    pub fn get<S: Symbolic>(&self, value: &S) -> Result<S::Value, TermError> {
        value.read(&self.inner)
    }

    /// m(e), with model completion
    ///
    /// Variables the model leaves free get some value.
    ///
    /// モデルが決めていない変数にも何かの値を入れて評価する。
    pub fn eval(&self, ast: &Dynamic) -> Option<Dynamic> {
        self.inner.eval(ast, true)
    }
}

impl Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.inner, f)
    }
}

/// ⋁ᵢ xᵢ ≠ m(xᵢ)
///
/// Some component differs from the model.
///
/// どれかの成分がモデルと違う。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = (1..=3).domain().fresh("x");
/// let mut s = Solver::new();
/// s.add(x.ne(2));
/// let m = s.solve()?;
/// s.add(differs(&m, &x));
/// assert_ne!(s.solve()?.get(&x)?, m.get(&x)?);
/// # Ok::<_, Box<dyn std::error::Error>>(())
/// ```
/// Some component differs from the model: ⋁ᵢ xᵢ ≠ m(xᵢ)
pub fn differs<S: Symbolic>(model: &Model, value: &S) -> Prop {
    let mut atoms = Vec::new();
    value.atoms(&mut atoms);
    Prop::any(atoms.iter().filter_map(|atom| {
        let v = model.eval(atom)?;
        Some(Prop::from_ast(Bool::not(&atom.eq(v))))
    }))
}
