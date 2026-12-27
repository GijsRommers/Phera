//! Register windows and write-through PHP reference assignment.

use phera_bytecode::{Reg, TypeMask};
use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::{ObjectIds, Value};

use crate::Vm;
use crate::calls::prepared_call::CallKind;
use crate::types::{converted, own_type};

impl Vm {
    /// An undefined CV supplies null. The warning handler can still change
    /// the other operand before the operation uses it.
    pub(crate) async fn warn_missing_operand(
        &mut self,
        register: Reg,
    ) -> Result<bool, NativeError> {
        if !self.is_missing_operand(register) {
            return Ok(false);
        }
        self.read_local(register);
        self.drain_error_handlers().await?;
        Ok(true)
    }

    /// Whether an operand is a variable that was never assigned.
    pub(crate) fn is_missing_operand(&self, register: Reg) -> bool {
        self.current().is_none_or(|frame| {
            frame
                .slots(&self.registers)
                .get(register.index())
                .is_none_or(|slot| slot.is_none())
        })
    }

    /// Whether two registers are one variable, or two names of one.
    pub(crate) fn is_same_variable(&self, one: Reg, other: Reg) -> bool {
        one == other
            || matches!(
                (self.raw_local(one), self.raw_local(other)),
                (Value::Reference(one), Value::Reference(other)) if Shared::ptr_eq(&one, &other)
            )
    }

    /// `[...$nope]`: PHP refuses the null of a missing variable even when the
    /// warning's handler threw, whose exception is then the previous one.
    pub(crate) async fn refuse_missing_operand(
        &mut self,
        register: Reg,
        refusal: impl FnOnce() -> NativeError,
    ) -> Result<(), NativeError> {
        match self.warn_missing_operand(register).await {
            Ok(false) => Ok(()),
            Ok(true) => Err(refusal()),
            Err(thrown) => Err(self.chain_exceptions(thrown, refusal())),
        }
    }

    /// The value of a local variable, or `None` when it was never assigned.
    /// A PHP reference is followed to the value it points at.
    pub(crate) fn read_defined_local(&self, register: Reg) -> Option<Value> {
        let slot = self
            .current()?
            .slots(&self.registers)
            .get(register.index())?;
        Some(slot.as_ref().as_ref()?.deref().clone())
    }

    /// Like `read_defined_local`, but an unassigned variable warns
    /// ("Undefined variable $name") and reads as null, as in PHP.
    pub(crate) fn read_local(&mut self, register: Reg) -> Value {
        if let Some(value) = self.read_defined_local(register) {
            return value;
        }
        if let Some(name) = self
            .current()
            .and_then(|frame| {
                frame
                    .function()
                    .locals
                    .get(register.index())
                    .and_then(|name| frame.unit().names.get(name.index()))
            })
            .cloned()
        {
            self.warn(format!("Undefined variable ${name}"));
        }
        Value::Null
    }

    /// Assignment updates the shared cell when a local already holds a PHP reference.
    #[inline]
    pub(crate) fn assign_local(&mut self, register: Reg, value: Value) -> Result<(), NativeError> {
        self.assign_and_convert(register, value)?;
        Ok(())
    }

    /// Assigns `value` to a variable. Answers what it became, when the
    /// variable is a reference whose type converted it.
    pub(crate) fn assign_and_convert(
        &mut self,
        register: Reg,
        value: Value,
    ) -> Result<Option<Value>, NativeError> {
        let reference = self.current().and_then(|frame| {
            match self.registers.stored_at(frame.base() + register.index())? {
                Some(Value::Reference(reference)) if register.index() < frame.count() => {
                    Some(reference.clone())
                }
                _ => None,
            }
        });
        if let Some(reference) = reference {
            let given = own_type(&value);
            let raised = self.error_handlers.pending.len();
            let value = self.check_reference_assignment(&reference, value)?;
            let converted = converted(given, &value);
            if self.reports_first(raised, &converted) {
                self.store_local(register, value, None)?;
                return Ok(converted);
            }
            *reference
                .try_borrow_mut()
                .map_err(|_| internal_error!("borrowed reference"))? = value;
            return Ok(converted);
        }
        self.set(register, value);
        Ok(None)
    }
}

mod storage;

use storage::Slot;
pub(crate) use storage::{Arguments, Operand, OperandRef};

const _: () = assert!(size_of::<Slot>() == 16);

/// Borrow a by-value argument without constructing a diagnostic on a
/// reference conflict. The caller can still perform the original send.
#[inline(always)]
pub(super) fn borrow_operand(value: &Value) -> Option<phera_value::ValueRef<'_>> {
    match value {
        Value::Reference(cell) => Some(phera_value::ValueRef::Indirect(cell.try_borrow().ok()?)),
        value => Some(phera_value::ValueRef::Direct(value)),
    }
}

impl std::ops::Deref for Operand<'_> {
    type Target = Option<Value>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}

/// A single register stack shared by calls. The storage module defines the
/// slot representation, including how values cross the native slice ABI.
#[derive(Default)]
pub(crate) struct Registers {
    slots: Vec<Slot>,
    top: usize,
}

impl Registers {
    pub(crate) fn heap_bytes(&self) -> usize {
        self.slots.capacity() * size_of::<Slot>()
    }
    pub(crate) fn new() -> Self {
        Self::default()
    }
    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.top
    }
    #[inline(always)]
    pub(crate) fn grow_to(&mut self, end: usize) {
        if self.top < end {
            if self.slots.len() < end {
                self.grow_backing(end);
            }
            self.top = end;
        }
    }
    #[cold]
    fn grow_backing(&mut self, end: usize) {
        self.slots.resize(end + 64, Slot::default());
    }
    pub(crate) fn insert_undefined(&mut self, index: usize) {
        self.slots.insert(index, Slot::default());
        self.top += 1;
    }
    pub(crate) fn push_undefined(&mut self) {
        self.grow_to(self.top + 1);
    }
    #[inline]
    pub(crate) fn truncate(&mut self, base: usize) {
        if base < self.top {
            self.clear_arguments(base, self.top - base);
            self.top = base;
        }
    }
    #[inline]
    pub(crate) fn clear_arguments(&mut self, base: usize, count: usize) {
        if let Some(words) = self.slots.get_mut(base..base + count) {
            for word in words {
                if word.is_some() {
                    crate::fast::write_slot(word, None);
                }
            }
        }
    }
    pub(crate) fn release_prepared(&mut self, start: usize, end: usize) {
        debug_assert!(self.slots[end..self.top].iter().all(Option::is_none));
        self.top = end;
        self.truncate(start);
    }
    /// Whether releasing the registers from `start` to `end` could free an
    /// object, and so run a destructor.
    pub(crate) fn frees_any(&self, start: usize, end: usize) -> bool {
        self.slots
            .get(start..end)
            .is_some_and(|slots| slots.iter().any(crate::fast::frees_on_drop))
    }
    /// Release locals in PHP order, then the saved receiver or closure.
    #[inline(always)]
    pub(crate) fn release_returned(&mut self, start: usize, base: usize) {
        self.truncate(base);
        if start + 1 == self.top {
            // A method's receiver is the only prefix slot on the common path.
            match self.take_defined(start) {
                Some(Value::Object(object)) => drop(object),
                other => drop(other),
            }
            self.top = start;
        } else {
            self.truncate(start);
        }
    }
    /// Leaves the window at `base` of a frame of `kind`: moves the value in
    /// its register `source` (null without one) to `target`, a register of
    /// the caller, and empties the window. `false`, with nothing changed,
    /// when `accepts` does not have the whole kind of the value (see
    /// [`crate::types::whole_kind`]), and when the old value of `target` has
    /// to be released. `GUARDED` where a value can have a destructor: once
    /// one is due, [`Registers::release_frame`] goes on.
    #[inline(always)]
    pub(super) fn leave_window<const GUARDED: bool>(
        &mut self,
        ids: &ObjectIds,
        (base, kind): (usize, CallKind),
        source: Option<Reg>,
        target: usize,
        accepts: TypeMask,
    ) -> bool {
        let count = self.top - base;
        let Some((callers, window)) = self.slots.split_at_mut_checked(base) else {
            return false;
        };
        let Some(window) = window.get_mut(..count) else {
            return false;
        };
        let Some(target) = callers.get_mut(target) else {
            return false;
        };
        if !crate::fast::holds_plain(target) {
            return false;
        }
        // The result first: no value is then held while the others go. The
        // old value of `target` owns nothing.
        match source {
            Some(source) => {
                let Some(slot) = window.get_mut(source.index()) else {
                    return false;
                };
                if !accepts.contains(crate::types::whole_kind(slot)) {
                    return false;
                }
                std::mem::swap(slot, target);
            }
            None => {
                if !accepts.intersects(TypeMask::NULL.union(TypeMask::VOID)) {
                    return false;
                }
                crate::fast::write_slot(target, Some(Value::Null));
            }
        }
        if GUARDED && ids.has_doomed() {
            self.release_frame(ids, base - kind.prefix(), base);
            return true;
        }
        if release_each::<GUARDED>(ids, window).is_some() {
            self.release_frame(ids, base - kind.prefix(), base);
            return true;
        }
        self.top = base;
        if kind == CallKind::Method {
            if let Some(Value::Object(this)) = callers.last_mut().and_then(Option::take) {
                drop(this);
            }
            self.top = base - 1;
        } else if kind != CallKind::Function {
            if GUARDED {
                self.release_frame(ids, base - kind.prefix(), base);
            } else {
                self.truncate(base - kind.prefix());
            }
        }
        true
    }
    /// Empties a window from `base` for the frame's next call, `GUARDED`
    /// where a value can have a destructor (see
    /// [`Registers::release_frame`]).
    #[inline]
    pub(super) fn release_locals<const GUARDED: bool>(&mut self, ids: &ObjectIds, base: usize) {
        if GUARDED {
            self.release_frame(ids, base, base);
        } else {
            self.truncate(base);
        }
    }
    /// The same where a value can have a destructor: what comes after it
    /// waits until that has run, as PHP releases it then
    /// ([`phera_value::Unreleased`]). Only a value that frees something can
    /// make one due, so nothing else is followed by a look at the queue.
    #[inline(never)]
    pub(crate) fn release_frame(&mut self, ids: &ObjectIds, start: usize, base: usize) {
        for range in [base..self.top, start..base] {
            let first = range.start;
            let Some(slots) = self.slots.get_mut(range) else {
                continue;
            };
            if ids.has_doomed() {
                return self.release_in_order(ids, start, base, first);
            }
            if let Some(count) = release_each::<true>(ids, slots) {
                return self.release_in_order(ids, start, base, first + count);
            }
        }
        self.top = start;
    }
    /// The rest of [`Registers::release_frame`], from register `next` on,
    /// once something waits for the interpreter.
    #[cold]
    #[inline(never)]
    fn release_in_order(&mut self, ids: &ObjectIds, start: usize, base: usize, next: usize) {
        let mut order = if next >= base {
            (next..self.top).chain(start..base)
        } else {
            (next..base).chain(0..0)
        };
        while let Some(index) = order.next() {
            let Some(value) = self.take_defined(index) else {
                continue;
            };
            if ids.holds_released() {
                let mut rest = vec![value];
                rest.extend(order.filter_map(|index| self.take_defined(index)));
                rest.reverse();
                ids.release_later(rest);
                break;
            }
            drop(value);
        }
        self.top = start;
    }
    /// Puts what a call through a closure's own method holds at the end of
    /// the window that is about to be released: PHP lets go of it after the
    /// function's variables ([`super::frame_extras::FrameExtras::take_outliving`]).
    /// The window starts at `start`.
    #[inline]
    pub(crate) fn keep_past_locals(
        &mut self,
        start: usize,
        invoked: Option<Box<super::frame_extras::Invoked>>,
    ) {
        let Some(invoked) = invoked else {
            return;
        };
        if invoked.bound {
            // The copy of the closure and its `$this` are of its own frame.
            for own in [start + 1, start] {
                if let Some(value) = self.take_defined(own) {
                    self.append(value);
                }
            }
        }
        self.append(Value::Array(invoked.arguments));
        if let Some(closure) = invoked.closure {
            self.append(Value::Object(closure));
        }
    }
    fn append(&mut self, value: Value) {
        let end = self.top;
        self.grow_to(end + 1);
        self.put_empty(end, value);
    }
    /// Takes the values of a frame out, the first one to release last.
    pub(crate) fn take_frame(&mut self, start: usize, base: usize) -> Vec<Value> {
        let order = (start..base).rev().chain((base..self.top).rev());
        let values = order.filter_map(|index| self.take_defined(index)).collect();
        self.top = start;
        values
    }
    /// Moves the window from `start` to the end of `out`, whose buffer has
    /// only empty slots past its end, as this one has: the slots change
    /// places, so that nothing is dropped or looked at.
    #[inline]
    pub(crate) fn detach(&mut self, start: usize, out: &mut Registers) -> Result<(), NativeError> {
        let Some(count) = self.top.checked_sub(start) else {
            return Err(internal_error!("generator register window"));
        };
        let dest = out.top;
        out.grow_exact(dest + count);
        out.slots[dest..dest + count].swap_with_slice(&mut self.slots[start..start + count]);
        self.top = start;
        Ok(())
    }
    /// Moves the window that [`Registers::detach`] kept in `src` to the end.
    #[inline]
    pub(crate) fn attach(&mut self, src: &mut Registers) {
        let (start, count) = (self.top, src.top);
        self.grow_to(start + count);
        debug_assert!(
            self.slots[start..start + count].iter().all(Option::is_none),
            "a slot past the end of the registers is defined"
        );
        self.slots[start..start + count].swap_with_slice(&mut src.slots[..count]);
        src.top = 0;
    }
    /// [`Registers::grow_to`] without room to spare: a detached window
    /// keeps its size.
    #[inline]
    fn grow_exact(&mut self, end: usize) {
        if self.slots.len() < end {
            self.slots.reserve_exact(end - self.slots.len());
            self.slots.resize(end, Slot::default());
        }
        self.top = self.top.max(end);
    }
    #[inline(always)]
    pub(crate) fn move_slot(&mut self, from: usize, to: usize) {
        self.slots.swap(from, to);
    }
    /// Defined, and usable as a by-value argument or return without
    /// dereferencing a PHP reference.
    #[inline(always)]
    pub(crate) fn plain_value(&self, index: usize) -> bool {
        matches!(self.slots.get(index), Some(Some(value)) if !value.is_reference())
    }

    /// The caller allocated this entire window at once. Check its bounds
    /// once too. On a decline every source register is still intact, and the
    /// first empty slot of the window is where the copying stopped.
    #[inline]
    pub(super) fn copy_site_window(
        &mut self,
        caller: usize,
        first: usize,
        args: &[phera_bytecode::SiteArgument],
        first_mask: Option<phera_bytecode::TypeMask>,
        masks: &[phera_bytecode::TypeMask],
    ) -> bool {
        let (source, window) = self.slots.split_at_mut(first);
        let source = &source[caller..];
        let target = &mut window[..args.len()];
        for (i, (arg, dst)) in args.iter().zip(target).enumerate() {
            let Some(src) = source.get(arg.register().index()) else {
                return false;
            };
            let mask = if i == 0 {
                first_mask
            } else {
                masks.get(i).copied()
            };
            debug_assert!(dst.is_none());
            let Some(value) = src else {
                return false;
            };
            if value.is_reference()
                || mask.is_some_and(|m| !m.intersects(crate::types::own_type(value)))
            {
                return false;
            }
            storage::write_new(dst, crate::fast::duplicate(value));
        }
        true
    }

    #[inline]
    pub(crate) fn transfer_arguments(
        &mut self,
        from: usize,
        base: usize,
        count: usize,
        copy: bool,
    ) {
        let (caller, callee) = self.slots.split_at_mut(base);
        let source = &mut caller[from..from + count];
        let target = &mut callee[..count];
        if copy {
            for (src, dst) in source.iter().zip(target) {
                storage::copy_slot(src, dst);
            }
        } else {
            source.swap_with_slice(target);
        }
    }

    #[inline(always)]
    pub(crate) fn take(&mut self, index: usize) -> Value {
        self.take_defined(index).unwrap_or_default()
    }
    #[inline(always)]
    pub(crate) fn take_defined(&mut self, index: usize) -> Option<Value> {
        self.slots.get_mut(index)?.take()
    }
    pub(crate) fn swap_value(&mut self, index: usize, value: &mut Option<Value>) {
        if let Some(slot) = self.slot_mut_at(index) {
            std::mem::swap(slot, value);
        }
    }
    #[inline(always)]
    pub(crate) fn put(&mut self, index: usize, value: Value) {
        crate::fast::write_slot(&mut self.slots[index], Some(value));
    }
    #[inline(always)]
    pub(crate) fn put_empty(&mut self, index: usize, value: Value) {
        storage::write_new(&mut self.slots[index], value);
    }

    /// Gives the fresh method window at `start` its `$this`: the object in
    /// register `receiver`, moved if the call has `taken` it.
    #[inline(always)]
    pub(super) fn place_receiver(&mut self, receiver: usize, start: usize, taken: bool) {
        if taken {
            self.move_slot(receiver, start);
        } else if let Some(Some(Value::Object(object))) = self.slots.get(receiver) {
            let object = object.clone();
            self.put_empty(start, Value::Object(object));
        }
    }

    #[inline(always)]
    pub(crate) fn put_fast(&mut self, index: usize, value: Value) {
        storage::write_return(&mut self.slots[index], value);
    }
    #[inline(always)]
    pub(crate) fn string_at(&self, index: usize) -> Option<phera_value::StrRef<'_>> {
        storage::string(self.slots.get(index)?)
    }

    /// Keep a numeric-looking string intact until the array lookup. Dynamic
    /// property names use string_at instead and never normalize integer keys.
    #[inline]
    pub(super) fn array_key_at(&self, index: usize) -> Option<phera_value::KeyRef<'_>> {
        phera_value::KeyRef::of(self.value_at(index)?)
    }

    /// The value in one slot, if there is one.
    #[inline(always)]
    pub(crate) fn value_at(&self, index: usize) -> Option<&phera_value::Value> {
        self.slots.get(index)?.as_ref()
    }
    #[inline(always)]
    pub(crate) fn slot_at(&self, index: usize) -> Option<Operand<'_>> {
        self.slots.get(index).map(Operand)
    }
    #[inline(always)]
    pub(super) fn array_mut_at(
        &mut self,
        index: usize,
    ) -> Option<&mut Shared<phera_value::PhpArray>> {
        storage::array_mut(self.slots.get_mut(index)?)
    }

    /// The callback can change the array, but cannot change the slot's type.
    /// A borrowed reference cell is a decline, just like a non-array.
    #[inline]
    pub(super) fn update_array<R>(
        &mut self,
        index: usize,
        update: impl FnOnce(&mut Shared<phera_value::PhpArray>) -> R,
    ) -> Option<R> {
        if let Some(Some(Value::Reference(cell))) = self.stored_at(index) {
            let mut value = cell.try_borrow_mut().ok()?;
            let Value::Array(array) = &mut *value else {
                return None;
            };
            return Some(update(array));
        }
        Some(update(self.array_mut_at(index)?))
    }

    #[inline(always)]
    pub(crate) fn slot_mut_at(&mut self, index: usize) -> Option<&mut Option<Value>> {
        self.slots.get_mut(index)
    }
    #[inline(always)]
    pub(crate) fn stored_at(&self, index: usize) -> Option<&Option<Value>> {
        self.slots.get(index)
    }
    #[inline(always)]
    pub(crate) fn one(&self, index: usize) -> Single<'_> {
        Single(self.slot_at(index))
    }
    #[inline(always)]
    pub(crate) fn one_mut(&mut self, index: usize) -> &mut [Option<Value>] {
        self.slot_mut_at(index)
            .map_or(&mut [], std::slice::from_mut)
    }
    /// Lend the caller’s contiguous register slice directly to the native handler.
    #[inline]
    pub(crate) fn with_arguments<R>(
        &self,
        base: usize,
        count: usize,
        read: impl FnOnce(&[Option<Value>]) -> R,
    ) -> R {
        read(self.window(base, count).slots)
    }

    pub(crate) fn values(&self, base: usize, count: usize) -> Arguments<'_> {
        self.window(base, count).values()
    }
    #[inline(always)]
    pub(crate) fn window(&self, base: usize, count: usize) -> Read<'_> {
        Read {
            slots: self.slots.get(base..base + count).unwrap_or_default(),
        }
    }
    #[inline(always)]
    pub(crate) fn tail_mut(&mut self, base: usize) -> Tail<'_> {
        Tail {
            slots: &mut self.slots[base..],
            receiver: None,
        }
    }
    /// The registers from `base` on, and the receiver before them.
    #[inline(always)]
    pub(crate) fn frame_mut(&mut self, base: usize) -> Tail<'_> {
        let (prefix, slots) = self.slots.split_at_mut(base);
        let receiver = prefix.last();
        Tail { slots, receiver }
    }
    #[inline(always)]
    pub(crate) fn window_at(&mut self, base: usize) -> Option<Window<'_>> {
        let end = base + WINDOW;
        if self.slots.len() < end {
            self.grow_backing(end);
        }
        let (prefix, slots) = self.slots.get_mut(..end)?.split_at_mut(base);
        let receiver = prefix.last();
        Some(Tail { slots, receiver })
    }
}

/// One borrowed operand exposed as a zero- or one-element slice.
pub(crate) struct Single<'a>(Option<Operand<'a>>);
impl Single<'_> {
    #[inline(always)]
    pub(crate) fn as_slice(&self) -> &[Option<Value>] {
        self.0.as_deref().map_or(&[], std::slice::from_ref)
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Read<'a> {
    slots: &'a [Slot],
}
impl<'a> Read<'a> {
    #[inline(always)]
    pub(crate) fn get(&self, index: usize) -> Option<Operand<'a>> {
        self.slots.get(index).map(Operand)
    }
    pub(crate) fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = Operand<'a>> + ExactSizeIterator + 'a {
        self.slots.iter().map(Operand)
    }
}
pub(crate) const WINDOW: usize = 256;
pub(crate) type Window<'a> = Tail<'a, true>;
pub(crate) struct Tail<'a, const FIXED: bool = false> {
    slots: &'a mut [Slot],
    receiver: Option<&'a Slot>,
}
impl<const FIXED: bool> Tail<'_, FIXED> {
    /// The same window for one call that is not inlined. The loop's own
    /// `Tail` then stays out of memory that such a call could write, and the
    /// compiler still knows how long the window is after it: otherwise every
    /// later register access checks its bounds.
    #[inline(always)]
    pub(crate) fn lent(&mut self) -> Tail<'_, FIXED> {
        Tail {
            slots: &mut *self.slots,
            receiver: self.receiver,
        }
    }
    #[inline(always)]
    pub(crate) fn get(&self, index: usize) -> Option<Operand<'_>> {
        self.slots.get(index).map(Operand)
    }
    #[inline(always)]
    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut Option<Value>> {
        self.slots.get_mut(index)
    }
    #[inline]
    pub(crate) fn target_source(
        &mut self,
        target: Reg,
        source: Reg,
    ) -> Option<(&mut Value, Operand<'_>)> {
        storage::target_source(
            self.slots
                .get_disjoint_mut([Self::index(target), Self::index(source)])
                .ok()?,
        )
    }
    /// Two registers at once, the first to change; `None` when they are one.
    #[inline(always)]
    pub(crate) fn target_and_source(
        &mut self,
        target: Reg,
        source: Reg,
    ) -> Option<(&mut Option<Value>, &Option<Value>)> {
        let [target, source] = self
            .slots
            .get_disjoint_mut([Self::index(target), Self::index(source)])
            .ok()?;
        Some((target, source))
    }
    pub(crate) fn receiver(&self) -> Option<&Value> {
        self.receiver?.as_ref()
    }
}
/// The window position of register `register`: its low byte, always below
/// [`WINDOW`], so that indexing the window needs no bounds check.
#[inline(always)]
pub(crate) fn slot(register: phera_bytecode::Reg) -> usize {
    usize::from(register.0 as u8)
}

impl<const FIXED: bool> Tail<'_, FIXED> {
    #[inline(always)]
    fn index(register: Reg) -> usize {
        if FIXED {
            slot(register)
        } else {
            register.index()
        }
    }
    #[inline(always)]
    pub(crate) fn string(&self, register: Reg) -> Option<phera_value::StrRef<'_>> {
        storage::string(self.slots.get(Self::index(register))?)
    }

    #[inline(always)]
    pub(crate) fn stored(&self, register: Reg) -> Option<&Value> {
        self.slots.get(Self::index(register))?.as_ref()
    }

    #[inline(always)]
    pub(crate) fn slot(&self, register: Reg) -> Option<Operand<'_>> {
        self.get(Self::index(register))
    }
    #[inline(always)]
    pub(crate) fn array_mut(
        &mut self,
        register: Reg,
    ) -> Option<&mut Shared<phera_value::PhpArray>> {
        storage::array_mut(self.slots.get_mut(Self::index(register))?)
    }

    #[inline(always)]
    pub(crate) fn slot_mut(&mut self, register: Reg) -> Option<&mut Option<Value>> {
        self.get_mut(Self::index(register))
    }
    /// The `count` registers from `base` on.
    #[inline(always)]
    pub(crate) fn arguments(&self, base: Reg, count: usize) -> Option<&[Option<Value>]> {
        let base = Self::index(base);
        self.slots.get(base..base + count)
    }
    #[inline(always)]
    pub(crate) fn empty_range(&self, base: usize, count: usize) -> bool {
        self.slots
            .get(base..base + count)
            .is_some_and(|slots| slots.iter().all(Option::is_none))
    }

    #[inline(always)]
    pub(crate) fn holds_reference(&self, reg: Reg) -> bool {
        let Some(slot) = self.slots.get(Self::index(reg)) else {
            return false;
        };
        matches!(slot, Some(Value::Reference(_)))
    }

    /// Keep a scalar condition in its register representation. Interned
    /// strings still need the PHP string test, including the special "0".
    #[inline(always)]
    pub(crate) fn truthy(&self, reg: Reg) -> Option<bool> {
        let operand = self.slot(reg)?;
        Some(match operand.as_ref().as_ref()? {
            Value::Boolean(value) => value.get(),
            // A NaN condition warns at the branch, including through an alias.
            Value::Double(value) if value.get().is_nan() => return None,
            Value::Reference(_) => return None,
            other => phera_value::to_bool(other),
        })
    }

    /// The temporary has a single owner. Move its slot and release the old
    /// destination in place.
    #[inline(always)]
    pub(crate) fn assign_take<const GUARDED: bool>(
        &mut self,
        dst: Reg,
        src: Reg,
    ) -> crate::fast::ScalarStep {
        use crate::fast::ScalarStep;
        let (from, to) = (Self::index(src), Self::index(dst));
        let Some(source) = self.slots.get(from) else {
            return ScalarStep::Fallback;
        };
        if to >= self.slots.len()
            || matches!(source, None | Some(Value::Reference(_)))
            || self.holds_reference(dst)
        {
            return ScalarStep::Fallback;
        }
        if from == to {
            return ScalarStep::Complete;
        }
        self.slots.swap(from, to);
        self.clear::<GUARDED>(src)
    }

    #[inline(always)]
    pub(crate) fn integer(&self, register: Reg) -> Option<i64> {
        storage::integer(self.slots.get(Self::index(register))?)
    }
    #[inline(always)]
    pub(crate) fn store<const GUARDED: bool>(
        &mut self,
        register: Reg,
        value: Value,
    ) -> crate::fast::ScalarStep {
        use crate::fast::ScalarStep;
        let Some(word) = self.slots.get_mut(Self::index(register)) else {
            return ScalarStep::Fallback;
        };
        let released = GUARDED && crate::fast::frees_on_drop(word);
        crate::fast::write_slot(word, Some(value));
        if released {
            ScalarStep::Released
        } else {
            ScalarStep::Complete
        }
    }
    #[inline(always)]
    pub(crate) fn clear<const GUARDED: bool>(&mut self, register: Reg) -> crate::fast::ScalarStep {
        use crate::fast::ScalarStep;
        let Some(word) = self.slots.get_mut(Self::index(register)) else {
            return ScalarStep::Fallback;
        };
        let released = GUARDED && crate::fast::frees_on_drop(word);
        crate::fast::write_slot(word, None);
        if released {
            ScalarStep::Released
        } else {
            ScalarStep::Complete
        }
    }
}

impl Drop for Registers {
    fn drop(&mut self) {
        // Explicitly release live registers in PHP order.
        self.truncate(0);
    }
}

impl crate::snapshot::ForkCopy for Registers {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let mut copy = Self {
            slots: vec![Slot::default(); self.top],
            top: self.top,
        };
        for (index, slot) in self.window(0, self.top).iter().enumerate() {
            if let Some(value) = slot.as_ref().fork_copy(fork) {
                copy.put(index, value);
            }
        }
        copy
    }
}

/// Empties `slots` in order. `GUARDED` where a value can have a destructor:
/// how many slots are empty when one is due, which has to run before the rest
/// goes. The queue was empty before, and one flag says whether it still is.
#[inline(always)]
fn release_each<const GUARDED: bool>(
    ids: &ObjectIds,
    slots: &mut [Option<Value>],
) -> Option<usize> {
    for (index, slot) in slots.iter_mut().enumerate() {
        if slot.is_none() {
            continue;
        }
        let queues = GUARDED && crate::fast::owns_heap_values(slot);
        crate::fast::write_slot(slot, None);
        if queues && ids.has_doomed() {
            return Some(index + 1);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::rc::Rc;

    use super::Registers;
    use crate::snapshot::ForkCopy;
    use phera_value::{Fork, NativeFork, Object, ObjectIds, Resource, Value};

    struct TestNatives;

    impl NativeFork for TestNatives {
        fn fork_native(
            &self,
            _object: &Object,
            _state: &dyn Any,
            _fork: &mut Fork<'_>,
        ) -> Result<Box<dyn Any>, String> {
            Err("unexpected native".into())
        }

        fn fork_resource(
            &self,
            _resource: &Resource,
            _fork: &mut Fork<'_>,
        ) -> Result<Resource, String> {
            Err("unexpected resource".into())
        }
    }

    #[test]
    fn a_declined_method_window_releases_only_the_partial_copies() {
        use phera_bytecode::{Reg, SiteArgument, TypeMask};
        use phera_value::PhpArray;

        let mut regs = Registers::new();
        regs.grow_to(5);
        let array = phera_value::Shared::new(PhpArray::from_values([Value::Int(7)], 1));
        regs.put(1, Value::Array(array.clone()));
        *regs.slot_mut_at(2).unwrap() = Some(Value::Int(9));
        let reference = phera_value::Shared::new(std::cell::RefCell::new(Value::Int(9)));
        regs.put(3, Value::Reference(reference.clone()));
        let _held = reference.borrow_mut();
        let masks = [TypeMask::ARRAY, TypeMask::INT];
        // The second argument is a reference, undefined, missing or mistyped.
        for second in [2, 3, 500, 0] {
            regs.grow_to(8);
            let args = [
                SiteArgument::Local(Reg(0)),
                SiteArgument::Value(Reg(second)),
            ];
            assert!(!regs.copy_site_window(1, 6, &args, Some(masks[0]), &masks));
            assert_eq!(phera_value::Shared::strong_count(&array), 3);
            regs.truncate(5);
            assert_eq!(phera_value::Shared::strong_count(&array), 2);
        }
        regs.grow_to(9);
        let args = [
            SiteArgument::Local(Reg(0)),
            SiteArgument::Value(Reg(1)),
            SiteArgument::Local(Reg(0)),
        ];
        assert!(regs.copy_site_window(1, 6, &args, Some(masks[0]), &masks));
        assert_eq!(phera_value::Shared::strong_count(&array), 4);
        assert_eq!(regs.take(7), Value::Int(9));
        regs.release_returned(5, 6);
        assert_eq!(phera_value::Shared::strong_count(&array), 2);
        assert_eq!(regs.take(2), Value::Int(9));
        assert_eq!(phera_value::Shared::strong_count(&reference), 2);
    }

    #[test]
    fn a_window_is_left_only_with_a_result_its_caller_can_take() {
        use crate::calls::prepared_call::CallKind;
        use crate::types::ANY_KIND;
        use phera_bytecode::{Reg, TypeMask};
        use phera_value::PhpArray;

        let ids = ObjectIds::default();
        let array = phera_value::Shared::new(PhpArray::from_values([Value::Int(7)], 1));
        let reference = phera_value::Shared::new(std::cell::RefCell::new(Value::Int(3)));
        let mut regs = Registers::new();
        regs.grow_to(9);
        regs.put(0, Value::Int(1));
        regs.put(1, Value::Array(array.clone()));
        regs.put(3, Value::Array(array.clone()));
        regs.put(4, Value::Reference(reference));
        regs.put(5, Value::Bool(false));
        let window = (3, CallKind::Method);
        let mut leave = |source: Option<u16>, target, accepts| {
            regs.leave_window::<false>(&ids, window, source.map(Reg), target, accepts)
        };
        // A reference, an empty register, a type that has only one of the
        // booleans or none of the value, no result for a type that needs
        // one, and a target whose old value has to be released.
        assert!(!leave(Some(1), 0, ANY_KIND));
        assert!(!leave(Some(3), 0, ANY_KIND));
        assert!(!leave(Some(2), 0, TypeMask::FALSE));
        assert!(!leave(Some(0), 0, TypeMask::INT));
        assert!(!leave(None, 0, TypeMask::ARRAY));
        assert!(!leave(Some(0), 1, ANY_KIND));
        assert_eq!(phera_value::Shared::strong_count(&array), 3);
        assert!(leave(Some(0), 0, TypeMask::ARRAY));
        assert_eq!(phera_value::Shared::strong_count(&array), 3);
        // The receiver's register went with the window.
        assert_eq!(regs.len(), 2);
        assert!(regs.slots[2..].iter().all(Option::is_none));
        assert!(matches!(regs.take(0), Value::Array(_)));
    }

    #[test]
    fn only_defined_non_references_can_move_as_plain_values() {
        let mut regs = Registers::new();
        regs.grow_to(4);
        regs.put(0, Value::Int(i64::MAX));
        regs.put(1, Value::Null);
        let reference = phera_value::Shared::new(std::cell::RefCell::new(Value::Int(3)));
        regs.put(2, Value::Reference(reference.clone()));
        let _borrow = reference.borrow_mut();
        assert!(regs.plain_value(0));
        assert!(regs.plain_value(1));
        assert!(!regs.plain_value(2));
        assert!(!regs.plain_value(3));
        assert!(regs.slot_mut_at(3).unwrap().is_none());
        assert!(!regs.plain_value(3));
        assert!(!regs.plain_value(usize::MAX));
    }

    #[test]
    fn fork_copy_trims_unused_register_tail() {
        let mut registers = Registers::new();
        registers.grow_to(512);
        registers.put(0, Value::Int(42));
        registers.truncate(1);
        assert!(registers.slots.len() >= 512);

        let ids = Rc::new(ObjectIds::default());
        let mut fork = Fork::new(&ids, &TestNatives);
        let copied = registers.fork_copy(&mut fork);
        assert_eq!(copied.len(), 1);
        assert_eq!(copied.slots.len(), 1);
        assert_eq!(copied.one(0).as_slice(), &[Some(Value::Int(42))]);
    }
}
