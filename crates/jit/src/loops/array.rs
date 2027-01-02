//! Arrays and array elements in native loops.
//!
//! ```php
//! while ($left < $middle || $right < $end) {
//!     if ($right >= $end || ($left < $middle && $items[$left]->key <= $items[$right]->key)) {
//!         $sorted[] = $items[$left++];
//!     } else {
//!         $sorted[] = $items[$right++];
//!     }
//! }
//! ```
//!
//! Read-only arrays are held by [`Arrays`] as cloned [`Shared<PhpArray>`]
//! handles for the duration of one native call. Mutated local arrays are
//! moved out of their host register before entry via [`super::Host::take_array`]
//! and unconditionally returned in [`super::Left::registers`], so unique arrays
//! mutate in place with zero copies across slices while shared arrays detach
//! lazily through [`PhpArray::separate`] on the first write.
//!
//! Every helper below is safe Rust (`extern "C" fn`), matching `text.rs`.
//! Read and write helpers return `1` on success and `0` when the loop must exit to the VM
//! (missing key on a plain read, PHP reference, unexpected element type,
//! class mismatch, lazy/uninitialized property, destructor-bearing overwrite,
//! saturated append key, or exceeded memory limit). Nothing is mutated before
//! a `0` return.

use crate::duplicate_for_return;
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, Value as Word, types::I64};
use cranelift_frontend::FunctionBuilder;
use phera_bytecode::Reg;
use phera_value::{KeyRef, PhpArray, Shared, SlotRead, Value};

use super::{Host, WORDS, bits, staged_word};
use smallvec::SmallVec;

/// How many staged element slots native code may hold live at once.
pub(super) const STAGED: usize = 8;

/// How many distinct array-element property sites a loop may use.
pub(super) const ELEM_PROPS: usize = 16;

/// A read-only prefix followed by the arrays taken from local registers.
/// A source, a destination and up to two other inputs fit inline.
pub(super) struct Arrays {
    values: SmallVec<[(u8, Shared<PhpArray>); 4]>,
    borrowed: usize,
    staged: [Value; STAGED],
}

impl Default for Arrays {
    fn default() -> Self {
        Self {
            values: SmallVec::new(),
            borrowed: 0,
            staged: [const { Value::Null }; STAGED],
        }
    }
}

impl Arrays {
    pub fn hold(&mut self, place: u8, array: &Shared<PhpArray>) {
        self.values.push((place, array.clone()));
        self.borrowed += 1;
    }

    /// Take only after every entry guard passed. A host that declines part
    /// way gets all the earlier arrays back through the ordinary exit.
    pub fn take_mutables(&mut self, mutated: u64, host: &mut dyn Host) -> bool {
        for cell in bits(mutated.into()) {
            let Some(array) = host.take_array(Reg(cell as u16)) else {
                return false;
            };
            self.values.push((cell as u8, array));
        }
        true
    }

    /// Nothing moves or resizes these buffers until the native call returns.
    pub fn place(&mut self, words: &mut [u64; WORDS]) {
        if self.values.is_empty() {
            return;
        }
        for (place, array) in &mut self.values {
            words[usize::from(*place)] = std::ptr::from_mut(array).expose_provenance() as u64;
        }
        for (slot, value) in self.staged.iter_mut().enumerate() {
            words[staged_word(slot)] = std::ptr::from_mut(value).expose_provenance() as u64;
        }
    }

    /// Only read-only inputs can be copied into another register.
    pub fn at(&self, word: u64) -> Value {
        let (_, array) = self.values[..self.borrowed]
            .iter()
            .find(|(_, value)| std::ptr::from_ref(value).addr() as u64 == word)
            .expect("array word from a read-only input");
        Value::Array(array.clone())
    }

    /// Another handle on a staged value at an address that native code gives back.
    pub fn staged_at(&self, word: u64) -> Option<Value> {
        let first = self.staged.as_ptr().addr() as u64;
        let diff = word.checked_sub(first)?;
        let stride = size_of::<Value>() as u64;
        if !diff.is_multiple_of(stride) {
            return None;
        }
        self.staged
            .get((diff / stride) as usize)
            .map(Value::duplicate)
    }

    /// Another handle on staged slot `slot`.
    pub fn staged_slot(&self, slot: usize) -> Value {
        self.staged[slot].duplicate()
    }

    pub fn restore(&mut self, registers: &mut Vec<(Reg, Option<Value>)>) {
        registers.extend(
            self.values
                .drain(self.borrowed..)
                .map(|(reg, array)| (Reg(reg.into()), Some(Value::Array(array)))),
        );
    }
}

#[derive(Clone, Copy)]
pub(super) enum SampleKind {
    Null,
    Bool,
    Int,
    Float,
    Text,
    Staged,
}

impl SampleKind {
    pub(super) fn of(value: &Value) -> Option<Self> {
        Some(match value {
            Value::Null => Self::Null,
            Value::Boolean(_) => Self::Bool,
            Value::Int(_) => Self::Int,
            Value::Double(_) => Self::Float,
            Value::String(_) | Value::InternedStr(_) => Self::Text,
            Value::Reference(_) => return None,
            Value::Array(_) | Value::Object(_) | Value::Resource(_) => Self::Staged,
        })
    }
}

/// What native code asks about or performs on arrays.
#[derive(Clone, Copy)]
pub(super) enum ArrayOp {
    /// `count($a)` / `sizeof($a)` -> `i64`.
    Len,
    /// `(bool) $a` (`!is_empty()`) -> `0` or `1`.
    Truth,
    /// `(bool) staged_val` -> `0` (false), `1` (true), `-1` (bail).
    StagedTruth,

    // (array, key, second key or descriptor, output) -> success
    Read {
        sample: SampleKind,
        is_text: bool,
        nested: bool,
        quiet: bool,
    },
    Property {
        sample: SampleKind,
        is_text: bool,
    },

    // isset: -> 0 (bail) | 1 (false) | 2 (true)
    IssetKInt,
    IssetKText,
    Isset2KIntInt,
    Isset2KTextText,

    // Appends (`$a[] = $v`): (array, val) -> 1 (ok) | 0 (bail)
    AppendInt,
    AppendFloat,
    AppendBool,
    AppendNull,
    AppendVal,
    AppendTake,

    // Indexed writes (`$a[$k] = $v`): (array, key, val) -> 1 (ok) | 0 (bail)
    WriteIntKInt,
    WriteFloatKInt,
    WriteBoolKInt,
    WriteNullKInt,
    WriteValKInt,
    WriteTakeKInt,
    WriteIntKText,
    WriteFloatKText,
    WriteBoolKText,
    WriteNullKText,
    WriteValKText,
    WriteTakeKText,
}

impl ArrayOp {
    fn address(self) -> *const () {
        match self {
            Self::Len => array_len as *const (),
            Self::Truth => array_truth as *const (),
            Self::StagedTruth => staged_truth as *const (),

            Self::Read {
                sample,
                is_text,
                nested,
                quiet,
            } => match (is_text, nested) {
                (false, false) => reader::<i64, false>(sample, quiet),
                (true, false) => reader::<&Value, false>(sample, quiet),
                (false, true) => reader::<i64, true>(sample, quiet),
                (true, true) => reader::<&Value, true>(sample, quiet),
            },
            Self::Property {
                sample,
                is_text: true,
            } => property_reader::<&Value>(sample),
            Self::Property {
                sample,
                is_text: false,
            } => property_reader::<i64>(sample),

            Self::IssetKInt => isset_kint as *const (),
            Self::IssetKText => isset_ktext as *const (),
            Self::Isset2KIntInt => isset2_kii as *const (),
            Self::Isset2KTextText => isset2_ktt as *const (),

            Self::AppendInt => append_int as *const (),
            Self::AppendFloat => append_float as *const (),
            Self::AppendBool => append_bool as *const (),
            Self::AppendNull => append_null as *const (),
            Self::AppendVal => append_val as *const (),
            Self::AppendTake => append_take as *const (),

            Self::WriteIntKInt => write_int_kint as *const (),
            Self::WriteFloatKInt => write_float_kint as *const (),
            Self::WriteBoolKInt => write_bool_kint as *const (),
            Self::WriteNullKInt => write_null_kint as *const (),
            Self::WriteValKInt => write_val_kint as *const (),
            Self::WriteTakeKInt => write_take_kint as *const (),
            Self::WriteIntKText => write_int_ktext as *const (),
            Self::WriteFloatKText => write_float_ktext as *const (),
            Self::WriteBoolKText => write_bool_ktext as *const (),
            Self::WriteNullKText => write_null_ktext as *const (),
            Self::WriteValKText => write_val_ktext as *const (),
            Self::WriteTakeKText => write_take_ktext as *const (),
        }
    }

    /// Emits an indirect call passing `args` as `I64` words and returning one `I64`.
    pub fn emit<const N: usize>(self, b: &mut FunctionBuilder<'_>, args: [Word; N]) -> Word {
        let mut signature = Signature::new(b.func.signature.call_conv);
        signature.params.extend([AbiParam::new(I64); N]);
        signature.returns.push(AbiParam::new(I64));
        let signature = b.import_signature(signature);
        let address = b
            .ins()
            .iconst(I64, self.address().expose_provenance() as i64);
        let call = b.ins().call_indirect(signature, address, &args);
        b.inst_results(call)[0]
    }
}

/// Only overwrite scalars and strings. The last visible owner of an
/// object can disappear even when an extra native temporary still holds it.
/// Keeping every source alive also makes staged slot reuse silent.
#[inline]
fn can_overwrite_silently(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Boolean(_)
            | Value::Int(_)
            | Value::Double(_)
            | Value::InternedStr(_)
            | Value::String(_)
    )
}

#[inline]
fn store_staged(dst: &mut Value, value: &Value) -> i64 {
    let Some(value) = duplicate_for_return(value) else {
        return 0;
    };
    *dst = value;
    1
}

#[inline]
fn stage_heap(dst: &mut Value, value: Option<&Value>) -> i64 {
    match value {
        Some(v @ (Value::Object(_) | Value::Array(_) | Value::Resource(_))) => store_staged(dst, v),
        _ => 0,
    }
}

/// The two possible key words in the native ABI. A text word points to a
/// retained Value. KeyRef applies PHP's numeric string rules.
trait Key {
    fn key(&self) -> Option<KeyRef<'_>>;
}

impl Key for i64 {
    #[inline]
    fn key(&self) -> Option<KeyRef<'_>> {
        Some(KeyRef::Int(*self))
    }
}

impl Key for &Value {
    #[inline]
    fn key(&self) -> Option<KeyRef<'_>> {
        KeyRef::of(self)
    }
}

extern "C" fn array_len(array: &Shared<PhpArray>) -> i64 {
    array.len() as i64
}

extern "C" fn array_truth(array: &Shared<PhpArray>) -> i64 {
    i64::from(!array.is_empty())
}

extern "C" fn staged_truth(value: &Value) -> i64 {
    match value {
        Value::Array(array) => i64::from(!array.is_empty()),
        Value::Resource(_) => 1,
        // Object casts may run user code.
        _ => -1,
    }
}

// Tags returned by Object::read_slot_copy_fast.
const NULL: u8 = 1;
const BOOL: u8 = 2;
const INT: u8 = 3;
const FLOAT: u8 = 4;

fn reader<K: Key, const NESTED: bool>(sample: SampleKind, quiet: bool) -> *const () {
    match sample {
        SampleKind::Int => read_scalar::<K, NESTED, INT> as *const (),
        SampleKind::Float => read_scalar::<K, NESTED, FLOAT> as *const (),
        SampleKind::Bool => read_scalar::<K, NESTED, BOOL> as *const (),
        SampleKind::Null if quiet => read_null::<K, NESTED, true> as *const (),
        SampleKind::Null => read_null::<K, NESTED, false> as *const (),
        SampleKind::Text => read_staged::<K, NESTED, true> as *const (),
        SampleKind::Staged => read_staged::<K, NESTED, false> as *const (),
    }
}

/// A missing key differs from a non-array intermediate value. Only a
/// missing key or null is silent on both kinds of quiet read.
#[inline]
fn lookup<K: Key, const NESTED: bool>(
    array: &PhpArray,
    first: K,
    second: K,
) -> Result<Option<&Value>, ()> {
    let found = first.key().ok_or(())?.get(array);
    if !NESTED {
        return Ok(found);
    }
    match found {
        Some(Value::Array(inner)) => Ok(second.key().ok_or(())?.get(inner)),
        None | Some(Value::Null) => Ok(None),
        _ => Err(()),
    }
}

extern "C" fn read_scalar<K: Key, const NESTED: bool, const TAG: u8>(
    array: &Shared<PhpArray>,
    first: K,
    second: K,
    out: &mut u64,
) -> i64 {
    *out = match lookup::<K, NESTED>(array, first, second) {
        Ok(Some(Value::Int(v))) if TAG == INT => *v as u64,
        Ok(Some(Value::Double(v))) if TAG == FLOAT => v.get().to_bits(),
        Ok(Some(Value::Boolean(v))) if TAG == BOOL => u64::from(v.get()),
        _ => return 0,
    };
    1
}

extern "C" fn read_null<K: Key, const NESTED: bool, const QUIET: bool>(
    array: &Shared<PhpArray>,
    first: K,
    second: K,
    _: &mut u64,
) -> i64 {
    match lookup::<K, NESTED>(array, first, second) {
        Ok(Some(Value::Null)) => 1,
        Ok(None) if QUIET => 1,
        _ => 0,
    }
}

extern "C" fn read_staged<K: Key, const NESTED: bool, const TEXT: bool>(
    array: &Shared<PhpArray>,
    first: K,
    second: K,
    dst: &mut Value,
) -> i64 {
    let Ok(found) = lookup::<K, NESTED>(array, first, second) else {
        return 0;
    };
    if !TEXT {
        return stage_heap(dst, found);
    }
    match found {
        Some(v @ (Value::String(_) | Value::InternedStr(_))) => store_staged(dst, v),
        _ => 0,
    }
}

// --- isset ---

#[inline(always)]
fn isset_value(found: Option<&Value>) -> i64 {
    match found {
        None | Some(Value::Null) => 1,
        Some(Value::Reference(_)) => 0,
        Some(_) => 2,
    }
}

extern "C" fn isset_kint(array: &Shared<PhpArray>, key: i64) -> i64 {
    isset_value(array.get_int(key))
}

extern "C" fn isset_ktext(array: &Shared<PhpArray>, key: &Value) -> i64 {
    let Some(key_ref) = KeyRef::of(key) else {
        return 0;
    };
    isset_value(key_ref.get(array))
}

#[inline(always)]
fn isset2_inner(array: &PhpArray, k1: KeyRef<'_>, k2: KeyRef<'_>) -> i64 {
    match k1.get(array) {
        None | Some(Value::Null | Value::Int(_) | Value::Double(_) | Value::Boolean(_)) => 1,
        Some(Value::Array(inner)) => isset_value(k2.get(inner)),
        // String offsets, ArrayAccess objects, references: leave to VM.
        Some(
            Value::String(_)
            | Value::InternedStr(_)
            | Value::Object(_)
            | Value::Resource(_)
            | Value::Reference(_),
        ) => 0,
    }
}

extern "C" fn isset2_kii(array: &Shared<PhpArray>, k1: i64, k2: i64) -> i64 {
    isset2_inner(array, KeyRef::Int(k1), KeyRef::Int(k2))
}

extern "C" fn isset2_ktt(array: &Shared<PhpArray>, k1: &Value, k2: &Value) -> i64 {
    let (Some(k1), Some(k2)) = (KeyRef::of(k1), KeyRef::of(k2)) else {
        return 0;
    };
    isset2_inner(array, k1, k2)
}

// --- Array-element property reads (`$items[$k]->prop`) ---

fn property_reader<K: Key>(sample: SampleKind) -> *const () {
    match sample {
        SampleKind::Int => elem_scalar::<K, INT> as *const (),
        SampleKind::Float => elem_scalar::<K, FLOAT> as *const (),
        SampleKind::Bool => elem_scalar::<K, BOOL> as *const (),
        SampleKind::Null => elem_scalar::<K, NULL> as *const (),
        SampleKind::Text => elem_text::<K> as *const (),
        SampleKind::Staged => unreachable!("only scalar or string properties are lowered"),
    }
}

#[inline]
fn elem_object<K: Key>(
    array: &PhpArray,
    key: K,
    spec: u64,
) -> Option<(&phera_value::Object, usize)> {
    let slot = (spec & 0xffff) as usize;
    let class_index = (spec >> 16) as u32;
    let has_lazy = (spec >> 48) != 0;
    let Value::Object(object) = key.key()?.get(array)? else {
        return None;
    };
    if object.class.class_index() != class_index || (has_lazy && object.lazy().is_some()) {
        return None;
    }
    Some((object, slot))
}

extern "C" fn elem_scalar<K: Key, const TAG: u8>(
    array: &Shared<PhpArray>,
    key: K,
    spec: u64,
    out: &mut u64,
) -> i64 {
    let Some((object, slot)) = elem_object(array, key, spec) else {
        return 0;
    };
    let (tag, bits) = object.read_slot_copy_fast(slot);
    if tag != TAG {
        return 0;
    }
    *out = bits;
    1
}

extern "C" fn elem_text<K: Key>(
    array: &Shared<PhpArray>,
    key: K,
    spec: u64,
    dst: &mut Value,
) -> i64 {
    let Some((object, slot)) = elem_object(array, key, spec) else {
        return 0;
    };
    match object.read_slot_fast(slot) {
        SlotRead::Value(v @ (Value::String(_) | Value::InternedStr(_))) => {
            *dst = v;
            1
        }
        _ => 0,
    }
}

// --- Appends (`$a[] = $v`) ---

#[inline(always)]
fn can_append(array: &PhpArray) -> bool {
    if phera_value::memory::is_exceeded() {
        return false;
    }
    !(array.next_free_index() == Some(i64::MAX) && array.contains_int(i64::MAX))
}

#[inline(always)]
fn append_value(array: &mut Shared<PhpArray>, value: Value) -> i64 {
    if !can_append(array) {
        return 0;
    }
    let _ = PhpArray::separate(array).push(value);
    1
}

extern "C" fn append_int(array: &mut Shared<PhpArray>, val: i64) -> i64 {
    append_value(array, Value::Int(val))
}

extern "C" fn append_float(array: &mut Shared<PhpArray>, bits: u64) -> i64 {
    append_value(array, Value::Float(f64::from_bits(bits)))
}

extern "C" fn append_bool(array: &mut Shared<PhpArray>, val: i64) -> i64 {
    append_value(array, Value::Bool(val != 0))
}

extern "C" fn append_null(array: &mut Shared<PhpArray>) -> i64 {
    append_value(array, Value::Null)
}

extern "C" fn append_val(array: &mut Shared<PhpArray>, val: &Value) -> i64 {
    let Some(value) = duplicate_for_return(val) else {
        return 0;
    };
    append_value(array, value)
}

extern "C" fn append_take(array: &mut Shared<PhpArray>, slot: &mut Value) -> i64 {
    if slot.is_reference() || !can_append(array) {
        return 0;
    }
    let val = std::mem::replace(slot, Value::Null);
    let _ = PhpArray::separate(array).push(val);
    1
}

// --- Indexed writes (`$a[$k] = $v`) ---

#[inline(always)]
fn write_int_key_scalar_fast(
    array: &mut Shared<PhpArray>,
    key: i64,
    value: Value,
) -> Result<(), Value> {
    if let Some(arr) = Shared::get_mut(array)
        && let Some((start, slots)) = arr.list_slots_mut()
        && key >= start
        && let Ok(pos) = usize::try_from(key.abs_diff(start))
        && let Some(Some(existing)) = slots.get_mut(pos)
        && matches!(
            existing,
            Value::Null | Value::Boolean(_) | Value::Int(_) | Value::Double(_)
        )
    {
        *existing = value;
        return Ok(());
    }
    Err(value)
}

#[inline(never)]
fn write_int_key_slow(array: &mut Shared<PhpArray>, key: i64, value: Value) -> i64 {
    if phera_value::memory::is_exceeded() {
        return 0;
    }
    if array
        .get_int(key)
        .is_some_and(|existing| !can_overwrite_silently(existing))
    {
        return 0;
    }
    let old = PhpArray::separate(array).insert_int(key, value);
    drop(old);
    1
}

#[inline(always)]
fn write_int_key(array: &mut Shared<PhpArray>, key: i64, value: Value) -> i64 {
    match write_int_key_scalar_fast(array, key, value) {
        Ok(()) => 1,
        Err(value) => write_int_key_slow(array, key, value),
    }
}

extern "C" fn write_int_kint(array: &mut Shared<PhpArray>, key: i64, val: i64) -> i64 {
    write_int_key(array, key, Value::Int(val))
}

extern "C" fn write_float_kint(array: &mut Shared<PhpArray>, key: i64, bits: u64) -> i64 {
    write_int_key(array, key, Value::Float(f64::from_bits(bits)))
}

extern "C" fn write_bool_kint(array: &mut Shared<PhpArray>, key: i64, val: i64) -> i64 {
    write_int_key(array, key, Value::Bool(val != 0))
}

extern "C" fn write_null_kint(array: &mut Shared<PhpArray>, key: i64) -> i64 {
    write_int_key(array, key, Value::Null)
}

extern "C" fn write_val_kint(array: &mut Shared<PhpArray>, key: i64, val: &Value) -> i64 {
    let Some(value) = duplicate_for_return(val) else {
        return 0;
    };
    write_int_key(array, key, value)
}

extern "C" fn write_take_kint(array: &mut Shared<PhpArray>, key: i64, slot: &mut Value) -> i64 {
    if slot.is_reference() || phera_value::memory::is_exceeded() {
        return 0;
    }
    if array
        .get_int(key)
        .is_some_and(|existing| !can_overwrite_silently(existing))
    {
        return 0;
    }
    let val = std::mem::replace(slot, Value::Null);
    let old = PhpArray::separate(array).insert_int(key, val);
    drop(old);
    1
}

#[inline(always)]
fn write_text_key(array: &mut Shared<PhpArray>, key: &Value, value: Value) -> i64 {
    if phera_value::memory::is_exceeded() {
        return 0;
    }
    let Some(key_ref) = KeyRef::of(key) else {
        return 0;
    };
    if key_ref
        .get(array)
        .is_some_and(|existing| !can_overwrite_silently(existing))
    {
        return 0;
    }
    let old = PhpArray::separate(array).insert(key_ref.to_key(), value);
    drop(old);
    1
}

extern "C" fn write_int_ktext(array: &mut Shared<PhpArray>, key: &Value, val: i64) -> i64 {
    write_text_key(array, key, Value::Int(val))
}

extern "C" fn write_float_ktext(array: &mut Shared<PhpArray>, key: &Value, bits: u64) -> i64 {
    write_text_key(array, key, Value::Float(f64::from_bits(bits)))
}

extern "C" fn write_bool_ktext(array: &mut Shared<PhpArray>, key: &Value, val: i64) -> i64 {
    write_text_key(array, key, Value::Bool(val != 0))
}

extern "C" fn write_null_ktext(array: &mut Shared<PhpArray>, key: &Value) -> i64 {
    write_text_key(array, key, Value::Null)
}

extern "C" fn write_val_ktext(array: &mut Shared<PhpArray>, key: &Value, val: &Value) -> i64 {
    let Some(value) = duplicate_for_return(val) else {
        return 0;
    };
    write_text_key(array, key, value)
}

extern "C" fn write_take_ktext(array: &mut Shared<PhpArray>, key: &Value, slot: &mut Value) -> i64 {
    if slot.is_reference() || phera_value::memory::is_exceeded() {
        return 0;
    }
    let Some(key_ref) = KeyRef::of(key) else {
        return 0;
    };
    if key_ref
        .get(array)
        .is_some_and(|existing| !can_overwrite_silently(existing))
    {
        return 0;
    }
    let val = std::mem::replace(slot, Value::Null);
    let old = PhpArray::separate(array).insert(key_ref.to_key(), val);
    drop(old);
    1
}
