//! [`Aot2Runtime`] for the VM: what compiled code asks of its host.
//!
//! Values cross between the slab of [`Heap`](super::heap::Heap) and the
//! VM's own places (properties, arrays, constants) here. No object with a
//! destructor exists while compiled code runs: the interpreter does not
//! enter it then, and a call that made one does not return to it. Releasing
//! a value therefore never runs PHP code.

use std::cell::Cell;

use phera_bytecode::{BinaryOp, BuiltinUnary, CastKind, SymbolId, TypeMask, UnaryOp};
use phera_bytecode::{ClassKind, Visibility};
use phera_value::{ArrayKey, Object, PhpArray, ShortStr, SlotRead, Value};

use super::abi::{
    Aot2Exit, Aot2Path, Aot2Res, Aot2Runtime, Aot2Val, COMPARE_DECLINED, DeoptFrame, ShadowFrame,
    ShadowParams, SlotMask, walk_steps,
};
use super::arrays::{is_quiet, removable, remove, storable, store};
use super::heap::Heap;
use super::paths;
use super::program::Kind;
use super::world::Target;
use crate::Vm;
use crate::calls::fast_class_constants::ConstantReader;
use crate::calls::fast_properties::{
    PropertyWriter, read_computed_property, read_dynamic_property,
};
use crate::classes::class::ClassOrigin;
use crate::classes::method_table::MethodKind;
use crate::classes::{Class, ClassIndex, MethodBody};
use crate::code_table::FunctionIndex;
use crate::exceptions::TraceOrigin;

/// A number of 48 bits or a float, as PHP compares the two.
#[inline(always)]
fn number(value: Aot2Val) -> Option<f64> {
    if value.is_int48() {
        Some(value.small_int() as f64)
    } else {
        value.is_float().then(|| value.as_float())
    }
}

/// `$guarded == ['*']`: `==` of arrays that hold scalars and more such
/// arrays, which calls nothing and converts nothing.
#[inline(never)]
fn compare_arrays(op: BinaryOp, left: &Value, right: &Value) -> u32 {
    let equal = match op {
        BinaryOp::Equal => true,
        BinaryOp::NotEqual => false,
        _ => return COMPARE_DECLINED,
    };
    match equal_arrays(left, right, 8) {
        Some(same) => u32::from(same == equal),
        None => COMPARE_DECLINED,
    }
}

fn equal_arrays(left: &Value, right: &Value, depth: u32) -> Option<bool> {
    let (Value::Array(left), Value::Array(right)) = (left, right) else {
        return crate::fast_values::binary_condition(BinaryOp::Equal, left, right);
    };
    if left.len() != right.len() {
        return Some(false);
    }
    for (key, value) in left.iter() {
        let Some(other) = right.get(&key) else {
            return Some(false);
        };
        if !equal_arrays(value, other, depth.checked_sub(1)?)? {
            return Some(false);
        }
    }
    Some(true)
}

/// An operator on two numbers, without giving them another form.
#[inline(always)]
fn arithmetic(op: BinaryOp, lhs: Aot2Val, rhs: Aot2Val) -> Option<Aot2Val> {
    if lhs.is_int48() && rhs.is_int48() {
        let (a, b) = (lhs.small_int(), rhs.small_int());
        return match op {
            BinaryOp::Divide if b != 0 && a % b != 0 => Some(Aot2Val::float(a as f64 / b as f64)),
            BinaryOp::Divide if b != 0 => Aot2Val::int48(a / b),
            BinaryOp::Modulo if b != 0 => Aot2Val::int48(a % b),
            BinaryOp::BitwiseAnd => Aot2Val::int48(a & b),
            BinaryOp::BitwiseOr => Aot2Val::int48(a | b),
            BinaryOp::BitwiseXor => Aot2Val::int48(a ^ b),
            BinaryOp::ShiftLeft if (0..16).contains(&b) => Aot2Val::int48(a << b),
            BinaryOp::ShiftRight if (0..64).contains(&b) => Aot2Val::int48(a >> b),
            _ => None,
        };
    }
    let (a, b) = (number(lhs)?, number(rhs)?);
    Some(Aot2Val::float(match op {
        BinaryOp::Add => a + b,
        BinaryOp::Subtract => a - b,
        BinaryOp::Multiply => a * b,
        BinaryOp::Divide if b != 0.0 => a / b,
        _ => return None,
    }))
}

const BINARY: [BinaryOp; 23] = {
    use BinaryOp::*;
    [
        Add,
        Subtract,
        Multiply,
        Divide,
        Modulo,
        Power,
        Concat,
        BitwiseAnd,
        BitwiseOr,
        BitwiseXor,
        ShiftLeft,
        ShiftRight,
        LogicalXor,
        Equal,
        NotEqual,
        Identical,
        NotIdentical,
        Less,
        LessEqual,
        Greater,
        GreaterEqual,
        Spaceship,
        Coalesce,
    ]
};
const _: () = {
    let mut at = 0;
    while at < BINARY.len() {
        assert!(BINARY[at] as usize == at);
        at += 1;
    }
};
const UNARY: [UnaryOp; 4] = [
    UnaryOp::Plus,
    UnaryOp::Negate,
    UnaryOp::Not,
    UnaryOp::BitwiseNot,
];
const CASTS: [CastKind; 5] = [
    CastKind::Bool,
    CastKind::Int,
    CastKind::Float,
    CastKind::String,
    CastKind::Array,
];
const BUILTINS: [BuiltinUnary; 9] = [
    BuiltinUnary::Strlen,
    BuiltinUnary::Count,
    BuiltinUnary::Sizeof,
    BuiltinUnary::IsResource,
    BuiltinUnary::GetType,
    BuiltinUnary::GetClass,
    BuiltinUnary::Defined,
    BuiltinUnary::ObjectId,
    BuiltinUnary::StrToLower,
];

/// Loop turns between two looks at the clock, and how many of those looks
/// before other tasks get a turn.
const TURNS_PER_LOOK: u32 = 1 << 16;
const LOOKS: u32 = 1 << 10;

impl Vm {
    #[inline(never)]
    fn append_copy(&mut self, target: Aot2Val, value: Aot2Val) -> Aot2Res {
        let result = self.concat(target, value);
        if !result.declined() && target.is_rc() {
            self.request_heap_mut().dec(target);
        }
        result
    }

    #[inline(never)]
    fn is_long_text(&self, value: Aot2Val, constant: Aot2Val) -> bool {
        self.request_heap().identical_strings(value, constant)
    }

    #[inline(never)]
    fn identical_values(&self, lhs: Aot2Val, rhs: Aot2Val) -> bool {
        let heap = self.request_heap();
        let (mut a, mut b) = (Value::Null, Value::Null);
        crate::fast_values::identical(heap.view(lhs, &mut a), heap.view(rhs, &mut b))
    }

    #[inline(never)]
    fn binary_values(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res {
        let (mut a, mut b) = (Value::Null, Value::Null);
        let heap = self.request_heap();
        let (left, right) = (heap.view(lhs, &mut a), heap.view(rhs, &mut b));
        // Array union merges keys without inspecting or converting elements.
        // Both inputs are borrowed, including when the result replaces lhs.
        let value = match (BINARY[op as usize], left, right) {
            #[cfg(feature = "aot2-class-queries")]
            (BinaryOp::Add, Value::Array(_), Value::Array(_)) => {
                phera_value::add(left, right, &mut phera_value::NoDiagnostics).ok()
            }
            (op, _, _) => crate::fast_values::plain_binary(op, left, right),
        };
        self.found(value)
    }

    #[inline(never)]
    fn write_any_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool {
        self.request_heap_mut().settle();
        let value = self.request_heap().export(value);
        let Some(object) = self.aot2_object(this) else {
            return false;
        };
        let slot = slot as usize;
        let mut value = Some(value);
        if crate::calls::fast_properties::write_slot_direct(object, slot, &mut value, false) {
            return true;
        }
        Self::fill_slot(object, slot, value)
    }

    #[cold]
    #[inline(never)]
    fn fill_slot(object: &Object, slot: usize, mut value: Option<Value>) -> bool {
        // Not assigned yet: `__set` may want to know.
        let fills = object
            .class
            .as_any()
            .downcast_ref::<Class>()
            .is_some_and(|class| class.property_table().fills_missing_directly());
        fills
            && value.is_some()
            && crate::calls::fast_properties::write_slot_direct(object, slot, &mut value, true)
    }

    /// The bits of the value's own type; none for a resource.
    #[inline(always)]
    pub(super) fn aot2_mask(&self, value: Aot2Val) -> u32 {
        use crate::word_type::WordType;
        value.type_bit().0.into()
    }

    #[inline(always)]
    pub(super) fn aot2_object(&self, handle: u32) -> Option<&Object> {
        let object = self.request_heap().object(handle)?;
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        Some(object)
    }

    /// The value of declared slot `slot`, as a scratch value if `SCRATCH`.
    /// What fits in a word goes from the object into it, and nothing here
    /// needs a register saved; the rest is left to the functions below.
    #[inline]
    fn slot_word<const SCRATCH: bool>(&mut self, this: u32, slot: u32) -> Aot2Res {
        let Some(object) = self.aot2_object(this) else {
            return Aot2Res::DECLINED;
        };
        let read =
            object.with_properties(
                |properties| match properties.slot_entry_fast(slot as usize) {
                    Some(Some(Value::Reference(_))) | None => Err(None),
                    Some(Some(value)) => Heap::read_value(value).map_err(Some),
                    Some(None) => Ok(Aot2Val::UNDEF),
                },
            );
        match read {
            Some(Ok(word)) if !word.is_undef() => Aot2Res::new(word),
            Some(Err(Some((tag, value)))) => {
                Aot2Res::new(self.request_heap_mut().import_cell(tag, value, SCRATCH))
            }
            Some(Err(None)) => self.odd_slot::<SCRATCH>(this, slot),
            _ => Aot2Res::DECLINED,
        }
    }

    #[inline(always)]
    fn slot_result<const SCRATCH: bool>(&mut self, value: Value) -> Aot2Res {
        let heap = self.request_heap_mut();
        Aot2Res::new(if SCRATCH {
            heap.import_scratch(value)
        } else {
            heap.import(value)
        })
    }

    /// A reference, which reads as the value it refers to: `array_pop($this->with)` leaves one in the slot.
    #[cold]
    #[inline(never)]
    fn odd_slot<const SCRATCH: bool>(&mut self, this: u32, slot: u32) -> Aot2Res {
        let read = |properties: &phera_value::Properties| match properties.slot(slot as usize)? {
            value @ Value::Reference(_) => Some(value.deref().clone()),
            _ => None,
        };
        let object = self.aot2_object(this);
        match object.and_then(|object| object.with_properties(read).flatten()) {
            Some(value) => self.slot_result::<SCRATCH>(value),
            None => Aot2Res::DECLINED,
        }
    }

    /// `$object->name`, when it is a plain read.
    #[inline]
    fn named_property(&self, object: Aot2Val, name: u32, mode: u32, func: u32) -> Option<Value> {
        let quiet = is_quiet(mode);
        if !object.is_object() {
            return (quiet && object.is_unset()).then_some(Value::Null);
        }
        let object = self.aot2_object(object.handle())?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let (first, name) = self.aot2_name(name)?;
        let scope = self.aot2_scope(func);
        let table = class.property_table();
        let Some(packed) = table.resolve(self.code.unit_prop_key(first, name), scope) else {
            return read_dynamic_property(&self.code, (first, name), object, table, quiet);
        };
        if !packed.visible_to(scope, &self.classes) || !packed.is_plain_readable() {
            return None;
        }
        match object.read_slot_fast(packed.slot()) {
            SlotRead::Int(value) => Some(Value::Int(value)),
            SlotRead::Float(value) => Some(Value::Float(value)),
            SlotRead::Value(value) => Some(value),
            SlotRead::Missing => (quiet && table.quiet_null_when_missing()).then_some(Value::Null),
            SlotRead::Slow => None,
        }
    }

    /// `$object->{$name}` with a computed name, when it is a plain read.
    #[inline(never)]
    fn computed_property(
        &self,
        object: Aot2Val,
        name: Aot2Val,
        mode: u32,
        func: u32,
    ) -> Option<Value> {
        if !object.is_object() || !name.is_string() {
            return None;
        }
        let object = self.aot2_object(object.handle())?;
        let mut temp = Value::Null;
        let name = self.request_heap().view(name, &mut temp);
        let key = match name {
            Value::InternedStr(name) => ArrayKey::Interned(name),
            Value::String(name) => ArrayKey::String(name.clone()),
            _ => return None,
        };
        let name = str::from_utf8(name.as_str_bytes()?).ok()?;
        if name.starts_with('\0') {
            return None;
        }
        read_computed_property(
            (&self.classes, self.aot2_scope(func)),
            object,
            (name, &key),
            is_quiet(mode),
        )
    }

    /// The value of an initialized static property.
    fn static_value(&mut self, class: u32, name: u32, func: u32, scratch: bool) -> Option<Aot2Val> {
        let slot = self.static_value_slot((class, name, func), |vm| {
            Some(vm.static_slot(class, name, func)?.slot().0)
        })?;
        let storage = self.class_states.existing_slot(slot)?;
        if !storage.initialized.get() || !storage.value_initialized.get() {
            return None;
        }
        let read = {
            let cell = storage.reference.try_borrow().ok()?;
            let value = cell.try_borrow().ok()?;
            if value.is_reference() {
                return None;
            }
            Heap::read_value(&value)
        };
        Some(match read {
            Ok(word) => word,
            Err((tag, value)) => self.request_heap_mut().import_cell(tag, value, scratch),
        })
    }

    fn static_slot(
        &self,
        class: u32,
        name: u32,
        func: u32,
    ) -> Option<crate::classes::property_table::PackedStaticProp> {
        let target = self.classes.class(self.aot2_class(class)?);
        if target.kind == ClassKind::Trait {
            return None;
        }
        let (first, name) = self.aot2_name(name)?;
        let packed = target
            .static_prop_table()
            .get(self.code.unit_prop_key(first, name))?;
        packed
            .visible_to(self.aot2_scope(func), &self.classes)
            .then_some(packed)
    }

    /// The class a computed class operand names now, `Some(None)` when there
    /// is none, and `None` for a value that cannot name one.
    fn class_of_operand(&self, class: Aot2Val) -> Option<Option<ClassIndex>> {
        let mut temp = Value::Null;
        match self.request_heap().view(class, &mut temp) {
            Value::Object(object) => {
                let class = object.class.as_any().downcast_ref::<Class>()?;
                Some(Some(class.index))
            }
            name => {
                let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
                Some(self.classes.get_ref(name).map(|class| class.index))
            }
        }
    }

    /// Whether every declared parameter of a PHP function is by value.
    pub(super) fn takes_values(&self, function: FunctionIndex) -> bool {
        self.code.facts(function).takes_values_only() || {
            let parameters = &self.code.function(function).parameters;
            !parameters.iter().any(|parameter| parameter.by_reference)
        }
    }

    /// Whether an object's class answers a call of this name at all, without
    /// a reference: a PHP method, `__call`, or a plain native method.
    fn answers_method(&self, receiver: Aot2Val, name: u32) -> bool {
        let Some(object) = self.request_heap().object(receiver.handle()) else {
            return false;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let Some((first, name)) = self.aot2_name(name) else {
            return false;
        };
        let key = self.code.unit_name_key(first, name);
        match self.classes.method_table(class).get(key) {
            None => class
                .magic
                .as_ref()
                .is_some_and(|magic| magic.call.is_some()),
            Some(method) => match method.kind() {
                MethodKind::User => false,
                MethodKind::Native => {
                    method.visibility() == Visibility::Public
                        && class.name != "Generator"
                        && self
                            .classes
                            .method_table(class)
                            .extra(method)
                            .is_some_and(|extra| match &extra.method.body {
                                MethodBody::Native(entry) => {
                                    !entry.params.iter().any(|it| it.by_ref)
                                }
                                _ => false,
                            })
                }
                MethodKind::Enum | MethodKind::Closure => false,
            },
        }
    }

    /// A new object of a class whose construction is plain.
    fn aot2_instance(&mut self, class: ClassIndex) -> Option<Value> {
        let class = self.classes.class(class);
        let template = self.classes.template(class)?;
        let destructs = class
            .magic
            .as_ref()
            .is_some_and(|magic| magic.destruct.is_some());
        if destructs
            || class.origin == ClassOrigin::Closure
            || class.origin == ClassOrigin::Native && class.name == "Generator"
            || class.kind != ClassKind::Class
            || class.is_abstract
            || Vm::check_script_construction(class).is_err()
        {
            return None;
        }
        if let Some(constructor) = &class.constructor {
            let MethodBody::User(function) = constructor.body else {
                if !class.is_throwable {
                    return None;
                }
                return self.aot2_throwable(class.index);
            };
            if constructor.visibility != Visibility::Public
                || constructor.is_abstract
                || !self.takes_values(function)
            {
                return None;
            }
        }
        if class.is_throwable {
            return self.aot2_throwable(class.index);
        }
        debug_assert!(template.layout().is_some() || template.is_empty());
        let (class, evaluated) = (class.index, class.evaluated_slot.is_some());
        self.aot2.note_plain(class, evaluated);
        Some(self.plain_instance(class))
    }

    /// A new object of a class [`Self::aot2_instance`] found plain. It takes
    /// over the memory of one that compiled code just gave up, if it can.
    #[inline]
    fn plain_instance(&mut self, class: ClassIndex) -> Value {
        self.request_heap_mut().settle();
        let parked = self.classes.try_take_recycled(class);
        if let Some(object) = parked
            && let Some(template) = self.classes.template(self.classes.class(class))
            && object.init_recycled_from_template(template)
        {
            return Value::Object(object);
        }
        let class = self.classes.class(class).clone();
        let template = self.classes.template(&class).cloned().unwrap_or_default();
        Value::Object(self.classes.allocate_with_properties(class, template))
    }

    /// Gives up the object behind `handle`, whose last reference is gone.
    #[inline(never)]
    fn free_object(&mut self, handle: u32) {
        if let Some(object) = self.request_heap_mut().take_dead(handle) {
            self.classes.recycle_object(object);
        }
    }

    /// A throwable remembers where it was made.
    #[cold]
    #[inline(never)]
    fn aot2_throwable(&mut self, class: ClassIndex) -> Option<Value> {
        if self.aot2.shadows.len() == self.aot2.entry {
            return None;
        }
        let class = self.classes.class(class).clone();
        let template = self.classes.template(&class)?.clone();
        self.flush_shadows();
        let object = self.classes.allocate_with_properties(class, template);
        // The interpreter tries again, and reports it.
        self.initialize_throwable(&object, TraceOrigin::Construction)
            .ok()?;
        Some(Value::Object(object))
    }

    #[cold]
    #[inline(never)]
    fn make_constant(&mut self, constant: u32) -> Aot2Val {
        let value = self.constant_value(constant).unwrap_or_default();
        if let (Value::InternedStr(string), Some(literal)) =
            (&value, self.aot2.literals.get(constant as usize))
        {
            literal.set(Some(string));
        }
        let word = self.request_heap_mut().import_constant(value);
        if let Some(slot) = self.aot2.constants.get_mut(constant as usize) {
            *slot = !word.0;
        }
        word
    }

    #[cold]
    #[inline(never)]
    fn look_at_clock(&mut self) -> bool {
        // Left to the interpreter, which reports it at the same loop.
        self.aot2.rounds.is_multiple_of(TURNS_PER_LOOK * LOOKS)
            || self.check_execution_time().is_err()
    }

    #[inline(always)]
    fn found(&mut self, value: Option<Value>) -> Aot2Res {
        match value {
            Some(value) => Aot2Res::new(self.request_heap_mut().import(value)),
            None => Aot2Res::DECLINED,
        }
    }

    #[inline(always)]
    fn peeked(&mut self, value: Option<Value>) -> Aot2Res {
        match value {
            Some(value) => Aot2Res::new(self.request_heap_mut().import_scratch(value)),
            None => Aot2Res::DECLINED,
        }
    }

    /// Runs `write` on the array in a declared slot.
    fn with_slot_array(
        &mut self,
        (this, slot): (u32, u32),
        write: impl FnOnce(
            &super::heap::Heap,
            &mut std::rc::Rc<phera_value::PhpArray>,
        ) -> Option<Option<Value>>,
    ) -> bool {
        self.request_heap_mut().settle();
        let heap = self.request_heap();
        let Some(object) = self.aot2_object(this) else {
            return false;
        };
        let replaced = object
            .update(|properties| {
                properties.layout()?;
                match properties.slot_mut(slot as usize) {
                    Some(Value::Array(array)) => write(heap, array),
                    // A variable shares the slot, and sees the change too.
                    Some(Value::Reference(cell)) => match &mut *cell.try_borrow_mut().ok()? {
                        Value::Array(array) => write(heap, array),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .flatten();
        replaced.is_some()
    }
}

impl Aot2Runtime for Vm {
    #[inline(always)]
    fn inc_ref(&mut self, value: Aot2Val) {
        self.request_heap_mut().inc(value);
    }
    #[inline(always)]
    fn dec_ref(&mut self, value: Aot2Val) -> bool {
        if self.request_heap_mut().count_down(value) {
            if value.is_object() {
                self.free_object(value.handle());
            } else {
                self.request_heap_mut().release(value.handle());
            }
        }
        true
    }
    #[inline]
    fn release_rc_mask(&mut self, regs: &[Aot2Val], rc_mask: SlotMask) -> bool {
        for register in rc_mask.iter() {
            if let Some(&value) = regs.get(register)
                && value.is_rc()
            {
                let _ = self.dec_ref(value);
            }
        }
        true
    }
    #[inline(never)]
    fn box_wide_int(&mut self, value: i64) -> Aot2Val {
        self.request_heap_mut().import(Value::Int(value))
    }
    fn wide_int(&mut self, value: Aot2Val) -> i64 {
        match self.request_heap().cell(value.handle()) {
            Value::Int(value) => *value,
            _ => 0,
        }
    }
    fn take_wide_int(&mut self, value: Aot2Val) -> i64 {
        let wide = self.wide_int(value);
        self.request_heap_mut().dec(value);
        wide
    }

    #[inline]
    fn type_mask(&mut self, value: Aot2Val) -> u32 {
        self.aot2_mask(value)
    }
    #[inline]
    fn class_of(&mut self, value: Aot2Val) -> u32 {
        match self.request_heap().object(value.handle()) {
            Some(object) if value.is_object() => {
                let class = ClassIndex::from_number(object.class.class_index());
                self.aot2.class_number(class)
            }
            _ => super::abi::NO_CLASS,
        }
    }
    fn instance_of(&mut self, value: Aot2Val, class: u32) -> bool {
        if !value.is_object() {
            return false;
        }
        // A class nobody declared has no instances.
        let (Some(object), Some(class)) = (
            self.request_heap().object(value.handle()),
            self.aot2_class(class),
        ) else {
            return false;
        };
        let own = object.class.as_any().downcast_ref::<Class>();
        own.is_some_and(|own| own.derives_from_index(class))
    }
    fn instance_of_value(&mut self, value: Aot2Val, class: Aot2Val) -> Aot2Res {
        let Some(target) = self.class_of_operand(class) else {
            return Aot2Res::DECLINED;
        };
        let own = value
            .is_object()
            .then(|| self.request_heap().object(value.handle()))
            .flatten()
            .and_then(|object| object.class.as_any().downcast_ref::<Class>());
        let is_one = match (own, target) {
            (Some(own), Some(target)) => own.derives_from_index(target),
            _ => false,
        };
        Aot2Res::new(Aot2Val::bool(is_one))
    }
    fn type_matches(&mut self, value: Aot2Val, type_id: u32) -> bool {
        let Some((first, ty)) = self.aot2_type(type_id) else {
            return false;
        };
        let declared = &self.code.unit(first).types[ty.index()];
        if u32::from(declared.mask.0) & self.aot2_mask(value) != 0 {
            return true;
        }
        if !value.is_object() {
            return false;
        }
        let object = self.request_heap().cell(value.handle());
        crate::types::closure_for_callable(object, declared)
            || crate::class_types::fast_class_type_matches(
                &self.code,
                &self.classes,
                first,
                ty,
                object,
            )
    }

    #[inline]
    fn constant(&mut self, constant: u32) -> Aot2Val {
        match self.aot2.constants.get(constant as usize) {
            Some(&word) if word != 0 => Aot2Val(!word),
            _ => self.make_constant(constant),
        }
    }
    fn collect(&mut self, args: &[Aot2Val], take: u32) -> Aot2Val {
        self.collected(args, take)
    }
    fn assertions_off(&mut self) -> bool {
        self.assertions_disabled()
    }
    fn named_constant(&mut self, symbol: u32) -> Aot2Res {
        let Some((first, local)) = self.aot2_place(Kind::Symbol, symbol) else {
            return Aot2Res::DECLINED;
        };
        let epoch = self.constants.epoch();
        let known = self.code.cache(first).known_constant(local as usize, epoch);
        if known.is_some() {
            return self.found(known);
        }
        let unit = self.code.unit(first).clone();
        match self.constants.fetch(unit, SymbolId(local)) {
            Ok(constant) if constant.deprecated.is_none() => {
                self.code
                    .cache(first)
                    .remember_constant(local as usize, epoch, &constant.value);
                self.found(Some(constant.value))
            }
            _ => Aot2Res::DECLINED,
        }
    }
    fn class_constant(&mut self, class: u32, name: u32, func: u32) -> Aot2Res {
        let value = self.aot2_class(class).and_then(|class| {
            let (first, name) = self.aot2_name(name)?;
            let reader = ConstantReader {
                classes: &self.classes,
                states: &self.class_states,
                cases: &self.enum_cases,
            };
            let key = self.code.unit_prop_key(first, name);
            reader.read(self.aot2_scope(func), self.classes.class(class), key)
        });
        self.found(value)
    }
    fn class_constant_of(&mut self, class: Aot2Val, name: u32, func: u32) -> Aot2Res {
        let value = self.class_of_operand(class).flatten().and_then(|class| {
            let (first, name) = self.aot2_name(name)?;
            let reader = ConstantReader {
                classes: &self.classes,
                states: &self.class_states,
                cases: &self.enum_cases,
            };
            let key = self.code.unit_prop_key(first, name);
            reader.read(self.aot2_scope(func), self.classes.class(class), key)
        });
        self.found(value)
    }
    fn static_variable(&mut self, func: u32, variable: u32) -> Aot2Res {
        let value = self.aot2_function(func).and_then(|function| {
            let key = crate::references::StaticKey {
                function,
                variable: variable as u16,
            };
            match self.static_variables.get(&key)? {
                Value::Reference(cell) => Some(cell.borrow().clone()),
                _ => None,
            }
        });
        self.found(value)
    }
    fn joined(&mut self, func: u32, pc: u32) -> Aot2Val {
        let known = self.request_heap().joined.get(&(func, pc));
        known.copied().unwrap_or(Aot2Val::UNDEF)
    }
    #[cold]
    fn join(&mut self, func: u32, pc: u32, text: Aot2Val) -> Aot2Val {
        let heap = self.request_heap_mut();
        let text = match heap.take(text) {
            Value::String(text) => Value::interned(text.as_bytes()),
            text => text,
        };
        let word = heap.import_constant(text);
        heap.joined.insert((func, pc), word);
        word
    }
    fn symbol_name(&mut self, symbol: u32) -> Aot2Val {
        let name = self
            .aot2_place(Kind::Symbol, symbol)
            .and_then(|(first, local)| {
                let cache = self.code.cache(first);
                Some(cache.class_names.get(local as usize)?.clone())
            });
        self.request_heap_mut().import(name.unwrap_or_default())
    }
    fn class_name(&mut self, class: u32) -> Aot2Val {
        match self.aot2_class(class) {
            Some(class) => {
                let name = self.classes.class(class).name_value.clone();
                self.request_heap_mut().import(name)
            }
            None => Aot2Val::NULL,
        }
    }
    #[inline(always)]
    fn this_value(&mut self, this: u32) -> Aot2Val {
        Aot2Val::object(this, false)
    }

    #[inline(always)]
    fn read_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res {
        self.slot_word::<false>(this, slot)
    }
    #[inline(always)]
    fn peek_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res {
        self.slot_word::<true>(this, slot)
    }
    #[inline]
    fn write_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool {
        // A number over a number: nothing is given up, and nothing noticed.
        if value.is_int48()
            && let Some(object) = self.aot2_object(this)
            && object.write_slot_int_fast(slot as usize, value.small_int(), false)
        {
            return true;
        }
        self.write_any_slot(this, slot, value)
    }
    fn append_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool {
        self.request_heap_mut().settle();
        let mut temp = Value::Null;
        let value = self.request_heap().view(value, &mut temp);
        let Some(object) = self.aot2_object(this) else {
            return false;
        };
        object
            .update(|properties| {
                properties.layout()?;
                let target = properties.slot_mut(slot as usize)?;
                if target.is_reference()
                    && !crate::typed_references::dissolve_property(object, target)
                {
                    return None;
                }
                if crate::fast_values::append_operand(target, value) {
                    return Some(());
                }
                if !matches!(target, Value::InternedStr(_) | Value::String(_)) {
                    return None;
                }
                *target = crate::fast_values::plain_binary(BinaryOp::Concat, target, value)?;
                Some(())
            })
            .flatten()
            .is_some()
    }
    fn change_prop_slot(
        &mut self,
        symbol: u32,
        this: u32,
        slot: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Res {
        let answer = match self.aot2_target(symbol) {
            Target::Native(id) => self.native_on_slot(id, (this, slot), args, take),
            _ => None,
        };
        answer.map_or(Aot2Res::DECLINED, Aot2Res::new)
    }
    fn write_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val], value: Aot2Val) -> bool {
        let value = self.request_heap().export(value);
        self.with_slot_array((this, slot), |heap, array| {
            storable(heap, Some(array), keys).then(|| store(heap, array, keys, value))
        })
    }
    fn unset_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val]) -> bool {
        self.with_slot_array((this, slot), |heap, array| {
            removable(heap, array, keys).then(|| remove(heap, array, keys))
        })
    }

    fn peek_prop(&mut self, object: Aot2Val, name: u32, mode: u32, func: u32) -> Aot2Res {
        let value = self.named_property(object, name, mode, func);
        self.peeked(value)
    }
    fn write_prop(&mut self, object: Aot2Val, name: u32, value: Aot2Val, func: u32) -> bool {
        if !object.is_object() {
            return false;
        }
        self.request_heap_mut().settle();
        let mut value = Some(self.request_heap().export(value));
        let (Some(object), Some((first, name))) =
            (self.aot2_object(object.handle()), self.aot2_name(name))
        else {
            return false;
        };
        let writer = PropertyWriter {
            classes: &self.classes,
            states: &self.class_states,
        };
        let key = self.code.unit_prop_key(first, name);
        writer.write_declared(object, key, self.aot2_scope(func), &mut value)
    }
    #[inline(always)]
    fn static_prop(&mut self, class: u32, name: u32, func: u32) -> Aot2Res {
        self.static_value(class, name, func, false)
            .map_or(Aot2Res::DECLINED, Aot2Res::new)
    }
    #[inline(always)]
    fn peek_static_prop(&mut self, class: u32, name: u32, func: u32) -> Aot2Res {
        self.static_value(class, name, func, true)
            .map_or(Aot2Res::DECLINED, Aot2Res::new)
    }
    fn peek_prop_of(&mut self, object: Aot2Val, name: Aot2Val, mode: u32, func: u32) -> Aot2Res {
        let value = self.computed_property(object, name, mode, func);
        self.peeked(value)
    }
    fn write_static_prop(&mut self, class: u32, name: u32, value: Aot2Val, func: u32) -> bool {
        self.request_heap_mut().settle();
        let value = self.request_heap().export(value);
        self.static_slot(class, name, func)
            .and_then(|packed| {
                let storage = self.class_states.existing_slot(packed.slot())?;
                if !storage.initialized.get()
                    || !storage.value_initialized.get()
                    || !packed.accepts_write(crate::types::own_type(&value))
                {
                    return None;
                }
                let cell = storage.reference.try_borrow().ok()?;
                if std::rc::Rc::strong_count(&cell) != 1 {
                    return None;
                }
                let mut current = cell.try_borrow_mut().ok()?;
                if current.is_reference() {
                    return None;
                }
                let old = std::mem::replace(&mut *current, value);
                drop(current);
                drop(old);
                Some(())
            })
            .is_some()
    }

    #[inline(always)]
    fn dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res {
        self.request_heap_mut().read_element(base, key, mode, false)
    }
    #[inline(always)]
    fn peek_dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res {
        self.request_heap_mut().read_element(base, key, mode, true)
    }
    #[inline(never)]
    fn read_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> Aot2Res {
        self.value_at::<P, true>(base, path, mode)
    }
    #[inline(never)]
    fn peek_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> Aot2Res {
        self.value_at::<P, false>(base, path, mode)
    }
    #[inline(never)]
    fn is_null_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> u32 {
        let test = |value: &Value| matches!(value, Value::Null).into();
        self.test_at(base, path, mode, test, |_, value| value.is_null().into())
    }
    #[inline(never)]
    fn truthy_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> u32 {
        self.test_at(base, path, mode, paths::truthy, |vm, value| {
            if value.is_nan() {
                return COMPARE_DECLINED;
            }
            super::abi::truthy(vm, value).into()
        })
    }
    #[inline(never)]
    fn same_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32, other: Aot2Val) -> u32 {
        let answer = self.walk_from(base, path, mode, |value| self.is_same(value, other));
        if let Some(same) = answer {
            return same.into();
        }
        let found = walk_steps(self, base, path, mode, false);
        if found.declined() {
            return COMPARE_DECLINED;
        }
        super::abi::identical(self, found.val(), other).into()
    }
    #[inline(never)]
    fn is_literal_path<P: Aot2Path>(
        &mut self,
        base: Aot2Val,
        path: P,
        mode: u32,
        constant: u32,
    ) -> u32 {
        if let Some(literal) = self
            .aot2
            .literals
            .get(constant as usize)
            .and_then(Cell::get)
            && let Some(same) = self.walk_from(base, path, mode, |value| match value {
                Value::InternedStr(string) => std::ptr::eq(*string, literal),
                Value::String(string) => string.as_bytes() == literal.as_bytes(),
                _ => false,
            })
        {
            return same.into();
        }
        let other = self.constant(constant);
        self.same_path(base, path, mode, other)
    }
    fn key_exists(&mut self, array: Aot2Val, key: Aot2Val) -> Aot2Res {
        match self.request_heap().has_key(array, key) {
            Some(found) => Aot2Res::new(Aot2Val::bool(found)),
            None => Aot2Res::DECLINED,
        }
    }
    fn in_literal(&mut self, haystack: Aot2Val, needle: Aot2Val, strict: bool) -> Aot2Res {
        let (mut a, mut b) = (Value::Null, Value::Null);
        let heap = self.request_heap();
        let Value::Array(values) = heap.view(haystack, &mut a) else {
            return Aot2Res::DECLINED;
        };
        match crate::calls::fast_natives::literal_contains(
            values,
            heap.view(needle, &mut b),
            strict,
        ) {
            Some(found) => Aot2Res::new(Aot2Val::bool(found)),
            None => Aot2Res::DECLINED,
        }
    }
    #[inline]
    fn byte_at(&mut self, text: Aot2Val, index: i64, mode: u32) -> Aot2Res {
        self.request_heap().read_byte(text, index, mode)
    }
    #[inline]
    fn strlen(&mut self, text: Aot2Val) -> i64 {
        let mut temp = [0; Aot2Val::SMALL_STR_MAX];
        self.request_heap().bytes(text, &mut temp).len() as i64
    }
    #[inline]
    fn count(&mut self, array: Aot2Val) -> i64 {
        if !array.is_heap_array() {
            return 0;
        }
        match self.request_heap().cell(array.handle()) {
            Value::Array(array) => array.len() as i64,
            _ => 0,
        }
    }
    fn make_closure(
        &mut self,
        function: u32,
        place: (u32, u32),
        flags: u32,
        captures: &[Aot2Val],
    ) -> Aot2Res {
        let object = self.closure_object(function, place, flags, captures);
        self.found(object.map(Value::Object))
    }
    fn new_map(&mut self, entries: u32) -> Aot2Val {
        let array = PhpArray::with_map_capacity(entries as usize);
        self.request_heap_mut().import(Value::from(array))
    }
    fn new_array(&mut self, capacity: u32) -> Aot2Val {
        let capacity = u16::try_from(capacity).unwrap_or(phera_bytecode::UNRESERVED_ARRAY_CAPACITY);
        self.request_heap_mut()
            .import(crate::arrays::new_array(capacity))
    }
    #[inline]
    fn array_push(&mut self, array: Aot2Val, value: Aot2Val) -> Aot2Res {
        self.request_heap_mut().push_element(array, value)
    }
    #[inline]
    fn array_set(&mut self, array: Aot2Val, key: Aot2Val, value: Aot2Val) -> Aot2Res {
        self.request_heap_mut().set_element(array, key, value)
    }
    #[inline]
    fn array_fill(&mut self, array: Aot2Val, position: usize, value: Aot2Val) -> Aot2Res {
        self.request_heap_mut().fill_element(array, position, value)
    }
    fn write_dims(&mut self, base: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Res {
        self.request_heap_mut().write_dims(base, keys, value)
    }
    fn unset_dims(&mut self, base: Aot2Val, keys: &[Aot2Val]) -> Aot2Res {
        self.request_heap_mut().unset_dims(base, keys)
    }
    fn new_cell(&mut self, value: Aot2Val) -> Aot2Val {
        let value = self.request_heap_mut().take(value);
        let cell = std::rc::Rc::new(std::cell::RefCell::new(value));
        self.request_heap_mut().import_reference(cell)
    }
    #[inline]
    fn load_cell(&mut self, cell: Aot2Val) -> Aot2Val {
        self.request_heap_mut().load_reference(cell)
    }
    #[inline]
    fn store_cell(&mut self, cell: Aot2Val, value: Aot2Val) {
        self.request_heap_mut().store_reference(cell, value);
    }
    #[inline]
    fn guards_cell(&mut self, cell: Aot2Val) -> bool {
        // No object has a destructor while compiled code runs.
        !cell.is_undef() && self.is_constrained(cell)
    }
    fn write_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> bool {
        !self.is_constrained(cell) && self.request_heap_mut().write_reference(cell, keys, value)
    }
    fn unset_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val]) -> bool {
        self.request_heap_mut().unset_in_reference(cell, keys)
    }
    fn append_cell(&mut self, cell: Aot2Val, value: Aot2Val) -> bool {
        !self.is_constrained(cell) && self.request_heap_mut().append_reference(cell, value)
    }
    fn iter_start(&mut self, subject: Aot2Val) -> Aot2Res {
        if !subject.is_array() && subject != Aot2Val::EMPTY_ARR {
            return Aot2Res::DECLINED;
        }
        match self.request_heap().export(subject) {
            Value::Array(array) => Aot2Res::new(self.request_heap_mut().add_iter(array)),
            _ => Aot2Res::DECLINED,
        }
    }
    #[inline]
    fn iter_next(&mut self, iterator: Aot2Val) -> Aot2Val {
        let Some(iter) = self.request_heap_mut().iter_mut(iterator) else {
            return Aot2Val::UNDEF;
        };
        iter.started = true;
        let Some((at, entry)) = iter
            .next
            .and_then(|at| Some((at, iter.array.entry_at(at)?)))
        else {
            return Aot2Val::UNDEF;
        };
        let value = match entry.1 {
            Value::Reference(_) => entry.1.deref().clone(),
            value => crate::fast::duplicate(value),
        };
        iter.current = Some(at);
        iter.next = iter.array.next_position(at);
        self.request_heap_mut().import(value)
    }
    #[inline]
    fn iter_key(&mut self, iterator: Aot2Val) -> Aot2Val {
        let key = self.request_heap_mut().iter_mut(iterator).and_then(|iter| {
            let (key, _) = iter.array.entry_at(iter.current?)?;
            Some(Value::from(key))
        });
        self.request_heap_mut().import(key.unwrap_or_default())
    }

    #[inline(always)]
    fn binary(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res {
        if let Some(value) = arithmetic(BINARY[op as usize], lhs, rhs) {
            return Aot2Res::new(value);
        }
        self.binary_values(op, lhs, rhs)
    }
    fn unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res {
        let mut temp = Value::Null;
        let value = self.request_heap().view(value, &mut temp);
        let value = crate::fast_values::quiet_unary(UNARY[op as usize], value);
        self.found(value)
    }
    fn cast(&mut self, kind: u32, value: Aot2Val) -> Aot2Res {
        let Some(&kind) = CASTS.get(kind as usize) else {
            return Aot2Res::DECLINED;
        };
        if kind == CastKind::String && value.is_string() {
            if value.is_rc() {
                self.request_heap_mut().inc(value);
            }
            return Aot2Res::new(value);
        }
        if kind == CastKind::String && value.is_int48() {
            let (digits, start) = phera_value::integer_digits(value.small_int());
            let bytes = &digits[start..];
            return Aot2Res::new(
                Aot2Val::small_str(bytes)
                    .unwrap_or_else(|| self.request_heap_mut().import(Value::from_bytes(bytes))),
            );
        }
        // `(int) '07'`: digits too few to need a number parser.
        if kind == CastKind::Int && value.is_small_str() {
            let (bytes, len) = value.small_str_bytes();
            let digits = &bytes[..len];
            if len != 0 && digits.iter().all(u8::is_ascii_digit) {
                let number = digits
                    .iter()
                    .fold(0, |number, digit| number * 10 + i64::from(digit - b'0'));
                return Aot2Res::new(Aot2Val::int48(number).expect("five digits"));
            }
        }
        let mut temp = None;
        let operand = self.request_heap().view_slot(value, &mut temp);
        let answer = match operand {
            Some(Value::Object(object)) if kind == CastKind::Array => {
                self.plain_array_of(object).map(Value::from)
            }
            _ => crate::fast_values::cast_operand(kind, Some(operand)),
        };
        self.found(answer)
    }
    fn inc_dec(&mut self, value: Aot2Val, delta: i32) -> Aot2Res {
        let mut temp = Value::Null;
        let value = match *self.request_heap().view(value, &mut temp) {
            Value::Int(value) => Some(match value.checked_add(delta.into()) {
                Some(sum) => Value::Int(sum),
                None => Value::Float(value as f64 + f64::from(delta)),
            }),
            Value::Double(value) => Some(Value::Float(value.get() + f64::from(delta))),
            _ => None,
        };
        self.found(value)
    }
    fn compare(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> u32 {
        if let (Some(a), Some(b)) = (number(lhs), number(rhs)) {
            return u32::from(match BINARY[op as usize] {
                BinaryOp::Equal => a == b,
                BinaryOp::NotEqual => a != b,
                BinaryOp::Less => a < b,
                BinaryOp::LessEqual => a <= b,
                BinaryOp::Greater => a > b,
                _ => a >= b,
            });
        }
        let (mut a, mut b) = (Value::Null, Value::Null);
        let heap = self.request_heap();
        let (left, right) = (heap.view(lhs, &mut a), heap.view(rhs, &mut b));
        match crate::fast_values::binary_condition(BINARY[op as usize], left, right) {
            Some(holds) => holds.into(),
            None => compare_arrays(BINARY[op as usize], left, right),
        }
    }
    #[inline(always)]
    fn identical(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> bool {
        let heap = self.request_heap();
        if lhs.is_string() && rhs.is_string() {
            return heap.identical_strings(lhs, rhs);
        }
        if lhs.is_unset() || rhs.is_unset() {
            return lhs.is_unset() && rhs.is_unset();
        }
        self.identical_values(lhs, rhs)
    }
    #[inline(always)]
    fn is_text(&mut self, value: Aot2Val, constant: u32, short: bool) -> bool {
        // Only a text that is too long for a word has a cell.
        if value.is_small_str() || short && !value.is_interned_str() {
            return false;
        }
        let constant = self.constant(constant);
        value == constant || !value.is_interned_str() && self.is_long_text(value, constant)
    }
    fn truthy(&mut self, value: Aot2Val) -> bool {
        // The abi helper already handles bool and int48 inline; cover the
        // other scalars here before going through a `Value`.
        if value.is_null() || value.is_undef() {
            return false;
        }
        if value.is_float() {
            return value.as_float() != 0.0;
        }
        if value.is_small_str() {
            let (bytes, len) = value.small_str_bytes();
            let text = &bytes[..len];
            return !text.is_empty() && text != b"0";
        }
        if value == Aot2Val::EMPTY_ARR {
            return false;
        }
        let mut temp = Value::Null;
        phera_value::to_bool(self.request_heap().view(value, &mut temp))
    }
    fn concat(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res {
        if let Some(joined) = Heap::join_short(lhs, rhs) {
            return Aot2Res::new(joined);
        }
        if lhs.is_string() && rhs.is_string() {
            return Aot2Res::new(self.request_heap_mut().concat_strings(lhs, rhs));
        }
        self.binary(BinaryOp::Concat as u32, lhs, rhs)
    }
    #[inline]
    fn append(&mut self, target: Aot2Val, value: Aot2Val) -> Aot2Res {
        if let Some(joined) = Heap::join_short(target, value) {
            return Aot2Res::new(joined);
        }
        let heap = self.request_heap_mut();
        heap.settle();
        if heap.append_string(target, value) {
            return Aot2Res::new(target);
        }
        if target == Aot2Val::EMPTY_STR && value.is_string() {
            if value.is_rc() {
                heap.inc(value);
            }
            return Aot2Res::new(value);
        }
        self.append_copy(target, value)
    }
    fn builtin_unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res {
        let operation = match op.checked_sub(BUILTINS.len() as u32) {
            Some(mask) => BuiltinUnary::TypeCheck(TypeMask(mask as u16)),
            None => BUILTINS[op as usize],
        };
        let heap = self.request_heap();
        let length = match operation {
            BuiltinUnary::Strlen if value.is_string() => {
                let mut temp = [0; Aot2Val::SMALL_STR_MAX];
                Some(heap.bytes(value, &mut temp).len())
            }
            BuiltinUnary::Count | BuiltinUnary::Sizeof if value == Aot2Val::EMPTY_ARR => Some(0),
            BuiltinUnary::Count | BuiltinUnary::Sizeof if value.is_heap_array() => {
                let Value::Array(array) = heap.cell(value.handle()) else {
                    return Aot2Res::DECLINED;
                };
                Some(array.len())
            }
            _ => None,
        };
        if let Some(word) = length.and_then(|n| Aot2Val::int48(n as i64)) {
            return Aot2Res::new(word);
        }
        let mut temp = Value::Null;
        let value = heap.view(value, &mut temp);
        let value = crate::builtin_calls::builtin_value(operation, value);
        self.found(value)
    }

    #[inline(always)]
    fn call_frameless_0(&mut self, native: u32) -> Aot2Res {
        self.call_frameless(native, [], 0)
    }
    #[inline(always)]
    fn call_frameless_1(&mut self, native: u32, a: Aot2Val, take: u32) -> Aot2Res {
        self.call_frameless(native, [a], take)
    }
    #[inline(always)]
    fn call_frameless_2(&mut self, native: u32, a: Aot2Val, b: Aot2Val, take: u32) -> Aot2Res {
        self.call_frameless(native, [a, b], take)
    }
    #[inline(always)]
    fn call_frameless_3(
        &mut self,
        native: u32,
        a: Aot2Val,
        b: Aot2Val,
        c: Aot2Val,
        take: u32,
    ) -> Aot2Res {
        self.call_frameless(native, [a, b, c], take)
    }

    fn call_method_slow(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        self.slow_method(receiver, name, args, take)
    }
    fn call_named_slow(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        self.slow_named(receiver, name, args, take)
    }
    fn try_quiet_function(&mut self, symbol: u32, args: &[Aot2Val], take: u32) -> Option<Aot2Exit> {
        if self.aot2.shadows.len() >= super::frames::SHADOWS {
            return None;
        }
        let answer = match self.aot2_target(symbol) {
            Target::Native(id) => {
                let link = self.quiet_link(id)?;
                if !link.takes(args.len()) {
                    return None;
                }
                if args.len() == 4 {
                    let result = self.quiet_pad(link, args)?;
                    self.release_taken(args, take);
                    return Some(Aot2Exit::Return(result));
                }
                self.borrowed_native(link, args)?
            }
            Target::Intrinsic(query) => {
                let answer = self.answer_query(query, args)?;
                self.release_taken(args, take);
                return Some(self.finish_callee(answer));
            }
            _ => return None,
        };
        self.release_taken(args, take);
        Some(Aot2Exit::Return(self.request_heap_mut().import(answer)))
    }

    // Borrow inputs in place and publish the output only on success.
    fn try_quiet_output(
        &mut self,
        symbol: u32,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Option<Aot2Exit> {
        if refs != 0b100 {
            return None;
        }
        let [first, second, target] = *args else {
            return None;
        };
        if target.is_ref() && self.is_constrained(target) {
            return None;
        }
        if self.aot2.shadows.len() >= super::frames::SHADOWS {
            return None;
        }
        let Target::Native(id) = self.aot2_target(symbol) else {
            return None;
        };
        let link = self.quiet_link(id)?;
        if !link.accepts_string_output() {
            return None;
        }
        let body = self.registry.string_output_body(link.id)?;
        let heap = &self.aot2.heap;
        let (mut a, mut b) = (ShortStr::default(), ShortStr::default());
        let output = std::cell::RefCell::new(Value::Null);
        let pattern = heap.str_ref(first, &mut a)?;
        let text = heap.str_ref(second, &mut b)?;
        let answer = body(&mut self.state, pattern, text, &output)?;
        // Commit only after the handler has accepted both inputs. Dropping
        // the old output can schedule a destructor, checked by finish_callee.
        self.request_heap_mut().settle();
        let output = self.request_heap_mut().import(output.into_inner());
        if target.is_ref() {
            // The variable stays the reference it is.
            self.request_heap_mut().store_reference(target, output);
            self.release_taken(args, take);
        } else {
            self.release_taken(args, take | refs);
            args[2] = output;
        }
        Some(self.finish_callee(answer))
    }

    fn call_function_slow(&mut self, symbol: u32, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.slow_function(symbol, args, take)
    }
    fn call_body_slow(&mut self, func_id: u32, this: u32, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.slow_body(func_id, this, args, take)
    }
    fn call_static_slow(
        &mut self,
        class: u32,
        method_symbol: u32,
        _this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        self.slow_static(class, method_symbol, args, take)
    }
    fn call_value_slow(&mut self, callee: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.slow_value(callee, args, take)
    }
    fn construct_slow(&mut self, object: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.slow_construct(object, args, take)
    }
    fn call_function_refs(
        &mut self,
        symbol: u32,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit {
        self.slow_refs(symbol, args, take, refs)
    }

    fn can_call_method(&mut self, receiver: Aot2Val, name: u32, func: u32) -> bool {
        if !receiver.is_object() {
            return false;
        }
        match self.found_method(receiver, name, func) {
            Some(found) => found.function().is_none_or(|it| self.takes_values(it)),
            None => self.answers_method(receiver, name),
        }
    }
    fn can_call_named(&mut self, receiver: Aot2Val, name: Aot2Val, func: u32) -> bool {
        self.named_method(receiver, name, func)
            .is_some_and(|found| found.function().is_none_or(|it| self.takes_values(it)))
    }
    fn spread(&mut self, source: Aot2Val, args: &mut [Aot2Val], first: usize) -> Option<usize> {
        let mut temp = Value::Null;
        let Value::Array(array) = self.request_heap().view(source, &mut temp) else {
            return None;
        };
        let count = first + array.len();
        let plain = |(key, value): (ArrayKey, &Value)| {
            matches!(key, ArrayKey::Int(_)) && !value.is_reference()
        };
        if count > args.len() || !array.iter().all(plain) {
            return None;
        }
        let array = array.clone();
        for (arg, (_, value)) in args[first..count].iter_mut().zip(array.iter()) {
            *arg = self
                .request_heap_mut()
                .import(crate::fast::duplicate(value));
        }
        self.aot2.spread = true;
        Some(count)
    }
    fn can_call_function(&mut self, symbol: u32) -> bool {
        match self.aot2_target(symbol) {
            Target::Php(function) => self.takes_values(function),
            Target::Native(id) => self
                .registry
                .function_at(id)
                .is_some_and(|entry| !entry.params.iter().any(|it| it.by_ref)),
            Target::Intrinsic(_) => true,
            Target::None => false,
        }
    }
    fn can_call_static(&mut self, class: u32, method_symbol: u32, func: u32) -> bool {
        self.finds_static(class, method_symbol, func)
    }
    #[inline(always)]
    fn class_loaded(&mut self, class: u32) -> bool {
        self.aot2_class(class).is_some()
    }
    fn can_call_value(&mut self, callee: Aot2Val) -> bool {
        callee.is_object()
            && self
                .request_heap()
                .object(callee.handle())
                .and_then(crate::closures::closure_function)
                .is_some_and(|function| self.takes_values(function))
    }
    fn is_builtin(&mut self, symbol: u32) -> bool {
        !matches!(self.aot2_target(symbol), Target::Php(_))
    }
    fn interpret(
        &mut self,
        end: u32,
        written: usize,
        slots: &[u16],
        regs: &mut [Aot2Val],
    ) -> Aot2Exit {
        self.run_bridged(end as usize, written, slots, regs)
    }
    fn clone_object(&mut self, object: Aot2Val) -> Aot2Exit {
        self.slow_clone(object)
    }
    fn instantiate(&mut self, class: u32, _func: u32) -> Aot2Res {
        let Some(class) = self.aot2_class(class) else {
            return Aot2Res::DECLINED;
        };
        let object = match self.aot2.is_plain(class) {
            true => Some(self.plain_instance(class)),
            false => self.aot2_instance(class),
        };
        self.found(object)
    }
    fn constructor_failed(&mut self, _object: Aot2Val) {}

    #[inline]
    fn push_shadow(&mut self, frame: ShadowFrame, params: ShadowParams<'_>) -> bool {
        self.push_shadow_frame(frame, params)
    }
    #[inline]
    fn pop_shadow(&mut self) {
        self.drop_shadow();
    }
    fn throw(&mut self, value: Aot2Val) -> bool {
        if !value.is_object() {
            return false;
        }
        let throwable = self
            .request_heap()
            .object(value.handle())
            .and_then(|object| object.class.as_any().downcast_ref::<Class>())
            .is_some_and(|class| class.is_throwable);
        if throwable {
            self.aot2.exception = Some(self.request_heap().export(value));
        }
        throwable
    }
    fn take_exception(&mut self) -> Aot2Val {
        let exception = self.aot2.exception.take().unwrap_or_default();
        self.request_heap_mut().import(exception)
    }
    fn echo(&mut self, value: Aot2Val) -> bool {
        let gate = crate::output::EchoGate {
            reporter: &self.diagnostic_reporter,
            output: &self.output_writer,
        };
        if !gate.allows() {
            return false;
        }
        match self.request_heap().export(value) {
            Value::InternedStr(string) => self.out(string.as_bytes()),
            Value::String(string) => self.out(string.as_bytes()),
            Value::Int(value) => self.out(value.to_string().as_bytes()),
            _ => return false,
        }
        true
    }
    #[inline(always)]
    fn passes(&mut self, site: u32) {
        if let Some(word) = self.aot2.passed.get_mut(site as usize / 64) {
            *word |= 1 << (site % 64);
        }
    }
    #[inline(always)]
    fn interrupted(&mut self) -> bool {
        self.aot2.rounds = self.aot2.rounds.wrapping_add(1);
        self.aot2.rounds.is_multiple_of(TURNS_PER_LOOK) && self.look_at_clock()
    }
    fn materialize(&mut self, frame: DeoptFrame<'_>) {
        self.record_frame(frame);
    }
    #[inline(always)]
    fn is_switched_off(&mut self, func_id: u32) -> bool {
        let Some(code) = self.code.aot2() else {
            return false;
        };
        code.program.count_call(func_id, &mut self.aot2.until_call);
        code.program.switched_off(func_id)
    }
}
