//! Array literals, built in one go on the registers of the running frame.
//!
//! ```php
//! return ['id' => $id, 'name' => $name, 'active' => true];
//! $point = [$x, $y, 0];
//! ```
//!
//! The compiler makes each element with a load of the key, a load of the
//! value and an `ArraySet` or `ArrayPush`. Here the array is out of its
//! register from the first such instruction to the last, and a key or value
//! goes straight from where it is loaded into the array. Its register is
//! written only when the next element does not load it again, so that
//! afterwards every register holds what the instructions one by one leave.
//!
//! The run ends before the first instruction that is not one of these, or
//! that could warn. When it ends at once, nothing has been done.

use phera_value::Shared;

use phera_bytecode::{Instruction, Reg, UNRESERVED_ARRAY_CAPACITY};
use phera_value::{ArrayKey, DistinctEntries, KeyRef, PhpArray, Value};

use crate::calls::registers::Tail;
use crate::fast::{duplicate, holds_plain, store};

/// Where the value of a register that the run has not written comes from.
#[derive(Clone, Copy)]
enum Source<'a> {
    Constant(&'a Value),
    Register(Reg),
    Int(i64),
    Bool(bool),
    Null,
}

impl<'a> Source<'a> {
    /// Decode a load without executing it. The caller checks that a move
    /// reads a register whose value is still available.
    #[inline(always)]
    fn load(instruction: Instruction, constants: &'a [Value]) -> Option<(Reg, Self)> {
        Some(match instruction {
            Instruction::LoadConst { dst, constant } => {
                (dst, Self::Constant(constants.get(constant.index())?))
            }
            Instruction::LoadInt { dst, value } => (dst, Self::Int(i64::from(value))),
            Instruction::LoadBool { dst, value } => (dst, Self::Bool(value)),
            Instruction::LoadNull { dst } => (dst, Self::Null),
            Instruction::Move { dst, src } => (dst, Self::Register(src)),
            _ => return None,
        })
    }

    /// A copy of the value, not a PHP reference.
    #[inline(always)]
    fn read<const FIXED: bool>(self, slots: &Tail<'_, FIXED>) -> Option<Value> {
        Some(match self {
            Self::Constant(value) => duplicate(value),
            Self::Register(register) => match slots.stored(register)? {
                Value::Reference(_) => return None,
                value => duplicate(value),
            },
            Self::Int(integer) => Value::Int(integer),
            Self::Bool(boolean) => Value::Bool(boolean),
            Self::Null => Value::Null,
        })
    }
}

/// The loads that no register shows yet: of the key and of the value.
type Loads<'a> = [Option<(Reg, Source<'a>)>; 2];

/// Runs `instruction`, a `NewArray`, `ArraySet`, `ArrayPush` or `ArrayFill`, and what
/// follows it while that builds the same array, with the code of the running
/// function and the constants of its file. Says where the loop goes on, `None`
/// when nothing is done, as for a `NewArray` before an `ArraySpread`; `ip` is
/// the next instruction.
#[inline(always)]
pub(super) fn array_literal_step<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    (code, constants): (&[Instruction], &[Value]),
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> Option<usize> {
    match *instruction {
        Instruction::NewArray { dst, capacity } => {
            // In the guarded loop the register's old value may have a
            // destructor.
            if capacity < 2 || GUARDED || !elements_follow(code, ip, dst, 2) {
                if matches!(code.get(ip), Some(Instruction::ArraySpread { .. })) {
                    return None;
                }
                store::<GUARDED, _>(&mut slots, dst, crate::arrays::new_array(capacity));
                return Some(ip);
            }
            if capacity == UNRESERVED_ARRAY_CAPACITY
                && let Some(next) = keyed_prefix(dst, code, constants, &mut slots, ip)
            {
                return Some(next);
            }
            let array = crate::arrays::new_array(capacity);
            store::<false, _>(&mut slots, dst, Value::Null);
            Some(extend(dst, array, (code, constants), slots, ip))
        }
        // `[[1, 2], $pair]`: an element that was built on its own.
        Instruction::ArrayPush { array, src } if !elements_follow(code, ip, array, 1) => {
            let moves = matches!(code.get(ip), Some(Instruction::Clear { reg }) if *reg == src);
            push(&mut slots, array, src, moves).then_some(ip + usize::from(moves))
        }
        // `['name' => trim($name)]`: the value took more than a load.
        Instruction::ArraySet { array, key, src } if !elements_follow(code, ip, array, 1) => {
            let moves = src != key
                && matches!(code.get(ip), Some(Instruction::Clear { reg }) if *reg == src);
            set(&mut slots, (array, key, src), moves).then_some(ip + usize::from(moves))
        }
        Instruction::ArraySet { array, .. } | Instruction::ArrayPush { array, .. } => {
            let held = slots.slot_mut(array)?.take_if(|value| value.is_array())?;
            let next = extend(array, held, (code, constants), slots, ip - 1);
            (next >= ip).then_some(next)
        }
        Instruction::ArrayFill { array, .. } => fill_step(array, code, slots, ip),
        _ => None,
    }
}

/// Runs the `ArrayFill` before `ip` and those for the same array that follow
/// it, and says where the loop goes on. `None`, with nothing done, for a
/// variable that has no value or is a PHP reference.
///
/// ```php
/// ['id' => $id, 'name' => trim($name), 'type' => 'text']
/// // the constant ['id' => null, 'name' => null, 'type' => 'text'], and two
/// // elements to fill in
/// ```
fn fill_step<const FIXED: bool>(
    register: Reg,
    code: &[Instruction],
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> Option<usize> {
    let mut held = slots
        .slot_mut(register)?
        .take_if(|value| value.is_array())?;
    let mut at = ip - 1;
    if let Value::Array(array) = &mut held {
        let array = PhpArray::for_filling(array);
        while let Some(&Instruction::ArrayFill {
            array: target,
            src,
            position,
        }) = code.get(at)
        {
            let Some(slot) = slots.slot_mut(src).filter(|_| target == register) else {
                break;
            };
            // A temporary that is released right after gives its value away.
            let moves = matches!(code.get(at + 1), Some(Instruction::Clear { reg }) if *reg == src);
            let value = match slot {
                None | Some(Value::Reference(_)) => break,
                Some(_) if moves => slot.take(),
                Some(value) => Some(duplicate(value)),
            };
            let Some(value) = value else { break };
            array.fill(position.into(), value);
            at += 1 + usize::from(moves);
        }
    }
    if let Some(slot) = slots.slot_mut(register) {
        std::mem::forget(slot.replace(held));
    }
    (at >= ip).then_some(at)
}

/// `[...$first, ...$second]`: runs the `ArraySpread`s that follow the
/// `NewArray` of `target`, up to one that needs more than a copy of an array,
/// and answers where the loop goes on. `None` has done nothing.
#[inline(never)]
pub(super) fn unpack_all<const FIXED: bool>(
    target: Reg,
    code: &[Instruction],
    mut slots: Tail<'_, FIXED>,
    at: usize,
) -> Option<usize> {
    // What the register still holds goes before the arrays are read.
    if slots.stored(target).is_some_and(|held| !held.is_null()) {
        return None;
    }
    let sources = code
        .get(at..)?
        .iter()
        .map_while(|instruction| match *instruction {
            Instruction::ArraySpread { array, src } if array == target => match slots.stored(src) {
                Some(Value::Array(source)) => Some(source),
                _ => None,
            },
            _ => None,
        });
    let count = sources.clone().count();
    if count == 0 {
        return None;
    }
    let array = PhpArray::unpacked(sources)?;
    store::<false, _>(&mut slots, target, Value::Array(array));
    Some(at + count)
}

/// `['id' => 1, ...$source]`: adds the array in register `source` to the one
/// in register `target`. `false` leaves the instruction to the VM: nothing
/// is done, or the next key is taken, which it finds and reports again.
#[inline(never)]
pub(super) fn unpack<const FIXED: bool>(
    mut slots: Tail<'_, FIXED>,
    target: Reg,
    source: Reg,
) -> bool {
    let Some(Value::Array(source)) = slots.stored(source) else {
        return false;
    };
    let source = Shared::clone(source);
    slots.array_mut(target).is_some_and(|array| {
        phera_value::PhpArray::separate(array)
            .unpack(&source)
            .is_ok()
    })
}

/// A literal such as `['id' => $id, 'active' => true]` reuses the same
/// two temporaries for each field. Read independent loads straight into
/// the map, then publish just the last pair of loads. Nothing is written
/// for a field that needs the ordinary path, including its key load.
#[inline(never)]
fn keyed_prefix<const FIXED: bool>(
    dst: Reg,
    code: &[Instruction],
    constants: &[Value],
    slots: &mut Tail<'_, FIXED>,
    ip: usize,
) -> Option<usize> {
    use Instruction as I;
    let (fields, _) = code.get(ip..)?.as_chunks::<3>();
    let [_, _, I::ArraySet { array, key, src }] = *fields.first()? else {
        return None;
    };
    if array != dst
        || key == src
        || key == dst
        || src == dst
        || !holds_plain(slots.slot(dst)?.as_ref())
        || !holds_plain(slots.slot(key)?.as_ref())
        || !holds_plain(slots.slot(src)?.as_ref())
    {
        return None;
    }
    let mut entries = None;
    for field in fields.iter().take(DistinctEntries::SMALL_MAP_CAPACITY) {
        let [
            I::LoadConst { dst: k, constant },
            load,
            I::ArraySet {
                array,
                key: index,
                src: value,
            },
        ] = *field
        else {
            break;
        };
        if array != dst || k != key || index != key || value != src {
            break;
        }
        let Some(Value::InternedStr(name)) = constants.get(constant.index()) else {
            break;
        };
        let Some((target, source)) = Source::load(load, constants) else {
            break;
        };
        if target != src
            || matches!(source, Source::Register(from) if from == dst || from == key || from == src)
            || name.numeric_key().is_some()
        {
            break;
        }
        let Some(value) = source.read(slots) else {
            break;
        };
        let entries = entries.get_or_insert_with(|| {
            DistinctEntries::with_capacity(DistinctEntries::SMALL_MAP_CAPACITY)
        });
        let name = ArrayKey::Interned(name);
        if entries.iter().any(|(key, _)| *key == name) {
            break;
        }
        entries.push(name, value);
    }
    let array = entries?.into_array();
    let next = ip + 3 * array.len();
    let (name, value) = array.entry_at(array.len() - 1)?;
    store::<false, _>(slots, key, Value::from(name));
    store::<false, _>(slots, src, duplicate(value));
    store::<false, _>(slots, dst, Value::from(array));
    Some(next)
}

/// Runs the instructions from `at` on that add elements to `held`, an array
/// that belongs in `register`, which holds nothing to release. Answers the
/// first instruction that it did not run.
#[inline(never)]
fn extend<const FIXED: bool>(
    register: Reg,
    mut held: Value,
    (code, constants): (&[Instruction], &[Value]),
    mut slots: Tail<'_, FIXED>,
    at: usize,
) -> usize {
    let next = match &mut held {
        Value::Array(array) => fill(
            register,
            phera_value::PhpArray::separate(array),
            constants,
            code,
            &mut slots,
            at,
        ),
        _ => at,
    };
    if let Some(slot) = slots.slot_mut(register) {
        std::mem::forget(slot.replace(held));
    }
    next
}

/// Whether `count` whole elements of the array in `register` follow at `at`,
/// each no more than two loads and an `ArraySet` or `ArrayPush`. A run of
/// fewer costs more than it saves, and one that a call ends
/// (`'name' => trim($name)`) puts its loads back for nothing.
#[inline(always)]
fn elements_follow(code: &[Instruction], mut at: usize, register: Reg, count: usize) -> bool {
    for _ in 0..count {
        let mut loads = 0;
        loop {
            let Some(instruction) = code.get(at) else {
                return false;
            };
            at += 1;
            match instruction {
                Instruction::ArraySet { array, .. } | Instruction::ArrayPush { array, .. } => {
                    if *array != register {
                        return false;
                    }
                    break;
                }
                Instruction::LoadConst { .. }
                | Instruction::LoadInt { .. }
                | Instruction::LoadBool { .. }
                | Instruction::LoadNull { .. }
                | Instruction::Move { .. }
                    if loads < 2 =>
                {
                    loads += 1;
                }
                _ => return false,
            }
        }
    }
    true
}

/// Appends the value in register `source` to the array in register `target`,
/// or with `moves` takes it out of its register for that. `false`, with
/// nothing changed, for a value or an array that is not for this step.
#[inline(always)]
fn push<const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    target: Reg,
    source: Reg,
    moves: bool,
) -> bool {
    let Some(slot) = slots.slot_mut(source) else {
        return false;
    };
    let value = match slot {
        None | Some(Value::Reference(_)) => return false,
        Some(_) if moves => slot.take(),
        Some(value) => Some(duplicate(value)),
    };
    let Some(value) = value else { return false };
    // An array that is full would refuse the value, and with it gone.
    match slots.array_mut(target) {
        Some(array) if array.next_free_index() != Some(i64::MAX) => {
            phera_value::PhpArray::separate(array).push(value).is_ok()
        }
        _ => {
            if moves && let Some(slot) = slots.slot_mut(source) {
                *slot = Some(value);
            }
            false
        }
    }
}

/// Puts the value in register `source` at the key in register `key` of the
/// array in register `target`, as [`push`] does.
#[inline(always)]
fn set<const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    (target, key, source): (Reg, Reg, Reg),
    moves: bool,
) -> bool {
    let Some(key) = slots.stored(key).and_then(KeyRef::of).map(KeyRef::to_key) else {
        return false;
    };
    if source == target || !matches!(slots.stored(target), Some(Value::Array(_))) {
        return false;
    }
    let Some(slot) = slots.slot_mut(source) else {
        return false;
    };
    let value = match slot {
        None | Some(Value::Reference(_)) => return false,
        Some(_) if moves => slot.take(),
        Some(value) => Some(duplicate(value)),
    };
    let (Some(value), Some(array)) = (value, slots.array_mut(target)) else {
        return false;
    };
    let replaced = phera_value::PhpArray::separate(array).insert(key, value);
    drop(replaced);
    true
}

/// Adds elements to `array`, which belongs in `register`, from `at` on, and
/// answers the first instruction that it did not run.
#[inline(always)]
fn fill<const FIXED: bool>(
    register: Reg,
    array: &mut PhpArray,
    constants: &[Value],
    code: &[Instruction],
    slots: &mut Tail<'_, FIXED>,
    mut at: usize,
) -> usize {
    let mut loads: Loads<'_> = [None; 2];
    while let Some(instruction) = code.get(at) {
        let load = match *instruction {
            Instruction::ArraySet {
                array: target,
                key,
                src,
            } if target == register => {
                let Some(key) = array_key(&loads, slots, key) else {
                    break;
                };
                let Some(value) = loaded(&loads, src).read(slots) else {
                    break;
                };
                at += 1;
                // The same key twice: what goes may have a destructor.
                if array.insert(key, value).is_some() {
                    break;
                }
                continue;
            }
            Instruction::ArrayPush { array: target, src } if target == register => {
                let Some(value) = loaded(&loads, src).read(slots) else {
                    break;
                };
                if array.push(value).is_err() {
                    break;
                }
                at += 1;
                continue;
            }
            other => {
                let Some(load) = Source::load(other, constants) else {
                    break;
                };
                if let Source::Register(src) = load.1
                    && (src == register
                        || loads.iter().flatten().any(|(loaded, _)| *loaded == src)
                        || !matches!(slots.stored(src), Some(value) if !value.is_reference()))
                {
                    break;
                }
                load
            }
        };
        // A load of the array's own register is not part of a literal, and
        // neither is one of a register that a load before it still names.
        let (target, _) = load;
        let names =
            |source: &Source<'_>| matches!(source, Source::Register(from) if *from == target);
        if target == register || loads.iter().flatten().any(|(_, source)| names(source)) {
            break;
        }
        let place = loads
            .iter()
            .position(|load| matches!(load, Some((loaded, _)) if *loaded == target))
            .or_else(|| loads.iter().position(Option::is_none));
        let Some(place) = place.and_then(|place| loads.get_mut(place)) else {
            break;
        };
        *place = Some(load);
        at += 1;
    }
    for (target, source) in loads.into_iter().flatten() {
        if let Some(value) = source.read(slots) {
            store::<false, _>(slots, target, value);
        }
    }
    at
}

/// Where to read `register`: from what the run loaded there, if it did.
#[inline(always)]
fn loaded<'a>(loads: &Loads<'a>, register: Reg) -> Source<'a> {
    for (target, source) in loads.iter().flatten() {
        if *target == register {
            return *source;
        }
    }
    Source::Register(register)
}

/// The key in `register`, when it is an integer or a string.
#[inline(always)]
fn array_key<const FIXED: bool>(
    loads: &Loads<'_>,
    slots: &Tail<'_, FIXED>,
    register: Reg,
) -> Option<ArrayKey> {
    let value = match loaded(loads, register) {
        Source::Constant(value) => value,
        Source::Register(register) => slots.stored(register)?,
        Source::Int(integer) => return Some(ArrayKey::Int(integer)),
        Source::Bool(_) | Source::Null => return None,
    };
    Some(KeyRef::of(value)?.to_key())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calls::registers::Registers;
    use phera_bytecode::ConstId;

    #[test]
    fn keyed_prefix_publishes_only_completed_loads() {
        let (array, key, src) = (Reg(0), Reg(1), Reg(2));
        let load = |id| Instruction::LoadConst {
            dst: key,
            constant: ConstId(id),
        };
        let number = |value| Instruction::LoadInt { dst: src, value };
        let set = Instruction::ArraySet { array, key, src };
        let constants = [
            Value::interned(b"a"),
            Value::interned(b"b"),
            Value::interned(b"3"),
        ];
        for (next_key, next_value) in [
            (load(0), number(9)), // duplicate key
            (load(2), number(9)), // numeric key
            (
                load(1),
                Instruction::Move {
                    dst: src,
                    src: Reg(3),
                },
            ), // undefined
            (load(1), Instruction::Move { dst: src, src: key }), // reads a pending load
        ] {
            let code = [load(0), number(7), set, next_key, next_value, set];
            let mut regs = Registers::new();
            regs.grow_to(4);
            let mut slots = regs.frame_mut(0);
            assert_eq!(
                keyed_prefix(array, &code, &constants, &mut slots, 0),
                Some(3)
            );
            assert_eq!(slots.stored(key), Some(&constants[0]));
            assert_eq!(slots.stored(src), Some(&Value::Int(7)));
            let Some(Value::Array(map)) = slots.stored(array) else {
                panic!()
            };
            assert_eq!(map.len(), 1);
            assert_eq!(
                map.get_interned(phera_value::InternedStr::byte(b'a')),
                Some(&Value::Int(7))
            );
        }
    }
}
