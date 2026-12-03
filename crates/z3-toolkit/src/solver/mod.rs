mod check;
mod failure;
mod label;
mod model;

use std::collections::HashSet;

use z3::ast::{Bool, Dynamic};

pub use check::{Check, equiv, valid};
pub use failure::Failure;
pub use label::{Core, Label, Tag};
pub use model::{Model, differs};

use crate::{Prop, Symbolic, Term, term::registry};

pub trait Assertion {
    fn assert_into(self, solver: &mut Solver);
}

impl Assertion for Prop {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(self.ast().clone(), self.label_tag().cloned());
    }
}
impl Assertion for &Prop {
    fn assert_into(self, solver: &mut Solver) {
        self.clone().assert_into(solver);
    }
}
impl Assertion for Term<bool> {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(self.ast().clone(), None);
    }
}
impl Assertion for bool {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(Bool::from_bool(self), None);
    }
}

pub struct Solver {
    inner: z3::Solver,
    vars: HashSet<Dynamic>,
    tracked: Vec<(Bool, Tag)>,
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver {
    pub fn new() -> Self {
        Self {
            inner: z3::Solver::new(),
            vars: HashSet::new(),
            tracked: Vec::new(),
        }
    }

    pub fn add(&mut self, assertion: impl Assertion) {
        assertion.assert_into(self);
    }

    fn add_bool(&mut self, ast: Bool, tag: Option<Tag>) {
        for range in self.background(&ast) {
            self.inner.assert(&range);
        }
        match tag {
            Some(tag) => {
                // 名前はラベルから作らない(同じ命題を別のソルバーに入れてもぶつからない)
                let tracker = Bool::fresh_const("label");
                self.inner.assert_and_track(ast, &tracker);
                self.tracked.push((tracker, tag));
            }
            None => self.inner.assert(&ast),
        }
    }

    fn background(&mut self, ast: &Bool) -> Vec<Bool> {
        self.close(registry::consts(ast))
    }

    fn close(&mut self, seeds: Vec<Dynamic>) -> Vec<Bool> {
        let mut out = Vec::new();
        let mut work = seeds;
        while let Some(var) = work.pop() {
            if !self.vars.insert(var.clone()) {
                continue;
            }
            if let Some(range) = registry::membership(&var)
                && range.as_bool() != Some(true)
            {
                work.extend(registry::consts(&range));
                out.push(range);
            }
        }
        out
    }

    fn core(&self) -> Core {
        let core = self.inner.get_unsat_core();
        let tags = self
            .tracked
            .iter()
            .filter(|(tracker, _)| core.iter().any(|c| c.ast_eq(tracker)))
            .map(|(_, tag)| tag.clone())
            .collect();
        Core::new(tags)
    }

    pub fn solve(&mut self) -> Result<Model, Failure> {
        use z3::SatResult::*;
        match self.inner.check() {
            Sat => {
                let model = self
                    .inner
                    .get_model()
                    .ok_or_else(|| Failure::Unknown("There is no model".into()))?;
                Ok(Model::new(model))
            }
            Unsat => Err(Failure::Unsat(self.core())),
            Unknown => Err(Failure::Unknown(
                self.inner.get_reason_unknown().unwrap_or_default(),
            )),
        }
    }

    pub fn solve_all(self) -> SolveAll {
        SolveAll {
            solver: self,
            over: None,
            done: false,
        }
    }

    pub fn to_smt2(&self) -> String {
        self.inner.to_smt2()
    }
}

pub struct SolveAll {
    solver: Solver,
    over: Option<Vec<Dynamic>>,
    done: bool,
}

impl SolveAll {
    pub fn over<S: Symbolic>(mut self, value: &S) -> SolveAll {
        let mut atoms = Vec::new();
        value.atoms(&mut atoms);
        self.over = Some(atoms.clone());
        let seeds = atoms.iter().flat_map(registry::consts).collect();
        for range in self.solver.close(seeds) {
            self.solver.inner.assert(&range);
        }
        self
    }
}

impl Iterator for SolveAll {
    type Item = Result<Model, Failure>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        match self.solver.solve() {
            Ok(model) => {
                let atoms = match &self.over {
                    Some(atoms) => atoms.clone(),
                    None => self.solver.vars.iter().cloned().collect(),
                };
                let block = differs(&model, &DynAtoms(atoms));
                self.solver.inner.assert(block.ast());
                Some(Ok(model))
            }
            Err(Failure::Unsat(_)) => {
                self.done = true;
                None
            }
            Err(err) => {
                self.done = true;
                Some(Err(err))
            }
        }
    }
}

#[derive(Clone)]
struct DynAtoms(Vec<Dynamic>);

impl Symbolic for DynAtoms {
    type Value = ();

    fn ite(_: &Bool, on_true: &Self, _: &Self) -> Self {
        on_true.clone()
    }
    fn sym_eq(&self, _: &Self) -> Prop {
        unreachable!()
    }
    fn read(&self, _: &z3::Model) -> Result<Self::Value, crate::TermError> {
        Ok(())
    }
    fn atoms(&self, out: &mut Vec<Dynamic>) {
        out.extend(self.0.iter().cloned());
    }
}
