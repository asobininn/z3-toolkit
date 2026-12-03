use std::{array::from_fn, fmt::Debug};

use z3::ast::{Ast, Bool};

use crate::{Prop, Sort, Symbolic, Term, term::registry};

/// Sym(atom) = Term(atom)
/// Sym(A × B) = Sym(A) × Sym(B)
/// Sym(Tᴺ) = Sym(T)ᴺ
pub type Sym<T> = <T as Shape>::Sym;

/// Types usable as domain elements
pub trait Shape: Clone + PartialEq + Debug + 'static {
    type Sym: Symbolic;
    type Columns: Clone;

    fn lit(&self) -> Self::Sym;
    fn arity() -> usize;
    fn new_sym(names: &[&str]) -> Self::Sym;
    fn columns(elems: &[Self]) -> Self::Columns;
    fn declare(sym: &Self::Sym, membership: &Bool, columns: Option<&Self::Columns>);

    fn contains_elems(x: &Self::Sym, elems: &[Self]) -> Prop {
        Prop::any(elems.iter().map(|e| x.sym_eq(&e.lit())))
    }

    fn all_different(xs: &[Self::Sym]) -> Prop {
        let mut props = Vec::new();
        for (i, lhs) in xs.iter().enumerate() {
            for rhs in &xs[i + 1..] {
                props.push(!lhs.sym_eq(rhs));
            }
        }
        Prop::all(props)
    }
}

impl<T: Sort + PartialEq> Shape for T {
    type Sym = Term<T>;
    type Columns = Vec<T>;

    fn lit(&self) -> Self::Sym {
        Term::lit(self.clone())
    }
    fn arity() -> usize {
        1
    }
    fn new_sym(names: &[&str]) -> Self::Sym {
        Term::from_ast(T::new_const(names[0]))
    }
    fn columns(elems: &[Self]) -> Self::Columns {
        elems.iter().fold(Vec::new(), |mut unique, e| {
            if !unique.contains(e) {
                unique.push(e.clone());
            }
            unique
        })
    }
    fn declare(sym: &Self::Sym, membership: &Bool, columns: Option<&Self::Columns>) {
        let range = match T::intrinsic(sym.ast()) {
            Some(intrinsic) => Bool::and(&[&intrinsic, membership]),
            None => membership.clone(),
        };
        registry::declare::<T>(sym.ast(), range.simplify(), columns.cloned());
    }
    fn contains_elems(x: &Self::Sym, elems: &[Self]) -> Prop {
        T::contains_elems(x, elems)
    }
    fn all_different(xs: &[Self::Sym]) -> Prop {
        let asts: Vec<&T::Ast> = xs.iter().map(Term::ast).collect();
        Prop::from_ast(<T::Ast as Ast>::distinct(&asts))
    }
}
impl<T: Shape, const N: usize> Shape for [T; N] {
    type Sym = [T::Sym; N];
    type Columns = [T::Columns; N];

    fn lit(&self) -> Self::Sym {
        from_fn(|i| self[i].lit())
    }
    fn arity() -> usize {
        N * T::arity()
    }
    fn new_sym(names: &[&str]) -> Self::Sym {
        from_fn(|i| T::new_sym(&names[i * T::arity()..(i + 1) * T::arity()]))
    }
    fn columns(elems: &[Self]) -> Self::Columns {
        from_fn(|i| T::columns(&elems.iter().map(|e| e[i].clone()).collect::<Vec<T>>()))
    }
    fn declare(sym: &Self::Sym, membership: &Bool, columns: Option<&Self::Columns>) {
        for (i, s) in sym.iter().enumerate() {
            T::declare(s, membership, columns.map(|c| &c[i]));
        }
    }
}

macro_rules! tuple_shape {
    ($($S:ident $i:tt),+) => {
        impl<$($S: Shape),+> Shape for ($($S,)+) {
            type Sym = ($($S::Sym,)+);
            type Columns = ($($S::Columns,)+);

            fn lit(&self) -> Self::Sym {
                ($(self.$i.lit(),)+)
            }
            fn arity() -> usize {
                0 $(+ $S::arity())+
            }
            #[allow(unused_assignments)]
            fn new_sym(names: &[&str]) -> Self::Sym {
                let mut rest = names;
                ($({
                    let (head, tail) = rest.split_at($S::arity());
                    rest = tail;
                    $S::new_sym(head)
                },)+)
            }
            fn columns(elems: &[Self]) -> Self::Columns {
                ($($S::columns(&elems.iter().map(|e| e.$i.clone()).collect::<Vec<_>>()),)+)
            }
            fn declare(sym: &Self::Sym, membership: &Bool, columns: Option<&Self::Columns>) {
                $($S::declare(&sym.$i, membership, columns.map(|c| &c.$i));)+
            }
        }
    };
}
tuple_shape!(A 0, B 1);
tuple_shape!(A 0, B 1, C 2);
