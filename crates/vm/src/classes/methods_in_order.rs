//! The methods of a class, by name and in PHP's order.
//!
//! ```php
//! class Post extends Model { use Dates; function save() {} }
//! get_class_methods('Post');   // save, then those of Dates, then Model's
//! ```

use std::collections::hash_map::Entry;
use std::rc::Rc;

use foldhash::HashMap;

use super::Method;

/// The methods of a class by lowercase name. They are listed in PHP's order,
/// which `get_class_methods()` and reflection show:
///
/// 1. the methods written in the class, then an enum's own (`cases`),
/// 2. those of its traits,
/// 3. the parent's others, in the parent's order,
/// 4. what its traits require and nothing above has,
/// 5. what its interfaces require and nothing above has.
///
/// Linking adds them in this order and nothing changes them afterwards. A
/// call looks a method up without going through the list.
#[derive(Clone, Default)]
pub(crate) struct Methods {
    by_name: HashMap<String, Rc<Method>>,
    order: Vec<Rc<Method>>,
}

impl Methods {
    #[inline]
    pub(crate) fn get(&self, lowercase: &str) -> Option<&Rc<Method>> {
        self.by_name.get(lowercase)
    }

    /// Computed names have no bytecode key. For small classes try the
    /// existing declaration order directly, avoiding a lowercase copy,
    /// UTF-8 validation and hashing. A miss still uses the normal lookup.
    #[inline]
    pub(crate) fn short_lookup(&self, name: &[u8]) -> Option<&Rc<Method>> {
        if self.order.len() > 8 {
            return None;
        }
        self.order
            .iter()
            .find(|method| method.name.as_bytes().eq_ignore_ascii_case(name))
    }

    #[inline]
    pub(crate) fn contains_key(&self, lowercase: &str) -> bool {
        self.by_name.contains_key(lowercase)
    }

    pub(crate) fn len(&self) -> usize {
        self.order.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// In PHP's order.
    pub(crate) fn values(&self) -> std::slice::Iter<'_, Rc<Method>> {
        self.order.iter()
    }

    /// With their lowercase names, in no particular order.
    pub(super) fn by_name(&self) -> &HashMap<String, Rc<Method>> {
        &self.by_name
    }

    /// Where `method`, one of these methods, is in the order.
    pub(super) fn position(&self, method: &Rc<Method>) -> usize {
        self.values()
            .position(|other| Rc::ptr_eq(other, method))
            .unwrap_or(self.order.len())
    }

    /// Adds a method after the others, or in the place of one with its name.
    pub(super) fn insert(&mut self, lowercase: String, method: Rc<Method>) {
        match self.by_name.insert(lowercase, method.clone()) {
            None => self.order.push(method),
            Some(replaced) => {
                let position = self.position(&replaced);
                self.order[position] = method;
            }
        }
    }

    /// Adds the methods of a parent or an interface that are not here yet.
    pub(super) fn inherit(&mut self, inherited: &Methods) {
        if self.is_empty() {
            self.clone_from(inherited);
            return;
        }
        self.by_name.reserve(inherited.len());
        self.order.reserve(inherited.len());
        for method in &inherited.order {
            if let Entry::Vacant(place) = self.by_name.entry(method.name.to_ascii_lowercase()) {
                place.insert(method.clone());
                self.order.push(method.clone());
            }
        }
    }
}
