use std::ops::{Range, RangeInclusive};

use crate::{
    Bool, Dom, Int, IntoDomain, Nat, Rat, Shape,
    domain::{Elems, Interval},
};

impl IntoDomain for RangeInclusive<i64> {
    type Domain = Dom<Interval>;
    fn domain(self) -> Self::Domain {
        Dom::new(Interval {
            lo: *self.start(),
            hi: *self.end(),
        })
    }
}
impl IntoDomain for &RangeInclusive<i64> {
    type Domain = Dom<Interval>;
    fn domain(self) -> Self::Domain {
        self.clone().domain()
    }
}

impl IntoDomain for Range<i64> {
    type Domain = Dom<Interval>;
    fn domain(self) -> Self::Domain {
        Dom::new(Interval {
            lo: self.start,
            hi: self.end - 1,
        })
    }
}
impl IntoDomain for &Range<i64> {
    type Domain = Dom<Interval>;
    fn domain(self) -> Self::Domain {
        self.clone().domain()
    }
}

impl<T: Shape, const N: usize> IntoDomain for [T; N] {
    type Domain = Dom<Elems<T>>;
    fn domain(self) -> Self::Domain {
        Dom::new(Elems::new(self))
    }
}
impl<T: Shape, const N: usize> IntoDomain for &[T; N] {
    type Domain = Dom<Elems<T>>;
    fn domain(self) -> Self::Domain {
        Dom::new(Elems::new(self.iter().cloned()))
    }
}
impl<T: Shape> IntoDomain for &[T] {
    type Domain = Dom<Elems<T>>;
    fn domain(self) -> Self::Domain {
        Dom::new(Elems::new(self.iter().cloned()))
    }
}
impl<T: Shape> IntoDomain for Vec<T> {
    type Domain = Dom<Elems<T>>;
    fn domain(self) -> Self::Domain {
        Dom::new(Elems::new(self))
    }
}
impl<T: Shape> IntoDomain for &Vec<T> {
    type Domain = Dom<Elems<T>>;
    fn domain(self) -> Self::Domain {
        Dom::new(Elems::new(self.iter().cloned()))
    }
}
impl IntoDomain for Int {
    type Domain = Dom<Int>;
    fn domain(self) -> Self::Domain {
        Dom::new(self)
    }
}
impl IntoDomain for Nat {
    type Domain = Dom<Nat>;
    fn domain(self) -> Self::Domain {
        Dom::new(self)
    }
}
impl IntoDomain for Rat {
    type Domain = Dom<Rat>;
    fn domain(self) -> Self::Domain {
        Dom::new(self)
    }
}
impl IntoDomain for Bool {
    type Domain = Dom<Bool>;
    fn domain(self) -> Self::Domain {
        Dom::new(self)
    }
}
