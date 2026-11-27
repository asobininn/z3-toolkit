use std::{
    any::{Any, type_name},
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
};

use z3::{
    AstKind,
    ast::{Ast, Bool, Dynamic},
};

// (name, Z3 Sort)
pub(crate) type VarKey = (String, String);

struct Entry {
    rust_type: &'static str,
    membership: Bool,
    elems: Option<Rc<dyn Any>>,
}

thread_local! {
    static TABLE: RefCell<HashMap<VarKey, Entry>> = RefCell::new(HashMap::new());
}

pub(crate) fn key_of(ast: &impl Ast) -> Option<VarKey> {
    if ast.kind() != AstKind::App || !ast.is_const() {
        return None;
    }
    let name = ast.decl().name();
    (name != "true" && name != "false").then(|| (name, ast.get_sort().to_string()))
}

pub(crate) fn declare<T: Clone + 'static>(var: &impl Ast, membership: Bool, elems: Option<Vec<T>>) {
    let key = key_of(var).expect("Only constants can be declared.");
    TABLE.with_borrow_mut(|table| match table.get(&key) {
        Some(entry) => {
            assert!(
                entry.rust_type == type_name::<T>(),
                "The variable `{}` has already been declared with a different type({})",
                key.0,
                entry.rust_type
            );
            assert!(
                entry.membership.ast_eq(&membership),
                "The variable `{}` has already been declared in another scope: {} and {}",
                key.0,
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

pub(crate) fn membership(key: &VarKey) -> Option<Bool> {
    TABLE.with_borrow(|table| table.get(key).map(|e| e.membership.clone()))
}

pub(crate) fn elems<T: Clone + 'static>(key: &VarKey) -> Option<Vec<T>> {
    TABLE.with_borrow(|table| {
        let any = table.get(key)?.elems.clone()?;
        any.downcast_ref::<Vec<T>>().cloned()
    })
}

pub(crate) fn consts(root: &impl Ast) -> Vec<(VarKey, Dynamic)> {
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![Dynamic::from_ast(root)];
    let mut out = Vec::new();
    while let Some(node) = stack.pop() {
        if !seen.insert(node.clone()) {
            continue;
        }
        if let Some(key) = key_of(&node) {
            out.push((key, node));
        } else if node.is_app() {
            stack.extend(node.children());
        }
    }
    out
}
