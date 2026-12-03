use std::{
    any::{Any, type_name},
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
};

use z3::{
    DeclKind,
    ast::{Ast, Bool, Dynamic},
};

struct Entry {
    rust_type: &'static str,
    membership: Bool,
    elems: Option<Rc<dyn Any>>,
}

thread_local! {
    static TABLE: RefCell<HashMap<Dynamic, Entry>> = RefCell::new(HashMap::new());
}

pub fn is_var(ast: &impl Ast) -> bool {
    ast.is_const() && ast.decl().kind() == DeclKind::Uninterpreted
}

pub(crate) fn declare<T: Clone + 'static>(var: &impl Ast, membership: Bool, elems: Option<Vec<T>>) {
    assert!(
        is_var(var),
        "`{var:?}` is not a variable (an uninterpreted constant)"
    );
    let key = Dynamic::from_ast(var);
    let name = var.decl().name();
    TABLE.with_borrow_mut(|table| match table.get(&key) {
        Some(entry) => {
            assert!(
                entry.rust_type == type_name::<T>(),
                "The variable `{name}` has already been declared with a different type ({})",
                entry.rust_type
            );
            assert!(
                entry.membership.ast_eq(&membership),
                "The variable `{name}` has already been declared with a different domain: {} and {}",
                entry.membership,
                membership
            );
        }
        None => {
            let elems = elems.map(|v| Rc::new(v) as Rc<dyn Any>);
            let rust_type = type_name::<T>();
            table.insert(
                key,
                Entry {
                    rust_type,
                    membership,
                    elems,
                },
            );
        }
    });
}

pub(crate) fn membership(var: &Dynamic) -> Option<Bool> {
    TABLE.with_borrow(|table| table.get(var).map(|e| e.membership.clone()))
}

pub(crate) fn elems<T: Clone + 'static>(var: &Dynamic) -> Option<Vec<T>> {
    TABLE.with_borrow(|table| {
        let any = table.get(var)?.elems.clone()?;
        any.downcast_ref::<Vec<T>>().cloned()
    })
}

pub(crate) fn consts(root: &impl Ast) -> Vec<Dynamic> {
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![Dynamic::from_ast(root)];
    let mut out = Vec::new();
    while let Some(node) = stack.pop() {
        if !seen.insert(node.clone()) {
            continue;
        }
        if is_var(&node) {
            out.push(node);
        } else if node.is_app() {
            stack.extend(node.children());
        }
    }
    out
}
