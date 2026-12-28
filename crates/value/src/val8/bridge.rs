//! Crossing between [`Val`] and the reference-counted [`Value`], for code
//! that still works with the latter.
//!
//! [`from_legacy_value`] and [`to_legacy_value`] copy one graph. Within it,
//! what was shared stays shared and what was cyclic stays cyclic: each array,
//! object and reference is converted once.
//!
//! An object has an identity, and a native function that gets a copy of it
//! must not hand back another object. A [`Bridge`] covers one such call:
//!
//! ```text
//! let mut bridge = Bridge::new(ObjectMode::Share);
//! let argument = bridge.export(val, &mut heap);     // a copy, remembered
//! let result = native(argument);                    // may write to it
//! let result = bridge.import(&result, &mut heap);   // the copy is `val` again
//! bridge.finish(&mut heap);                         // and so are the writes
//! ```
//!
//! Both directions keep a work list, so nesting depth costs no stack.

use crate::Shared;
use std::cell::RefCell;
use std::mem::take;

use foldhash::fast::FixedState;
use hashbrown::HashMap;

use super::array::{Key, Place};
use super::heap::{DecRefOutcome, ValHeap};
use super::strings::StrCell;
use super::val::Val;
use crate::array::{ArrayKey, PhpArray};
use crate::destruction::Destruction;
use crate::intern::InternedStr;
use crate::object::Object;
use crate::string::PhpString;
use crate::value::Value;

/// What becomes of a `Value` object that enters the heap.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjectMode {
    /// A plain object becomes a [`ValObject`](super::ValObject) with the
    /// same id: the graph changes sides, and the caller drops the original.
    /// One with state that only the original can have (native data, a
    /// destructor still to run, an entry in a `WeakMap`, an enum case)
    /// stays what it is, in a `TAG_LEGACY` value.
    Convert,
    /// Every object stays what it is, so both sides see the same one.
    Share,
}

/// Copies a value into the heap. The caller owns the result.
pub fn from_legacy_value(value: &Value, heap: &mut ValHeap) -> Val {
    Bridge::new(ObjectMode::Convert).import_graph(value, heap)
}

/// Copies a value, which it borrows, out of the heap.
///
/// # Panics
///
/// When an object's class was not registered with
/// [`ValHeap::register_class`].
pub fn to_legacy_value(val: Val, heap: &ValHeap) -> Value {
    Bridge::new(ObjectMode::Convert).export_graph(val, heap)
}

type Map<K, V> = HashMap<K, V, FixedState>;

/// The values that crossed during one call, in both directions.
#[must_use = "`finish` releases what the bridge holds"]
pub struct Bridge {
    objects: ObjectMode,
    /// The counterpart of a container by its word, and back by its address.
    legacy: Map<u64, Value>,
    vals: Map<usize, Val>,
    /// Exported objects and references: what native code may have changed.
    exported: Vec<Val>,
    /// Containers converted since the last call, which still need a hold.
    fresh: Vec<Val>,
    /// References this bridge owns: they keep `vals` and `legacy` valid.
    held: Vec<Val>,
    /// The same for imported values, whose addresses are in `vals`.
    sources: Vec<Value>,
    /// Imported containers that are still empty.
    unfilled: Vec<(Value, Val)>,
}

impl Bridge {
    pub fn new(objects: ObjectMode) -> Self {
        Self {
            objects,
            legacy: Map::default(),
            vals: Map::default(),
            exported: Vec::new(),
            fresh: Vec::new(),
            held: Vec::new(),
            sources: Vec::new(),
            unfilled: Vec::new(),
        }
    }

    /// A `Value` for a value of the heap, which it borrows. The same object
    /// or reference gives the same `Rc` each time.
    pub fn export(&mut self, val: Val, heap: &mut ValHeap) -> Value {
        let value = self.export_graph(val, heap);
        self.hold_fresh(heap);
        value
    }

    /// A value of the heap, owned by the caller, for a `Value`. What this
    /// bridge exported comes back as what it was.
    pub fn import(&mut self, value: &Value, heap: &mut ValHeap) -> Val {
        let val = self.import_graph(value, heap);
        self.hold_fresh(heap);
        val
    }

    fn hold_fresh(&mut self, heap: &mut ValHeap) {
        for val in self.fresh.drain(..) {
            heap.inc_ref(val);
            self.held.push(val);
        }
    }

    /// Writes the heap's current values into the exported objects and
    /// references, for a native function that called back into PHP code.
    pub fn sync_to_legacy(&mut self, heap: &mut ValHeap) {
        self.fill_exported(heap, 0);
        self.hold_fresh(heap);
    }

    /// Takes over what native code wrote into the exported objects and
    /// references.
    pub fn sync_to_heap(&mut self, heap: &mut ValHeap) -> DecRefOutcome {
        let mut replaced = Vec::new();
        self.take_writes(heap, &mut replaced);
        self.hold_fresh(heap);
        heap.release_all(&replaced)
    }

    /// Ends the crossing: [`Bridge::sync_to_heap`], and then gives up every
    /// reference the bridge held.
    pub fn finish(mut self, heap: &mut ValHeap) -> DecRefOutcome {
        let mut released = Vec::new();
        self.take_writes(heap, &mut released);
        released.append(&mut self.held);
        heap.release_all(&released)
    }

    fn register(&mut self, val: Val, value: &Value) {
        let address = match value {
            Value::Array(array) => Shared::as_ptr(array).addr(),
            Value::Object(object) => Shared::as_ptr(object).addr(),
            Value::Reference(cell) => Shared::as_ptr(cell).addr(),
            _ => return,
        };
        self.vals.insert(address, val);
        self.legacy.insert(val.0, value.clone());
        self.fresh.push(val);
    }

    // ----- Out of the heap ------------------------------------------------

    fn export_graph(&mut self, val: Val, heap: &ValHeap) -> Value {
        let first = self.exported.len();
        let value = self.value_of(val, heap);
        self.fill_exported(heap, first);
        value
    }

    /// Fills the exported containers from `first` on, and those that this
    /// exports in turn.
    fn fill_exported(&mut self, heap: &ValHeap, first: usize) {
        let mut next = first;
        while let Some(&val) = self.exported.get(next) {
            self.fill_legacy(val, heap);
            next += 1;
        }
    }

    /// The `Value` for `val`. A new object or reference is still empty, and
    /// the last in `exported`.
    fn value_of(&mut self, val: Val, heap: &ValHeap) -> Value {
        if val.is_string() {
            return if val.is_interned_str() {
                Value::InternedStr(heap.interns().get(val.handle()))
            } else if val.is_heap_str() {
                Value::String(heap.strs().cell(val.handle()).to_php())
            } else {
                Value::from_bytes(&heap.str_bytes(val))
            };
        }
        if let Some(index) = heap.as_int(val) {
            return Value::Int(index);
        }
        if val.is_float() {
            return Value::Float(val.as_float());
        }
        if val.is_unset() {
            return Value::Null;
        }
        if val.is_bool() {
            return Value::Bool(val.is_true());
        }
        if val == Val::EMPTY_ARR {
            return Value::empty_array();
        }
        if let Some(value) = heap.legacy_value(val) {
            return value.clone();
        }
        if let Some(value) = self.legacy.get(&val.0) {
            return value.clone();
        }
        if val.is_heap_array() {
            return self.array_of(val, heap);
        }
        let value = if val.is_ref() {
            Value::Reference(Shared::new(RefCell::new(Value::Null)))
        } else {
            let object = heap.object(val.handle());
            let class = heap
                .class(object.class_id)
                .expect("the class of an exported object is registered");
            Value::Object(Shared::new(Object::new(object.object_id, class.clone())))
        };
        self.register(val, &value);
        self.exported.push(val);
        value
    }

    /// The `PhpArray` for an array. Its nested arrays are built first, on a
    /// stack of their own; a cycle can only go through an object or a
    /// reference, which are filled later.
    fn array_of(&mut self, root: Val, heap: &ValHeap) -> Value {
        struct Building {
            source: Val,
            next: usize,
            built: PhpArray,
        }
        let start = |source: Val| {
            let array = heap.array(source);
            Building {
                source,
                next: 0,
                built: if array.is_packed() {
                    PhpArray::with_capacity(array.len())
                } else {
                    PhpArray::with_map_capacity(array.len())
                },
            }
        };
        let mut outer = Vec::new();
        let mut current = start(root);
        loop {
            let array = heap.array(current.source);
            while let Some(position) = array.live_from(current.next) {
                let val = array.value_at(position);
                if val.is_heap_array() && !self.legacy.contains_key(&val.0) {
                    break;
                }
                let key = key_of(array.key_at(position), heap);
                current.built.insert(key, self.value_of(val, heap));
                current.next = position + 1;
            }
            if let Some(position) = array.live_from(current.next) {
                let inner = start(array.value_at(position));
                outer.push(std::mem::replace(&mut current, inner));
                continue;
            }
            finish_array(&mut current.built, array);
            let value = Value::Array(Shared::new(current.built));
            self.register(current.source, &value);
            match outer.pop() {
                Some(next) => current = next,
                None => return value,
            }
        }
    }

    fn fill_legacy(&mut self, val: Val, heap: &ValHeap) {
        match self.legacy.get(&val.0).cloned() {
            Some(Value::Reference(cell)) => {
                let value = self.value_of(heap.ref_value(val), heap);
                // Taken out of the cell before it is dropped: dropping a
                // value may reach the cell again.
                let old = cell
                    .try_borrow_mut()
                    .map(|mut held| std::mem::replace(&mut *held, value));
                drop(old);
            }
            Some(Value::Object(object)) => {
                let source = heap.object(val.handle());
                let slots: Vec<Option<Value>> = source
                    .props()
                    .iter()
                    .map(|&prop| (!prop.is_undef()).then(|| self.value_of(prop, heap)))
                    .collect();
                let others: Vec<(ArrayKey, Value)> = source
                    .dynamic_props()
                    .into_iter()
                    .flat_map(|array| heap.array(Val::array(array)).iter())
                    .map(|(key, prop)| (key_of(key, heap), self.value_of(prop, heap)))
                    .collect();
                let old = object.update(|properties| {
                    let mut old = Vec::new();
                    for (slot, value) in slots.into_iter().enumerate() {
                        match value {
                            Some(value) => {
                                let held = properties.set_slot(slot, value);
                                debug_assert!(held.is_some(), "a slot of the class's layout");
                                old.extend(held.flatten());
                            }
                            None => old.extend(properties.clear_slot(slot)),
                        }
                    }
                    let others_before = properties.others_mut().map(take);
                    for (key, value) in others {
                        properties.insert(key, value);
                    }
                    (old, others_before)
                });
                debug_assert!(old.is_some(), "nobody holds the properties");
            }
            _ => unreachable!("only objects and references are filled"),
        }
    }

    // ----- Into the heap --------------------------------------------------

    fn import_graph(&mut self, value: &Value, heap: &mut ValHeap) -> Val {
        let val = self.val_of(value, heap);
        self.fill_imported(heap);
        val
    }

    fn fill_imported(&mut self, heap: &mut ValHeap) {
        while let Some((source, val)) = self.unfilled.pop() {
            self.fill_val(&source, val, heap);
            self.sources.push(source);
        }
    }

    /// The value for `value`, owned by the caller. A new container is still
    /// empty, and the last in `unfilled`.
    fn val_of(&mut self, value: &Value, heap: &mut ValHeap) -> Val {
        let address = match value {
            Value::Null => return Val::NULL,
            Value::Boolean(value) => return Val::bool(value.get()),
            Value::Int(value) => return heap.int(*value),
            Value::Double(value) => return Val::float(value.get()),
            Value::InternedStr(string) => return interned(string, heap),
            Value::String(string) => return string_val(string, heap),
            Value::Resource(_) => return heap.new_legacy(value.clone()),
            Value::Array(array) if array.is_empty() && array.next_free_index().is_none() => {
                return Val::EMPTY_ARR;
            }
            Value::Array(array) => Shared::as_ptr(array).addr(),
            Value::Object(object) => Shared::as_ptr(object).addr(),
            Value::Reference(cell) => Shared::as_ptr(cell).addr(),
        };
        if let Some(&val) = self.vals.get(&address) {
            return heap.retain(val);
        }
        let val = match value {
            Value::Array(_) => heap.new_array(0),
            Value::Object(object) if self.objects == ObjectMode::Convert && is_plain(object) => {
                let class_id = heap.register_class(&object.class);
                let val = heap.instantiate_from_defaults(class_id, &[], false);
                heap.object_mut(val.handle()).object_id = object.id;
                val
            }
            Value::Reference(cell) if cell.try_borrow().is_ok() => heap.new_ref(Val::NULL),
            _ => {
                let val = heap.new_legacy(value.clone());
                self.register(val, value);
                return val;
            }
        };
        self.register(val, value);
        self.unfilled.push((value.clone(), val));
        val
    }

    fn fill_val(&mut self, source: &Value, val: Val, heap: &mut ValHeap) {
        match source {
            Value::Array(array) => self.fill_array(array, val.handle(), heap),
            Value::Reference(_) => {
                let inner = self.val_of(&source.deref(), heap);
                // It held null, so nothing is released.
                let _ = heap.set_ref(val, inner);
            }
            Value::Object(object) => {
                let (props, dynamic) = self.props_of(object, heap);
                let target = heap.object_mut(val.handle());
                target.props = props;
                target.dynamic_props = dynamic;
            }
            _ => unreachable!("only containers are filled"),
        }
    }

    fn fill_array(&mut self, source: &PhpArray, target: u32, heap: &mut ValHeap) {
        let mixed = source.list_slots().is_none();
        heap.array_mut(target).reserve(source.len(), mixed);
        for (key, value) in source.iter() {
            let val = self.val_of(value, heap);
            match key {
                ArrayKey::Int(index) => {
                    heap.array_mut(target).set_int(index, val);
                }
                ArrayKey::Interned(string) => {
                    let key = interned(string, heap);
                    heap.add_new_entry(target, key, val);
                }
                ArrayKey::String(string) => {
                    let key = string_val(&string, heap);
                    heap.add_new_entry(target, key, val);
                }
            }
        }
        let array = heap.array_mut(target);
        if let Some(next) = source.next_free_index() {
            array.set_next_int_key(next);
        }
        let current = source.key();
        if current != source.first().map(|(key, _)| key) {
            let position = match current {
                // The copy has no holes: a position is an ordinal.
                Some(current) => source.keys().position(|key| key == current),
                None => None,
            };
            array.set_pointer(position.unwrap_or(array.end_position()));
        }
    }

    /// A converted object's slots and array of undeclared properties.
    fn props_of(&mut self, object: &Object, heap: &mut ValHeap) -> (Vec<Val>, Option<u32>) {
        // Copied out first: the borrow must not last while values convert.
        let (slots, others): (Vec<Option<Value>>, Vec<(ArrayKey, Value)>) = object
            .with_properties(|properties| {
                let slots = properties.layout().map_or(0, |layout| layout.len());
                let others = properties.others().into_iter().flat_map(PhpArray::iter);
                (
                    (0..slots)
                        .map(|slot| properties.slot(slot).cloned())
                        .collect(),
                    others.map(|(key, value)| (key, value.clone())).collect(),
                )
            })
            .unwrap_or_default();
        let props = slots
            .iter()
            .map(|slot| match slot {
                Some(value) => self.val_of(value, heap),
                None => Val::UNDEF,
            })
            .collect();
        if others.is_empty() {
            return (props, None);
        }
        let dynamic = heap.new_map(others.len()).handle();
        for (key, value) in &others {
            let name = match key {
                ArrayKey::Int(index) => heap.new_str(index.to_string().as_bytes()),
                ArrayKey::Interned(string) => interned(string, heap),
                ArrayKey::String(string) => string_val(string, heap),
            };
            let val = self.val_of(value, heap);
            heap.add_new_entry(dynamic, name, val);
        }
        (props, Some(dynamic))
    }

    /// Imports the contents of everything exported, and adds what they
    /// replace to `replaced`.
    fn take_writes(&mut self, heap: &mut ValHeap, replaced: &mut Vec<Val>) {
        for position in 0..self.exported.len() {
            let val = self.exported[position];
            match self.legacy.get(&val.0).cloned() {
                Some(Value::Reference(cell)) => {
                    let Ok(value) = cell.try_borrow() else {
                        continue;
                    };
                    let new = self.val_of(&value, heap);
                    replaced.push(heap.replace_ref(val, new));
                }
                Some(Value::Object(object)) => {
                    let (props, dynamic) = self.props_of(&object, heap);
                    let target = heap.object_mut(val.handle());
                    replaced.append(&mut std::mem::replace(&mut target.props, props));
                    let old = std::mem::replace(&mut target.dynamic_props, dynamic);
                    replaced.extend(old.map(Val::array));
                }
                _ => unreachable!("only objects and references are exported"),
            }
        }
        self.fill_imported(heap);
    }
}

/// Whether an object is nothing but its class, its id and its properties.
fn is_plain(object: &Object) -> bool {
    object
        .native
        .try_borrow()
        .is_ok_and(|native| native.is_none())
        && object.destruction() == Destruction::Never
        && !object.has_attachments()
        && !object.class.is_enum()
        && !object.class.has_native_properties()
        && object.with_properties(|_| ()).is_some()
}

fn interned(string: &'static InternedStr, heap: &mut ValHeap) -> Val {
    match Val::small_str(string.as_bytes()) {
        Some(val) => val,
        None => Val::interned_str(heap.interns_mut().adopt(string)),
    }
}

fn string_val(string: &PhpString, heap: &mut ValHeap) -> Val {
    match Val::small_str(string.as_bytes()) {
        Some(val) => val,
        None => heap.new_str_cell(StrCell::from_php(string)),
    }
}

fn key_of(key: Key, heap: &ValHeap) -> ArrayKey {
    let string = match key {
        Key::Int(index) => return ArrayKey::Int(index),
        Key::Str(string) => string,
    };
    if string.is_interned_str() {
        return ArrayKey::Interned(heap.interns().get(string.handle()));
    }
    if string.is_heap_str() {
        return ArrayKey::String(heap.strs().cell(string.handle()).to_php());
    }
    match *heap.str_bytes(string) {
        [] => ArrayKey::Interned(InternedStr::empty()),
        [byte] => ArrayKey::Interned(InternedStr::byte(byte)),
        ref bytes => ArrayKey::String(PhpString::from(bytes)),
    }
}

/// Gives a built array the next key and the internal pointer of `source`.
fn finish_array(built: &mut PhpArray, source: &super::ValArray) {
    if let Some(next) = source.next_int_key()
        && built.next_free_index().is_none_or(|natural| natural < next)
    {
        // `$a = [1, 2]; unset($a[1]);` leaves 2 as the next key: so does
        // adding the key before it and taking it away.
        built.insert_int(next - 1, Value::Null);
        built.remove_int(next - 1);
    }
    match source.current_position() {
        None if !source.is_empty() => {
            built.end();
            built.advance();
        }
        None | Some(0) => {}
        Some(current) => {
            let before = (0..current).filter(|&slot| !source.value_at(slot).is_undef());
            for _ in before {
                built.advance();
            }
        }
    }
}

/// What the bridge needs from the array code beyond [`ValHeap`]'s methods.
impl ValHeap {
    /// Adds an entry whose key is not in the array, consuming both. The name
    /// of a property is a key as it is, so nothing is normalized here.
    fn add_new_entry(&mut self, array: u32, key: Val, val: Val) {
        let probe = self.strs().probe(key);
        let (stored, hash) = (probe.key(), probe.hash());
        debug_assert_eq!(key.is_rc(), stored.is_rc());
        match self.array(Val::array(array)).place(&probe, self.strs()) {
            Place::At(position) => debug_assert!(false, "a second {key:?} at {position}"),
            vacant => self.array_mut(array).add_str(stored, hash, val, vacant),
        }
    }
}
