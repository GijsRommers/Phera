//! The functions a request has declared, by name (`CodeTable::names`): what
//! has the code at hand can also find the function that a name means.

use std::{cell::RefCell, rc::Rc};

use foldhash::{HashMap, HashMapExt};

use phera_value::names::{NameHash, NameTable};

use crate::code_table::FunctionIndex;

/// Owns the request state for function table.
pub(crate) struct FunctionTable {
    /// Request-owned functions, shared copy-on-write across snapshot forks.
    functions: Rc<NameTable<FunctionIndex>>,
    order: Rc<Vec<FunctionIndex>>,
    /// Raw callable names retain resolved signatures until the declaration table changes.
    resolved: RefCell<HashMap<phera_value::PhpString, crate::calls::call_state::Callee>>,
}

impl FunctionTable {
    pub(crate) fn new() -> Self {
        Self {
            functions: Rc::default(),
            order: Rc::new(Vec::new()),
            resolved: RefCell::new(HashMap::new()),
        }
    }
}

impl FunctionTable {
    /// The function that a program declared as `name`, in any case.
    pub(crate) fn get(&self, name: &[u8]) -> Option<FunctionIndex> {
        self.get_hashed(NameHash::of(name), name)
    }

    /// [`Self::get`] of a name whose hash is `hash`.
    #[inline]
    pub(crate) fn get_hashed(&self, hash: NameHash, name: &[u8]) -> Option<FunctionIndex> {
        self.functions.get(hash, name)
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.get(name.as_bytes()).is_some()
    }

    pub(crate) fn exists(&self, registry: &phera_extension_api::Registry, name: &str) -> bool {
        let name = phera_extension_api::folded_name(name);
        self.contains(&name)
            || registry.get_folded_function(&name).is_some()
            || crate::intrinsics::Intrinsic::resolve_folded(&name).is_some()
    }

    /// Whether PHP itself has the function, so that a program cannot declare
    /// it. The functions in `Phera\` are not PHP's.
    pub(crate) fn is_builtin(registry: &phera_extension_api::Registry, lowercase: &str) -> bool {
        !lowercase.starts_with("phera\\")
            && (registry.get_folded_function(lowercase).is_some()
                || crate::intrinsics::Intrinsic::resolve_folded(lowercase).is_some())
    }

    /// Redeclaration checks stay at the caller because main and include differ.
    pub(crate) fn insert(&mut self, name: &str, function: FunctionIndex) {
        self.resolved.get_mut().clear();
        Rc::make_mut(&mut self.functions).insert(name, function);
        Rc::make_mut(&mut self.order).push(function);
    }

    pub(crate) fn declaration_order(&self) -> impl Iterator<Item = FunctionIndex> + '_ {
        self.order.iter().copied()
    }

    pub(crate) fn user_len(&self) -> usize {
        self.order.len()
    }
}

impl FunctionTable {
    /// Byte identity includes casing and namespace prefixes; resolution handles those on a miss.
    pub(crate) fn resolved(&self, name: &[u8]) -> Option<crate::calls::call_state::Callee> {
        self.resolved.borrow().get(name).cloned()
    }

    /// `read` of what [`Self::resolved`] would clone.
    pub(crate) fn with_resolved<R>(
        &self,
        name: &[u8],
        read: impl FnOnce(&crate::calls::call_state::Callee) -> R,
    ) -> Option<R> {
        self.resolved.try_borrow().ok()?.get(name).map(read)
    }

    /// Insertion invalidates this request-local cache, so later declarations cannot be hidden.
    pub(crate) fn cache_resolution(
        &self,
        name: &phera_value::PhpString,
        callee: &crate::calls::call_state::Callee,
    ) {
        self.resolved
            .borrow_mut()
            .insert(name.clone(), callee.clone());
    }
}

impl FunctionTable {
    /// A fork declares the same functions; resolved callables are a cache it
    /// fills again.
    pub(crate) fn forked(&self) -> Self {
        Self {
            functions: self.functions.clone(),
            order: self.order.clone(),
            resolved: RefCell::new(HashMap::new()),
        }
    }
}
