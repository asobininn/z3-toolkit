#[macro_export]
macro_rules! prop {
    ($($tokens:tt)*) => {
        $crate::__private::__prop! { ($crate) $($tokens)* }
    };
}

#[macro_export]
macro_rules! constraints {
    ($($tokens:tt)*) => {
        $crate::__private::__constraints! { ($crate) $($tokens)* }
    };
}
