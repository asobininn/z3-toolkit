use std::{any::Any, fmt::Debug, sync::Arc};

use z3::ast::Bool;

#[derive(Default)]
pub(crate) struct Labels {
    tracked: Vec<(Bool, Tag)>,
}
impl Labels {
    pub(crate) fn tracker(&mut self, tag: Tag) -> Bool {
        let tracker = Bool::fresh_const("label");
        self.tracked.push((tracker.clone(), tag));
        tracker
    }

    pub(crate) fn core(&self, core: &[Bool]) -> Core {
        let tags = self
            .tracked
            .iter()
            .filter(|(tracker, _)| core.iter().any(|c| c.ast_eq(tracker)))
            .map(|(_, tag)| tag.clone())
            .collect();
        Core::new(tags)
    }
}

/// A label for unsat cores; `&'static str` and enums are typical.
///
/// unsat core 用のラベル。`&'static str` や enum がよく使われる。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let p = Prop::from(true).label("p");
/// assert!(p.label_tag().is_some());
/// ```
pub trait Label: Copy + Debug + PartialEq + 'static {}

impl<T: Copy + Debug + PartialEq + 'static> Label for T {}

trait DynLabel: Debug {
    fn as_any(&self) -> &dyn Any;
}

impl<L: Label> DynLabel for L {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A label with its type erased.
///
/// 型を消したラベル。
#[derive(Clone)]
pub struct Tag(Arc<dyn DynLabel>);

impl Tag {
    pub fn new<L: Label>(label: L) -> Tag {
        Self(Arc::new(label))
    }

    /// `Some(label)` if it is an `L`
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::Tag;
    /// let tag = Tag::new("p");
    /// assert_eq!(tag.get::<&str>(), Some("p"));
    /// assert_eq!(tag.get::<i32>(), None);
    /// ```
    pub fn get<L: Label>(&self) -> Option<L> {
        self.0.as_any().downcast_ref::<L>().copied()
    }
}

impl Debug for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&*self.0, f)
    }
}

/// ⋀_{p ∈ core} p ⊨ ⊥, not necessarily minimal
///
/// The labeled assertions in an unsat core.
///
/// unsat core に含まれる、ラベル付きの制約。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let mut s = Solver::new();
/// s.add(x.gt(3).label("big"));
/// s.add(x.lt(2).label("small"));
/// let Err(Failure::Unsat(core)) = s.solve() else { panic!() };
/// assert!(core.of::<&str>().contains(&"big"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct Core {
    tags: Vec<Tag>,
}

impl Core {
    pub fn new(tags: Vec<Tag>) -> Self {
        Self { tags }
    }

    /// The labels of type `L`.
    ///
    /// 型が `L` のラベル。
    pub fn of<L: Label>(&self) -> Vec<L> {
        self.tags.iter().filter_map(Tag::get).collect()
    }

    /// All the labels.
    ///
    /// 全てのラベル。
    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
}
