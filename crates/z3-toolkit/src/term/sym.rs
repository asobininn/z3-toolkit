use z3::ast::{Bool, Dynamic};

use crate::{Encodable, Prop, Q, Sort, Term, TermError, term::registry};

/// Symbolic = `Term<T>` | `Prop` | Sᴺ | `Vec<S>` | S₁ × ... × Sₖ
///
/// Symbolic values that a model can read back.
///
/// モデルから読み戻せる記号の値。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// assert!(valid(&x.eq(3), &x.sym_eq(&Term::lit(3))).holds());
/// ```
pub trait Symbolic: Clone {
    type Value;

    /// ite(c, p, q), componentwise
    ///
    /// ## Panics
    /// If two `Vec`s differ in length.
    ///
    /// 長さの違う `Vec` どうしのとき。
    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self;
    /// p = q, componentwise; ⇔ for `Prop`
    fn sym_eq(&self, rhs: &Self) -> Prop;
    /// x ↦ m(x)
    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError>;
    /// The atoms, left to right.
    ///
    /// 原子を左から順に。
    fn atoms(&self, out: &mut Vec<Dynamic>);
}
impl<T: Sort> Symbolic for Term<T> {
    type Value = T;

    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
        Term::from_ast(cond.ite(on_true.ast(), on_false.ast()))
    }

    fn sym_eq(&self, rhs: &Self) -> Prop {
        self.eq(rhs)
    }

    /// m(x), checked against x ∈ D
    ///
    /// ## Errors
    /// [`TermError::OutOfDomain`] if m(x) ∉ D.
    ///
    /// m(x) ∉ D のとき [`TermError::OutOfDomain`]。
    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        let ast = self.ast();
        let value = model
            .eval(ast, true)
            .ok_or_else(|| TermError::Undetermined(ast.to_string()))?;
        let value = T::read_ast(&value)?;
        // どの制約にも出てこない変数の所属をチェック
        if let Some(membership) = registry::membership(&Dynamic::from_ast(ast))
            && model.eval(&membership, true).and_then(|b| b.as_bool()) == Some(false)
        {
            return Err(TermError::OutOfDomain(format!("{ast} = {value:?}")));
        }
        Ok(value)
    }

    fn atoms(&self, out: &mut Vec<Dynamic>) {
        out.push(Dynamic::from_ast(self.ast()));
    }
}
impl Symbolic for Prop {
    type Value = bool;

    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
        Prop::from_ast(cond.ite(on_true.ast(), on_false.ast()))
    }

    /// |p| ≠ |q| ⇒ ⊥
    fn sym_eq(&self, rhs: &Self) -> Prop {
        self.iff(rhs)
    }

    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        let ast = self.ast();
        let value = model
            .eval(ast, true)
            .ok_or_else(|| TermError::Undetermined(ast.to_string()))?;
        bool::read_ast(&value)
    }

    fn atoms(&self, out: &mut Vec<Dynamic>) {
        out.push(Dynamic::from_ast(self.ast()));
    }
}
impl<S: Symbolic, const N: usize> Symbolic for [S; N] {
    type Value = [S::Value; N];

    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
        std::array::from_fn(|i| S::ite(cond, &on_true[i], &on_false[i]))
    }

    fn sym_eq(&self, rhs: &Self) -> Prop {
        Prop::all(self.iter().zip(rhs).map(|(lhs, rhs)| lhs.sym_eq(rhs)))
    }

    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        let values = self
            .iter()
            .map(|s| s.read(model))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(values.try_into().unwrap_or_else(|_| unreachable!()))
    }

    fn atoms(&self, out: &mut Vec<Dynamic>) {
        self.iter().for_each(|s| s.atoms(out));
    }
}
impl<S: Symbolic> Symbolic for Vec<S> {
    type Value = Vec<S::Value>;

    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
        assert_eq!(
            on_true.len(),
            on_false.len(),
            "Vec elements of different lengths cannot be categorized by case"
        );
        on_true
            .iter()
            .zip(on_false)
            .map(|(t, f)| S::ite(cond, t, f))
            .collect()
    }

    fn sym_eq(&self, rhs: &Self) -> Prop {
        if self.len() != rhs.len() {
            return Prop::from(false);
        }
        Prop::all(self.iter().zip(rhs).map(|(lhs, rhs)| lhs.sym_eq(rhs)))
    }

    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        self.iter().map(|s| s.read(model)).collect()
    }

    fn atoms(&self, out: &mut Vec<Dynamic>) {
        self.iter().for_each(|s| s.atoms(out));
    }
}

macro_rules! tuple_symbolic {
    ($($S:ident $i:tt),+) => {
        impl<$($S: Symbolic),+> Symbolic for ($($S,)+) {
            type Value = ($($S::Value,)+);

            fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
                ($($S::ite(cond, &on_true.$i, &on_false.$i),)+)
            }

            fn sym_eq(&self, rhs: &Self) -> Prop {
                Prop::all([$(self.$i.sym_eq(&rhs.$i)),+])
            }

            fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
                Ok(($(self.$i.read(model)?,)+))
            }

            fn atoms(&self, out: &mut Vec<Dynamic>) {
                $(self.$i.atoms(out);)+
            }
        }

        impl<$($S: IntoSym),+> IntoSym for ($($S,)+) {
            type Out = ($($S::Out,)+);
            fn into_sym(self) -> Self::Out {
                ($(self.$i.into_sym(),)+)
            }
        }
    };
}

tuple_symbolic!(A 0, B 1);
tuple_symbolic!(A 0, B 1, C 2);
tuple_symbolic!(A 0, B 1, C 2, D 3);

/// into_sym(s) = ↑s, componentwise; `bool` ↦ `Prop`
///
/// Values liftable to a symbolic value.
///
/// 記号の値に持ち上げられる値。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let [_, y] = [1, 2].into_sym();
/// assert_eq!(y.to_string(), "2");
/// ```
pub trait IntoSym {
    type Out: Symbolic;

    fn into_sym(self) -> Self::Out;
}

impl<T: Sort> IntoSym for Term<T> {
    type Out = Term<T>;
    fn into_sym(self) -> Self::Out {
        self
    }
}
impl IntoSym for Prop {
    type Out = Prop;
    fn into_sym(self) -> Self::Out {
        self
    }
}
impl IntoSym for bool {
    type Out = Prop;
    fn into_sym(self) -> Self::Out {
        Prop::from(self)
    }
}
impl IntoSym for i64 {
    type Out = Term<i64>;
    fn into_sym(self) -> Self::Out {
        Term::lit(self)
    }
}
impl IntoSym for Q {
    type Out = Term<Q>;
    fn into_sym(self) -> Self::Out {
        Term::lit(self)
    }
}
impl<E: Encodable> IntoSym for E {
    type Out = Term<E>;
    fn into_sym(self) -> Self::Out {
        Term::lit(self)
    }
}
impl<S: IntoSym, const N: usize> IntoSym for [S; N] {
    type Out = [S::Out; N];
    fn into_sym(self) -> Self::Out {
        self.map(IntoSym::into_sym)
    }
}
