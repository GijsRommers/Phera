//! Operators on values of any type.
//!
//! The hot loop handles small integers, floats and strings itself. What it
//! declines comes here, and mixed scalars go on to `phera_value`, so that
//! the coercion rules exist once.

use phera_bytecode::{BinaryOp, CastKind, UnaryOp};
use phera_value::Value;

use super::array::WordArray;
use super::classes::is;
use super::convert::DEEPEST;
use super::errors::Severity;
use super::heap::Payload;
use super::val::WordVal;
use super::{Res, WordVm};

/// Whether `op` compares, which makes its result a boolean.
pub const fn is_comparison(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Identical
            | BinaryOp::NotIdentical
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
    )
}

/// How two values compare when neither is less, equal or greater: arrays
/// with different keys, objects of different classes, anything with NAN.
const UNCOMPARABLE: i8 = 2;

/// What stopped a comparison with `===`, which cannot throw by itself.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Nesting {
    #[default]
    Fine,
    /// See [`DEEPEST`].
    TooDeep,
    /// An array holds itself.
    Recursive,
}

/// An array whose elements are being compared, and the one that holds it.
struct Outer<'a> {
    array: WordVal,
    depth: u32,
    outer: Option<&'a Outer<'a>>,
}

/// `a op b` from the order of `a` and `b`.
const fn decide(op: BinaryOp, order: i8) -> bool {
    match op {
        BinaryOp::Equal => order == 0,
        BinaryOp::NotEqual => order != 0,
        BinaryOp::Less => order == -1,
        BinaryOp::LessEqual => order == -1 || order == 0,
        BinaryOp::Greater => order == 1,
        _ => order == 1 || order == 0,
    }
}

impl WordVm<'_> {
    /// `left op right`. The operands stay the caller's; references are
    /// looked through.
    pub(super) fn binary(&mut self, op: BinaryOp, left: WordVal, right: WordVal) -> Res<WordVal> {
        let (left, right) = (
            self.heap.deref(left).or_null(),
            self.heap.deref(right).or_null(),
        );
        match op {
            BinaryOp::Identical | BinaryOp::NotIdentical => {
                return self.compare(op, left, right).map(WordVal::bool);
            }
            BinaryOp::Concat => return self.concat(left, right),
            BinaryOp::LogicalXor => {
                return Ok(WordVal::bool(self.truthy(left)? ^ self.truthy(right)?));
            }
            BinaryOp::Coalesce => {
                let value = if left.is_null() { right } else { left };
                return Ok(self.heap.own(value));
            }
            BinaryOp::Spaceship => {
                let order = self.order(left, right)?;
                return Ok(WordVal::small(if order == UNCOMPARABLE {
                    1
                } else {
                    order.into()
                }));
            }
            _ if is_comparison(op) => return self.compare(op, left, right).map(WordVal::bool),
            BinaryOp::Add if left.is_array() && right.is_array() => {
                return Ok(self.array_union(left, right));
            }
            _ => {}
        }
        if let (Some(a), Some(b)) = (self.heap.as_int(left), self.heap.as_int(right))
            && let Some(result) = self.integer_arithmetic(op, a, b)
        {
            return Ok(result);
        }
        if left.is_object() || right.is_object() {
            // No class of this engine overloads arithmetic.
            let message = format!(
                "Unsupported operand types: {} {} {}",
                self.type_name(left),
                symbol(op),
                self.type_name(right)
            );
            return self.throw_error("TypeError", message);
        }
        let result = self.with_values(&[left, right], |values, diagnostics| {
            crate::ops::binary(op, &values[0], &values[1], diagnostics)
        })?;
        self.from_value(&result)
    }

    /// Integer results that stay integers; overflow, division and errors are
    /// left to the general rules.
    fn integer_arithmetic(&mut self, op: BinaryOp, a: i64, b: i64) -> Option<WordVal> {
        let result = match op {
            BinaryOp::Add => a.checked_add(b)?,
            BinaryOp::Subtract => a.checked_sub(b)?,
            BinaryOp::Multiply => a.checked_mul(b)?,
            BinaryOp::BitwiseAnd => a & b,
            BinaryOp::BitwiseOr => a | b,
            BinaryOp::BitwiseXor => a ^ b,
            _ => return None,
        };
        Some(self.heap.int(result))
    }

    /// `$a + $b` for arrays: the left one, with what only the right has.
    fn array_union(&mut self, left: WordVal, right: WordVal) -> WordVal {
        let mut union = self.heap.copy_array(left);
        union.has_refs |= self
            .heap
            .array_ref(right)
            .is_some_and(|array| array.has_refs);
        for at in 0..self.heap.array_ref(right).map_or(0, WordArray::end) {
            let entry = self
                .heap
                .array_ref(right)
                .map(|array| (array.key_at(at), array.at(at)));
            let Some((key, value)) = entry.filter(|(_, value)| !value.is_undef()) else {
                continue;
            };
            if union.find(key, &self.heap.strings).is_none() {
                if let Some(key) = key.owned() {
                    self.heap.own(key);
                }
                union.insert_new(key, self.heap.own(value));
            }
        }
        self.heap.array(union)
    }

    /// `===`. References inside arrays are looked through.
    pub(super) fn identical(&self, left: WordVal, right: WordVal) -> bool {
        self.identical_in(left, right, None)
    }

    fn identical_in(&self, left: WordVal, right: WordVal, outer: Option<&Outer<'_>>) -> bool {
        let (left, right) = (self.heap.deref(left), self.heap.deref(right));
        if left.is_float() && right.is_float() {
            return left.as_float() == right.as_float();
        }
        if left == right {
            return true;
        }
        if left.is_string() && right.is_string() {
            return self.heap.strings.equal(left, right);
        }
        if left.is_wide_int() && right.is_wide_int() {
            return self.heap.as_int(left) == self.heap.as_int(right);
        }
        if !left.is_array() || !right.is_array() {
            return left.is_unset() && right.is_unset();
        }
        if std::iter::successors(outer, |level| level.outer).any(|level| level.array == left) {
            self.nests.set(Nesting::Recursive);
            return false;
        }
        if self.heap.array_len(left) != self.heap.array_len(right) {
            return false;
        }
        let depth = outer.map_or(0, |level| level.depth + 1);
        if depth > DEEPEST {
            self.nests.set(Nesting::TooDeep);
            return false;
        }
        let level = Outer {
            array: left,
            depth,
            outer,
        };
        let elements = |value| {
            self.heap
                .array_ref(value)
                .into_iter()
                .flat_map(WordArray::iter)
        };
        elements(left)
            .zip(elements(right))
            .all(|((k1, v1), (k2, v2))| {
                let same_key = match (k1.as_string(), k2.as_string()) {
                    (Some(a), Some(b)) => self.heap.strings.equal(a, b),
                    (None, None) => k1.as_int() == k2.as_int(),
                    _ => false,
                };
                same_key && self.identical_in(v1, v2, Some(&level))
            })
    }

    /// A loose comparison with `==`, `<` and so on.
    pub(super) fn compare(&mut self, op: BinaryOp, left: WordVal, right: WordVal) -> Res<bool> {
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical) {
            self.nests.set(Nesting::Fine);
            let identical = self.identical(left, right);
            match self.nests.take() {
                Nesting::Fine => {}
                Nesting::TooDeep => return self.unsupported("comparing arrays nested this deep"),
                Nesting::Recursive => return self.refuse_recursion(),
            }
            return Ok(identical == (op == BinaryOp::Identical));
        }
        // `$a > $b` is `$b < $a`, which matters for the order of warnings
        // and for values that do not compare.
        match op {
            BinaryOp::Greater => Ok(decide(BinaryOp::Less, self.order(right, left)?)),
            BinaryOp::GreaterEqual => Ok(decide(BinaryOp::LessEqual, self.order(right, left)?)),
            _ => Ok(decide(op, self.order(left, right)?)),
        }
    }

    /// `left <=> right`, or [`UNCOMPARABLE`].
    pub(super) fn order(&mut self, left: WordVal, right: WordVal) -> Res<i8> {
        let (left, right) = (
            self.heap.deref(left).or_null(),
            self.heap.deref(right).or_null(),
        );
        if let (Some(a), Some(b)) = (self.heap.as_int(left), self.heap.as_int(right)) {
            return Ok(a.cmp(&b) as i8);
        }
        if left.is_float() && right.is_float() {
            let order = left.as_float().partial_cmp(&right.as_float());
            return Ok(order.map_or(UNCOMPARABLE, |order| order as i8));
        }
        if left.is_array() && right.is_array() || left.is_object() || right.is_object() {
            if self.nesting > DEEPEST {
                return self.unsupported("comparing values nested this deep");
            }
            self.nesting += 1;
            let order = match left.is_array() && right.is_array() {
                true => self.order_arrays(left, right),
                false => self.order_objects(left, right),
            };
            self.nesting -= 1;
            return order;
        }
        // Booleans and null compare by truth, and so do arrays with them.
        let logical = |value: WordVal| value.is_bool() || value.is_null();
        if (logical(left) || logical(right)) && !(left.is_string() || right.is_string()) {
            return Ok(self.is_truthy(left).cmp(&self.is_truthy(right)) as i8);
        }
        if left.is_array() || right.is_array() {
            if left.is_bool() || right.is_bool() {
                return Ok(self.is_truthy(left).cmp(&self.is_truthy(right)) as i8);
            }
            if !left.is_null() && !right.is_null() {
                return Ok(if left.is_array() { 1 } else { -1 });
            }
        }
        let compare = |op: BinaryOp| {
            move |values: &[Value], diagnostics: &mut phera_value::CollectDiagnostics| {
                crate::ops::binary(op, &values[0], &values[1], diagnostics)
                    .map(|result| phera_value::to_bool(&result))
            }
        };
        let operands = [left, right];
        if self.with_values(&operands, compare(BinaryOp::Equal))? {
            return Ok(0);
        }
        if self.with_values(&operands, compare(BinaryOp::Less))? {
            return Ok(-1);
        }
        Ok(
            if self.with_values(&operands, compare(BinaryOp::Greater))? {
                1
            } else {
                UNCOMPARABLE
            },
        )
    }

    /// Arrays compare by size, then by the elements of the left one.
    fn order_arrays(&mut self, left: WordVal, right: WordVal) -> Res<i8> {
        if left == right {
            return Ok(0);
        }
        if self.comparing.contains(&left) {
            return self.refuse_recursion();
        }
        self.comparing.push(left);
        let order = self.order_elements(left, right);
        self.comparing.pop();
        order
    }

    /// The error of comparing an array that holds itself.
    fn refuse_recursion<T>(&mut self) -> Res<T> {
        let message = "Nesting level too deep - recursive dependency?";
        self.throw_error("Error", message.to_owned())
    }

    fn order_elements(&mut self, left: WordVal, right: WordVal) -> Res<i8> {
        let (left_len, right_len) = (self.heap.array_len(left), self.heap.array_len(right));
        if left_len != right_len {
            return Ok(left_len.cmp(&right_len) as i8);
        }
        for at in 0..self.heap.array_ref(left).map_or(0, WordArray::end) {
            let Some(array) = self.heap.array_ref(left) else {
                break;
            };
            let value = array.at(at);
            if value.is_undef() {
                continue;
            }
            let key = array.key_at(at);
            let other = self
                .heap
                .array_ref(right)
                .and_then(|right| right.get(key, &self.heap.strings));
            let Some(other) = other else {
                return Ok(UNCOMPARABLE);
            };
            let order = self.order(value, other)?;
            if order != 0 {
                return Ok(order);
            }
        }
        Ok(0)
    }

    fn order_objects(&mut self, left: WordVal, right: WordVal) -> Res<i8> {
        if left == right {
            return Ok(0);
        }
        if left.is_object() && right.is_object() {
            self.refuse_host_object(left, "comparing objects of an extension")?;
            let (a, b) = (self.heap.object(left), self.heap.object(right));
            if let (Payload::Closure(a), Payload::Closure(b)) = (&a.payload, &b.payload) {
                // `strlen(...) == strlen(...)`, but two `fn` are never equal.
                let same = a.of_callable
                    && b.of_callable
                    && a.callee == b.callee
                    && a.this == b.this
                    && (a.called_class, a.scope) == (b.called_class, b.scope);
                return Ok(if same { 0 } else { UNCOMPARABLE });
            }
            if a.class != b.class {
                return Ok(UNCOMPARABLE);
            }
            let slots = a.slots.len().min(b.slots.len());
            for at in 0..slots {
                let a = self.heap.object(left).slots[at];
                let b = self.heap.object(right).slots[at];
                if a.is_undef() || b.is_undef() {
                    if a != b {
                        return Ok(UNCOMPARABLE);
                    }
                    continue;
                }
                let order = self.order(a, b)?;
                if order != 0 {
                    return Ok(order);
                }
            }
            let dynamic = |vm: &mut Self, object| {
                let copy = vm.heap.object(object).dynamic.clone();
                let mut copy = copy.map_or_else(WordArray::default, |copy| *copy);
                vm.heap.own_elements(&mut copy);
                vm.heap.array(copy)
            };
            let (a, b) = (dynamic(self, left), dynamic(self, right));
            let order = self.order_arrays(a, b);
            self.drop_quietly(a);
            self.drop_quietly(b);
            return order;
        }
        let (object, other) = if left.is_object() {
            (left, right)
        } else {
            (right, left)
        };
        let flip = |order: i8| {
            if left.is_object() || order == UNCOMPARABLE {
                order
            } else {
                -order
            }
        };
        if other.is_bool() || other.is_null() {
            return Ok(flip(1i8 - i8::from(other.is_true())));
        }
        if other.is_string() {
            let class = self.heap.object(object).class;
            if self.classes[class as usize].magic.to_string.is_none() {
                return Ok(flip(1));
            }
            let text = self.to_string_value(object)?;
            let order = self.order(text, other);
            self.release(text)?;
            return Ok(flip(order?));
        }
        if other.is_array() {
            return Ok(flip(1));
        }
        // A number: PHP converts the object to 1 and says so.
        let kind = if other.is_float() { "float" } else { "int" };
        let message = format!(
            "Object of class {} could not be converted to {kind}",
            self.type_name(object)
        );
        self.diagnose(Severity::Notice, &message)?;
        let order = self.order(WordVal::small(1), other)?;
        Ok(flip(order))
    }

    /// `left . right` for any values.
    pub(super) fn concat(&mut self, left: WordVal, right: WordVal) -> Res<WordVal> {
        let left = self.to_string_value(left)?;
        let right = match self.to_string_value(right) {
            Ok(right) => right,
            Err(error) => {
                self.drop_quietly(left);
                return Err(error);
            }
        };
        let joined = self.heap.strings.concat(left, right);
        self.drop_quietly(left);
        self.drop_quietly(right);
        Ok(joined)
    }

    /// A value as a string the caller owns, calling `__toString`.
    pub fn to_string_value(&mut self, value: WordVal) -> Res<WordVal> {
        let value = self.heap.deref(value);
        if value.is_string() {
            return Ok(self.heap.own(value));
        }
        if let Some(integer) = self.heap.as_int(value) {
            let (digits, start) = phera_value::integer_digits(integer);
            return Ok(self.heap.strings.create(&digits[start..]));
        }
        match value {
            WordVal::NULL | WordVal::UNDEF | WordVal::FALSE => return Ok(WordVal::EMPTY_STR),
            WordVal::TRUE => return Ok(WordVal::inline_str(b"1").unwrap_or(WordVal::EMPTY_STR)),
            _ if value.is_array() => {
                self.warn("Array to string conversion")?;
                return Ok(WordVal::inline_str(b"Array").unwrap_or(WordVal::EMPTY_STR));
            }
            _ => {}
        }
        if !value.is_object() {
            let result = self.with_values(&[value], |values, diagnostics| {
                phera_value::to_string_value(&values[0], diagnostics)
            })?;
            return self.from_value(&result);
        }
        let class = self.heap.object(value).class;
        let Some(method) = self.classes[class as usize].magic.to_string else {
            let message = format!(
                "Object of class {} could not be converted to string",
                self.type_name(value)
            );
            return self.throw_error("Error", message);
        };
        let text = self.call_magic(method, value, &[])?;
        let text = self.referent_of(text)?;
        if text.is_string() {
            return Ok(text);
        }
        let class = self.classes[class as usize].display.clone();
        let given = self.type_name(text);
        self.drop_quietly(text);
        let message =
            format!("{class}::__toString(): Return value must be of type string, {given} returned");
        self.throw_error("TypeError", message)
    }

    /// Whether `if ($value)` is taken.
    pub(super) fn truthy(&mut self, value: WordVal) -> Res<bool> {
        let value = self.heap.deref(value);
        if value.is_float() {
            let float = value.as_float();
            if float.is_nan() {
                self.warn("unexpected NAN value was coerced to bool")?;
            }
            return Ok(float != 0.0);
        }
        Ok(self.is_truthy(value))
    }

    /// [`Self::truthy`] where nothing has to be reported.
    #[inline(always)]
    pub(super) fn is_truthy(&self, value: WordVal) -> bool {
        match value {
            WordVal::UNDEF | WordVal::NULL | WordVal::FALSE | WordVal::EMPTY_ARR => false,
            WordVal::TRUE => true,
            _ if value.is_int48() => value.small_int() != 0,
            _ if value.is_float() => value.as_float() != 0.0,
            _ if value.is_string() => !matches!(&*self.heap.strings.bytes(value), b"" | b"0"),
            _ if value.is_heap_array() => self.heap.array_len(value) != 0,
            _ if value.is_ref() => self.is_truthy(self.heap.referent(value)),
            _ => true,
        }
    }

    pub(super) fn unary(&mut self, op: UnaryOp, value: WordVal) -> Res<WordVal> {
        let value = self.heap.deref(value).or_null();
        if op == UnaryOp::Not {
            return Ok(WordVal::bool(!self.truthy(value)?));
        }
        if value.is_float() && op == UnaryOp::Negate {
            return Ok(WordVal::float(-value.as_float()));
        }
        if value.is_object() || value.is_array() {
            let kind = self.type_name(value);
            let message = match op {
                UnaryOp::BitwiseNot => format!("Cannot perform bitwise not on {kind}"),
                // PHP computes `-$x` as `$x * -1`.
                _ => format!("Unsupported operand types: {kind} * int"),
            };
            return self.throw_error("TypeError", message);
        }
        let result = self.with_values(&[value], |values, diagnostics| {
            crate::ops::unary(op, &values[0], diagnostics)
        })?;
        self.from_value(&result)
    }

    /// `(int) $value` and the other casts.
    pub(super) fn cast(&mut self, to: CastKind, value: WordVal) -> Res<WordVal> {
        let value = self.heap.deref(value).or_null();
        match to {
            CastKind::Bool => return Ok(WordVal::bool(self.truthy(value)?)),
            CastKind::String => return self.to_string_value(value),
            CastKind::Void => return Ok(WordVal::NULL),
            CastKind::Array => return self.cast_to_array(value),
            CastKind::Object => return self.cast_to_object(value),
            CastKind::Int if self.heap.as_int(value).is_some() => {
                return Ok(self.heap.own(value));
            }
            CastKind::Float if value.is_float() => return Ok(value),
            CastKind::Int | CastKind::Float => {}
        }
        let (kind, one) = if to == CastKind::Int {
            ("int", WordVal::small(1))
        } else {
            ("float", WordVal::float(1.0))
        };
        if value.is_object() {
            let message = format!(
                "Object of class {} could not be converted to {kind}",
                self.type_name(value)
            );
            self.warn(&message)?;
            return Ok(one);
        }
        if value.is_array() {
            let filled = self.heap.array_len(value) != 0;
            return Ok(match (filled, to) {
                (true, _) => one,
                (false, CastKind::Int) => WordVal::small(0),
                (false, _) => WordVal::float(0.0),
            });
        }
        let result = self.with_values(&[value], |values, diagnostics| {
            Ok(if to == CastKind::Int {
                Value::Int(phera_value::to_int(&values[0], diagnostics)?)
            } else {
                Value::Float(phera_value::to_float(&values[0], diagnostics)?)
            })
        })?;
        self.from_value(&result)
    }

    /// `(array) $value`.
    fn cast_to_array(&mut self, value: WordVal) -> Res<WordVal> {
        if value.is_array() {
            return Ok(self.heap.own(value));
        }
        if value.is_null() {
            return Ok(WordVal::EMPTY_ARR);
        }
        if !value.is_object() {
            let value = self.heap.own(value);
            return Ok(self.heap.array(WordArray::list(vec![value])));
        }
        if let Payload::Array(array) = self.heap.object(value).payload {
            return Ok(self.heap.own(array));
        }
        let class = self.heap.object(value).class;
        if self.classes[class as usize].is(is::CLOSURE) {
            let value = self.heap.own(value);
            return Ok(self.heap.array(WordArray::list(vec![value])));
        }
        // Names of hidden properties carry their scope: "\0Order\0total".
        let mut array = WordArray::default();
        for slot in 0..self.heap.object(value).slots.len() {
            let property = &self.classes[class as usize].properties[slot];
            let owner = match property.visibility {
                phera_bytecode::Visibility::Public => None,
                phera_bytecode::Visibility::Protected => Some("*"),
                phera_bytecode::Visibility::Private => {
                    Some(self.classes[property.declaring as usize].display.as_str())
                }
            };
            let name = self.text(property.name);
            let name = owner.map_or(name.clone(), |owner| format!("\0{owner}\0{name}"));
            let element = self.heap.object(value).slots[slot];
            if !element.is_undef() {
                let name = self.heap.strings.intern(name.as_bytes());
                array.has_refs |= element.is_ref();
                let key = self.heap.strings.key(name);
                array.insert_new(key, self.heap.own(element));
            }
        }
        if let Some(mut dynamic) = self.heap.object(value).dynamic.clone() {
            self.heap.own_elements(&mut dynamic);
            array.has_refs |= dynamic.has_refs;
            for (key, element) in dynamic.iter() {
                // As an array key, the property "1" is the integer 1.
                let key = match key.as_string() {
                    Some(word) => self.heap.strings.key(word),
                    None => key,
                };
                array.insert_new(key, element);
            }
        }
        Ok(self.heap.array(array))
    }

    /// `(object) $value`.
    fn cast_to_object(&mut self, value: WordVal) -> Res<WordVal> {
        if value.is_object() {
            return Ok(self.heap.own(value));
        }
        let class = self.known_class("stdClass");
        let object = self.instantiate(class)?;
        let properties = if value.is_array() {
            let mut properties = WordArray::default();
            let copy = self.heap.copy_array(value);
            properties.has_refs = copy.has_refs;
            for (key, element) in copy.iter() {
                let key = match key.as_int() {
                    Some(number) => {
                        let name = self.heap.strings.create(number.to_string().as_bytes());
                        self.heap.strings.name_key(name)
                    }
                    None => key,
                };
                properties.insert_new(key, element);
            }
            properties
        } else if value.is_null() {
            WordArray::default()
        } else {
            let mut properties = WordArray::default();
            self.add_field(&mut properties, "scalar", value);
            properties
        };
        self.heap.object_mut(object).dynamic = Some(Box::new(properties));
        Ok(object)
    }

    /// `$x++` and `$x--` on a value that is not a small integer: the new
    /// value, which the caller owns.
    pub(super) fn step(&mut self, value: WordVal, up: bool) -> Res<WordVal> {
        if let Some(integer) = self.heap.as_int(value) {
            let next = if up {
                integer.checked_add(1)
            } else {
                integer.checked_sub(1)
            };
            return Ok(match next {
                Some(next) => self.heap.int(next),
                None => WordVal::float(integer as f64 + if up { 1.0 } else { -1.0 }),
            });
        }
        if value.is_object() || value.is_array() {
            let verb = if up { "increment" } else { "decrement" };
            let message = format!("Cannot {verb} {}", self.type_name(value));
            return self.throw_error("TypeError", message);
        }
        let result = self.with_values(&[value.or_null()], |values, diagnostics| {
            if up {
                phera_value::increment(&values[0], diagnostics)
            } else {
                phera_value::decrement(&values[0], diagnostics)
            }
        })?;
        self.from_value(&result)
    }
}

/// An operator as messages write it.
pub const fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Modulo => "%",
        BinaryOp::Power => "**",
        BinaryOp::Concat => ".",
        BinaryOp::BitwiseAnd => "&",
        BinaryOp::BitwiseOr => "|",
        BinaryOp::BitwiseXor => "^",
        BinaryOp::ShiftLeft => "<<",
        BinaryOp::ShiftRight => ">>",
        _ => "",
    }
}
