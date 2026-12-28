//! Iterative copy-on-write reconstruction for nested PHP array and string writes.

use phera_value::Flag;
use phera_value::Shared;
use std::{cell::RefCell, rc::Rc};

use phera_extension_api::NativeError;
use phera_value::{ArrayKey, Diagnostics, PhpArray, Value, to_php_string};

use crate::{inline_stack::InlineStack, reference_holders::ReferenceHolders};

/// What PHP calls the write of a property that turns out not to be on an
/// object.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropertyWrite {
    /// A step on the way to what is written, or a reference to the property.
    Modify,
    Assign,
    /// `$value->count++`.
    Increment,
}

impl PropertyWrite {
    /// The write of a property on a path, `last` when it is what is written.
    pub(crate) fn of(mutation: crate::access_mode::Mutation, last: bool) -> Self {
        if last && mutation == crate::access_mode::Mutation::Assign {
            Self::Assign
        } else {
            Self::Modify
        }
    }

    #[cold]
    pub(crate) fn error(self, key: &ArrayKey, value: &Value) -> NativeError {
        let verb = match self {
            Self::Modify => "modify",
            Self::Assign => "assign",
            Self::Increment => "increment/decrement",
        };
        NativeError::error(format!(
            "Attempt to {verb} property \"{}\" on {}",
            property_name(key),
            value.value_name()
        ))
    }
}

/// Parents retain each detached container while an iterative write visits its child.
enum Parent {
    String {
        original: phera_value::PhpString,
        bytes: Vec<u8>,
        index: usize,
    },
    Array {
        array: Shared<PhpArray>,
        key: ArrayKey,
    },
    Reference(Shared<RefCell<Value>>),
    Object {
        object: Shared<phera_value::Object>,
        key: ArrayKey,
    },
}

/// What a walk has left behind.
struct Above {
    /// The value the path started at, once the walk went on from a reference or an
    /// object below it (see [`Above::start_over`]).
    root: Option<Value>,
    parents: InlineStack<Parent>,
}

impl Above {
    /// Goes on from a reference or an object as if the path started there. What is above
    /// it is complete without it and is put back first: an array or object that contains
    /// itself leads there again, and must not find the hole that a detached child leaves.
    fn start_over(&mut self, current: &mut Value) {
        if self.parents.is_empty() || !matches!(current, Value::Reference(_) | Value::Object(_)) {
            return;
        }
        let shared = current.clone();
        restore(current, &mut self.parents);
        let above = std::mem::replace(current, shared);
        self.root.get_or_insert(above);
    }
}

/// Mutate a detached root in place and restore it before returning any failure.
pub(super) fn update(
    current: &mut Value,
    keys: &InlineStack<PathKey>,
    value: Value,
    mutation: crate::access_mode::Mutation,
    diagnostics: &mut dyn Diagnostics,
    references: &Rc<RefCell<ReferenceHolders>>,
) -> Result<(), NativeError> {
    let mut above = Above {
        root: None,
        parents: InlineStack::new(),
    };
    let result = walk(
        current,
        &mut above,
        keys,
        value,
        mutation,
        diagnostics,
        references,
    )
    .and_then(|()| {
        rebuild(
            current,
            &mut above.parents,
            mutation,
            diagnostics,
            references,
        )
    });
    if result.is_err() {
        restore(current, &mut above.parents);
    }
    if let Some(root) = above.root {
        *current = root;
    }
    result
}

/// Validate each step before detaching its owner; no failure can lose the active child.
fn walk(
    current: &mut Value,
    above: &mut Above,
    keys: &InlineStack<PathKey>,
    value: Value,
    mutation: crate::access_mode::Mutation,
    diagnostics: &mut dyn Diagnostics,
    references: &RefCell<ReferenceHolders>,
) -> Result<(), NativeError> {
    let mut steps = keys.iter().peekable();
    while let Some(key) = steps.next() {
        above.start_over(current);
        if let Value::Reference(reference) = current {
            let mut slot = reference
                .try_borrow_mut()
                .map_err(|_| internal_error!("borrowed reference"))?;
            if matches!(key, PathKey::Index(_))
                && (slot.is_null() || matches!(*slot, Value::Boolean(Flag::False)))
                && mutation != crate::access_mode::Mutation::Unset
            {
                crate::typed_references::check_reference_array_promotion(reference, references)?;
            }
            let child = std::mem::take(&mut *slot);
            drop(slot);
            let Value::Reference(reference) = std::mem::replace(current, child) else {
                return Err(internal_error!("detached reference"));
            };
            above.parents.push(Parent::Reference(reference));
        }
        match key {
            PathKey::Property(key) => {
                let Value::Object(object) = current else {
                    if mutation == crate::access_mode::Mutation::Unset {
                        // PHP: unset() on a property of a non-object does nothing.
                        restore(current, &mut above.parents);
                        return Ok(());
                    }
                    let write = PropertyWrite::of(mutation, steps.peek().is_none());
                    return Err(write.error(key, current));
                };
                let child = crate::property_storage::take(object, key);
                let Value::Object(object) = std::mem::replace(current, child) else {
                    return Err(internal_error!("detached object"));
                };
                above.parents.push(Parent::Object {
                    object,
                    key: key.clone(),
                });
            }
            PathKey::Index(key) => {
                if current.is_null() || matches!(current, Value::Boolean(Flag::False)) {
                    *current = Value::Array(Shared::new(PhpArray::new()));
                }
                if let Value::InternedStr(interned) = *current {
                    *current = Value::String(interned.to_php_string());
                }
                if let Value::String(string) = current {
                    let next = steps.peek().copied();
                    let Some(parent) =
                        prepare_string(string, key, next, &value, mutation, diagnostics)?
                    else {
                        return Ok(());
                    };
                    above.parents.push(parent);
                    *current = Value::Null;
                    continue;
                }
                let Value::Array(array) = current else {
                    let message = if let Value::Object(object) = current {
                        format!(
                            "Cannot use object of type {} as array",
                            object.class.display_name()
                        )
                    } else {
                        "Cannot use a scalar value as an array".to_owned()
                    };
                    return Err(NativeError::error(message));
                };
                let key = match key {
                    Some(key) => key.clone(),
                    None => Shared::make_mut(array).push(Value::Null)?,
                };
                let child = Shared::make_mut(array)
                    .get_mut(&key)
                    .map(std::mem::take)
                    .unwrap_or_default();
                let Value::Array(array) = std::mem::take(current) else {
                    return Err(internal_error!("detached array"));
                };
                above.parents.push(Parent::Array { array, key });
                *current = child;
            }
        }
    }
    if mutation == crate::access_mode::Mutation::Assign && current.is_reference() {
        above.start_over(current);
    }
    if let Value::Reference(reference) = current
        && mutation == crate::access_mode::Mutation::Assign
    {
        *reference
            .try_borrow_mut()
            .map_err(|_| internal_error!("borrowed reference"))? = value;
    } else {
        *current = value;
    }
    Ok(())
}

/// One byte of a string holds nothing further: `$string[0][1] = "x"` and
/// `$string[0]->name = "x"`.
#[cold]
pub(crate) fn string_offset_parent(property: bool) -> NativeError {
    NativeError::error(if property {
        "Cannot use string offset as an object"
    } else {
        "Cannot use string offset as an array"
    })
}

/// String offset writes retain PHP's warning and allocation-limit ordering.
fn prepare_string(
    string: &phera_value::PhpString,
    key: &Option<ArrayKey>,
    next: Option<&PathKey>,
    value: &Value,
    mutation: crate::access_mode::Mutation,
    diagnostics: &mut dyn Diagnostics,
) -> Result<Option<Parent>, NativeError> {
    let rebind = mutation != crate::access_mode::Mutation::Assign;
    let unset = mutation == crate::access_mode::Mutation::Unset;
    if unset && next.is_none() {
        return Err(NativeError::error("Cannot unset string offsets"));
    }
    let position = match key {
        Some(ArrayKey::Int(index)) => *index,
        Some(ArrayKey::Interned(string)) => {
            string.to_string_lossy().parse::<i64>().map_err(|_| {
                NativeError::type_error("Cannot access offset of type string on string")
            })?
        }
        Some(ArrayKey::String(string)) => {
            string.to_string_lossy().parse::<i64>().map_err(|_| {
                NativeError::type_error("Cannot access offset of type string on string")
            })?
        }
        None => return Err(NativeError::error("[] operator not supported for strings")),
    };
    if let Some(next) = next {
        return Err(string_offset_parent(matches!(next, PathKey::Property(_))));
    }
    if rebind && matches!(value, Value::Reference(_)) {
        return Err(NativeError::error(
            "Cannot create references to/from string offsets",
        ));
    }
    let from_start = if position < 0 {
        string.len() as i64 + position
    } else {
        position
    };
    let Ok(index) = usize::try_from(from_start) else {
        diagnostics.warning(format!("Illegal string offset {position}"));
        return Ok(None);
    };
    let mut bytes = string.as_bytes().to_vec();
    if index > 16 * 1024 * 1024 {
        return Err(NativeError::error(
            "Phera string offset allocation limit exceeded",
        ));
    }
    if bytes.len() <= index {
        bytes.resize(index + 1, b' ')
    }
    Ok(Some(Parent::String {
        original: string.clone(),
        bytes,
        index,
    }))
}

/// Reattach parents; fallible string conversions retain the original parent for recovery.
fn rebuild(
    current: &mut Value,
    parents: &mut InlineStack<Parent>,
    mutation: crate::access_mode::Mutation,
    diagnostics: &mut dyn Diagnostics,
    references: &Rc<RefCell<ReferenceHolders>>,
) -> Result<(), NativeError> {
    let mut remove = mutation == crate::access_mode::Mutation::Unset;
    while let Some(parent) = parents.pop() {
        let value = match parent {
            Parent::String {
                original,
                mut bytes,
                index,
            } => {
                let converted = to_php_string(current, diagnostics).map_err(NativeError::from);
                let string = match converted {
                    Ok(string) if !string.is_empty() => string,
                    result => {
                        parents.push(Parent::String {
                            original,
                            bytes,
                            index,
                        });
                        return Err(result.err().unwrap_or_else(|| {
                            NativeError::error("Cannot assign an empty string to a string offset")
                        }));
                    }
                };
                if string.len() > 1 {
                    diagnostics.warning(
                        "Only the first byte will be assigned to the string offset".into(),
                    );
                }
                if let (Some(slot), Some(byte)) = (bytes.get_mut(index), string.as_bytes().first())
                {
                    *slot = *byte;
                }
                Value::from(bytes)
            }
            Parent::Reference(reference) => {
                let result = reference
                    .try_borrow_mut()
                    .map(|mut slot| *slot = std::mem::take(current));
                if result.is_err() {
                    parents.push(Parent::Reference(reference));
                    return Err(internal_error!("borrowed reference"));
                }
                Value::Reference(reference)
            }
            Parent::Object { object, key } => {
                if remove {
                    object.remove(&key);
                    ReferenceHolders::untrack_object(&object, &key);
                    remove = false;
                } else {
                    if let Value::Reference(reference) = current {
                        if let Err(error) =
                            ReferenceHolders::track_object(references, &object, &key, reference)
                        {
                            parents.push(Parent::Object { object, key });
                            return Err(error);
                        }
                    } else if mutation == crate::access_mode::Mutation::Bind {
                        ReferenceHolders::untrack_object(&object, &key);
                    }
                    crate::property_storage::write(&object, key, std::mem::take(current));
                }
                Value::Object(object)
            }
            Parent::Array { mut array, key } => {
                if remove {
                    Shared::make_mut(&mut array).remove(&key);
                    remove = false;
                } else {
                    Shared::make_mut(&mut array).insert(key, std::mem::take(current));
                }
                Value::Array(array)
            }
        };
        *current = value;
    }
    Ok(())
}

/// Recovery invokes no PHP conversions and walks parents without Rust recursion.
fn restore(current: &mut Value, parents: &mut InlineStack<Parent>) {
    while let Some(parent) = parents.pop() {
        *current = match parent {
            Parent::String { original, .. } => Value::String(original),
            Parent::Reference(reference) => {
                if let Ok(mut slot) = reference.try_borrow_mut() {
                    *slot = std::mem::take(current);
                }
                Value::Reference(reference)
            }
            Parent::Object { object, key } => {
                crate::property_storage::write(&object, key, std::mem::take(current));
                Value::Object(object)
            }
            Parent::Array { mut array, key } => {
                Shared::make_mut(&mut array).insert(key, std::mem::take(current));
                Value::Array(array)
            }
        };
    }
}

/// Separates the arrays that an `unset` or a write walked through, by the
/// `keys` it has got to, when it ends there: the next level is not there, or
/// refuses its key. PHP separates each array as it gets to it.
///
/// ```php
/// $copy = $list;
/// unset($list['no such key']['name']);   // $list is no longer the array of $copy
/// ```
///
/// The caller must not hold the values on the way: they would count as
/// other owners.
pub(crate) fn separate_walked<'k>(root: &mut Value, mut keys: impl Iterator<Item = &'k PathKey>) {
    let mut next = separate_arrays(root, &mut keys);
    // Only one cell or object is lent at a time: the next can be the same.
    while let Some(owner) = next {
        next = match &owner {
            Value::Reference(cell) => match cell.try_borrow_mut() {
                Ok(mut value) => separate_arrays(&mut value, &mut keys),
                Err(_) => return,
            },
            Value::Object(object) => {
                let Some(PathKey::Property(key)) = keys.next() else {
                    return;
                };
                object
                    .update(|properties| separate_arrays(properties.get_mut(key)?, &mut keys))
                    .flatten()
            }
            _ => return,
        };
    }
}

/// [`separate_walked`] through arrays, up to the first reference or object.
fn separate_arrays<'k>(
    mut slot: &mut Value,
    keys: &mut impl Iterator<Item = &'k PathKey>,
) -> Option<Value> {
    loop {
        let array = match slot {
            Value::Reference(_) | Value::Object(_) => return Some(slot.clone()),
            Value::Array(array) => array,
            _ => return None,
        };
        let key = match keys.next() {
            Some(PathKey::Index(Some(key))) => Some(key),
            _ => None,
        };
        let further = key.filter(|key| {
            matches!(
                array.get(key),
                Some(Value::Array(_) | Value::Reference(_) | Value::Object(_))
            )
        });
        let Some(key) = further else {
            PhpArray::separate_for_nothing(array);
            return None;
        };
        slot = PhpArray::separate(array).get_mut(key)?;
    }
}

/// Property steps must never be confused with array offsets on scalar values.
#[derive(Clone)]
pub(crate) enum PathKey {
    Index(Option<ArrayKey>),
    Property(ArrayKey),
}

/// Diagnostics display the source property name rather than its storage prefix.
pub(crate) fn property_name(key: &ArrayKey) -> String {
    match key {
        ArrayKey::Interned(name) => {
            String::from_utf8_lossy(phera_value::split_property_key(name.as_bytes()).0).into_owned()
        }
        ArrayKey::String(name) => {
            String::from_utf8_lossy(phera_value::split_property_key(name.as_bytes()).0).into_owned()
        }
        ArrayKey::Int(index) => index.to_string(),
    }
}
