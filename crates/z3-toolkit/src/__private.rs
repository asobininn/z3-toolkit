#[doc(hidden)]
pub use crate::term::{pair, unpair};
#[doc(hidden)]
pub use z3_toolkit_derive::{__constraints, __prop};

pub trait ToSym {
    fn __sym(&self) -> Self;
}

impl<T: Clone> ToSym for T {
    fn __sym(&self) -> Self {
        self.clone()
    }
}
