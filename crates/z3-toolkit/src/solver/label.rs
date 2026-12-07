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

#[derive(Clone)]
pub struct Tag(Arc<dyn DynLabel>);

impl Tag {
    pub fn new<L: Label>(label: L) -> Tag {
        Self(Arc::new(label))
    }

    pub fn get<L: Label>(&self) -> Option<L> {
        self.0.as_any().downcast_ref::<L>().copied()
    }
}

impl Debug for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&*self.0, f)
    }
}

/// An unsat core: labelled assertions whose conjunction is unsat (not necessarily minimal).
#[derive(Clone, Debug, Default)]
pub struct Core {
    tags: Vec<Tag>,
}

impl Core {
    pub fn new(tags: Vec<Tag>) -> Self {
        Self { tags }
    }

    pub fn of<L: Label>(&self) -> Vec<L> {
        self.tags.iter().filter_map(Tag::get).collect()
    }

    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
}
