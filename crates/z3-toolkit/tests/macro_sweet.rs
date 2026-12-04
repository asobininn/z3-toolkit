use z3_toolkit::prelude::*;

#[test]
fn base() {
    let x = Int.domain().fresh("x");
    prop!(x.eq(1));
}