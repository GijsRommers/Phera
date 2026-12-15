//! The common cases that are too long to repeat inside the hot loop.
//!
//! Each is a leaf function over the heap: no PHP code runs, nothing is
//! raised. `UNDEF`, which is never a result, means "not a common case", and
//! nothing has happened then.

use phera_bytecode::{BinaryOp, CastKind, FetchMode};

use super::array::WordKey;
use super::heap::{Heap, IterKind, Payload, WordIter};
use super::val::WordVal;

/// The outcome of comparing two values, one bit each.
pub(super) const LESS: u8 = 1;
pub(super) const EQUAL: u8 = 2;
pub(super) const GREATER: u8 = 4;
/// A comparison with NAN: only `!=` and `!==` hold.
const UNORDERED: u8 = 8;

/// Which outcomes make each operator true, by the operator's number. Other
/// operators have none.
pub(super) const HOLDS: [u8; 32] = {
    let mut holds = [0; 32];
    holds[BinaryOp::Equal as usize] = EQUAL;
    holds[BinaryOp::Identical as usize] = EQUAL;
    holds[BinaryOp::NotEqual as usize] = LESS | GREATER | UNORDERED;
    holds[BinaryOp::NotIdentical as usize] = LESS | GREATER | UNORDERED;
    holds[BinaryOp::Less as usize] = LESS;
    holds[BinaryOp::LessEqual as usize] = LESS | EQUAL;
    holds[BinaryOp::Greater as usize] = GREATER;
    holds[BinaryOp::GreaterEqual as usize] = GREATER | EQUAL;
    holds
};

/// The outcome for two 48-bit integers.
#[inline(always)]
pub(super) const fn order_small(left: WordVal, right: WordVal) -> u8 {
    // Shifting the tag out keeps the order and the sign.
    let (left, right) = ((left.0 << 16) as i64, (right.0 << 16) as i64);
    if left < right {
        LESS
    } else if left == right {
        EQUAL
    } else {
        GREATER
    }
}

const ADD: u8 = BinaryOp::Add as u8;
const SUBTRACT: u8 = BinaryOp::Subtract as u8;
const MULTIPLY: u8 = BinaryOp::Multiply as u8;
const DIVIDE: u8 = BinaryOp::Divide as u8;
const MODULO: u8 = BinaryOp::Modulo as u8;
const CONCAT: u8 = BinaryOp::Concat as u8;
const AND: u8 = BinaryOp::BitwiseAnd as u8;
const OR: u8 = BinaryOp::BitwiseOr as u8;
const XOR: u8 = BinaryOp::BitwiseXor as u8;
const SHIFT_LEFT: u8 = BinaryOp::ShiftLeft as u8;
const SHIFT_RIGHT: u8 = BinaryOp::ShiftRight as u8;
const IDENTICAL: u8 = BinaryOp::Identical as u8;
const NOT_IDENTICAL: u8 = BinaryOp::NotIdentical as u8;
const SPACESHIP: u8 = BinaryOp::Spaceship as u8;

/// Room for the digits of an integer.
const DIGITS: usize = 20;

/// `left op right` for two small integers or two floats, where the loop does
/// it in place. `UNDEF` for anything else, and when the result does not fit.
#[inline(always)]
pub(super) fn arithmetic(op: u8, left: WordVal, right: WordVal) -> WordVal {
    if left.both_int48(right) {
        let (a, b) = (left.small_int(), right.small_int());
        let result = match op {
            ADD => a + b,
            SUBTRACT => a - b,
            MULTIPLY => match a.checked_mul(b) {
                Some(product) => product,
                None => return WordVal::UNDEF,
            },
            MODULO if b > 0 => a % b,
            _ => return WordVal::UNDEF,
        };
        return WordVal::int48(result).unwrap_or(WordVal::UNDEF);
    }
    if left.is_float() && right.is_float() {
        let (a, b) = (left.as_float(), right.as_float());
        return WordVal::float(match op {
            ADD => a + b,
            SUBTRACT => a - b,
            MULTIPLY => a * b,
            _ => return WordVal::UNDEF,
        });
    }
    WordVal::UNDEF
}

impl Heap {
    /// `(int) $x`, `(string) $x` and the others where nothing can warn. The
    /// caller owns the result.
    #[inline(never)]
    pub(super) fn cast_plain(&mut self, to: u8, value: WordVal) -> WordVal {
        const INT: u8 = CastKind::Int as u8;
        const FLOAT: u8 = CastKind::Float as u8;
        const STRING: u8 = CastKind::String as u8;
        const ARRAY: u8 = CastKind::Array as u8;
        /// Floats below this are cut to a small integer exactly.
        const LIMIT: f64 = (1u64 << 47) as f64;
        match to {
            INT if value.is_int48() => value,
            INT if value.is_bool() => WordVal::small(value.is_true().into()),
            INT if value.is_float() && value.as_float().abs() < LIMIT => {
                self.int(value.as_float() as i64)
            }
            FLOAT if value.is_float() => value,
            FLOAT if value.is_int48() => WordVal::float(value.small_int() as f64),
            STRING if value.is_string() => self.own(value),
            STRING if value.is_int48() => {
                let mut buffer = [0; DIGITS];
                self.strings.create(digits_of(value, &mut buffer))
            }
            ARRAY if value.is_array() => self.own(value),
            _ => WordVal::UNDEF,
        }
    }

    /// The start of a loop over an array by value.
    #[inline(never)]
    pub(super) fn start_plain(&mut self, array: WordVal) -> WordVal {
        let subject = self.own(array);
        self.iterator(WordIter {
            subject,
            position: 0,
            walk: 0,
            kind: IterKind::Array,
        })
    }

    /// `left op right` for numbers and strings.
    #[inline(never)]
    pub(super) fn operate(&mut self, op: u8, left: WordVal, right: WordVal) -> WordVal {
        if op == CONCAT {
            return self.join(left, right);
        }
        if HOLDS[usize::from(op & 31)] != 0 {
            return match self.holds(op, left, right) {
                Some(answer) => WordVal::bool(answer),
                None => WordVal::UNDEF,
            };
        }
        if let (Some(a), Some(b)) = (self.as_int(left), self.as_int(right)) {
            return self.integers(op, a, b);
        }
        let (Some(a), Some(b)) = (self.as_number(left), self.as_number(right)) else {
            return WordVal::UNDEF;
        };
        WordVal::float(match op {
            ADD => a + b,
            SUBTRACT => a - b,
            MULTIPLY => a * b,
            DIVIDE if b != 0.0 => a / b,
            _ => return WordVal::UNDEF,
        })
    }

    fn integers(&mut self, op: u8, a: i64, b: i64) -> WordVal {
        let result = match op {
            ADD => a.checked_add(b),
            SUBTRACT => a.checked_sub(b),
            MULTIPLY => a.checked_mul(b),
            DIVIDE if b != 0 && b != -1 => {
                if a % b != 0 {
                    return WordVal::float(a as f64 / b as f64);
                }
                Some(a / b)
            }
            MODULO if b != 0 => Some(a.wrapping_rem(b)),
            AND => Some(a & b),
            OR => Some(a | b),
            XOR => Some(a ^ b),
            SHIFT_LEFT if b >= 0 => Some(if b < 64 { a << b } else { 0 }),
            SHIFT_RIGHT if b >= 0 => Some(a >> b.min(63)),
            SPACESHIP => Some(a.cmp(&b) as i64),
            _ => None,
        };
        match result {
            Some(result) => self.int(result),
            None => WordVal::UNDEF,
        }
    }

    fn as_number(&self, value: WordVal) -> Option<f64> {
        if value.is_float() {
            return Some(value.as_float());
        }
        self.as_int(value).map(|integer| integer as f64)
    }

    /// Whether a comparison holds, for values that compare without a
    /// conversion that could warn.
    #[inline(never)]
    pub(super) fn holds(&self, op: u8, left: WordVal, right: WordVal) -> Option<bool> {
        let exact = op == IDENTICAL || op == NOT_IDENTICAL;
        let outcome = if left.both_int48(right) {
            order_small(left, right)
        } else if left.is_string() && right.is_string() {
            self.order_strings(op, left, right, exact)?
        } else if exact {
            if left.is_float() && right.is_float() {
                order_floats(left.as_float(), right.as_float())
            } else if left.is_wide_int() && right.is_wide_int() {
                if self.as_int(left) == self.as_int(right) {
                    EQUAL
                } else {
                    LESS
                }
            } else if left.is_heap_array() && right.is_heap_array() && left != right
                || left.is_undef()
                || right.is_undef()
                || left.is_ref()
                || right.is_ref()
            {
                return None;
            } else if left == right {
                EQUAL
            } else {
                // Different types, or different constants and objects. An
                // empty array made at run time is still an empty array.
                if left.is_array() && right.is_array() {
                    return None;
                }
                LESS
            }
        } else if let (Some(a), Some(b)) = (self.as_int(left), self.as_int(right)) {
            match a.cmp(&b) {
                std::cmp::Ordering::Less => LESS,
                std::cmp::Ordering::Equal => EQUAL,
                std::cmp::Ordering::Greater => GREATER,
            }
        } else {
            order_floats(self.as_number(left)?, self.as_number(right)?)
        };
        Some(HOLDS[usize::from(op & 31)] & outcome != 0)
    }

    /// Only whether two strings are equal. `==` compares numeric strings as
    /// numbers, so unequal bytes decide only when one is plainly no number.
    fn order_strings(&self, op: u8, left: WordVal, right: WordVal, exact: bool) -> Option<u8> {
        if !exact && op != BinaryOp::Equal as u8 && op != BinaryOp::NotEqual as u8 {
            return None;
        }
        if self.strings.equal(left, right) {
            return Some(EQUAL);
        }
        let wordy = |text: WordVal| {
            self.strings
                .bytes(text)
                .first()
                .is_none_or(|first| first.is_ascii_alphabetic() || *first == b'_')
        };
        (exact || wordy(left) || wordy(right)).then_some(LESS)
    }

    /// `left . right` for strings and integers. The result is new.
    #[inline(never)]
    pub(super) fn join(&mut self, left: WordVal, right: WordVal) -> WordVal {
        let (mut first, mut second) = ([0; DIGITS], [0; DIGITS]);
        match (left.is_string(), right.is_string()) {
            (true, true) => self.strings.concat(left, right),
            (true, false) if right.is_int48() => {
                let digits = digits_of(right, &mut second);
                self.strings.join_bytes(&[], left, digits)
            }
            (false, true) if left.is_int48() => {
                let digits = digits_of(left, &mut first);
                self.strings.join_bytes(digits, right, &[])
            }
            _ => WordVal::UNDEF,
        }
    }

    /// `left .= right`, where the caller gives up its reference to `left`
    /// when there is a result.
    #[inline(never)]
    pub(super) fn extend(&mut self, left: WordVal, right: WordVal) -> WordVal {
        if !left.is_string() {
            return WordVal::UNDEF;
        }
        if right.is_string() {
            return self.strings.append(left, right);
        }
        if !right.is_int48() {
            return WordVal::UNDEF;
        }
        let mut buffer = [0; DIGITS];
        let digits = digits_of(right, &mut buffer);
        let text = self.strings.create(digits);
        let joined = self.strings.append(left, text);
        if self.disown(text) {
            self.strings.free(text.handle());
        }
        joined
    }

    /// `$array[$index]` when it is there, looking through references. The
    /// element stays the array's.
    #[inline(never)]
    pub(super) fn element(&self, array: WordVal, index: WordVal, mode: u8) -> WordVal {
        let array = self.deref(array);
        if !array.is_array() {
            return WordVal::UNDEF;
        }
        let key = if index.is_int48() {
            WordKey::int(index.small_int())
        } else if index.is_string() {
            self.strings.key(index)
        } else {
            return WordVal::UNDEF;
        };
        let found = self
            .array_ref(array)
            .and_then(|array| array.get(key, &self.strings));
        match found {
            Some(found) => self.deref(found),
            None if mode == FetchMode::Read as u8 || mode == FetchMode::Destructure as u8 => {
                WordVal::UNDEF
            }
            None => WordVal::NULL,
        }
    }

    /// `$array[$index] = $value` in an array only the caller holds. `false`
    /// when the key needs a conversion or a reference is in the way. The old
    /// element comes back through `old`.
    #[inline(never)]
    pub(super) fn set_element(
        &mut self,
        array: WordVal,
        index: WordVal,
        value: WordVal,
        old: &mut WordVal,
    ) -> bool {
        let key = if index.is_int48() {
            WordKey::int(index.small_int())
        } else if index.is_string() {
            self.strings.key(index)
        } else {
            return false;
        };
        let target = &mut self.arrays.data[array.handle() as usize];
        match target.find(key, &self.strings) {
            Some(at) => {
                let slot = target.at_mut(at);
                if slot.is_ref() {
                    return false;
                }
                *old = std::mem::replace(slot, value);
            }
            None => {
                target.insert_new(key, value);
                if let Some(key) = key.owned() {
                    self.own(key);
                }
            }
        }
        true
    }

    /// `$object->name[$key] = $value` for an array in a declared property;
    /// without a key for `[]`. Gives the old element, or `None` when nothing
    /// was done.
    #[inline(never)]
    pub(super) fn set_nested(
        &mut self,
        object: u32,
        slot: usize,
        key: WordVal,
        value: WordVal,
    ) -> Option<WordVal> {
        let held = *self.objects.data[object as usize].slots.get(slot)?;
        if !held.is_array() {
            return None;
        }
        let array = self.separate(held);
        self.objects.data[object as usize].slots[slot] = array;
        self.own(value);
        let mut old = WordVal::UNDEF;
        let done = if key.is_undef() {
            self.arrays.data[array.handle() as usize]
                .append(value)
                .is_some()
        } else {
            self.set_element(array, key, value, &mut old)
        };
        if !done {
            // Not the last reference: the caller has one.
            let _ = self.disown(value);
        }
        done.then_some(old)
    }

    /// The next element of a loop over an array: its position, key and
    /// value, which the caller owns. `UNDEF` at the end of the array, and
    /// `None` for another kind of loop.
    #[inline(never)]
    pub(super) fn next_plain(
        &mut self,
        iterator: WordVal,
        keyed: bool,
    ) -> Option<(WordVal, WordVal)> {
        let state = *self.iter_mut(iterator)?;
        if state.kind != IterKind::Array {
            return None;
        }
        let Some(array) = self.array_ref(state.subject) else {
            return Some((WordVal::NULL, WordVal::UNDEF));
        };
        let mut at = state.position as usize;
        while at < array.end() && array.at(at).is_undef() {
            at += 1;
        }
        if at >= array.end() {
            return Some((WordVal::NULL, WordVal::UNDEF));
        }
        let value = self.deref(array.at(at));
        let key = if keyed {
            array.key_at(at)
        } else {
            WordKey::int(0)
        };
        if let Some(state) = self.iter_mut(iterator) {
            state.position = at as u32 + 1;
        }
        let key = match key.as_string() {
            Some(name) => self.own(name),
            None => self.int(key.as_int().unwrap_or_default()),
        };
        Some((key, self.own(value)))
    }

    /// Gives up one reference. `false` when that was the last one of a value
    /// that takes more than a moment to free: the caller releases its parts.
    #[inline(never)]
    pub(super) fn let_go(&mut self, value: WordVal) -> bool {
        !self.disown(value) || self.free_flat(value)
    }

    /// Frees a dead value that holds nothing counted itself: a string, an
    /// array of numbers, a point with two coordinates.
    pub(super) fn free_flat(&mut self, value: WordVal) -> bool {
        if self.free_simple(value) {
            return true;
        }
        let handle = value.handle();
        if value.is_heap_array() {
            let array = &mut self.arrays.data[handle as usize];
            let flat = !array.has_heap_keys() && !array.values().iter().any(|v| v.is_rc());
            if flat {
                array.recycle();
                self.arrays.free(handle);
            }
            return flat;
        }
        if !value.is_object() || value.has_destructor() {
            return false;
        }
        let object = self.object_mut(value);
        let flat = object.dynamic.is_none()
            && matches!(object.payload, Payload::None)
            && !object.slots.iter().any(|slot| slot.is_rc());
        if flat {
            object.slots.clear();
            self.objects.free(handle);
        }
        flat
    }

    /// The bytes `echo` writes for a string or integer.
    #[inline(never)]
    pub(super) fn print(&self, value: WordVal, output: &mut Vec<u8>) -> bool {
        if value.is_string() {
            output.extend_from_slice(&self.strings.bytes(value));
            return true;
        }
        if value.is_int48() {
            let mut buffer = [0; DIGITS];
            output.extend_from_slice(digits_of(value, &mut buffer));
            return true;
        }
        false
    }
}

const fn order_floats(a: f64, b: f64) -> u8 {
    if a < b {
        LESS
    } else if a == b {
        EQUAL
    } else if a > b {
        GREATER
    } else {
        UNORDERED
    }
}

fn digits_of(value: WordVal, buffer: &mut [u8; DIGITS]) -> &[u8] {
    let (digits, start) = phera_value::integer_digits(value.small_int());
    *buffer = digits;
    &buffer[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_leave_the_word_only_when_they_must() {
        let mut heap = Heap::default();
        let edge = WordVal::int48((1 << 47) - 1).expect("the largest small integer");
        let sum = heap.operate(ADD, edge, WordVal::small(1));
        assert!(sum.is_wide_int());
        assert_eq!(heap.as_int(sum), Some(1 << 47));
        let back = heap.operate(SUBTRACT, sum, WordVal::small(1));
        assert_eq!(back, edge);
        let max = heap.int(i64::MAX);
        assert_eq!(heap.operate(ADD, max, WordVal::small(1)), WordVal::UNDEF);
        let min = heap.int(i64::MIN);
        assert_eq!(
            heap.operate(MODULO, min, WordVal::small(-1)),
            WordVal::small(0)
        );
    }

    #[test]
    fn nan_is_different_from_everything() {
        let heap = Heap::default();
        let nan = WordVal::float(f64::NAN);
        assert_eq!(heap.holds(IDENTICAL, nan, nan), Some(false));
        assert_eq!(heap.holds(NOT_IDENTICAL, nan, nan), Some(true));
        assert_eq!(heap.holds(BinaryOp::LessEqual as u8, nan, nan), Some(false));
        let (zero, minus) = (WordVal::float(0.0), WordVal::float(-0.0));
        assert_eq!(heap.holds(IDENTICAL, zero, minus), Some(true));
    }

    #[test]
    fn numeric_strings_are_not_decided_here() {
        let mut heap = Heap::default();
        let (a, b) = (heap.strings.intern(b"1e3"), heap.strings.intern(b"1000"));
        let equal = BinaryOp::Equal as u8;
        assert_eq!(heap.holds(equal, a, b), None);
        assert_eq!(heap.holds(IDENTICAL, a, b), Some(false));
        let word = heap.strings.intern(b"abc");
        assert_eq!(heap.holds(equal, a, word), Some(false));
    }
}
