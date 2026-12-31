//! Out-of-line OOP helpers for the Tier-2 compact register VM (`FastVm`).
//!
//! Keeps cold site resolution, property writes, `new` construction (including
//! promoted-property constructors), static calls, and method frame entry out of
//! `exec::run_fast`'s hot dispatch loop so scalar/array kernels stay compact.

use phera_value::Shared;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use phera_bytecode::{
    ClassBinding, ClassKind, Instruction, MethodSite, SiteArgument, Step as PathStep, SymbolId,
    TypeMask, Visibility,
};
use phera_value::{Object, PhpArray, PhpString, Properties, SlotRead, Value};

use crate::calls::call_stack::CallStack;
use crate::calls::call_view::CallView;
use crate::calls::fast_class_constants::ConstantReader;
use crate::calls::method_steps::{self, MethodStep};
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCall, PreparedCallee};
use crate::calls::registers::Registers;
use crate::calls::step_operands::{self, Operand};
use crate::classes::class::ClassOrigin;
use crate::classes::class_state::ClassStates;
use crate::classes::enums::EnumCases;
use crate::classes::method_table::{MethodKind, PackedMethod};
use crate::classes::{Class, ClassIndex, ClassTable, MethodBody};
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape, NameKey};
use crate::fast_tier::dynamic_calls;
use crate::fast_tier::exec::scalar_text;
use crate::fast_tier::stack::{
    Bits, FastFrame, FastStack, FreeSlots, PendingNew, Running, Tags, WINDOW,
};
use crate::fast_tier::{
    FastEntry, FastFunction, FastOp, MAX_ARGUMENTS, NEW_CONCAT, NEW_COUNT, NEW_FILLED,
    NEW_FILLED_TAKE, STATIC_READ, STATIC_WRITE, TAG_BOOL, TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT,
    TAG_NULL, TAG_UNINIT,
};
use crate::function_facts::FunctionLeaf;
use crate::undeclared_properties::{Undeclared, fill_undeclared, named_last};
use crate::unit_caches::{
    CachedSite, MethodExpression, PropSite, PropSiteCell, SiteOutcome, SiteRecord, StaticCallCache,
    StaticCallMode, StaticSlot, UnitCache,
};

/// The OOP metadata slices of one function. Its size is a power of two, so
/// that [`OopTables`] finds one with a shift.
#[derive(Clone, Copy)]
#[repr(align(128))]
pub(crate) struct FrameOop<'a> {
    pub(crate) cache: &'a UnitCache,
    pub(crate) consts: &'a [Value],
    pub(crate) prop_sites: &'a [PropSiteCell],
    pub(crate) method_sites: &'a [MethodSite],
    pub(crate) site_args: &'a [SiteArgument],
    pub(crate) site_records: &'a [Cell<SiteRecord>],
    pub(crate) scope_index: Option<ClassIndex>,
    pub(crate) scope_bits: u32,
    /// The same for every function. Here the ops that need them get them with
    /// the rest, and the loop does not have to keep them at hand.
    pub(crate) values: ClassValues<'a>,
}

impl<'a> FrameOop<'a> {
    #[inline(always)]
    pub(crate) fn for_function(
        code: &'a CodeTable,
        fast: &FastFunction,
        values: ClassValues<'a>,
    ) -> Self {
        let (body, cache, facts) = code.function_parts(fast.index);
        let scope = facts.class().or_else(|| fast.closure_scope());
        Self {
            cache,
            consts: &cache.constants,
            prop_sites: cache.prop_sites_slice(facts, body.paths.len()),
            method_sites: &body.method_sites,
            site_args: &body.site_arguments,
            site_records: cache.site_records_slice(facts, body.method_sites.len()),
            scope_index: scope,
            scope_bits: PropSite::scope_bits(scope),
            values,
        }
    }
}

/// Entries of [`OopTables`] (a power of two).
const TABLES: usize = 4;

const _: () = assert!(std::mem::size_of::<FrameOop<'_>>() == 128);

/// The OOP tables of the functions that ran last, by function number.
pub(crate) struct OopTables<'a> {
    functions: [FunctionIndex; TABLES],
    tables: [FrameOop<'a>; TABLES],
}

impl<'a> OopTables<'a> {
    pub(crate) fn new(code: &'a CodeTable, fast: &FastFunction, values: ClassValues<'a>) -> Self {
        Self {
            functions: [fast.index; TABLES],
            tables: [FrameOop::for_function(code, fast, values); TABLES],
        }
    }

    /// The tables of the running function `fast`. `place` is where they are, or
    /// [`Self::UNKNOWN`] for the first op that asks since the function runs:
    /// the ones after it need only `place`, and not the number of the function.
    #[inline(always)]
    pub(crate) fn of(
        &mut self,
        code: &'a CodeTable,
        fast: &FastFunction,
        place: &mut usize,
    ) -> &FrameOop<'a> {
        if *place == Self::UNKNOWN {
            *place = fast.index.0 as usize & (TABLES - 1);
            if self.functions[*place] != fast.index {
                self.load(code, fast);
            }
        }
        &self.tables[*place & (TABLES - 1)]
    }

    /// See [`Self::of`].
    pub(crate) const UNKNOWN: usize = usize::MAX;

    #[cold]
    #[inline(never)]
    fn load(&mut self, code: &'a CodeTable, fast: &FastFunction) {
        let at = fast.index.0 as usize & (TABLES - 1);
        self.functions[at] = fast.index;
        self.tables[at] = FrameOop::for_function(code, fast, self.tables[at].values);
    }

    /// Drops the tables of `function`, which is about to run in another class
    /// scope.
    pub(crate) fn forget(&mut self, function: FunctionIndex) {
        for known in &mut self.functions {
            if *known == function {
                *known = Self::NOBODY;
            }
        }
    }

    /// No function has this number.
    const NOBODY: FunctionIndex = FunctionIndex(u32::MAX);
}

/// The function whose property sites a Tier-2 op uses: the code and
/// classes they resolve against, and the function's OOP tables.
#[derive(Clone, Copy)]
pub(crate) struct PropScope<'c, 'a> {
    pub(crate) code: &'a CodeTable,
    pub(crate) classes: &'c ClassTable,
    pub(crate) function: FunctionIndex,
    pub(crate) oop: &'c FrameOop<'a>,
}

/// The register window of the running frame, for the helpers that write a
/// register out of line.
pub(crate) struct Window<'w, const DUE: bool> {
    pub(crate) t: &'w mut Tags,
    pub(crate) v: &'w mut Bits,
    pub(crate) heap: &'w mut Vec<Option<Value>>,
    pub(crate) free_heap: &'w mut FreeSlots<DUE>,
    /// How many registers are named variables: one of them holding a PHP
    /// reference is not overwritten here.
    pub(crate) local_count: u8,
    /// Set when a register gets a heap value.
    pub(crate) has_heap: &'w mut bool,
}

impl<const DUE: bool> Window<'_, DUE> {
    /// Whether register `dst` is a named variable holding a PHP reference, or
    /// holds a value whose release would run PHP code.
    #[inline(always)]
    pub(crate) fn is_kept(&self, dst: usize) -> bool {
        dst < self.local_count as usize
            && self.t[dst] == TAG_HEAP
            && self
                .heap
                .get(self.v[dst] as usize)
                .and_then(Option::as_ref)
                .is_some_and(Value::is_reference)
            || DUE && self.t[dst] == TAG_HEAP && self.free_heap.keeps_slot(self.heap, self.v[dst])
    }

    /// The constant or heap value in register `register`, where it is.
    #[inline(always)]
    fn lent<'v>(&'v self, register: usize, consts: &'v [Value]) -> Option<&'v Value> {
        let at = self.v[register] as usize;
        match self.t[register] {
            TAG_CONST => consts.get(at),
            TAG_HEAP => self.heap.get(at)?.as_ref(),
            _ => None,
        }
    }

    /// Writes a scalar into register `dst`, releasing the heap value it held.
    #[inline(always)]
    pub(crate) fn write_scalar(&mut self, dst: usize, tag: u8, bit: u64) -> bool {
        if self.is_kept(dst) {
            return false;
        }
        if self.t[dst] == TAG_HEAP {
            let idx = self.v[dst] as usize;
            if let Some(entry) = self.heap.get_mut(idx) {
                *entry = None;
                self.free_heap.push(idx as u32);
            }
        }
        self.t[dst] = tag;
        self.v[dst] = bit;
        true
    }

    /// Writes any value into register `dst`.
    #[inline(always)]
    pub(crate) fn write_value(&mut self, dst: usize, value: Value) -> bool {
        let (tag, bits) = match value {
            Value::Null => (TAG_NULL, 0),
            Value::Boolean(boolean) => (TAG_BOOL, u64::from(boolean.get())),
            Value::Int(integer) => (TAG_INT, integer as u64),
            Value::Double(float) => (TAG_FLOAT, float.get().to_bits()),
            value => return self.write_heap(dst, value),
        };
        self.write_scalar(dst, tag, bits)
    }

    /// Writes a heap value into register `dst`, reusing the heap slot it held.
    #[inline(always)]
    fn write_heap(&mut self, dst: usize, value: Value) -> bool {
        if self.is_kept(dst) {
            return false;
        }
        if self.t[dst] == TAG_HEAP
            && let Some(entry) = self.heap.get_mut(self.v[dst] as usize)
        {
            *entry = Some(value);
            *self.has_heap = true;
            return true;
        }
        let idx = if let Some(slot) = self.free_heap.pop() {
            self.heap[slot as usize] = Some(value);
            slot
        } else {
            let slot = self.heap.len() as u32;
            self.heap.push(Some(value));
            slot
        };
        self.t[dst] = TAG_HEAP;
        self.v[dst] = u64::from(idx);
        *self.has_heap = true;
        true
    }
}

/// Cold property-site resolver for Tier 2 (`FetchProp`, `AssignProp`,
/// `IncDecProp`, `PropArrPush`, `ArrPropGet`): populates `site_cell` in place
/// so hot loops warm up on iteration 0 without deopting. `None` for a property
/// that is not declared; the cell then has its site, if it has one.
#[cold]
#[inline(never)]
fn fill_prop_site_fast(
    at: PropScope<'_, '_>,
    path_idx: usize,
    object: &Object,
    site_cell: &PropSiteCell,
    allow_chain: bool,
) -> Option<PropSite> {
    let PropScope {
        code,
        classes,
        function,
        oop,
    } = at;
    let scope = oop.scope_index;
    if classes.has_lazy_objects && object.lazy().is_some() {
        return None;
    }
    let scope_bits = PropSite::scope_bits(scope);
    if scope.is_some() && scope_bits == PropSite::NO_SCOPE {
        return None;
    }
    let body = code.function(function);
    let path_body = body.paths.get(path_idx)?;
    let prop_name = match path_body.steps.as_slice() {
        [PathStep::Property(name)] => *name,
        [PathStep::Property(name), PathStep::Append] if allow_chain => *name,
        [PathStep::Index(_), PathStep::Property(name)] if allow_chain => *name,
        _ => return None,
    };
    let class_num = object.class.class_index();
    if class_num == u32::MAX {
        return None;
    }
    let class = classes.class(ClassIndex::from_number(class_num));
    let table = class.property_table();
    let key = code.unit_prop_key(function, prop_name);
    let Some(packed) = table.resolve(key, scope) else {
        if named_last(&path_body.steps).is_some() {
            fill_undeclared(
                (code, classes),
                function,
                object,
                prop_name,
                scope,
                site_cell,
            );
        }
        return None;
    };
    if !packed.visible_to(scope, classes) || packed.slot() >= usize::from(PropSite::UNDECLARED) {
        return None;
    }
    let mut flags = scope_bits;
    if packed.is_plain_readable() {
        flags |= PropSite::PROP_READABLE;
    }
    if table.quiet_null_when_missing() {
        flags |= PropSite::PROP_QUIET_NULL;
    }
    if packed.is_plain_writable() {
        flags |= PropSite::PROP_WRITABLE;
    }
    if packed.is_untyped() {
        flags |= PropSite::PROP_UNTYPED;
    }
    if table.fills_missing_directly() {
        flags |= PropSite::PROP_FILLS_MISSING;
    }
    if packed.allows_int() {
        flags |= PropSite::PROP_ALLOWS_INT;
    }
    if packed.has_class_type() {
        flags |= PropSite::PROP_HAS_CLASS_TYPE;
    }
    if packed.is_direct_assignable()
        && (!packed.has_set_visibility() || packed.set_visible_to(scope, classes))
    {
        flags |= PropSite::PROP_DIRECT_ASSIGN;
    }
    let site = PropSite {
        class: SiteRecord::address(&object.class),
        scope_flags: flags,
        slot: packed.slot() as u16,
        type_mask: packed.type_mask(),
    };
    site_cell.set(site);
    oop.cache
        .note_receiver(classes, std::iter::once(class.index).chain(scope));
    Some(site)
}

/// What a path names in an object that its site was not filled for.
enum PastSite<'a> {
    Declared(PropSite),
    Undeclared(Undeclared<'a>),
}

/// How an op uses a property: the flag that the site of a declared one needs,
/// and what the site of an undeclared one must allow.
#[derive(Clone, Copy)]
struct Access {
    declared: u32,
    undeclared: u16,
}

impl Access {
    const READ: Self = Self {
        declared: PropSite::PROP_READABLE,
        undeclared: PropSite::READS,
    };
    const WRITE: Self = Self {
        declared: PropSite::PROP_WRITABLE,
        undeclared: PropSite::WRITES,
    };
    const CHANGE: Self = Self {
        declared: PropSite::PROP_WRITABLE,
        undeclared: PropSite::READS | PropSite::WRITES,
    };
}

/// The property that path `path_idx` names in `object`, whose class or scope
/// the path's site was not filled for, or whose class does not declare it.
/// `None` when the running scope cannot use it directly.
#[inline(always)]
fn past_site<'a>(
    at: PropScope<'_, 'a>,
    path_idx: usize,
    object: &Object,
    access: Access,
    allow_chain: bool,
) -> Option<PastSite<'a>> {
    let cell = at.oop.prop_sites.get(path_idx)?;
    let class = SiteRecord::address(&object.class);
    let undeclared = |site: PropSite| {
        let steps = &at.code.function(at.function).paths.get(path_idx)?.steps;
        Undeclared::new(at.oop.cache, named_last(steps)?, cell, site).map(PastSite::Undeclared)
    };
    let last = cell.get();
    if last.is_undeclared(class, at.oop.scope_bits, access.undeclared) {
        if at.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        return undeclared(last);
    }
    if let Some(site) = fill_prop_site_fast(at, path_idx, object, cell, allow_chain) {
        return (site.scope_flags & access.declared != 0).then_some(PastSite::Declared(site));
    }
    let site = cell.get();
    site.is_undeclared(class, at.oop.scope_bits, access.undeclared)
        .then(|| undeclared(site))?
}

/// `Op::FetchProp` of the object in heap slot `object_slot`, when the path's
/// site is not one of a declared property of its class. Cold like the other
/// calls on a miss: a call in `run_fast` that is not makes the compiler keep
/// the loop's position in memory, which every op then pays for.
#[cold]
#[inline(never)]
pub(crate) fn fetch_prop_past_site<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    object_slot: usize,
    op: FastOp,
) -> bool {
    let quiet = op.c & 2 != 0;
    let Some(Some(Value::Object(object))) = window.heap.get(object_slot) else {
        return false;
    };
    match read_past_site(at, op.imm as usize, object, quiet, false) {
        Some(value) => window.write_value(op.a as usize, value),
        None => false,
    }
}

/// The value of path `path_idx` of `object`, null for none in a `quiet` read,
/// when the path's site is not one of a declared property of its class.
#[cold]
#[inline(never)]
fn read_past_site(
    at: PropScope<'_, '_>,
    path_idx: usize,
    object: &Object,
    quiet: bool,
    allow_chain: bool,
) -> Option<Value> {
    match past_site(at, path_idx, object, Access::READ, allow_chain)? {
        PastSite::Declared(site) => read_declared(object, usize::from(site.slot), quiet, site),
        PastSite::Undeclared(property) => read_undeclared(object, property, quiet),
    }
}

/// The value in declared slot `slot`, null for none in a `quiet` read.
#[inline(always)]
fn read_declared(object: &Object, slot: usize, quiet: bool, site: PropSite) -> Option<Value> {
    match object.read_slot_fast(slot) {
        SlotRead::Int(integer) => Some(Value::Int(integer)),
        SlotRead::Float(float) => Some(Value::Float(float)),
        SlotRead::Value(value) => Some(value),
        SlotRead::Missing if quiet && site.scope_flags & PropSite::PROP_QUIET_NULL != 0 => {
            Some(Value::Null)
        }
        SlotRead::Missing | SlotRead::Slow => None,
    }
}

/// The value of an undeclared property, null for none in a `quiet` read.
#[inline(always)]
fn read_undeclared(object: &Object, property: Undeclared<'_>, quiet: bool) -> Option<Value> {
    property.read(object, |value| match value {
        Some(value) => Some(crate::fast::duplicate(value)),
        None => quiet.then_some(Value::Null),
    })?
}

/// `Op::AssignProp` of the value `(tag, bits)` to path `path_idx` of `object`,
/// when the path's site is not one of a declared property of its class. Gives
/// the float that a `float` property made of an integer, or else the value as
/// it was; `None` when nothing was written.
#[cold]
#[inline(never)]
pub(crate) fn assign_prop_past_site<const DUE: bool>(
    at: PropScope<'_, '_>,
    object: &Object,
    path_idx: usize,
    (tag, bits): (u8, u64),
    heap: &[Option<Value>],
) -> Option<(u8, u64)> {
    let (written, takes_as_is) = match past_site(at, path_idx, object, Access::WRITE, false)? {
        PastSite::Declared(site) => (
            assign_prop_other_fast::<DUE>(at.classes, object, site, tag, bits, heap, at.oop.consts),
            site.scope_flags & (PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT) != 0,
        ),
        PastSite::Undeclared(property) => {
            let value = value_of_register(tag, bits, heap, at.oop.consts)?;
            (property.write::<DUE>(object, value), true)
        }
    };
    written.then_some(match tag {
        TAG_INT if !takes_as_is => (TAG_FLOAT, (bits as i64 as f64).to_bits()),
        _ => (tag, bits),
    })
}

/// `Op::IncDecProp` of the object in heap slot `object_slot`, when the path's
/// site is not one of a declared property of its class.
#[cold]
#[inline(never)]
pub(crate) fn inc_dec_prop_past_site<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    object_slot: usize,
    op: FastOp,
) -> bool {
    let (delta, post) = (if op.c & 3 < 2 { 1 } else { -1 }, op.c & 1 != 0);
    let Some(Some(Value::Object(object))) = window.heap.get(object_slot) else {
        return false;
    };
    let result = match past_site(at, op.imm as usize, object, Access::CHANGE, false) {
        Some(PastSite::Declared(site)) => {
            let integers = PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT;
            if site.scope_flags & integers == 0 {
                return false;
            }
            object.inc_dec_slot_int_fast(usize::from(site.slot), delta, post)
        }
        Some(PastSite::Undeclared(property)) => property.change_integer(object, |old| {
            let new = old.checked_add(delta)?;
            Some((new, if post { old } else { new }))
        }),
        None => None,
    };
    match result {
        Some(result) => window.write_scalar(op.a as usize, TAG_INT, result as u64),
        None => false,
    }
}

/// Where the values of static properties, class constants and enum cases are.
#[derive(Clone, Copy)]
pub(crate) struct ClassValues<'a> {
    pub(crate) states: &'a ClassStates,
    pub(crate) cases: &'a EnumCases,
}

/// `Op::NewValue`. Answers `false`, with nothing changed, for a value that the
/// interpreter has to make.
#[inline(never)]
pub(crate) fn new_value<const DUE: bool>(
    scope: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
) -> bool {
    match op.c {
        NEW_CONCAT => concat(scope.oop.consts, window, op),
        NEW_COUNT => count(scope.oop.consts, window, op),
        NEW_FILLED | NEW_FILLED_TAKE => fill(scope.oop.consts, window, op),
        _ => class_const(scope, window, op),
    }
}

/// `$dst = $left . $right`, in one new string.
fn concat<const DUE: bool>(consts: &[Value], window: &mut Window<'_, DUE>, op: FastOp) -> bool {
    let (mut left_digits, mut right_digits) = ([0; 20], [0; 20]);
    let text = |register: usize| match window.lent(register, consts)? {
        Value::InternedStr(text) => Some(text.as_bytes()),
        Value::String(text) => Some(text.as_bytes()),
        _ => None,
    };
    let (left, right) = (op.imm as usize, op.b as usize);
    // Nothing joined to a text is that text, not a copy.
    let whole = match (text(left), text(right)) {
        (Some(b""), Some(_)) => window.lent(right, consts),
        (Some(_), Some(b"")) => window.lent(left, consts),
        _ => None,
    };
    if let Some(whole) = whole.map(crate::fast::duplicate) {
        return window.write_value(op.a as usize, whole);
    }
    let (Some(left), Some(right)) = (
        text(left).or_else(|| scalar_text(window.t[left], window.v[left], &mut left_digits)),
        text(right).or_else(|| scalar_text(window.t[right], window.v[right], &mut right_digits)),
    ) else {
        return false;
    };
    let joined = PhpString::concat(left, right);
    window.write_value(op.a as usize, Value::String(joined))
}

/// `$dst = count($array)`.
fn count<const DUE: bool>(consts: &[Value], window: &mut Window<'_, DUE>, op: FastOp) -> bool {
    let Some(Value::Array(array)) = window.lent(op.b as usize, consts) else {
        return false;
    };
    let count = array.len() as u64;
    window.write_scalar(op.a as usize, TAG_INT, count)
}

/// Gives an element of an array literal its value.
///
/// ```php
/// ['id' => $id, 'type' => 'text']
/// // the constant ['id' => null, 'type' => 'text'], copied when `$id` comes in
/// ```
fn fill<const DUE: bool>(consts: &[Value], window: &mut Window<'_, DUE>, op: FastOp) -> bool {
    let (array, source, position) = (op.a as usize, op.b as usize, op.imm as usize);
    if !matches!(window.lent(array, consts), Some(Value::Array(_))) {
        return false;
    }
    let bits = window.v[source];
    let value = if op.c == NEW_FILLED_TAKE && window.t[source] == TAG_HEAP {
        let Some(held) = window.heap.get_mut(bits as usize) else {
            return false;
        };
        let Some(value) = held.take_if(|value| !value.is_reference()) else {
            return false;
        };
        window.free_heap.push(bits as u32);
        window.t[source] = TAG_UNINIT;
        value
    } else {
        let Some(value) = value_of_register(window.t[source], bits, window.heap, consts) else {
            return false;
        };
        value
    };
    let at = window.v[array] as usize;
    if window.t[array] == TAG_CONST {
        let Some(Value::Array(shape)) = consts.get(at) else {
            return false;
        };
        let mut filled = Shared::clone(shape);
        PhpArray::for_filling(&mut filled).fill(position, value);
        return window.write_heap(array, Value::Array(filled));
    }
    if let Some(Some(Value::Array(held))) = window.heap.get_mut(at) {
        PhpArray::for_filling(held).fill(position, value);
    }
    true
}

/// Reads a constant of a class that the code names.
/// Answers `false`, with nothing changed, when the class is not declared yet,
/// for a constant that has no value yet, that the running class may not see
/// or that is deprecated, and (with `DUE`) when the old value of the register
/// would run PHP code.
#[inline(never)]
fn class_const<const DUE: bool>(
    scope: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
) -> bool {
    let PropScope {
        code,
        classes,
        function,
        oop,
    } = scope;
    let Some(&Instruction::FetchNamedClassConstant { class, name, .. }) =
        code.instructions(function).get(op.imm as usize)
    else {
        return false;
    };
    let Some(class) = code.unit_symbol_class(function, class, classes) else {
        return false;
    };
    let reader = ConstantReader {
        classes,
        states: oop.values.states,
        cases: oop.values.cases,
    };
    match reader.read(oop.scope_index, class, code.unit_prop_key(function, name)) {
        Some(value) => window.write_value(op.a as usize, value),
        None => false,
    }
}

/// `Op::StaticProp`: reads, writes or steps the static property of path
/// `op.imm`, by the storage slot that the interpreter left in the path's site.
/// Answers `false`, with nothing changed, for a site it left none in or whose
/// property depends on the called class, for a property without a value yet,
/// for a write that needs a conversion or has a reference to look after, and
/// (with `DUE`) when the old value or register would run PHP code.
#[inline(never)]
pub(crate) fn static_prop_fast<const DUE: bool>(
    oop: &FrameOop<'_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
) -> bool {
    let statics = oop.values.states;
    let Some(site) = oop.prop_sites.get(op.imm as usize).map(PropSiteCell::get) else {
        return false;
    };
    if site.scope_flags != oop.scope_bits | PropSite::PROP_READABLE || !statics.serves(site) {
        return false;
    }
    let slot = crate::classes::class_state::StaticSlot(u32::from(site.slot));
    let Some(Ok(cell)) = statics.value(slot).map(RefCell::try_borrow) else {
        return false;
    };
    let dst = op.a as usize;
    if op.c == STATIC_READ {
        let value = match cell.try_borrow().as_deref() {
            Ok(Value::Reference(_)) | Err(_) => return false,
            Ok(value) => crate::fast::duplicate(value),
        };
        return window.write_value(dst, value);
    }
    // Another holder of the cell can have a type of its own.
    if Shared::strong_count(&cell) != 1 {
        return false;
    }
    let Ok(mut current) = cell.try_borrow_mut() else {
        return false;
    };
    if op.c == STATIC_WRITE {
        let (tag, bits) = (window.t[op.b as usize], window.v[op.b as usize]);
        let Some(value) = value_of_register(tag, bits, window.heap, oop.consts) else {
            return false;
        };
        if current.is_reference()
            || !site.type_mask.intersects(crate::types::own_type(&value))
            || DUE && current.release_runs_code()
        {
            return false;
        }
        let old = std::mem::replace(&mut *current, value);
        // Nothing holds the cell while the old value goes.
        drop(current);
        drop(old);
        return true;
    }
    let (delta, post) = (if op.c & 3 < 2 { 1 } else { -1 }, op.c & 1 != 0);
    if window.is_kept(dst) || !site.type_mask.intersects(TypeMask::INT) {
        return false;
    }
    let Value::Int(old) = *current else {
        return false;
    };
    let Some(new) = old.checked_add(delta) else {
        return false;
    };
    *current = Value::Int(new);
    window.write_scalar(dst, TAG_INT, if post { old } else { new } as u64)
}

/// The value that a register holds; `None` for one without a value or with a
/// PHP reference.
#[inline(always)]
fn value_of_register(
    tag: u8,
    bits: u64,
    heap: &[Option<Value>],
    consts: &[Value],
) -> Option<Value> {
    Some(match tag {
        TAG_INT => Value::Int(bits as i64),
        TAG_FLOAT => Value::Float(f64::from_bits(bits)),
        TAG_NULL => Value::Null,
        TAG_BOOL => Value::Bool(bits != 0),
        TAG_CONST => consts.get(bits as usize)?.clone(),
        TAG_HEAP => match heap.get(bits as usize)?.as_ref()? {
            Value::Reference(_) => return None,
            value => crate::fast::duplicate(value),
        },
        _ => return None,
    })
}

/// Cold fallback for `Op::PropAddAssign` when `site_cell` misses, the target
/// local is not `TAG_INT`, the property is not `Value::Int`, or `i64` addition
/// overflows to `f64`.
#[cold]
#[inline(never)]
pub(crate) fn prop_add_assign_slow(
    at: PropScope<'_, '_>,
    (obj_heap_idx, path_idx): (usize, usize),
    loc: usize,
    t: &mut Tags,
    v: &mut Bits,
    heap: &[Option<Value>],
) -> bool {
    let (rt, rb) = {
        let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx) else {
            return false;
        };
        if at.classes.has_lazy_objects && object.lazy().is_some() {
            return false;
        }
        let found = match past_site(at, path_idx, object, Access::READ, false) {
            Some(PastSite::Declared(site)) => {
                Some(object.read_slot_copy_fast(usize::from(site.slot)))
            }
            Some(PastSite::Undeclared(property)) => property.read(object, |value| match value {
                Some(Value::Int(integer)) => (TAG_INT, *integer as u64),
                Some(Value::Double(float)) => (TAG_FLOAT, float.get().to_bits()),
                _ => (TAG_UNINIT, 0),
            }),
            None => None,
        };
        let Some(found) = found else {
            return false;
        };
        found
    };
    let lt = t[loc];
    if lt == TAG_INT && rt == TAG_INT {
        match (v[loc] as i64).checked_add(rb as i64) {
            Some(s) => v[loc] = s as u64,
            None => {
                t[loc] = TAG_FLOAT;
                v[loc] = (((v[loc] as i64) as f64) + ((rb as i64) as f64)).to_bits();
            }
        }
        true
    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
        v[loc] = (f64::from_bits(v[loc]) + f64::from_bits(rb)).to_bits();
        true
    } else if (lt == TAG_INT || lt == TAG_FLOAT) && (rt == TAG_INT || rt == TAG_FLOAT) {
        let a = if lt == TAG_FLOAT {
            f64::from_bits(v[loc])
        } else {
            (v[loc] as i64) as f64
        };
        let b = if rt == TAG_FLOAT {
            f64::from_bits(rb)
        } else {
            (rb as i64) as f64
        };
        t[loc] = TAG_FLOAT;
        v[loc] = (a + b).to_bits();
        true
    } else {
        false
    }
}

/// Cold fallback for `Op::FetchProp` when `read_slot_copy_fast` saw a heap
/// value (string/array/object) or an uninitialized/missing slot.
#[cold]
#[inline(never)]
pub(crate) fn fetch_prop_other_fast<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    obj_heap_idx: usize,
    cached: PropSite,
    quiet: bool,
    dst: usize,
) -> bool {
    let read = {
        let Some(Some(Value::Object(object))) = window.heap.get(obj_heap_idx) else {
            return false;
        };
        object.read_slot_fast(cached.slot as usize)
    };
    match read {
        SlotRead::Value(val) => window.write_heap(dst, val),
        SlotRead::Missing if quiet && (cached.scope_flags & PropSite::PROP_QUIET_NULL) != 0 => {
            window.write_scalar(dst, TAG_NULL, 0)
        }
        _ => false,
    }
}

/// Cold fallback for `SiteOutcome::PropGetter` when `read_slot_copy_fast` saw a
/// heap value (string/array/object) or missing slot.
/// `return_mask` is the getter's declared return type, `None` when it has none.
#[cold]
#[inline(never)]
pub(crate) fn prop_getter_other_fast<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    recv_heap_idx: u32,
    slot: usize,
    return_mask: Option<TypeMask>,
    dst: usize,
) -> bool {
    let read = {
        let Some(Some(Value::Object(object))) = window.heap.get(recv_heap_idx as usize) else {
            return false;
        };
        object.read_slot_fast(slot)
    };
    match read {
        SlotRead::Value(val)
            if return_mask.is_none_or(|mask| mask.intersects(crate::types::own_type(&val))) =>
        {
            window.write_heap(dst, val)
        }
        _ => false,
    }
}

/// Read `$arr[$idx]->prop` (`Op::ArrPropGet`) without cloning the intermediate
/// `Shared<Object>`! Directly indexes `PhpArray::list_slots()` and reads the
/// object's declared slot using `read_slot_copy_fast`.
///
/// The op's registers: `a` the destination, `b` the array, `c` the index;
/// `imm` the property path in its low 24 bits, a quiet read (`??`) above.
#[inline(never)]
pub(crate) fn arr_prop_get_fast<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
) -> bool {
    let (classes, oop) = (at.classes, at.oop);
    let (dst, arr_r, idx_r) = (op.a as usize, op.b as usize, op.c as usize);
    let (path_idx, quiet) = ((op.imm & 0x00FF_FFFF) as usize, (op.imm >> 24) != 0);
    let (t, v) = (&*window.t, &*window.v);
    if t[arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    let arr_idx = v[arr_r] as usize;
    enum Got {
        Scalar(u8, u64),
        Heap(Value),
        Any(Value),
        Bail,
    }
    let got = {
        let Some(Some(Value::Array(rc))) = window.heap.get(arr_idx) else {
            return false;
        };
        let elem = if let Some((start, slots)) = rc.list_slots() {
            let off = key.wrapping_sub(start);
            if off >= 0 && (off as usize) < slots.len() {
                slots[off as usize].as_ref()
            } else {
                None
            }
        } else {
            rc.get_int(key)
        };
        match elem {
            Some(Value::Object(object)) => {
                if classes.has_lazy_objects && object.lazy().is_some() {
                    Got::Bail
                } else if let Some(site_cell) = oop.prop_sites.get(path_idx) {
                    let expected = oop.scope_bits | PropSite::PROP_READABLE;
                    let cached = site_cell.get();
                    if cached.class == SiteRecord::address(&object.class)
                        && (cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE))
                            == expected
                    {
                        let slot = usize::from(cached.slot);
                        let (tag, bits) = object.read_slot_copy_fast(slot);
                        if tag != 0 {
                            Got::Scalar(tag, bits)
                        } else {
                            match object.read_slot_fast(slot) {
                                SlotRead::Value(value) => Got::Heap(value),
                                SlotRead::Missing
                                    if quiet
                                        && cached.scope_flags & PropSite::PROP_QUIET_NULL != 0 =>
                                {
                                    Got::Scalar(TAG_NULL, 0)
                                }
                                _ => Got::Bail,
                            }
                        }
                    } else {
                        match read_past_site(at, path_idx, object, quiet, true) {
                            Some(value) => Got::Any(value),
                            None => Got::Bail,
                        }
                    }
                } else {
                    Got::Bail
                }
            }
            None if quiet => Got::Scalar(TAG_NULL, 0),
            _ => Got::Bail,
        }
    };
    match got {
        Got::Scalar(tag, bits) => window.write_scalar(dst, tag, bits),
        Got::Heap(value) => window.write_heap(dst, value),
        Got::Any(value) => window.write_value(dst, value),
        Got::Bail => false,
    }
}

/// Out-of-line general property write for `Op::AssignProp` (strings, arrays,
/// objects including class-typed properties, bools, nulls, and int/float
/// fallback when overwriting a slot holding a different variant).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn assign_prop_other_fast<const DUE: bool>(
    classes: &ClassTable,
    object: &Object,
    cached: PropSite,
    tag: u8,
    bit: u64,
    heap: &[Option<Value>],
    consts: &[Value],
) -> bool {
    let Some(value) = value_of_register(tag, bit, heap, consts) else {
        return false;
    };
    assign_value_fast::<DUE>(classes, object, cached, value)
}

/// Writes `value` into the declared property of `object` that `cached`, a
/// writable site, stands for. Answers `false`, with nothing changed, when that
/// takes a conversion, an error or (with `DUE`) PHP code for the old value.
#[inline(always)]
pub(crate) fn assign_value_fast<const DUE: bool>(
    classes: &ClassTable,
    object: &Object,
    cached: PropSite,
    mut value: Value,
) -> bool {
    if (cached.scope_flags & PropSite::PROP_UNTYPED) == 0 {
        let own = crate::types::own_type(&value);
        if !cached.type_mask.intersects(own) {
            if let Value::Int(i) = value
                && cached.type_mask.intersects(TypeMask::FLOAT)
            {
                value = Value::Float(i as f64);
            } else if (cached.scope_flags & PropSite::PROP_HAS_CLASS_TYPE) != 0
                && let Value::Object(ref val_obj) = value
                && let Some(val_class) = val_obj.class.as_any().downcast_ref::<Class>()
                && let Some(owner_class) = object.class.as_any().downcast_ref::<Class>()
                && owner_class.property_table().allows_object_class(
                    cached.slot as usize,
                    val_class,
                    classes,
                )
            {
                // Class-typed property satisfied!
            } else {
                return false;
            }
        }
    }
    if DUE && object.slot_release_runs_code(cached.slot as usize) {
        return false;
    }
    let fill_missing = (cached.scope_flags & PropSite::PROP_FILLS_MISSING) != 0;
    object
        .write_slot_plain_fast(cached.slot as usize, value, fill_missing)
        .is_ok()
}

/// Append a value into a declared array property (`$this->items[] = $v`).
///
/// The op's registers: `a` the object (unless `c` says `$this`, in heap
/// slot `this_slot`), `b` the value; `imm` the property path.
#[inline(never)]
pub(crate) fn prop_arr_push_fast(
    at: PropScope<'_, '_>,
    this_slot: u32,
    op: FastOp,
    t: &Tags,
    v: &Bits,
    heap: &[Option<Value>],
) -> bool {
    let (classes, oop) = (at.classes, at.oop);
    let (obj_reg, src_reg, is_this, path_idx) =
        (op.a as usize, op.b as usize, op.c != 0, op.imm as usize);
    let obj_heap_idx = if is_this {
        if this_slot == u32::MAX {
            return false;
        }
        this_slot as usize
    } else if t[obj_reg] == TAG_HEAP {
        v[obj_reg] as usize
    } else {
        return false;
    };
    let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx) else {
        return false;
    };
    let Some(site_cell) = oop.prop_sites.get(path_idx) else {
        return false;
    };
    let expected = oop.scope_bits | PropSite::PROP_WRITABLE;
    let addr = SiteRecord::address(&object.class);
    let mut cached = site_cell.get();
    if cached.class != addr
        || (cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)) != expected
        || (classes.has_lazy_objects && object.lazy().is_some())
    {
        let Some(filled) = fill_prop_site_fast(at, path_idx, object, site_cell, true) else {
            return false;
        };
        if (filled.scope_flags & PropSite::PROP_WRITABLE) == 0 {
            return false;
        }
        cached = filled;
    }
    if (cached.scope_flags & PropSite::PROP_UNTYPED) == 0
        && !cached.type_mask.intersects(TypeMask::ARRAY)
    {
        return false;
    }
    let Some(val) = value_of_register(t[src_reg], v[src_reg], heap, oop.consts) else {
        return false;
    };
    let slot = cached.slot as usize;
    object
        .update(|properties| {
            properties.layout()?;
            let Some(Value::Array(array)) = properties.slot_mut(slot) else {
                return None;
            };
            Shared::make_mut(array).push(val).ok()?;
            Some(())
        })
        .flatten()
        .is_some()
}

/// Cold method-site resolver for Tier 2 `Op::CallMethod`: mirrors
/// `Machine::resolve_site` and writes the resolved `SiteRecord` in place so
/// monomorphic and polymorphic sites warm up without deopting.
#[cold]
#[inline(never)]
pub(crate) fn resolve_method_site_fast(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    scope_index: Option<ClassIndex>,
    site: &MethodSite,
    object: &Object,
    record_cell: &Cell<SiteRecord>,
) -> SiteOutcome {
    let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
        return SiteOutcome::Vm;
    };
    code.cache(function)
        .note_receiver(classes, std::iter::once(class.index).chain(scope_index));
    let key = code.unit_name_key(function, site.method);
    let table = classes.method_table(class);
    let scope = scope_index.map(|idx| classes.class(idx));
    let outcome = match table.get(key) {
        None => crate::classes::magic::missing_method_site(code, classes, class, scope, key),
        Some(packed) if packed.is_abstract() || packed.is_static() => SiteOutcome::Vm,
        Some(packed) => match packed.kind() {
            MethodKind::User => match packed.user_function() {
                Some(callee_fn)
                    if may_call_fast(packed, scope, classes)
                        && !shadowed_by_private_fast(scope, key, packed, classes) =>
                {
                    let callee_facts = code.facts(callee_fn);
                    if callee_facts.shape == FunctionShape::Plain
                        && callee_facts.parameters <= u16::from(u8::MAX)
                        && callee_facts.required <= u16::from(u8::MAX)
                    {
                        let untyped_ret = callee_facts.return_mask.is_none();
                        let return_mask = callee_facts.return_mask.unwrap_or(TypeMask(0));
                        let leaf_ret_flag = if untyped_ret {
                            SiteOutcome::LEAF_UNTYPED_RETURN
                        } else {
                            0
                        };
                        match callee_facts.leaf {
                            FunctionLeaf::ReturnThisProp(path)
                                if callee_facts.parameters == 0
                                    && callee_facts.required == 0
                                    && callee_facts.takes_values_only() =>
                            {
                                let callee_body = code.function(callee_fn);
                                let prop_table = class.property_table();
                                if let Some(path_body) = callee_body.paths.get(path.index())
                                    && let [PathStep::Property(prop_name)] =
                                        path_body.steps.as_slice()
                                    && let Some(prop_packed) = prop_table.resolve(
                                        code.unit_prop_key(callee_fn, *prop_name),
                                        callee_facts.class(),
                                    )
                                    && prop_packed.visible_to(callee_facts.class(), classes)
                                    && prop_packed.is_plain_readable()
                                    && prop_packed.slot() <= u16::MAX as usize
                                {
                                    let out = SiteOutcome::PropGetter {
                                        function: callee_fn,
                                        slot: prop_packed.slot() as u16,
                                        return_mask,
                                        parameters: 0,
                                        flags: leaf_ret_flag,
                                    };
                                    record_cell.set(SiteRecord {
                                        class: SiteRecord::address(&object.class),
                                        scope: scope_index,
                                        outcome: out,
                                    });
                                    return out;
                                }
                            }
                            FunctionLeaf::ReturnParam(0)
                                if callee_facts.parameters == 1
                                    && callee_facts.required == 1
                                    && callee_facts.takes_values_only() =>
                            {
                                let untyped_p0 = !callee_facts.is_typed(0);
                                let param0_mask = if untyped_p0 {
                                    TypeMask::MIXED
                                } else {
                                    code.parameter_masks(callee_fn)
                                        .first()
                                        .copied()
                                        .unwrap_or(TypeMask(0))
                                };
                                let mut flags = leaf_ret_flag;
                                if untyped_p0 {
                                    flags |= SiteOutcome::LEAF_UNTYPED_PARAM0;
                                }
                                // If parameter or return is class/interface-typed, check once
                                // whether the receiver's own class satisfies both so monomorphic
                                // calls (`$a->next($b)`) pass with a single pointer compare!
                                if (!untyped_p0 && !param0_mask.intersects(TypeMask::OBJECT))
                                    || (!untyped_ret && !return_mask.intersects(TypeMask::OBJECT))
                                {
                                    let body = code.function(callee_fn);
                                    let p0_ok = untyped_p0
                                        || param0_mask.intersects(TypeMask::OBJECT)
                                        || body.parameters.first().and_then(|p| p.ty).is_some_and(
                                            |ty| {
                                                crate::class_types::fast_class_type_matches_class(
                                                    code,
                                                    classes,
                                                    callee_fn,
                                                    ty,
                                                    class,
                                                    Some(class.index),
                                                )
                                            },
                                        );
                                    let ret_ok = untyped_ret
                                        || return_mask.intersects(TypeMask::OBJECT)
                                        || body.return_type.is_some_and(|ty| {
                                            crate::class_types::fast_class_type_matches_class(
                                                code,
                                                classes,
                                                callee_fn,
                                                ty,
                                                class,
                                                Some(class.index),
                                            )
                                        });
                                    if p0_ok && ret_ok {
                                        flags |= SiteOutcome::LEAF_ARG0_IS_SELF_CLASS;
                                    }
                                }
                                let out = SiteOutcome::LeafParam {
                                    function: callee_fn,
                                    param0_mask,
                                    return_mask,
                                    parameters: 1,
                                    flags,
                                };
                                record_cell.set(SiteRecord {
                                    class: SiteRecord::address(&object.class),
                                    scope: scope_index,
                                    outcome: out,
                                });
                                return out;
                            }
                            FunctionLeaf::ReturnInt(value)
                                if callee_facts.parameters == 0 && callee_facts.required == 0 =>
                            {
                                let out = SiteOutcome::LeafInt {
                                    function: callee_fn,
                                    value,
                                    return_mask,
                                    parameters: 0,
                                    flags: leaf_ret_flag,
                                };
                                record_cell.set(SiteRecord {
                                    class: SiteRecord::address(&object.class),
                                    scope: scope_index,
                                    outcome: out,
                                });
                                return out;
                            }
                            _ => {
                                if let Some(literal) = crate::unit_caches::LeafLiteral::of(
                                    callee_facts,
                                    &code.cache(callee_fn).constants,
                                ) {
                                    let out = SiteOutcome::LeafLiteral {
                                        function: callee_fn,
                                        literal,
                                    };
                                    record_cell.set(SiteRecord {
                                        class: SiteRecord::address(&object.class),
                                        scope: scope_index,
                                        outcome: out,
                                    });
                                    return out;
                                }
                            }
                        }
                        if let Some(
                            expression @ (MethodExpression::Integers(_)
                            | MethodExpression::Forward {
                                plan: crate::unit_caches::ForwardedMethod::Integers(_),
                                ..
                            }
                            | MethodExpression::Step(_)
                            | MethodExpression::IntegerStep(_)
                            | MethodExpression::PropertyStep(_)
                            | MethodExpression::List(_)
                            | MethodExpression::Constant(_)
                            | MethodExpression::Unary { .. }
                            | MethodExpression::EmptyIteration(_)),
                        ) = MethodExpression::resolve(code, classes, callee_fn, site, class)
                        {
                            SiteOutcome::Expression {
                                function: callee_fn,
                                expression,
                            }
                        } else {
                            SiteOutcome::plain(code, callee_fn)
                        }
                    } else {
                        SiteOutcome::Enter(callee_fn)
                    }
                }
                _ => SiteOutcome::Vm,
            },
            MethodKind::Native if class.name == "Generator" => {
                crate::generators::MethodCall::site_outcome(table.extra(packed), site)
            }
            MethodKind::Native => match table.extra(packed) {
                Some(extra) => match extra.method.body {
                    MethodBody::Native(entry)
                        if packed.visibility() == Visibility::Public
                            && !shadowed_by_private_fast(scope, key, packed, classes) =>
                    {
                        crate::calls::native_signature::site_outcome(
                            &extra.method,
                            entry,
                            site.arguments as usize,
                        )
                        .unwrap_or(SiteOutcome::Native)
                    }
                    _ => SiteOutcome::Native,
                },
                None => SiteOutcome::Vm,
            },
            MethodKind::Closure => {
                crate::calls::closure_sites::ClosureSite::outcome(table.extra(packed))
            }
            MethodKind::Enum => SiteOutcome::Vm,
        },
    };
    record_cell.set(SiteRecord {
        class: SiteRecord::address(&object.class),
        scope: scope_index,
        outcome,
    });
    outcome
}

#[inline(always)]
fn may_call_fast(packed: PackedMethod, scope: Option<&Rc<Class>>, classes: &ClassTable) -> bool {
    match packed.visibility() {
        Visibility::Public => true,
        Visibility::Private => {
            packed.declaring.is_valid()
                && scope.is_some_and(|scope| scope.index == packed.declaring)
        }
        Visibility::Protected => {
            packed.declaring.is_valid()
                && scope.is_some_and(|scope| scope.is_related_to(classes.class(packed.declaring)))
        }
    }
}

/// The PHP method that the `InitMethodCall` at `init` calls on `object`, if a
/// frame of Tier 2 can run it.
#[cold]
#[inline(never)]
pub(crate) fn method_of(
    code: &CodeTable,
    classes: &ClassTable,
    (caller, scope_index): (FunctionIndex, Option<ClassIndex>),
    init: usize,
    object: &Object,
) -> Option<FunctionIndex> {
    let phera_bytecode::Instruction::InitMethodCall { method, .. } =
        *code.instructions(caller).get(init)?
    else {
        return None;
    };
    let class = object.class.as_any().downcast_ref::<Class>()?;
    code.cache(caller)
        .note_classes(classes, std::iter::once(class.index).chain(scope_index));
    let key = code.unit_name_key(caller, method);
    let scope = scope_index.map(|index| classes.class(index));
    let packed = classes.method_table(class).get(key)?;
    if packed.is_abstract()
        || packed.is_static()
        || !may_call_fast(packed, scope, classes)
        || shadowed_by_private_fast(scope, key, packed, classes)
    {
        return None;
    }
    let function = packed.user_function()?;
    (code.facts(function).shape == FunctionShape::Plain).then_some(function)
}

#[inline(always)]
fn shadowed_by_private_fast(
    scope: Option<&Rc<Class>>,
    key: NameKey,
    packed: PackedMethod,
    classes: &ClassTable,
) -> bool {
    scope.is_some_and(|scope| {
        classes
            .method_table(scope)
            .private(key)
            .is_some_and(|private_method| private_method.declaring != packed.declaring)
    })
}

/// Class-type check for `LeafParam` (`next(Link $value): Link`) in Tier 2.
#[inline]
pub(crate) fn leaf_param_class_matches_fast(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    value: &Value,
    p0_ok: bool,
    ret_ok: bool,
) -> bool {
    let body = code.function(function);
    let p0_ty = body.parameters.first().and_then(|p| p.ty);
    let ret_ty = body.return_type;
    if !p0_ok
        && !p0_ty.is_some_and(|ty| {
            crate::class_types::fast_class_type_matches(code, classes, function, ty, value)
        })
    {
        return false;
    }
    if !ret_ok {
        if !p0_ok && ret_ty == p0_ty {
            return true;
        }
        return ret_ty.is_some_and(|ty| {
            crate::class_types::fast_class_type_matches(code, classes, function, ty, value)
        });
    }
    true
}

/// Check class / `: static` return type in Tier 2 when built-in `return_mask`
/// did not match.
#[inline(never)]
pub(crate) fn return_class_fits_fast(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    ret_t: u8,
    ret_b: u64,
    this_slot: u32,
    heap: &[Option<Value>],
) -> bool {
    if ret_t != TAG_HEAP {
        return false;
    }
    let Some(Some(value @ Value::Object(_))) = heap.get(ret_b as usize) else {
        return false;
    };
    let Some(declared) = code.function(function).return_type else {
        return false;
    };
    let called = if this_slot != u32::MAX {
        match heap.get(this_slot as usize) {
            Some(Some(Value::Object(this))) => {
                let ci = this.class.class_index();
                if ci != u32::MAX {
                    Some(ClassIndex::from_number(ci))
                } else {
                    code.facts(function).class()
                }
            }
            _ => code.facts(function).class(),
        }
    } else {
        code.facts(function).class()
    };
    crate::class_types::fast_class_type_matches_in(code, classes, function, declared, value, called)
}

/// Outcome of a `new` in Tier 2.
pub(crate) enum NewResult<'a> {
    /// Completed in place without pushing a frame (caller advances `ip += 1`).
    Done,
    /// Pushed the caller's frame and filled the window of the constructor,
    /// whose `$this` is in heap slot `this_slot`.
    Enter {
        callee: &'a FastFunction,
        has_heap: bool,
        this_slot: u32,
    },
    /// Callee is `FastEntry::Unchecked`; compile it and retry Tier 2.
    Compile(FunctionIndex),
    /// Deopt to Tier 1.
    Bail,
}

/// The parameters a Tier-2 call checks its arguments against: those of `func`.
#[derive(Clone, Copy)]
pub(crate) struct Params<'c> {
    pub(crate) code: &'c CodeTable,
    pub(crate) classes: &'c ClassTable,
    pub(crate) func: &'c FastFunction,
    /// The literals of the caller's file, and whether that is another file
    /// than the callee's: a literal then goes there as a value.
    pub(crate) consts: &'c [Value],
    pub(crate) foreign: bool,
}

impl Params<'_> {
    /// Whether parameter `index` takes the PHP value `value`.
    fn take_value(&self, index: usize, value: &Value) -> bool {
        takes_value(self.code, self.classes, self.func, index, value)
    }
}

/// Whether parameter `index` of `callee` takes the PHP value `value` as it is.
#[inline(always)]
pub(crate) fn takes_value(
    code: &CodeTable,
    classes: &ClassTable,
    callee: &FastFunction,
    index: usize,
    value: &Value,
) -> bool {
    callee.typed_params >> (index & 63) & 1 == 0
        || callee
            .param_masks
            .get(index)
            .is_some_and(|mask| mask.intersects(crate::types::own_type(value)))
        || takes_object(code, classes, callee, index, value)
}

/// The rest of [`takes_value`], for a type that names a class.
#[inline(never)]
fn takes_object(
    code: &CodeTable,
    classes: &ClassTable,
    callee: &FastFunction,
    index: usize,
    value: &Value,
) -> bool {
    let declared = code.function(callee.index).parameters[index].ty;
    declared.is_some_and(|declared| {
        crate::class_types::fast_class_type_matches(code, classes, callee.index, declared, value)
    })
}

/// Validate one argument `(tag, bit)` against parameter `index` and give what
/// the callee's register gets, supporting PHP `int -> float` widening and class
/// parameter types. A heap value is copied, unless the call takes it (`taken`)
/// from the caller.
#[inline(always)]
fn prepare_arg_fast<const DUE: bool>(
    params: Params<'_>,
    index: usize,
    (tag, bit): (u8, u64),
    taken: bool,
    (heap, free_heap): (&mut Vec<Option<Value>>, &mut FreeSlots<DUE>),
) -> Option<(u8, u64)> {
    let copied = match tag {
        TAG_UNINIT => return None,
        TAG_HEAP => {
            let value = heap.get(bit as usize)?.as_ref()?;
            // The check runs before the copy and before any change to the
            // free list.
            if value.is_reference() || !params.take_value(index, value) {
                return None;
            }
            if taken {
                return Some((tag, bit));
            }
            crate::fast::duplicate(value)
        }
        TAG_CONST => {
            let value = params.consts.get(bit as usize)?;
            if !params.take_value(index, value) {
                return None;
            }
            if !params.foreign {
                return Some((tag, bit));
            }
            value.clone()
        }
        _ => {
            if params.func.accepts.get(index)? >> tag & 1 != 0 {
                return Some((tag, bit));
            }
            let mask = params.func.param_masks.get(index)?;
            return match tag {
                TAG_INT if mask.intersects(TypeMask::FLOAT) => {
                    Some((TAG_FLOAT, ((bit as i64) as f64).to_bits()))
                }
                TAG_BOOL
                    if mask.intersects(if bit != 0 {
                        TypeMask::TRUE
                    } else {
                        TypeMask::FALSE
                    }) =>
                {
                    Some((tag, bit))
                }
                _ => None,
            };
        }
    };
    let slot = if let Some(slot) = free_heap.pop() {
        heap[slot as usize] = Some(copied);
        slot
    } else {
        let slot = heap.len() as u32;
        heap.push(Some(copied));
        slot
    };
    Some((TAG_HEAP, u64::from(slot)))
}

/// Puts the arguments of a call into the callee's registers, from `first` on
/// in `window`, when one of them is not a scalar that its parameter takes as
/// it is. Answers whether one is a heap value, or `None`, with the caller's
/// registers as they were, when the interpreter has to make the call. (Copies
/// made for earlier arguments go when Tier 2 is left.)
#[inline(never)]
pub(crate) fn pass_arguments<const DUE: bool>(
    params: Params<'_>,
    window: Window<'_, DUE>,
    (arguments, done): (&[u8], usize),
    taken: u16,
    first: usize,
) -> Option<bool> {
    let Window {
        t,
        v,
        heap,
        free_heap,
        ..
    } = window;
    let mut has_heap = false;
    for (index, &register) in arguments.iter().enumerate().skip(done) {
        let from = register as usize;
        let slots = (&mut *heap, &mut *free_heap);
        let taken = taken >> (index % MAX_ARGUMENTS) & 1 != 0;
        let (tag, bit) = prepare_arg_fast(params, index, (t[from], v[from]), taken, slots)?;
        t[first + index] = tag;
        v[first + index] = bit;
        has_heap |= tag == TAG_HEAP;
    }
    Some(has_heap)
}

#[inline(always)]
fn dst_is_kept<const DUE: bool>(
    fast_stack: &FastStack<DUE>,
    base: usize,
    dst: usize,
    local_count: u8,
) -> bool {
    dst < local_count as usize
        && fast_stack.tags[base + dst] == TAG_HEAP
        && fast_stack
            .heap
            .get(fast_stack.bits[base + dst] as usize)
            .and_then(Option::as_ref)
            .is_some_and(Value::is_reference)
        || DUE
            && fast_stack.tags[base + dst] == TAG_HEAP
            && fast_stack
                .free_heap
                .keeps_slot(&fast_stack.heap, fast_stack.bits[base + dst])
}

/// Answers the call with the expression in the record of its site. The caller
/// has verified the receiver, scope and frame budget. As for an
/// integer literal, consume the receiver only after the destination accepts
/// the result. A miss resumes at the call instruction with all inputs live.
#[inline(never)]
pub(crate) fn method_expression<const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    caller: &FrameOop<'_>,
    op: FastOp,
    mut window: Window<'_, DUE>,
) -> bool {
    let SiteOutcome::Expression {
        function,
        expression,
    } = caller.site_records[op.imm as usize].get().outcome
    else {
        return false;
    };
    let index = window.v[op.b as usize] as usize;
    if classes.has_lazy_objects
        && matches!(window.heap.get(index), Some(Some(Value::Object(obj))) if obj.lazy().is_some())
    {
        return false;
    }
    if let MethodExpression::PropertyStep(step) = expression
        && let Some(Some(Value::Object(object))) = window.heap.get(index)
        && let Some(value) = step.of_property(object)
    {
        let written = window.write_scalar(op.a as usize, TAG_INT, value as u64);
        if written {
            give_up_receiver(classes, &mut window, op);
        }
        return written;
    }
    // `function`, or the one it only calls, computes with the arguments.
    let plan = match expression {
        MethodExpression::Integers(plan) => Some((function, plan)),
        MethodExpression::Forward {
            target,
            plan: crate::unit_caches::ForwardedMethod::Integers(plan),
        } => Some((target, plan)),
        _ => None,
    };
    if let Some((function, plan)) = plan {
        let site = &caller.method_sites[op.imm as usize];
        let Some(args) = caller.site_args.get(site.argument_range()) else {
            return false;
        };
        let value = plan.evaluate(code.facts(function).instructions.as_ref(), args, |r| {
            (window.t[r] == TAG_INT).then_some(window.v[r] as i64)
        });
        let Some(value) = value else {
            return false;
        };
        let written = window.write_scalar(op.a as usize, TAG_INT, value as u64);
        if written {
            give_up_receiver(classes, &mut window, op);
        }
        return written;
    }
    let known = (code, classes);
    match expression {
        MethodExpression::IntegerStep(step) | MethodExpression::PropertyStep(step) => {
            integer_step(known, caller, op, window, function, step)
        }
        MethodExpression::Step(step) => any_step(known, caller, op, window, function, step),
        MethodExpression::List(_)
        | MethodExpression::Constant(_)
        | MethodExpression::Unary { .. }
        | MethodExpression::EmptyIteration(_) => {
            read_in_place(known, caller, op, window, function, expression)
        }
        MethodExpression::Integers(_) => false,
        // Tier 1 answers these. From the next round on, this tier enters the
        // method instead of leaving.
        MethodExpression::Forward { .. } => {
            SiteRecord::use_frame(code, &caller.site_records[op.imm as usize], function);
            false
        }
    }
}

/// Answers with [`MethodExpression::read`]: a short list, a constant of the
/// called class, a builtin of one argument, or a loop over an empty array.
#[inline(never)]
fn read_in_place<const DUE: bool>(
    (code, classes): (&CodeTable, &mut ClassTable),
    caller: &FrameOop<'_>,
    op: FastOp,
    mut window: Window<'_, DUE>,
    function: FunctionIndex,
    expression: MethodExpression,
) -> bool {
    let index = window.v[op.b as usize] as usize;
    let Some(Some(Value::Object(object))) = window.heap.get(index) else {
        return false;
    };
    let site = &caller.method_sites[op.imm as usize];
    let Some(sites) = caller.site_args.get(site.argument_range()) else {
        return false;
    };
    let arguments = Lent {
        sites,
        tags: &*window.t,
        bits: &*window.v,
        heap: window.heap,
        consts: caller.consts,
    };
    let scalar;
    let argument = match arguments.get(0) {
        Operand::Value(value) => Some(value),
        operand => {
            scalar = match operand {
                Operand::Null => Some(Value::Null),
                Operand::Bool(flag) => Some(Value::Bool(flag)),
                Operand::Int(integer) => Some(Value::Int(integer)),
                Operand::Float(float) => Some(Value::Float(float)),
                _ => None,
            };
            scalar.as_ref()
        }
    };
    let constants = ConstantReader {
        classes: &*classes,
        states: caller.values.states,
        cases: caller.values.cases,
    };
    let answer = expression.read(code, constants, function, object, || argument);
    let written = answer.is_some_and(|value| window.write_value(op.a as usize, value));
    if written {
        give_up_receiver(classes, &mut window, op);
    }
    written
}

/// A step that most often meets nothing but integers.
#[inline(never)]
fn integer_step<const DUE: bool>(
    (code, classes): (&CodeTable, &mut ClassTable),
    caller: &FrameOop<'_>,
    op: FastOp,
    mut window: Window<'_, DUE>,
    function: FunctionIndex,
    step: MethodStep,
) -> bool {
    let integers = IntegersOnly(step);
    if call_in_place((code, classes), caller, op, &mut window, function, integers) {
        return true;
    }
    let called = any_step((code, classes), caller, op, window, function, step);
    if called && let Some(record) = caller.site_records.get(op.imm as usize) {
        method_steps::takes_more_than_integers(record, function);
    }
    called
}

#[inline(never)]
fn any_step<const DUE: bool>(
    (code, classes): (&CodeTable, &mut ClassTable),
    caller: &FrameOop<'_>,
    op: FastOp,
    mut window: Window<'_, DUE>,
    function: FunctionIndex,
    step: MethodStep,
) -> bool {
    call_in_place((code, classes), caller, op, &mut window, function, step)
}

/// The arguments of a call without a frame, in the caller's registers.
struct Lent<'v> {
    sites: &'v [SiteArgument],
    tags: &'v Tags,
    bits: &'v Bits,
    heap: &'v [Option<Value>],
    consts: &'v [Value],
}

impl<'v> Lent<'v> {
    #[inline(always)]
    fn get(&self, index: usize) -> Operand<'v> {
        let Some(site) = self.sites.get(index) else {
            return Operand::Unset;
        };
        let register = site.register().index() & (WINDOW - 1);
        let bits = self.bits[register];
        let held = match self.tags[register] {
            TAG_INT => return Operand::Int(bits as i64),
            TAG_FLOAT => return Operand::Float(f64::from_bits(bits)),
            TAG_BOOL => return Operand::Bool(bits != 0),
            TAG_NULL => return Operand::Null,
            TAG_CONST => self.consts.get(bits as usize),
            TAG_HEAP => self.heap.get(bits as usize).and_then(Option::as_ref),
            _ => None,
        };
        held.map_or(Operand::Unset, Operand::of)
    }
}

/// A way to run a method without a frame.
trait InPlace {
    /// Calls `function` on `object`. `None`, with nothing changed, when that
    /// needs a frame.
    fn run<'v>(
        self,
        known: (&'v CodeTable, &'v ClassTable),
        function: FunctionIndex,
        object: &Object,
        arguments: &Lent<'v>,
    ) -> Option<Operand<'v>>;
}

impl InPlace for MethodStep {
    #[inline(always)]
    fn run<'v>(
        self,
        known: (&'v CodeTable, &'v ClassTable),
        function: FunctionIndex,
        object: &Object,
        arguments: &Lent<'v>,
    ) -> Option<Operand<'v>> {
        self.run(known, function, object, |index| arguments.get(index))
    }
}

/// A step on nothing but integers.
struct IntegersOnly(MethodStep);

impl InPlace for IntegersOnly {
    #[inline(always)]
    fn run<'v>(
        self,
        _: (&'v CodeTable, &'v ClassTable),
        _: FunctionIndex,
        object: &Object,
        arguments: &Lent<'v>,
    ) -> Option<Operand<'v>> {
        self.0.integers(object, |index| arguments.get(index))
    }
}

/// Does the call `op` of `function` in the way of `body`. Answers `false`,
/// with nothing changed, when that way needs a frame.
#[inline(always)]
fn call_in_place<const DUE: bool>(
    (code, classes): (&CodeTable, &mut ClassTable),
    caller: &FrameOop<'_>,
    op: FastOp,
    window: &mut Window<'_, DUE>,
    function: FunctionIndex,
    body: impl InPlace,
) -> bool {
    let dst = op.a as usize;
    let receiver = op.b as usize;
    let index = window.v[receiver] as usize;
    // The method may have written its property when the answer comes.
    if window.is_kept(dst) {
        return false;
    }
    let Some(Some(Value::Object(object))) = window.heap.get(index) else {
        return false;
    };
    let site = &caller.method_sites[op.imm as usize];
    let Some(sites) = caller.site_args.get(site.argument_range()) else {
        return false;
    };
    let arguments = Lent {
        sites,
        tags: &*window.t,
        bits: &*window.v,
        heap: window.heap,
        consts: caller.consts,
    };
    let taken = op.c & 1 != 0;
    let (tag, bits) = match InPlace::run(body, (code, &*classes), function, object, &arguments) {
        Some(Operand::Int(integer)) => (TAG_INT, integer as u64),
        Some(Operand::Null) => (TAG_NULL, 0),
        Some(Operand::Bool(flag)) => (TAG_BOOL, u64::from(flag)),
        Some(Operand::Float(float)) => (TAG_FLOAT, float.to_bits()),
        Some(Operand::Value(value)) => {
            let value = crate::fast::duplicate(value);
            return window.write_heap(dst, value) && {
                give_up_receiver(classes, window, op);
                true
            };
        }
        Some(Operand::Property(slot)) => {
            let Some(value) = step_operands::property(code, function, object, slot) else {
                return false;
            };
            return window.write_heap(dst, value) && {
                give_up_receiver(classes, window, op);
                true
            };
        }
        // The receiver itself goes to where the answer has to be.
        Some(Operand::This) if taken => {
            if receiver != dst {
                window.write_scalar(dst, TAG_NULL, 0);
                window.t[dst] = TAG_HEAP;
                window.v[dst] = index as u64;
                window.t[receiver] = TAG_UNINIT;
                *window.has_heap = true;
            }
            return true;
        }
        Some(Operand::This) => {
            let object = Value::Object(Shared::clone(object));
            return window.write_heap(dst, object);
        }
        Some(Operand::Unset) | None => return false,
    };
    if !window.write_scalar(dst, tag, bits) {
        return false;
    }
    give_up_receiver(classes, window, op);
    true
}

/// Releases the receiver of the call `op` if the call takes it.
#[inline(always)]
fn give_up_receiver<const DUE: bool>(
    classes: &mut ClassTable,
    window: &mut Window<'_, DUE>,
    op: FastOp,
) {
    let receiver = op.b as usize;
    if op.c & 1 == 0 || receiver == op.a as usize {
        return;
    }
    let index = window.v[receiver] as usize;
    if let Some(old) = window.heap[index].take() {
        classes.recycle_object(old);
    }
    window.free_heap.push(index as u32);
    window.t[receiver] = TAG_UNINIT;
}

/// How a static call enters its callee.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StaticEntry {
    /// Without `$this`.
    Static,
    /// With the `$this` of the caller: `self::run()` of an instance method.
    Instance,
    /// Not at all: the call has no arguments, and the body is `return 2;`.
    Int(i32),
    /// The same for `return;`.
    Null,
}

/// The function that the static call `site` calls, and how, if Tier 2 can run
/// it: the callee must run for the class that declares it, because a frame here
/// does not say which class it was called for.
#[inline(never)]
pub(crate) fn resolve_static_call(
    code: &CodeTable,
    classes: &ClassTable,
    oop: &FrameOop<'_>,
    fast_stack_heap: &[Option<Value>],
    caller: (FunctionIndex, u32),
    (init_bc_ip, arguments): (usize, u8),
) -> Option<(FunctionIndex, StaticEntry)> {
    let (cur_fn_idx, this_slot) = caller;
    // What the site keeps holds for one class scope. The body of a closure
    // can run in several, one after the other (`dynamic_calls::adopt_scope`).
    let in_closure = code.facts(cur_fn_idx).class() != oop.scope_index;
    if in_closure {
        return None;
    }
    let site = code.read_site(cur_fn_idx, init_bc_ip + 1, |site| match site {
        CachedSite::StaticCall(call) => Some(*call),
        _ => None,
    });
    let cached = match site.flatten() {
        Some(call) => call,
        None => resolve_static_cold(code, classes, cur_fn_idx, oop.scope_index, init_bc_ip)?,
    };
    let callee = code.facts(cached.function);
    let declaring = callee.class();
    // A body that is only a number or null cannot ask for the called class.
    let returns = callee.return_mask;
    let leaf = match callee.leaf {
        _ if arguments != 0 || callee.shape != FunctionShape::Plain || callee.required != 0 => None,
        FunctionLeaf::ReturnInt(value)
            if returns.is_none_or(|mask| mask.intersects(TypeMask::INT)) =>
        {
            Some(StaticEntry::Int(value))
        }
        FunctionLeaf::ReturnNull
            if returns.is_none_or(|mask| {
                mask.intersects(TypeMask::NULL) || mask.intersects(TypeMask::VOID)
            }) =>
        {
            Some(StaticEntry::Null)
        }
        _ => None,
    };
    let this = fast_stack_heap
        .get(this_slot as usize)
        .and_then(Option::as_ref);
    let (entry, class) = match (cached.mode, this) {
        (StaticCallMode::Instance, Some(Value::Object(_))) => {
            (leaf.unwrap_or(StaticEntry::Instance), 0)
        }
        (StaticCallMode::Instance, _) => return None,
        _ if let Some(leaf) = leaf => (leaf, 0),
        (StaticCallMode::Static, _) => {
            if Some(cached.called) != declaring {
                return None;
            }
            (StaticEntry::Static, 0)
        }
        (StaticCallMode::Forward, Some(Value::Object(this))) => {
            let called = Rc::as_ptr(classes.class(cached.called)).cast::<()>() as usize;
            if SiteRecord::address(&this.class) != called || Some(cached.called) != declaring {
                return None;
            }
            (StaticEntry::Static, called)
        }
        (StaticCallMode::Forward, _) => {
            // A static method runs here for the class that declares it, and
            // `parent::make()` passes that class on, not the parent.
            if code.facts(cur_fn_idx).class() != declaring {
                return None;
            }
            (StaticEntry::Static, 0)
        }
    };
    let key = StaticSlot::key(cur_fn_idx, init_bc_ip);
    oop.cache.static_slots()[StaticSlot::place(key)].set(StaticSlot {
        key,
        function: cached.function,
        entry,
        class,
    });
    Some((cached.function, entry))
}

#[cold]
#[inline(never)]
fn resolve_static_cold(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    scope_index: Option<ClassIndex>,
    init_bc_ip: usize,
) -> Option<StaticCallCache> {
    use phera_bytecode::Instruction as I;
    use phera_bytecode::name_keys::{key_parent, key_self, key_static};
    let I::InitStaticCall {
        class: class_sym,
        method: method_sym,
        binding,
    } = *code.instructions(function).get(init_bc_ip)?
    else {
        return None;
    };
    let class_key = code.unit_symbol_key(function, class_sym);
    if class_key == key_static() {
        return None;
    }
    let scope = scope_index.map(|idx| classes.class(idx));
    let (class_ref, relative): (&Class, bool) = if class_key == key_self() {
        (scope?.as_ref(), true)
    } else if class_key == key_parent() {
        (scope?.parent.as_ref()?.as_ref(), true)
    } else {
        (
            code.unit_symbol_class(function, class_sym, classes)?
                .as_ref(),
            false,
        )
    };
    let key = code.unit_symbol_key(function, method_sym);
    let table = classes.method_table(class_ref);
    let packed = table.get(key)?;
    let target_fn = packed.user_function()?;
    if packed.is_abstract()
        || !may_call_fast(packed, scope, classes)
        || shadowed_by_private_fast(scope, key, packed, classes)
    {
        return None;
    }
    if !packed.is_static() && !relative {
        return None;
    }
    let mode = if !packed.is_static() {
        StaticCallMode::Instance
    } else if binding == ClassBinding::Forward {
        StaticCallMode::Forward
    } else {
        StaticCallMode::Static
    };
    let entry = StaticCallCache {
        function: target_fn,
        called: class_ref.index,
        mode,
    };
    code.write_site(function, init_bc_ip + 1, CachedSite::StaticCall(entry));
    // The caller copies it to the file's `static0_sites`.
    code.cache(function)
        .note_classes(classes, std::iter::once(class_ref.index).chain(scope_index));
    Some(entry)
}

pub(crate) const NEW_CLASS_STATIC: u32 = u32::MAX;
pub(crate) const NEW_CLASS_SELF: u32 = u32::MAX - 1;
/// Set on a cached `resolved_new_classes` entry when the resolved plain class
/// has no `__construct` method (enabling zero-call inline `Op::NewObj0` recycle).
pub(crate) const NEW_CLASS_NO_CTOR_BIT: u32 = 1 << 30;
pub(crate) const NEW_CLASS_NUM_MASK: u32 = (1 << 30) - 1;

#[inline(always)]
fn is_plain_new_class(code: &CodeTable, class: &Class) -> bool {
    class.origin == ClassOrigin::User
        && class.kind == ClassKind::Class
        && !class.is_abstract
        && !class.is_throwable
        && class.property_template.is_some()
        && !class
            .magic
            .as_ref()
            .is_some_and(|magic| magic.destruct.is_some())
        && match &class.constructor {
            None => true,
            Some(ctor) => {
                ctor.visibility == Visibility::Public
                    && !ctor.is_abstract
                    // The arguments are sent before the constructor is looked
                    // at, by value: one that takes a reference is not for
                    // Tier 2.
                    && matches!(ctor.body, MethodBody::User(function)
                        if code.facts(function).takes_values_only())
            }
        }
}

/// Where a `new` expression is written: its function, that function's OOP
/// tables, and the `$this` it runs with (for `new static`).
#[derive(Clone, Copy)]
pub(crate) struct NewScope<'o, 'a> {
    pub(crate) function: FunctionIndex,
    pub(crate) oop: &'o FrameOop<'a>,
    pub(crate) this_slot: u32,
}

impl NewScope<'_, '_> {
    /// The class `static` names: the class of `$this`, else the class that
    /// declares the function.
    fn static_class(&self, heap: &[Option<Value>]) -> Option<ClassIndex> {
        if self.this_slot != u32::MAX
            && let Some(Some(Value::Object(this))) = heap.get(self.this_slot as usize)
        {
            let ci = this.class.class_index();
            if ci != u32::MAX {
                return Some(ClassIndex::from_number(ci));
            }
        }
        self.oop.scope_index
    }
}

/// Resolve a plain non-destructor user class index for `Op::NewObj0` /
/// `Op::BeginNew` using the per-unit `resolved_new_classes` flat cache
/// (zero hash lookups and zero `Rc::clone`!).
#[inline(always)]
fn resolve_plain_new_class_index(
    code: &CodeTable,
    classes: &ClassTable,
    scope: NewScope<'_, '_>,
    heap: &[Option<Value>],
    symbol: SymbolId,
) -> Option<ClassIndex> {
    let cells = scope.oop.cache.resolved_new_classes_slice();
    let cached = cells.get(symbol.index()).map(Cell::get).unwrap_or(0);
    if cached != 0 {
        if cached < NEW_CLASS_SELF {
            return Some(ClassIndex::from_number((cached & NEW_CLASS_NUM_MASK) - 1));
        }
        let idx = if cached == NEW_CLASS_STATIC {
            scope.static_class(heap)?
        } else {
            scope.oop.scope_index?
        };
        let class = classes.class(idx);
        return is_plain_new_class(code, class).then_some(idx);
    }
    resolve_plain_new_class_index_cold(code, classes, cells, scope, heap, symbol)
}

#[cold]
#[inline(never)]
fn resolve_plain_new_class_index_cold(
    code: &CodeTable,
    classes: &ClassTable,
    cells: &[Cell<u32>],
    scope: NewScope<'_, '_>,
    heap: &[Option<Value>],
    symbol: SymbolId,
) -> Option<ClassIndex> {
    use phera_bytecode::name_keys::{key_self, key_static};
    let key = code.unit_symbol_key(scope.function, symbol);
    if key == key_static() {
        if let Some(cell) = cells.get(symbol.index()) {
            cell.set(NEW_CLASS_STATIC);
        }
        let idx = scope.static_class(heap)?;
        let class = classes.class(idx);
        return is_plain_new_class(code, class).then_some(idx);
    }
    if key == key_self() {
        if let Some(cell) = cells.get(symbol.index()) {
            cell.set(NEW_CLASS_SELF);
        }
        let idx = scope.oop.scope_index?;
        let class = classes.class(idx);
        return is_plain_new_class(code, class).then_some(idx);
    }
    let named = code.unit_symbol_class(scope.function, symbol, classes)?;
    if !is_plain_new_class(code, named) {
        return None;
    }
    let num = named.index.number();
    if num < NEW_CLASS_NUM_MASK - 1
        && let Some(cell) = cells.get(symbol.index())
    {
        let encoded = (num + 1)
            | if named.constructor.is_none() {
                NEW_CLASS_NO_CTOR_BIT
            } else {
                0
            };
        cell.set(encoded);
    }
    Some(named.index)
}

/// Allocate or recycle an instance of `class_idx` initialized from its
/// `property_template` (zero `malloc`, zero `Rc::clone(Class)` on recycle hit!).
#[inline(always)]
fn allocate_plain_template(
    classes: &mut ClassTable,
    class_idx: ClassIndex,
) -> Option<Shared<Object>> {
    if let Some(object) = classes.try_take_recycled(class_idx) {
        let ok = classes
            .class(class_idx)
            .property_template
            .as_ref()
            .is_some_and(|tpl| object.init_recycled_from_template(tpl));
        if ok {
            return Some(object);
        }
    }
    let class = Rc::clone(classes.class(class_idx));
    let template = class.property_template.clone()?;
    Some(classes.allocate_with_properties(class, template))
}

/// Execute `Op::NewObj0` (`New { class } + Call { dst }`, 0 arguments) in Tier 2.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn new_obj0_fast<'a, const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    fast_table: &'a [FastEntry],
    fast_stack: &mut FastStack<DUE>,
    caller: Running,
    caller_fast: &FastFunction,
    cur_has_heap: &mut bool,
    oop: &FrameOop<'_>,
    ip: usize,
    dst: usize,
    symbol: SymbolId,
    max_fast_frames: usize,
) -> NewResult<'a> {
    let scope = NewScope {
        function: caller.function,
        oop,
        this_slot: caller.this_slot,
    };
    let (base, cur_local_count) = (caller.base, caller_fast.local_count);
    let Some(class_idx) =
        resolve_plain_new_class_index(code, classes, scope, &fast_stack.heap, symbol)
    else {
        return NewResult::Bail;
    };
    let ctor_fn_opt = {
        let class = classes.class(class_idx);
        if class.property_template.is_none() {
            return NewResult::Bail;
        }
        match &class.constructor {
            None => None,
            Some(method) => {
                if !fast_stack.scratch.pending_news.is_empty()
                    || method.visibility != Visibility::Public
                    || method.is_abstract
                {
                    return NewResult::Bail;
                }
                let MethodBody::User(ctor_fn) = method.body else {
                    return NewResult::Bail;
                };
                Some(ctor_fn)
            }
        }
    };
    if dst_is_kept(fast_stack, base, dst, cur_local_count) {
        return NewResult::Bail;
    }
    match ctor_fn_opt {
        None => {
            let Some(object) = allocate_plain_template(classes, class_idx) else {
                return NewResult::Bail;
            };
            if write_heap_fast(
                fast_stack,
                classes,
                base,
                dst,
                Value::Object(object),
                cur_local_count,
                cur_has_heap,
            ) {
                NewResult::Done
            } else {
                NewResult::Bail
            }
        }
        Some(ctor_fn) => {
            if fast_stack.frames.len() >= max_fast_frames {
                return NewResult::Bail;
            }
            let ctor_facts = code.facts(ctor_fn);
            if ctor_facts.shape != FunctionShape::Plain || ctor_facts.required != 0 {
                return NewResult::Bail;
            }
            let callee = match fast_table.get(ctor_fn.index()) {
                Some(FastEntry::Compiled(f)) => f.as_ref(),
                None | Some(FastEntry::Unchecked) => return NewResult::Compile(ctor_fn),
                Some(FastEntry::Ineligible) => return NewResult::Bail,
            };
            let Some(object) = allocate_plain_template(classes, class_idx) else {
                return NewResult::Bail;
            };
            let obj_slot = fast_stack.alloc_heap(Value::Object(object));
            let waiting = Running {
                has_heap: *cur_has_heap,
                ..caller
            };
            let new_base = base + caller_fast.reg_count as usize;
            fast_stack
                .frames
                .push(FastFrame::waiting(waiting, ip, 0, dst as u8));
            fast_stack.ensure_window(new_base);
            fast_stack.tags[new_base..new_base + callee.clean as usize].fill(TAG_UNINIT);
            NewResult::Enter {
                callee,
                has_heap: false,
                this_slot: obj_slot,
            }
        }
    }
}

/// Begins `new Class(...)` (`Op::BeginNew`): finds the plain class and pushes
/// a [`PendingNew`] without arguments.
///
/// With `op.a` set, the arguments make or free objects themselves: the object
/// is made now, as in PHP, so that it has the id PHP gives it. It waits in the
/// heap for its constructor.
#[inline(never)]
pub(crate) fn begin_new<const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    scope: NewScope<'_, '_>,
    (heap, free_heap): (&mut Vec<Option<Value>>, &mut FreeSlots<DUE>),
    pending_news: &mut Vec<PendingNew>,
    op: FastOp,
) -> bool {
    let symbol = SymbolId(op.imm as u32);
    let Some(class) = resolve_plain_new_class_index(code, classes, scope, heap, symbol) else {
        return false;
    };
    let mut pending = PendingNew::of(class);
    if op.a != 0 {
        let Some(object) = allocate_plain_template(classes, class) else {
            return false;
        };
        pending.made = dynamic_calls::put(heap, free_heap, Value::Object(object));
    }
    pending_news.push(pending);
    true
}

/// The object that [`begin_new`] made in heap slot `made`, if it did.
#[inline(always)]
fn take_made<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    made: u32,
) -> Option<Shared<Object>> {
    if made == PendingNew::NOT_MADE {
        return None;
    }
    match fast_stack.take_heap_slot(made) {
        Some(Value::Object(object)) => Some(object),
        _ => None,
    }
}

/// Finish `new Class(args...)` (`Op::FinishNew`), using `PromotedCtor` for
/// zero-frame direct-slot initialization whenever applicable or pushing a
/// Tier-2 constructor frame otherwise.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_new_fast<'a, const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    fast_table: &'a [FastEntry],
    fast_stack: &mut FastStack<DUE>,
    caller: Running,
    caller_fast: &FastFunction,
    cur_has_heap: &mut bool,
    consts: &[Value],
    ip: usize,
    dst: usize,
    max_fast_frames: usize,
) -> NewResult<'a> {
    let (base, cur_local_count) = (caller.base, caller_fast.local_count);
    if dst_is_kept(fast_stack, base, dst, cur_local_count) {
        return NewResult::Bail;
    }
    let Some((pending, outer)) = fast_stack.scratch.pending_news.split_last_mut() else {
        return NewResult::Bail;
    };
    let class_idx = pending.class;
    let made = pending.made;
    let count = pending.arg_count as usize;
    let class = classes.class(class_idx);
    // A pending `new` has room for as many arguments as this checks.
    let promoted_opt = class
        .promoted_ctor(code, classes)
        .filter(|promoted| usize::from(promoted.param_count) <= pending.arg_tags.len());
    if class.constructor.is_none() {
        if count != 0 {
            return NewResult::Bail;
        }
        let object = match made {
            PendingNew::NOT_MADE => allocate_plain_template(classes, class_idx),
            _ => take_made(fast_stack, made),
        };
        let Some(object) = object else {
            return NewResult::Bail;
        };
        fast_stack.scratch.pending_news.pop();
        if write_heap_fast(
            fast_stack,
            classes,
            base,
            dst,
            Value::Object(object),
            cur_local_count,
            cur_has_heap,
        ) {
            return NewResult::Done;
        }
        return NewResult::Bail;
    }

    // Fast path: plain promoted-property / direct-slot constructor — initialize
    // property slots directly, reusing a recycled same-class shell with zero
    // heap allocation whenever available!
    if let Some(promoted) = promoted_opt
        && count >= promoted.required as usize
        && count <= promoted.param_count as usize
        && fast_stack.frames.len() < max_fast_frames
    {
        if count < promoted.param_count as usize {
            // Only fill the unused tail. A bailout materializes exactly
            // arg_count original arguments, never these default values.
            pass_defaults(pending, promoted, count);
        }
        let values = PromotedValues {
            heap: &fast_stack.heap,
            sent: (count, consts),
            left_out: match count < promoted.param_count as usize {
                true => &code.cache(promoted.function).constants,
                false => &[],
            },
            classes,
            class: class_idx,
        };
        let covers_inline = promoted.covers_inline;
        if covers_inline > 0 {
            let mut slots = [const { None }; 4];
            if populate_promoted_inline(&mut slots, promoted, pending, values) {
                release_new_arguments(fast_stack, classes);
                let empty = match made {
                    PendingNew::NOT_MADE => classes.try_take_recycled(class_idx),
                    _ => take_made(fast_stack, made),
                };
                let object = if let Some(empty) = empty {
                    let ok = empty.init_recycled_inline(covers_inline, slots);
                    debug_assert!(ok);
                    empty
                } else {
                    let class = Rc::clone(classes.class(class_idx));
                    let properties =
                        Properties::from_inline_slots(class.layout.clone(), covers_inline, slots);
                    classes.allocate_with_properties(class, properties)
                };
                if write_heap_fast(
                    fast_stack,
                    classes,
                    base,
                    dst,
                    Value::Object(object),
                    cur_local_count,
                    cur_has_heap,
                ) {
                    return NewResult::Done;
                }
                return NewResult::Bail;
            }
        } else if let Some(mut properties) = class.property_template.clone()
            && populate_promoted_properties(&mut properties, promoted, pending, values)
        {
            release_new_arguments(fast_stack, classes);
            let object = if let Some(object) = take_made(fast_stack, made) {
                object.update(|empty| *empty = properties);
                object
            } else {
                let class = Rc::clone(classes.class(class_idx));
                classes.allocate_with_properties(class, properties)
            };
            if write_heap_fast(
                fast_stack,
                classes,
                base,
                dst,
                Value::Object(object),
                cur_local_count,
                cur_has_heap,
            ) {
                return NewResult::Done;
            }
            return NewResult::Bail;
        }
    }

    // General Tier-2 constructor frame entry (only when no outer PendingNew is
    // still open on `scratch.pending_news`, so deopt never attaches an outer
    // `PreparedCall` to the inner constructor frame).
    if !outer.is_empty() {
        return NewResult::Bail;
    }
    let ctor_fn = {
        let class = classes.class(class_idx);
        if class.property_template.is_none() {
            return NewResult::Bail;
        }
        let Some(method) = &class.constructor else {
            return NewResult::Bail;
        };
        let MethodBody::User(ctor_fn) = method.body else {
            return NewResult::Bail;
        };
        ctor_fn
    };
    if fast_stack.frames.len() >= max_fast_frames {
        return NewResult::Bail;
    }
    let callee = match fast_table.get(ctor_fn.index()) {
        Some(FastEntry::Compiled(f)) => f.as_ref(),
        None | Some(FastEntry::Unchecked) => return NewResult::Compile(ctor_fn),
        Some(FastEntry::Ineligible) => return NewResult::Bail,
    };
    if !callee.takes(count) {
        return NewResult::Bail;
    }
    let params = Params {
        code,
        classes,
        func: callee,
        consts,
        foreign: callee.unit != caller_fast.unit,
    };
    let mut args = [(TAG_UNINIT, 0u64); 4];
    let mut has_heap = false;
    for (index, arg) in args.iter_mut().enumerate().take(count) {
        let given = (pending.arg_tags[index], pending.arg_bits[index]);
        let slots = (&mut fast_stack.heap, &mut fast_stack.free_heap);
        // A failure leaves Tier 2, which gives back the copies made before.
        let Some(passed) = prepare_arg_fast(params, index, given, false, slots) else {
            return NewResult::Bail;
        };
        *arg = passed;
        has_heap |= passed.0 == TAG_HEAP;
    }
    release_new_arguments(fast_stack, classes);
    let obj_slot = if made == PendingNew::NOT_MADE {
        let Some(object) = allocate_plain_template(classes, class_idx) else {
            return NewResult::Bail;
        };
        fast_stack.alloc_heap(Value::Object(object))
    } else {
        made
    };
    let waiting = Running {
        has_heap: *cur_has_heap,
        ..caller
    };
    let new_base = base + caller_fast.reg_count as usize;
    fast_stack
        .frames
        .push(FastFrame::waiting(waiting, ip, count, dst as u8));
    fast_stack.ensure_window(new_base);
    fast_stack.tags[new_base..new_base + callee.clean as usize].fill(TAG_UNINIT);
    for (index, &(tag, bit)) in args.iter().enumerate().take(count) {
        fast_stack.tags[new_base + index] = tag;
        fast_stack.bits[new_base + index] = bit;
    }
    NewResult::Enter {
        callee,
        has_heap,
        this_slot: obj_slot,
    }
}

/// Consume the pending call only after all of its arguments passed.
#[inline]
fn release_new_arguments<const DUE: bool>(stack: &mut FastStack<DUE>, classes: &mut ClassTable) {
    // Unused entries are uninitialized or literal defaults. Look at the
    // four tags together before loading any heap indices.
    if stack
        .scratch
        .pending_news
        .last()
        .is_some_and(|call| call.arg_tags.contains(&TAG_HEAP))
    {
        release_new_heap_arguments(stack, classes);
    } else {
        stack.scratch.pending_news.pop();
    }
}

#[inline(never)]
fn release_new_heap_arguments<const DUE: bool>(
    stack: &mut FastStack<DUE>,
    classes: &mut ClassTable,
) {
    let pending = stack
        .scratch
        .pending_news
        .pop()
        .expect("pending constructor");
    for j in 0..usize::from(pending.arg_count) {
        if pending.arg_tags[j] == TAG_HEAP {
            stack.free_heap_slot_recycling(pending.arg_bits[j] as u32, classes);
        }
    }
}

/// Gives the parameters that `new` left out their default values.
#[cold]
#[inline(never)]
fn pass_defaults(
    pending: &mut PendingNew,
    promoted: &crate::classes::class::PromotedCtor,
    count: usize,
) {
    use crate::classes::class::PromotedDefault;
    for index in count..promoted.param_count as usize {
        (pending.arg_tags[index], pending.arg_bits[index]) = match promoted.defaults[index] {
            PromotedDefault::None => (TAG_UNINIT, 0),
            PromotedDefault::Null => (TAG_NULL, 0),
            PromotedDefault::Bool(value) => (TAG_BOOL, u64::from(value)),
            PromotedDefault::Int(value) => (TAG_INT, i64::from(value) as u64),
            PromotedDefault::Literal(constant) => (TAG_CONST, constant.index() as u64),
        };
    }
}

/// Where the values for a promoted constructor's properties are.
#[derive(Clone, Copy)]
struct PromotedValues<'a> {
    heap: &'a [Option<Value>],
    /// How many arguments were sent, and the literals of the caller's file,
    /// which they are of.
    sent: (usize, &'a [Value]),
    /// The literals of the constructor's file, for the other parameters.
    left_out: &'a [Value],
    classes: &'a ClassTable,
    class: ClassIndex,
}

#[inline(always)]
fn convert_promoted_field(
    field: crate::classes::class::PromotedField,
    pending: &PendingNew,
    values: PromotedValues<'_>,
) -> Option<Value> {
    use crate::classes::class::PromotedField;
    let heap = values.heap;
    let p = field.param as usize;
    let tag = pending.arg_tags[p];
    let bit = pending.arg_bits[p];
    let mask = field.direct_mask();
    match tag {
        TAG_INT if mask.intersects(TypeMask::INT) => Some(Value::Int(bit as i64)),
        TAG_INT if field.flags & PromotedField::WIDEN_INT != 0 => {
            Some(Value::Float(bit as i64 as f64))
        }
        TAG_FLOAT if mask.intersects(TypeMask::FLOAT) => Some(Value::Float(f64::from_bits(bit))),
        TAG_BOOL => {
            let b = bit != 0;
            let own = if b { TypeMask::TRUE } else { TypeMask::FALSE };
            mask.intersects(own).then_some(Value::Bool(b))
        }
        TAG_NULL if mask.intersects(TypeMask::NULL) => Some(Value::Null),
        TAG_CONST | TAG_HEAP => {
            let v = if tag == TAG_CONST {
                let consts = if p < values.sent.0 {
                    values.sent.1
                } else {
                    values.left_out
                };
                consts.get(bit as usize)?
            } else {
                heap.get(bit as usize)?.as_ref()?
            };
            if v.is_reference() {
                return None;
            }
            if field.flags & PromotedField::CLASS_TYPED != 0
                && let Value::Object(object) = v
            {
                let class = object.class.as_any().downcast_ref::<Class>()?;
                let table = values.classes.class(values.class).property_table();
                return table
                    .allows_object_class(field.slot as usize, class, values.classes)
                    .then(|| crate::fast::duplicate(v));
            }
            if let Value::Int(i) = v
                && field.flags & PromotedField::WIDEN_INT != 0
            {
                return Some(Value::Float(*i as f64));
            }
            (field.flags & PromotedField::UNTYPED != 0
                || mask.intersects(crate::types::own_type(v)))
            .then(|| crate::fast::duplicate(v))
        }
        _ => None,
    }
}

#[inline(always)]
fn populate_promoted_inline(
    slots: &mut [Option<Value>; 4],
    promoted: &crate::classes::class::PromotedCtor,
    pending: &PendingNew,
    values: PromotedValues<'_>,
) -> bool {
    for &field in &promoted.fields {
        let Some(val) = convert_promoted_field(field, pending, values) else {
            return false;
        };
        slots[field.slot as usize] = Some(val);
    }
    true
}

#[inline(always)]
fn populate_promoted_properties(
    properties: &mut Properties,
    promoted: &crate::classes::class::PromotedCtor,
    pending: &PendingNew,
    values: PromotedValues<'_>,
) -> bool {
    for &field in &promoted.fields {
        let Some(val) = convert_promoted_field(field, pending, values) else {
            return false;
        };
        if properties.set_slot(field.slot as usize, val).is_none() {
            return false;
        }
    }
    true
}

/// Materialize any active `PendingNew` entries onto `CallStack` and `Registers`
/// if Tier 2 deopts mid-argument between `BeginNew` and `FinishNew`.
#[cold]
#[inline(never)]
pub(crate) fn materialize_pending_news<const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    stack: &mut CallStack,
    registers: &mut Registers,
    fast_stack: &mut FastStack<DUE>,
    consts: &[Value],
) {
    let pending_list = std::mem::take(&mut fast_stack.scratch.pending_news);
    for pending in pending_list {
        let class = Rc::clone(classes.class(pending.class));
        let object = take_made(fast_stack, pending.made).unwrap_or_else(|| {
            let template = class.property_template.clone().unwrap_or_default();
            classes.allocate_with_properties(Rc::clone(&class), template)
        });
        let ctor = class.constructor.as_ref().and_then(|m| match m.body {
            MethodBody::User(f) => Some(f),
            _ => None,
        });
        let (callee, window) = match ctor {
            Some(function) => (
                PreparedCallee::Php(function),
                crate::calls::pending::php_window(code, function),
            ),
            None => (PreparedCallee::Constructed, 1),
        };
        let start = registers.len();
        registers.grow_to(start + CallKind::Constructor.prefix() + window);
        registers.put_empty(start, Value::Object(object));
        let mut call = PreparedCall::of_kind(callee, CallKind::Constructor, start);
        // Those that no parameter gets go behind the window, as when the
        // interpreter sends them.
        let slots = CallView::new(code, call, None, None).slots();
        for index in 0..pending.arg_count as usize {
            let (tag, bits) = (pending.arg_tags[index], pending.arg_bits[index]);
            if let Some(value) = fast_stack.take_value(tag, bits, consts) {
                let slot = slots.slot(index);
                registers.grow_to(slot + 1);
                registers.put(slot, value);
                call.mark_sent(index, true);
            }
        }
        if ctor.is_some() && pending.arg_count > 0 {
            call.flags.insert(CallFlags::DEFERRED_CHECKS);
            call.flags.insert(CallFlags::CODE_ARGUMENT);
        }
        stack.push_call(call, None);
    }
}

#[inline(always)]
fn write_heap_fast<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    classes: &mut ClassTable,
    base: usize,
    dst: usize,
    value: Value,
    local_count: u8,
    has_heap: &mut bool,
) -> bool {
    let slot = base + dst;
    if fast_stack.tags[slot] == TAG_HEAP {
        let idx = fast_stack.bits[slot] as usize;
        if dst_is_kept(fast_stack, base, dst, local_count) {
            return false;
        }
        if let Some(entry) = fast_stack.heap.get_mut(idx) {
            if let Some(old) = entry.replace(value) {
                classes.recycle_object(old);
            }
            *has_heap = true;
            return true;
        }
    }
    let idx = fast_stack.alloc_heap(value);
    fast_stack.tags[slot] = TAG_HEAP;
    fast_stack.bits[slot] = u64::from(idx);
    *has_heap = true;
    true
}
