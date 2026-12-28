//! A plain write of an array element, at the end of a few array keys.
//!
//! ```php
//! $row['id'] = $id;                // one key
//! $map[$group][$name] = $value;    // two keys
//! $lists[$group][] = $value;       // appended to the array at a key
//! $totals[$group][$name] += $n;    // an element that is there, changed
//! ```
//!
//! [`Keys::write`] and [`Keys::change`] are the whole of such a write when
//! every level on the way is an array, a PHP reference to one, or (for
//! `write`) missing or null, which PHP turns into an array without a word.
//! They walk down once: each array is separated from its other owners (copy
//! on write) and each key looked up a single time. `None` leaves the place
//! as PHP code sees it, for the general path, which handles the other
//! references, `ArrayAccess`, strings and the warnings. A level is only
//! added below which nothing can be refused.

use phera_value::Shared;

use phera_bytecode::{Reg, Step};
use phera_value::{KeyRef, PhpArray, Value};

/// How many keys a plain write walks.
pub(crate) const MOST_KEYS: usize = 3;

/// Room for the keys of one write, on the caller's stack.
pub(crate) type KeyRoom<'a> = [KeyRef<'a>; MOST_KEYS];

pub(crate) const NO_KEYS: KeyRoom<'static> = [KeyRef::Int(0); MOST_KEYS];

/// The keys of a write, borrowed from their registers, and whether it
/// appends after them (`[]`).
#[derive(Clone, Copy)]
pub(crate) struct Keys<'a> {
    keys: &'a [KeyRef<'a>],
    appends: bool,
}

impl<'a> Keys<'a> {
    /// The keys of `steps`, when they are one to three `[$key]` steps, the
    /// last of which may be `[]` instead. `key_in` gives the key that a
    /// register holds, `None` when [`KeyRef::of`] takes that for no key.
    #[inline(always)]
    pub(crate) fn read(
        steps: &[Step],
        room: &'a mut KeyRoom<'a>,
        key_in: impl Fn(Reg) -> Option<KeyRef<'a>>,
    ) -> Option<Self> {
        let (levels, appends) = match steps {
            [] => return None,
            [levels @ .., Step::Append] => (levels, true),
            levels => (levels, false),
        };
        for (at, step) in levels.iter().enumerate() {
            let Step::Index(register) = step else {
                return None;
            };
            *room.get_mut(at)? = key_in(*register)?;
        }
        Some(Self {
            keys: room.get(..levels.len())?,
            appends,
        })
    }

    #[inline(always)]
    pub(crate) fn single(key: &'a KeyRef<'a>) -> Self {
        Self {
            keys: std::slice::from_ref(key),
            appends: false,
        }
    }

    /// The last key and those before it, unless the path ends in `[]`.
    pub(crate) fn split_last(&self) -> Option<(KeyRef<'a>, &[KeyRef<'a>])> {
        if self.appends {
            return None;
        }
        let (last, levels) = self.keys.split_last()?;
        Some((*last, levels))
    }

    /// The keys before the `[]` that the path ends in, if it does.
    pub(crate) fn before_append(&self) -> Option<&[KeyRef<'a>]> {
        self.appends.then_some(self.keys)
    }

    /// Moves `value` to the place these keys name below `root`, an array or
    /// a reference to one. What it replaced, for the caller to release once
    /// nothing is lent.
    #[inline(always)]
    pub(crate) fn write(&self, root: &mut Value, value: &mut Option<Value>) -> Option<Value> {
        in_array(root, |array| write(array, self.keys, self.appends, value))
    }

    /// Changes the element that is at these keys below `root`. `None`, with
    /// nothing changed, when there is none, when it is a PHP reference, and
    /// when `change` says so.
    #[inline(always)]
    pub(crate) fn change<T>(
        &self,
        root: &mut Value,
        change: impl FnOnce(&mut Value) -> Option<T>,
    ) -> Option<T> {
        if self.appends {
            return None;
        }
        in_array(root, |array| {
            let (last, levels) = self.keys.split_last()?;
            let mut current = phera_value::PhpArray::separate(array);
            for key in levels {
                current = match key.get_mut(current)? {
                    Value::Array(inner) => phera_value::PhpArray::separate(inner),
                    _ => return None,
                };
            }
            match last.get_mut(current)? {
                Value::Reference(_) => None,
                element => change(element),
            }
        })
    }
}

/// Lends the array that `slot` holds, itself or through a reference. It
/// stays an array, so no declared type of the reference has to be asked.
#[inline(always)]
pub(crate) fn in_array<T>(
    slot: &mut Value,
    change: impl FnOnce(&mut Shared<PhpArray>) -> Option<T>,
) -> Option<T> {
    match slot {
        Value::Array(array) => change(array),
        Value::Reference(cell) => match &mut *cell.try_borrow_mut().ok()? {
            Value::Array(array) => change(array),
            _ => None,
        },
        _ => None,
    }
}

fn write(
    array: &mut Shared<PhpArray>,
    keys: &[KeyRef<'_>],
    appends: bool,
    value: &mut Option<Value>,
) -> Option<Value> {
    let mut current = phera_value::PhpArray::separate(array);
    let mut keys = keys.iter();
    while let Some(key) = keys.next() {
        if keys.as_slice().is_empty() && !appends {
            return write_element(current, *key, value);
        }
        let (element, _) = current.element_or_null(*key);
        // Not `is_null`, which looks into a reference: this can be the one
        // the walk came through, in an array that contains itself.
        if matches!(element, Value::Null) {
            *element = Value::Array(Shared::new(PhpArray::new()));
        }
        current = match element {
            Value::Array(inner) => phera_value::PhpArray::separate(inner),
            Value::Reference(cell) => {
                let Value::Array(inner) = &mut *cell.try_borrow_mut().ok()? else {
                    return None;
                };
                return write(inner, keys.as_slice(), appends, value);
            }
            _ => return None,
        };
    }
    current.push(value.take()?).ok().map(|_| Value::Null)
}

/// `$array[$key] = $value`, and what that replaced. `None`, with nothing
/// changed, when the element is a PHP reference.
#[inline]
pub(crate) fn write_element(
    array: &mut PhpArray,
    key: KeyRef<'_>,
    value: &mut Option<Value>,
) -> Option<Value> {
    let (element, _) = array.element_or_null(key);
    // A reference that nothing else holds is a plain element to PHP code.
    // (`array_pop($map[$group])` leaves one.)
    if let Value::Reference(cell) = element
        && !crate::typed_references::is_sole(cell)
    {
        return None;
    }
    Some(std::mem::replace(element, value.take()?))
}
