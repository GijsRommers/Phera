//! What the boot wrote into the superglobals, applied to every request.
//!
//! ```php
//! // vendor/symfony/dotenv, during the boot run:
//! $_SERVER['APP_ENV'] = 'prod';
//! Phera\snapshot();
//! // in every request: $_SERVER holds the request's own values, and APP_ENV
//! ```
//!
//! A fork gets the superglobals of its request. Under PHP-FPM the boot code
//! runs after those are set, so what it writes into them stays for the rest
//! of the request: environment loaders put their variables into `$_SERVER`
//! this way. So the changes the boot made (keys added, changed or removed,
//! compared with what the boot run started with) are made again on top of
//! each request's values. The values come from the fork's own copy of the
//! boot's superglobals, so that an object stored there is the fork's.
//!
//! A key the boot added, which its empty boot request did not have, yields
//! to the request's own value. Boot code that adds a key fills in what is
//! missing (WordPress's `wp_fix_server_vars()` sets `REQUEST_URI` when it is
//! empty, Dotenv does not override a variable that is already set), so
//! under PHP-FPM a request that has the key keeps its own value.

use phera_value::Shared;
use std::rc::Rc;

use phera_value::{ArrayKey, PhpArray, Value};
use phera_vm::{Snapshot, Vm};

/// The superglobals a boot can change and a request replaces.
const REQUEST_SUPERGLOBALS: [&str; 6] =
    ["_SERVER", "_GET", "_POST", "_COOKIE", "_REQUEST", "_FILES"];

/// The keys the boot set or removed, per superglobal, each with whether
/// the boot added it.
///
/// Flat, in the order a request applies them: one list of keys for all the
/// superglobals, a span end per superglobal, and one bit per key for
/// "added". A request reads these and clones none of them.
#[derive(Default)]
pub(crate) struct BootChanges {
    names: Vec<&'static str>,
    /// Where each superglobal's keys end in `keys`.
    ends: Vec<u32>,
    keys: Vec<ArrayKey>,
    /// Bit `n` is set when the boot added `keys[n]`.
    added: Vec<u64>,
}

/// The values of those keys in one fork, read before its request's
/// superglobals replace them: one slot per key of the changes it was read
/// for (`None` for a key the boot removed).
pub(crate) struct Carried {
    changes: Rc<BootChanges>,
    values: Vec<Option<Value>>,
}

impl BootChanges {
    /// What the boot changed: `before` holds the superglobals it started with.
    pub(crate) fn between(before: &[(&'static str, PhpArray)], snapshot: &Snapshot) -> Self {
        let mut changes = BootChanges::default();
        for (name, initial) in before {
            let current = match snapshot.global(name) {
                Some(Value::Array(array)) => array,
                _ => continue,
            };
            let first = changes.keys.len();
            for (key, value) in current.iter() {
                match initial.get(&key) {
                    None => changes.push(key, true),
                    Some(old) if !same(old, value) => changes.push(key, false),
                    Some(_) => {}
                }
            }
            for key in initial.keys().filter(|key| !current.contains_key(key)) {
                changes.push(key, false);
            }
            if changes.keys.len() > first {
                changes.names.push(name);
                changes.ends.push(changes.keys.len() as u32);
            }
        }
        changes
    }

    fn push(&mut self, key: ArrayKey, added: bool) {
        let index = self.keys.len();
        if index.is_multiple_of(64) {
            self.added.push(0);
        }
        self.added[index / 64] |= u64::from(added) << (index % 64);
        self.keys.push(key);
    }

    fn was_added(&self, index: usize) -> bool {
        (self.added[index / 64] >> (index % 64)) & 1 != 0
    }

    /// The superglobals of a boot run, as the boot started with them.
    pub(crate) fn initial(vm: &Vm) -> Vec<(&'static str, PhpArray)> {
        REQUEST_SUPERGLOBALS
            .iter()
            .filter_map(|name| match vm.global(name) {
                Some(Value::Array(array)) => Some((*name, (*array).clone())),
                _ => None,
            })
            .collect()
    }

    /// The values the changed keys have in a fork, before its request's
    /// superglobals are set.
    pub(crate) fn carry(self: &Rc<Self>, vm: &Vm) -> Carried {
        let mut values = Vec::with_capacity(self.keys.len());
        let mut start = 0;
        for (name, &end) in self.names.iter().zip(&self.ends) {
            let array = match vm.global(name) {
                Some(Value::Array(array)) => Some(array),
                _ => None,
            };
            let keys = &self.keys[start..end as usize];
            values.extend(
                keys.iter()
                    .map(|key| array.as_ref().and_then(|array| array.get(key)).cloned()),
            );
            start = end as usize;
        }
        Carried {
            changes: Rc::clone(self),
            values,
        }
    }
}

impl Carried {
    /// Makes the boot's changes on a fork whose superglobals are set.
    pub(crate) fn apply(self, vm: &mut Vm) {
        let Carried { changes, values } = self;
        let mut values = values.into_iter();
        let mut start = 0;
        for (name, &end) in changes.names.iter().zip(&changes.ends) {
            let mut array = match vm.global(name) {
                Some(Value::Array(shared)) => {
                    // The fork holds the array too, so editing `shared` would
                    // copy all of it. Let go of the fork's hold first: the
                    // array is then ours alone, and the changes are made in
                    // place. The last `set_global` puts it back.
                    vm.set_global(name, Value::Array(PhpArray::empty_rc()));
                    Shared::try_unwrap(shared).unwrap_or_else(|shared| (*shared).clone())
                }
                _ => PhpArray::new(),
            };
            for (index, key) in changes.keys[start..end as usize].iter().enumerate() {
                let value = values.next().flatten();
                if changes.was_added(start + index) && array.contains_key(key) {
                    continue;
                }
                match value {
                    Some(value) => {
                        array.insert(key.clone(), value);
                    }
                    None => {
                        array.remove(key);
                    }
                }
            }
            start = end as usize;
            vm.set_global(name, Value::from(array));
        }
    }
}

/// Whether the boot left a value as it was: the same string or number.
fn same(old: &Value, new: &Value) -> bool {
    match (old, new) {
        (Value::InternedStr(old), Value::InternedStr(new)) => std::ptr::eq(*old, *new),
        (Value::InternedStr(old), Value::String(new)) => old.as_bytes() == new.as_bytes(),
        (Value::String(old), Value::InternedStr(new)) => old.as_bytes() == new.as_bytes(),
        (Value::String(old), Value::String(new)) => old.as_bytes() == new.as_bytes(),
        (Value::Int(old), Value::Int(new)) => old == new,
        (Value::Double(old), Value::Double(new)) => old.get().to_bits() == new.get().to_bits(),
        (Value::Boolean(old), Value::Boolean(new)) => old.get() == new.get(),
        (Value::Null, Value::Null) => true,
        (Value::Array(old), Value::Array(new)) => Shared::ptr_eq(old, new),
        _ => false,
    }
}
