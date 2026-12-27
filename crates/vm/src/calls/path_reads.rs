//! Reads of an element more than one step away, on the registers of the
//! running frame.
//!
//! ```php
//! $name = $row['user']['name'];               // Fetch, Read
//! $name = $given ?? 'none';                   // Fetch, Quiet
//! $value = $options[$group][$key] ?? null;    // Fetch, Quiet
//! return $this->instances[$id];               // Fetch, Read
//! return self::$instance;                     // Fetch, Read
//! return $this->$name;                        // Fetch, Read
//! return $this->{$name}[$key] ?? null;        // Fetch, Quiet
//! if (isset($this->bindings[$id])) { ... }    // Fetch, Isset
//! ```
//!
//! The registers, the path and the path's property site are all that these
//! need. The arrays on the way are only looked into; the element alone is
//! copied, and not even that when the next instructions only test it for null.
//!
//! `Fallback` has done nothing: a missing element of a plain read, a level
//! that is no array, a key that PHP converts, and a property that the site
//! does not know or that may not be read directly.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::{FetchMode, Instruction, Path, PathBase, Reg, Step};
use phera_value::{KeyRef, Value};

use crate::calls::access_steps::{Named, Running};
use crate::calls::registers::Tail;
use crate::fast::{ScalarStep, duplicate, null_test, read_result, store};
use crate::unit_caches::PropSite;

/// Runs the `Fetch` `instruction` of `frame`, when its path names an element
/// of an array in a local or a declared property, or a property whose name
/// is a value. Also says where the
/// loop goes on; `ip` is the next instruction.
#[inline]
pub(super) fn path_read_step<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    body: &Path,
    running: &Running<'_>,
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> (ScalarStep, usize) {
    let slots = &mut slots;
    let Instruction::Fetch { dst, path, mode } = *instruction else {
        return (ScalarStep::Fallback, ip);
    };
    let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
    let instructions = &running.facts.instructions[..];
    let test = match quiet {
        true => null_test(instructions, ip, dst, slots),
        false => None,
    };
    let result = |found: Option<&Value>| read_result(found, test, instructions, ip);
    let read = match (body.base, body.steps.as_slice()) {
        // `fetch_path` asks for a local on its own only in a quiet read.
        (PathBase::Register(root), steps @ ([] | [Step::Index(_), ..])) => {
            walk(slots, steps, slots.stored(root), quiet, result)
        }
        (base, [Step::DynamicProperty(name), steps @ ..]) => running
            .named(slots, base, *name)
            .and_then(|(object, property)| {
                object.with_properties(|properties| match property {
                    Named::Declared(site) => {
                        if site.scope_flags & PropSite::PROP_READABLE == 0 {
                            return None;
                        }
                        let null = quiet && site.scope_flags & PropSite::PROP_QUIET_NULL != 0;
                        match properties.slot_entry_fast(usize::from(site.slot))? {
                            None if !null => None,
                            value => walk(slots, steps, value.as_ref(), quiet, result),
                        }
                    }
                    Named::Undeclared { key, reads, .. } => {
                        let value = properties.others().and_then(|others| others.get(&key));
                        match value {
                            _ if !reads => None,
                            None if !quiet => None,
                            value => walk(slots, steps, value, quiet, result),
                        }
                    }
                })?
            }),
        (base, [Step::Property(_), steps @ ..]) if !steps.is_empty() => running
            .site(slots, base, path, PropSite::PROP_READABLE)
            .and_then(|(object, site)| {
                let unset_is_null = quiet && site.scope_flags & PropSite::PROP_QUIET_NULL != 0;
                object.with_properties(|properties| {
                    match properties.slot_entry_fast(site.slot as usize)? {
                        None if !unset_is_null => None,
                        root => walk(slots, steps, root.as_ref(), quiet, result),
                    }
                })?
            }),
        _ => None,
    };
    match read {
        Some((Some(value), next)) => (store::<GUARDED, _>(slots, dst, value), next),
        Some((None, next)) => (ScalarStep::Complete, next),
        None => (ScalarStep::Fallback, ip),
    }
}

/// Runs a `Fetch` in `mode` to `dst`, of the static property in `cell` or of
/// the element at `steps` below it. Apart from [`path_read_step`], whose
/// paths are read more often. `None` has done nothing.
#[inline(always)]
pub(super) fn static_read_step<const GUARDED: bool, const FIXED: bool>(
    cell: &RefCell<Rc<RefCell<Value>>>,
    steps: &[Step],
    (dst, mode): (Reg, FetchMode),
    instructions: &[Instruction],
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> Option<usize> {
    let slots = &mut slots;
    if steps.is_empty() && mode == FetchMode::Read {
        let value = {
            let cell = cell.try_borrow().ok()?;
            let value = cell.try_borrow().ok()?;
            (!value.is_reference()).then(|| duplicate(&value))?
        };
        let stored = store::<GUARDED, _>(slots, dst, value);
        return (!matches!(stored, ScalarStep::Fallback)).then_some(ip);
    }
    let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
    let test = match quiet {
        true => null_test(instructions, ip, dst, slots),
        false => None,
    };
    let result = |found: Option<&Value>| read_result(found, test, instructions, ip);
    let (value, next) = {
        let cell = cell.try_borrow().ok()?;
        let value = cell.try_borrow().ok()?;
        match steps {
            [] if value.is_reference() => return None,
            [] => result(Some(&*value)),
            steps => walk(slots, steps, Some(&*value), quiet, result)?,
        }
    };
    if let Some(value) = value
        && matches!(store::<GUARDED, _>(slots, dst, value), ScalarStep::Fallback)
    {
        return None;
    }
    Some(next)
}

/// Lends the element that is at `steps`, all of them `[$key]`, below `root`
/// to `read`: `None` for one that is missing, when the read is `quiet`. Such
/// a read also takes null, or a variable without a value, for a level without
/// elements. No answer when PHP code could notice the read, or when a level
/// is no array.
#[inline(always)]
fn walk<T, const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
    steps: &[Step],
    root: Option<&Value>,
    quiet: bool,
    read: impl FnOnce(Option<&Value>) -> T,
) -> Option<T> {
    let mut current = root;
    let mut left = steps;
    while let [step, below @ ..] = left {
        current = match current {
            Some(Value::Array(array)) => key_of(slots, step)?.get(array),
            // The keys further on can still be ones that PHP converts.
            None | Some(Value::Null) if quiet => {
                return left
                    .iter()
                    .all(|step| key_of(slots, step).is_some())
                    .then(|| read(None));
            }
            Some(Value::Reference(cell)) => return walk_below(slots, left, cell, quiet, read),
            _ => return None,
        };
        left = below;
    }
    match current {
        Some(Value::Reference(cell)) => walk_below(slots, &[], cell, quiet, read),
        None if !quiet => None,
        found => Some(read(found)),
    }
}

/// [`walk`] of the steps that are left below a PHP reference.
#[inline(never)]
fn walk_below<T, const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
    steps: &[Step],
    cell: &RefCell<Value>,
    quiet: bool,
    read: impl FnOnce(Option<&Value>) -> T,
) -> Option<T> {
    let held = cell.try_borrow().ok()?;
    match &*held {
        Value::Reference(_) => None,
        value => walk(slots, steps, Some(value), quiet, read),
    }
}

/// The key of a `[$key]` step.
#[inline(always)]
fn key_of<'s, const FIXED: bool>(slots: &'s Tail<'_, FIXED>, step: &Step) -> Option<KeyRef<'s>> {
    match step {
        Step::Index(register) => KeyRef::of(slots.stored(*register)?),
        _ => None,
    }
}
