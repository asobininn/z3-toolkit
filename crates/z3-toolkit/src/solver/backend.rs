use z3::ast::Bool;
use z3::{Model, SatResult};

mod sealed {
    pub trait Sealed {}
    impl Sealed for z3::Solver {}
    impl Sealed for z3::Optimize {}
}

/// `z3::Solver` or `z3::Optimize`
///
/// The engine inside `Solver<B>`; sealed.
///
/// `Solver<B>` の中身。外からは実装できない。
#[doc(hidden)]
pub trait Backend: sealed::Sealed {
    fn create() -> Self;
    fn assert(&self, ast: &Bool);
    fn assert_and_track(&self, ast: &Bool, tag: &Bool);
    fn check(&self) -> SatResult;
    fn model(&self) -> Option<Model>;
    fn unsat_core(&self) -> Vec<Bool>;
    fn reason_unknown(&self) -> Option<String>;
}

impl Backend for z3::Solver {
    fn create() -> Self {
        z3::Solver::new()
    }
    fn assert(&self, ast: &Bool) {
        z3::Solver::assert(self, ast);
    }
    fn assert_and_track(&self, ast: &Bool, tag: &Bool) {
        z3::Solver::assert_and_track(self, ast.clone(), tag);
    }
    fn check(&self) -> SatResult {
        z3::Solver::check(self)
    }
    fn model(&self) -> Option<Model> {
        self.get_model()
    }
    fn unsat_core(&self) -> Vec<Bool> {
        self.get_unsat_core()
    }
    fn reason_unknown(&self) -> Option<String> {
        self.get_reason_unknown()
    }
}

impl Backend for z3::Optimize {
    fn create() -> Self {
        z3::Optimize::new()
    }
    fn assert(&self, ast: &Bool) {
        z3::Optimize::assert(self, ast);
    }
    fn assert_and_track(&self, ast: &Bool, tag: &Bool) {
        z3::Optimize::assert_and_track(self, ast, tag);
    }
    fn check(&self) -> SatResult {
        z3::Optimize::check(self, &[])
    }
    fn model(&self) -> Option<Model> {
        self.get_model()
    }
    fn unsat_core(&self) -> Vec<Bool> {
        self.get_unsat_core()
    }
    fn reason_unknown(&self) -> Option<String> {
        self.get_reason_unknown()
    }
}
