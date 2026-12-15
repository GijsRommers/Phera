//! The 8-byte values against what they are to replace: `ValArray` against
//! `PhpArray`, `ValObject` against `Object`, and the word's layout against
//! the one generated code is compiled with. `val8_oracle.rs` compares the
//! arrays with PHP itself.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use phera_value::val8::{
    Bridge, ClassTemplate, DecRefOutcome, Key, LiveHandles, ObjectMode, Val, ValArray, ValHeap,
    ValObject, from_legacy_value, to_legacy_value,
};
use phera_value::{
    ArrayKey, ClassHandle, CollectDiagnostics, InternedStr, Object, PhpArray, PhpString,
    PropertyLayout, Resource, Value,
};

#[path = "../../native-gen/src/aot2/abi.rs"]
mod abi;

// ----- Helpers ------------------------------------------------------------

/// xorshift64*: the tests need the same numbers on every run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }
}

struct Class {
    name: &'static str,
    layout: Rc<PropertyLayout>,
}

impl Class {
    fn handle(name: &'static str, props: &[&str]) -> Rc<dyn ClassHandle> {
        let keys = props.iter().map(|prop| ArrayKey::interned(prop.as_bytes()));
        Rc::new(Self {
            name,
            layout: Rc::new(PropertyLayout::new(keys)),
        })
    }
}

impl ClassHandle for Class {
    fn name(&self) -> &str {
        self.name
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property_layout(&self) -> Option<Rc<PropertyLayout>> {
        Some(self.layout.clone())
    }
}

#[track_caller]
fn assert_nothing_lives(heap: &mut ValHeap) {
    assert_eq!(heap.live(), LiveHandles::default());
    assert!(!heap.has_due_destructors());
    assert_eq!(heap.reset_request(), Ok(()));
}

#[track_caller]
fn free(heap: &mut ValHeap, val: Val) {
    assert!(!matches!(heap.release(val), DecRefOutcome::NeedsDtor(_)));
}

/// Every entry in order, with the next key and the internal pointer.
#[track_caller]
fn assert_same_array(heap: &ValHeap, val: Val, legacy: &PhpArray) {
    let array = heap.array(val);
    assert_eq!(array.len(), legacy.len());
    assert_eq!(array.is_empty(), legacy.is_empty());
    assert_eq!(array.next_int_key(), legacy.next_free_index());
    assert_eq!(array.is_list(), legacy.is_list());
    let mut expected = legacy.iter();
    for (key, element) in array.iter() {
        let (expected_key, expected_element) = expected.next().expect("as many entries");
        match key {
            Key::Int(index) => assert_eq!(expected_key, ArrayKey::Int(index)),
            Key::Str(string) => assert_eq!(
                Some(heap.str_bytes(string).to_vec()),
                expected_key.as_str_bytes().map(<[u8]>::to_vec)
            ),
        }
        assert_eq!(to_legacy_value(element, heap), *expected_element);
    }
    assert!(expected.next().is_none());
    let current = array.current_position().map(|at| array.value_at(at));
    assert_eq!(
        current.map(|element| to_legacy_value(element, heap)),
        legacy.current().cloned()
    );
}

// ----- The word -----------------------------------------------------------

/// `Aot2Val` and `Val` must be the same bits: generated code passes one where
/// the heap expects the other.
#[test]
fn the_word_is_the_one_generated_code_uses() {
    use abi::{Aot2Res, Aot2Val};
    assert_eq!(size_of::<Val>(), 8);
    assert!(!std::mem::needs_drop::<Val>());

    for (ours, theirs) in [
        (Val::TAG_SPECIAL, Aot2Val::TAG_SPECIAL),
        (Val::TAG_INT48, Aot2Val::TAG_INT48),
        (Val::TAG_INTERNED, Aot2Val::TAG_INTERNED),
        (Val::TAG_SMALLSTR, Aot2Val::TAG_SMALLSTR),
        (Val::RC_BASE, Aot2Val::RC_BASE),
        (Val::TAG_OBJECT, Aot2Val::TAG_OBJECT),
        (Val::TAG_ARRAY, Aot2Val::TAG_ARRAY),
        (Val::TAG_STRING, Aot2Val::TAG_STRING),
        (Val::TAG_OTHER, Aot2Val::TAG_OTHER),
        (Val::TAG_WIDE_INT, Aot2Val::TAG_OTHER),
        (Val::OBJ_HAS_DTOR, Aot2Val::OBJ_HAS_DTOR),
        (Val::UNDEF.0, Aot2Val::UNDEF.0),
        (Val::NULL.0, Aot2Val::NULL.0),
        (Val::FALSE.0, Aot2Val::FALSE.0),
        (Val::TRUE.0, Aot2Val::TRUE.0),
        (Val::EMPTY_ARR.0, Aot2Val::EMPTY_ARR.0),
        (Val::DECLINED.0, Aot2Res::DECLINED.val().0),
        (Val::object(9, true).0, Aot2Val::object(9, true).0),
        (Val::object(9, false).0, Aot2Val::object(9, false).0),
    ] {
        assert_eq!(ours, theirs);
    }
    for value in [0, 1, -1, 1 << 46, 1 << 47, -(1 << 47), i64::MIN, i64::MAX] {
        assert_eq!(
            Val::int48(value).map(|val| val.0),
            Aot2Val::int48(value).map(|val| val.0)
        );
    }
    for bits in [0, 1 << 63, 0x7FF8 << 48, 0xFFF8 << 48, 0xFFF9 << 48, !0] {
        let value = f64::from_bits(bits);
        assert_eq!(Val::float(value).0, Aot2Val::float(value).0);
    }

    // The predicates agree on every tag, and on bit 47 and the sub-tags.
    for tag in 0xFFF0..=0xFFFF_u64 {
        for payload in [0, 1, 2, 3, 4, 5, 1 << 40, 3 << 40, 1 << 47, (1 << 48) - 1] {
            let bits = tag << 48 | payload;
            let (ours, theirs) = (Val(bits), Aot2Val(bits));
            assert_eq!(ours.is_rc(), theirs.is_rc());
            assert_eq!(ours.is_undef(), theirs.is_undef());
            assert_eq!(ours.is_unset(), theirs.is_unset());
            assert_eq!(ours.is_null(), theirs.is_null());
            assert_eq!(ours.is_bool(), theirs.is_bool());
            assert_eq!(ours.is_true(), theirs.is_true());
            assert_eq!(ours.is_int48(), theirs.is_int48());
            assert_eq!(ours.is_float(), theirs.is_float());
            assert_eq!(ours.is_string(), theirs.is_string());
            assert_eq!(ours.is_array(), theirs.is_array());
            assert_eq!(ours.is_object(), theirs.is_object());
            assert_eq!(ours.small_int(), theirs.small_int());
            assert_eq!(ours.handle(), theirs.handle());
            assert_eq!(ours.or_null().0, theirs.or_null().0);
        }
    }
}

#[test]
fn payloads_have_the_documented_sizes() {
    assert_eq!(size_of::<ValArray>(), 128);
    assert_eq!(size_of::<ValObject>(), 48);
    assert_eq!(size_of::<Key>(), 16);
    println!("ValHeap: {} bytes", size_of::<ValHeap>());
    assert_eq!(size_of::<DecRefOutcome>(), 8);
}

// ----- Arrays against PhpArray --------------------------------------------

/// Keys that stress the normalization, the packed range and the columns.
const KEYS: [&str; 34] = [
    "0",
    "1",
    "2",
    "3",
    "42",
    "-1",
    "-5",
    "-0",
    "00",
    "01",
    "007",
    " 1",
    "1 ",
    "+1",
    "1.0",
    "1e3",
    "",
    "-",
    "a",
    "ab",
    "abcde",
    "abcdef",
    "name",
    "identifier",
    "a key that is longer than any inline cell can hold, by some way",
    "99999",
    "140737488355327",
    "140737488355328",
    "-140737488355329",
    "9223372036854775806",
    "9223372036854775807",
    "9223372036854775808",
    "-9223372036854775808",
    "-9223372036854775809",
];

struct Twins {
    heap: ValHeap,
    val: Val,
    legacy: Rc<PhpArray>,
    random: Random,
}

impl Twins {
    fn new(seed: u64) -> Self {
        Self {
            heap: ValHeap::new(),
            val: Val::EMPTY_ARR,
            legacy: Rc::new(PhpArray::new()),
            random: Random(seed),
        }
    }

    /// The same key for both: an integer, or a string in one of the forms a
    /// string value has.
    fn key(&mut self, wide: bool) -> (Val, ArrayKey) {
        if !wide && self.random.below(60) != 0 {
            let index = self.random.below(self.legacy.end_position() as u64 + 1) as i64;
            return (self.heap.int(index), ArrayKey::Int(index));
        }
        if self.random.below(if wide { 2 } else { 12 }) != 0 {
            let index = match self.random.below(8) {
                0 => -(self.random.below(6) as i64),
                1 => self.random.next() as i64,
                _ => self.random.below(24) as i64,
            };
            return (self.heap.int(index), ArrayKey::Int(index));
        }
        let text = if self.random.below(3) == 0 {
            format!("generated key {}", self.random.below(40))
        } else {
            self.random.pick(&KEYS).to_string()
        };
        let val = if self.random.below(2) == 0 {
            self.heap.intern(text.as_bytes())
        } else {
            self.heap.new_str(text.as_bytes())
        };
        (val, ArrayKey::from_string(PhpString::from(text.as_str())))
    }

    fn value(&mut self) -> (Val, Value) {
        match self.random.below(9) {
            0 => (Val::NULL, Value::Null),
            1 => (Val::TRUE, Value::Bool(true)),
            2 => {
                let number = self.random.next() as f64 / 3.0;
                (Val::float(number), Value::Float(number))
            }
            3 => {
                // Outside 48 bits, so counted.
                let number = (self.random.next() as i64).wrapping_mul(65_537);
                (self.heap.int(number), Value::Int(number))
            }
            4 => {
                let text = format!("value number {}", self.random.below(100));
                (self.heap.new_str(text.as_bytes()), Value::from(text))
            }
            5 => {
                let inner = Val::small(self.random.below(10) as i32);
                let list = self.heap.new_list(&[inner, Val::NULL]);
                let legacy = [Value::Int(inner.small_int()), Value::Null];
                (list, Value::from(PhpArray::from_values(legacy, 2)))
            }
            _ => {
                let number = self.random.below(1000) as i64;
                (self.heap.int(number), Value::Int(number))
            }
        }
    }

    /// Writing after the last entry but below the next key lowers the next
    /// key of a packed table in PHP, and in `ValArray`. `PhpArray` never
    /// lowers it, so this is compared with PHP itself in `val8_oracle`.
    fn may_lower_next_key(&self, key: &ArrayKey) -> bool {
        let ArrayKey::Int(index) = *key else {
            return false;
        };
        let next = self.legacy.next_free_index();
        next.is_some_and(|next| index < next - 1)
            && (self.legacy.keys()).all(|key| matches!(key, ArrayKey::Int(used) if used < index))
    }

    /// One random operation on both, comparing what it answers.
    fn step(&mut self, mixed: bool) {
        if self.legacy.current().is_none() {
            // PHP starts a pointer past the end over when it copies the
            // array, and moves it when a packed table becomes a hash table.
            // So does `ValArray`, which `val8_oracle` compares with PHP;
            // `PhpArray` leaves it there.
            Rc::make_mut(&mut self.legacy).reset();
            self.val = self
                .heap
                .array_move_pointer(self.val, ValArray::reset_pointer);
        }
        match self.random.below(21) {
            0..=3 => {
                let (val, value) = self.value();
                let pushed = Rc::make_mut(&mut self.legacy).push(value);
                match self.heap.array_push(self.val, val) {
                    Ok(array) => {
                        self.val = array;
                        assert!(pushed.is_ok());
                    }
                    Err((array, error)) => {
                        self.val = array;
                        assert_eq!(pushed.err(), Some(error));
                        free(&mut self.heap, val);
                    }
                }
            }
            4..=8 => {
                let (key, legacy_key) = self.key(mixed);
                if self.may_lower_next_key(&legacy_key) {
                    return free(&mut self.heap, key);
                }
                let (val, value) = self.value();
                let text = legacy_key.as_str_bytes().map(<[u8]>::to_vec);
                Rc::make_mut(&mut self.legacy).insert(legacy_key, value);
                self.val = match text {
                    Some(text) if self.random.below(2) == 0 => {
                        self.heap.array_set_bytes(self.val, &text, val)
                    }
                    _ => {
                        let key = self
                            .heap
                            .normalize_key(key, &mut phera_value::NoDiagnostics);
                        self.heap.array_set(self.val, key.expect("a key"), val)
                    }
                };
                free(&mut self.heap, key);
            }
            9..=11 => {
                let (key, legacy_key) = self.key(mixed);
                let normalized = self
                    .heap
                    .normalize_key(key, &mut phera_value::NoDiagnostics)
                    .expect("a key");
                let expected = self.legacy.get(&legacy_key);
                let found = self.heap.array_get(self.val, normalized);
                assert_eq!(found.is_undef(), expected.is_none());
                let in_one_step = self.heap.array_get_offset(self.val, key);
                assert_eq!(
                    in_one_step,
                    (!key.is_rc() || key.is_string()).then_some(found)
                );
                assert_eq!(
                    self.heap.array_key_exists(self.val, normalized),
                    expected.is_some()
                );
                assert_eq!(
                    self.heap.array_isset(self.val, normalized),
                    expected.is_some_and(|value| !value.is_null())
                );
                if let Some(expected) = expected {
                    assert_eq!(to_legacy_value(found, &self.heap), *expected);
                }
                if let Some(text) = legacy_key.as_str_bytes() {
                    assert_eq!(self.heap.array_get_bytes(self.val, text), found);
                }
                free(&mut self.heap, key);
            }
            12..=14 => {
                let (key, legacy_key) = self.key(mixed);
                let normalized = self
                    .heap
                    .normalize_key(key, &mut phera_value::NoDiagnostics)
                    .expect("a key");
                Rc::make_mut(&mut self.legacy).remove(&legacy_key);
                self.val = self.heap.array_unset(self.val, normalized);
                free(&mut self.heap, key);
            }
            15..=16 => {
                let expected = Rc::make_mut(&mut self.legacy).pop();
                let (array, popped) = self.heap.array_pop(self.val);
                self.val = array;
                assert_eq!(popped.is_undef(), expected.is_none());
                assert_eq!(
                    to_legacy_value(popped, &self.heap),
                    expected.unwrap_or_default()
                );
                free(&mut self.heap, popped);
            }
            17 => {
                let expected = Rc::make_mut(&mut self.legacy).shift();
                let (array, shifted) = self.heap.array_shift(self.val);
                self.val = array;
                assert_eq!(
                    to_legacy_value(shifted, &self.heap),
                    expected.unwrap_or_default()
                );
                free(&mut self.heap, shifted);
            }
            // The internal pointer moves.
            _ if self.heap.array(self.val).is_empty() => {}
            18 => {
                Rc::make_mut(&mut self.legacy).advance();
                self.val = self.heap.array_move_pointer(self.val, ValArray::advance);
            }
            19 => {
                Rc::make_mut(&mut self.legacy).rewind_back();
                self.val = self.heap.array_move_pointer(self.val, ValArray::step_back);
            }
            _ => {
                let (legacy, to_end) = (Rc::make_mut(&mut self.legacy), self.random.below(2) == 0);
                if to_end {
                    legacy.end();
                    self.val = self
                        .heap
                        .array_move_pointer(self.val, ValArray::end_pointer);
                } else {
                    legacy.reset();
                    self.val = self
                        .heap
                        .array_move_pointer(self.val, ValArray::reset_pointer);
                }
            }
        }
    }
}

/// 120,000 operations from 24 seeds. Every few hundred, a copy of the array
/// is kept aside on both sides; at the end it must still be what it was.
#[test]
fn random_operations_agree_with_php_array() {
    let mut packed_steps = 0;
    let mut indexed_steps = 0;
    for seed in 1..=24_u64 {
        let mut twins = Twins::new(seed * 0x9E37_79B9);
        let mut aliases: Vec<(Val, Rc<PhpArray>)> = Vec::new();
        for step in 0..5_000 {
            // Half of the runs use string keys now and then, so that packed
            // arrays with holes get their share.
            twins.step(seed % 2 == 0);
            assert_same_array(&twins.heap, twins.val, &twins.legacy);
            let array = twins.heap.array(twins.val);
            packed_steps += u32::from(array.is_packed());
            indexed_steps += u32::from(!array.is_packed() && array.len() > 8);
            if step % 500 == 250 {
                let alias = twins.heap.retain(twins.val);
                aliases.push((alias, twins.legacy.clone()));
            }
            if step % 1500 == 1499 {
                // Start over, so that small arrays are common too.
                free(&mut twins.heap, twins.val);
                twins.val = Val::EMPTY_ARR;
                twins.legacy = Rc::new(PhpArray::new());
            }
        }
        for (alias, legacy) in aliases {
            assert_same_array(&twins.heap, alias, &legacy);
            free(&mut twins.heap, alias);
        }
        free(&mut twins.heap, twins.val);
        assert_nothing_lives(&mut twins.heap);
    }
    assert!(packed_steps > 10_000, "{packed_steps} packed");
    assert!(indexed_steps > 10_000, "{indexed_steps} indexed");
}

#[test]
fn large_maps_keep_every_entry_through_growth_and_removal() {
    let mut heap = ValHeap::new();
    let mut map = Val::EMPTY_ARR;
    for index in 0..20_000_i64 {
        map = heap.array_set_bytes(map, format!("key number {index}").as_bytes(), Val::small(1));
        map = heap.array_set_int(map, index * 1_000_003, Val::small(2));
    }
    assert_eq!(heap.array(map).len(), 40_000);
    for index in (0..20_000_i64).step_by(2) {
        map = heap.array_unset(map, Key::Int(index * 1_000_003));
    }
    for index in 0..20_000_i64 {
        let found = heap.array_get_int(map, index * 1_000_003);
        assert_eq!(found.is_undef(), index % 2 == 0);
        let key = format!("key number {index}");
        assert_eq!(heap.array_get_bytes(map, key.as_bytes()), Val::small(1));
    }
    assert!(heap.array_get_bytes(map, b"key number 20000").is_undef());
    // A queue: the index must not fill up with the keys that left.
    for index in 0..100_000_i64 {
        map = heap.array_set_int(map, -index - 1, Val::NULL);
        map = heap.array_unset(map, Key::Int(-index - 1));
    }
    assert_eq!(heap.array(map).len(), 30_000);
    assert!(heap.array(map).heap_bytes() < 8 * 1024 * 1024);
    free(&mut heap, map);
    assert_nothing_lives(&mut heap);
}

#[test]
fn offsets_become_keys_with_phps_diagnostics() {
    let mut heap = ValHeap::new();
    let class = Class::handle("Point", &["x"]);
    let class_id = heap.register_class(&class);
    let object = heap.instantiate_from_defaults(class_id, &[Val::UNDEF], false);
    let resource = Value::Resource(Rc::new(Resource::new(7, "stream", None)));
    let mut offsets: Vec<Value> = KEYS.iter().map(|key| Value::from(*key)).collect();
    offsets.extend(KEYS.iter().map(|key| Value::interned(key.as_bytes())));
    offsets.extend([
        Value::Null,
        Value::Bool(false),
        Value::Bool(true),
        Value::Int(i64::MIN),
        Value::Float(1.0),
        Value::Float(1.5),
        Value::Float(-0.0),
        Value::Float(1e30),
        Value::Float(f64::NAN),
        Value::Float(f64::INFINITY),
        Value::empty_array(),
        Value::Object(Rc::new(Object::new(1, class))),
        resource,
        Value::Reference(Rc::new(RefCell::new(Value::from("42")))),
    ]);
    for offset in offsets {
        let val = match &offset {
            Value::Object(_) => heap.retain(object),
            other => from_legacy_value(other, &mut heap),
        };
        let mut expected_diag = CollectDiagnostics::default();
        let mut diag = CollectDiagnostics::default();
        let expected = ArrayKey::from_value_diag(&offset, &mut expected_diag);
        let key = heap.normalize_key(val, &mut diag);
        assert_eq!(diag.entries, expected_diag.entries, "{offset:?}");
        match (key, expected) {
            (Ok(Key::Int(index)), Ok(expected)) => assert_eq!(ArrayKey::Int(index), expected),
            (Ok(Key::Str(string)), Ok(expected)) => assert_eq!(
                Some(&*heap.str_bytes(string)),
                expected.as_str_bytes(),
                "{offset:?}"
            ),
            (Err(error), Err(expected)) => assert_eq!(error, expected),
            (key, expected) => panic!("{offset:?}: {key:?} but {expected:?}"),
        }
        free(&mut heap, val);
    }
    free(&mut heap, object);
    assert_nothing_lives(&mut heap);
}

#[test]
fn one_key_in_any_form_is_one_entry() {
    let mut heap = ValHeap::new();
    for text in ["ab", "abcde", "abcdef", "a longer key than fits a word"] {
        let literal = heap.intern(text.as_bytes());
        let id = {
            // A string constant of generated code has an id at any length.
            let mut bridge = Bridge::new(ObjectMode::Share);
            let string = InternedStr::try_intern(text.as_bytes()).expect("interned");
            bridge.import(&Value::InternedStr(string), &mut heap)
        };
        let counted = heap.new_str(text.as_bytes());
        let mut map = heap.array_set(Val::EMPTY_ARR, Key::Str(counted), Val::small(1));
        map = heap.array_set(map, Key::Str(literal), Val::small(2));
        map = heap.array_set(map, Key::Str(id), Val::small(3));
        map = heap.array_set_bytes(map, text.as_bytes(), Val::small(4));
        assert_eq!(heap.array(map).len(), 1);
        for key in [counted, literal, id] {
            assert_eq!(heap.array_get(map, Key::Str(key)), Val::small(4));
        }
        free(&mut heap, counted);
        assert_eq!(heap.array_get_bytes(map, text.as_bytes()), Val::small(4));
        free(&mut heap, map);
    }
    assert_nothing_lives(&mut heap);
}

#[test]
fn null_is_an_entry_and_undef_never_is() {
    let mut heap = ValHeap::new();
    let mut array = heap.new_list(&[Val::NULL, Val::small(1)]);
    assert!(heap.array_key_exists(array, Key::Int(0)));
    assert!(!heap.array_isset(array, Key::Int(0)));
    assert!(!heap.array_key_exists(array, Key::Int(2)));
    // Assigning an unassigned variable stores null.
    array = heap.array_set_int(array, 1, Val::UNDEF);
    array = heap.array_push(array, Val::UNDEF).expect("a next key");
    array = heap.array_set_bytes(array, b"key", Val::UNDEF);
    let elements: Vec<Val> = heap.array(array).iter().map(|(_, val)| val).collect();
    assert_eq!(elements, [Val::NULL; 4]);
    free(&mut heap, array);
    assert_nothing_lives(&mut heap);
}

#[test]
fn a_write_copies_a_shared_array_once_and_only_one_level() {
    let mut heap = ValHeap::new();
    let text = heap.new_str(b"a string with a count");
    let inner = heap.new_list(&[text, Val::small(1)]);
    let outer = heap.new_list(&[inner, Val::small(2)]);
    let mut copy = heap.retain(outer);
    assert_eq!(heap.rc(outer), 2);

    copy = heap.array_set_int(copy, 1, Val::small(3));
    assert_ne!(copy, outer);
    assert_eq!((heap.rc(outer), heap.rc(copy)), (1, 1));
    assert_eq!(heap.rc(inner), 2);
    assert_eq!(heap.rc(text), 1);
    assert_eq!(heap.array_get_int(outer, 1), Val::small(2));

    // Alone now: written in place.
    assert_eq!(heap.array_set_int(copy, 1, Val::small(4)), copy);
    // Unsetting what is not there needs no copy.
    let alias = heap.retain(copy);
    assert_eq!(heap.array_unset(copy, Key::Int(9)), copy);
    free(&mut heap, alias);

    free(&mut heap, outer);
    assert_eq!(heap.rc(inner), 1);
    free(&mut heap, copy);
    assert_nothing_lives(&mut heap);
}

/// `$v =& $a[0]; $b = $a; $b[0] = 2;` writes both while `$v` lives, and only
/// `$b` after `unset($v)`.
#[test]
fn an_element_reference_is_shared_by_copies_while_it_is_bound() {
    let mut heap = ValHeap::new();
    for bound in [true, false] {
        let array = heap.new_list(&[Val::small(1)]);
        let (array, reference) = heap.array_bind_ref(array, Key::Int(0));
        assert!(heap.array_get_int(array, 0).is_ref());
        if !bound {
            free(&mut heap, reference);
        }
        let mut copy = heap.retain(array);
        copy = heap.array_set_int(copy, 1, Val::NULL);
        copy = heap.array_set_int(copy, 0, Val::small(2));
        let original = heap.deref(heap.array_get_int(array, 0));
        assert_eq!(original, Val::small(if bound { 2 } else { 1 }));
        if bound {
            assert_eq!(heap.ref_value(reference), Val::small(2));
            free(&mut heap, reference);
        }
        free(&mut heap, copy);
        free(&mut heap, array);
    }
    // Binding a missing element makes it, as null.
    let (array, reference) = heap.array_bind_ref(Val::EMPTY_ARR, Key::Int(5));
    assert!(heap.ref_value(reference).is_null());
    // Binding over it takes the old reference out instead of writing to it.
    let other = heap.new_ref(Val::small(8));
    let array = heap.array_put_ref(array, Key::Int(5), other);
    assert!(heap.ref_value(reference).is_null());
    assert_eq!(heap.deref(heap.array_get_int(array, 5)), Val::small(8));
    free(&mut heap, reference);
    free(&mut heap, array);
    assert_nothing_lives(&mut heap);
}

#[test]
fn the_largest_key_can_be_used_once() {
    let mut heap = ValHeap::new();
    let array = heap.array_set_int(Val::EMPTY_ARR, i64::MAX - 1, Val::small(1));
    let array = heap.array_push(array, Val::small(2)).expect("one key left");
    assert_eq!(heap.array_get_int(array, i64::MAX), Val::small(2));
    let shared = heap.retain(array);
    let text = heap.new_str(b"not stored anywhere");
    let (array, error) = heap.array_push(array, text).expect_err("no key left");
    assert_eq!(
        error.message,
        "Cannot add element to the array as the next element is already occupied"
    );
    // The text was not consumed. The array was separated, as in PHP.
    assert_ne!(array, shared);
    assert_eq!((heap.rc(array), heap.rc(shared), heap.rc(text)), (1, 1, 1));
    assert_eq!(heap.array(array).len(), 2);
    for val in [text, shared, array] {
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}

// ----- Strings and integers -----------------------------------------------

#[test]
fn strings_grow_in_place_and_copy_when_shared() {
    let mut heap = ValHeap::new();
    let mut text = Val::small_str(b"").expect("short");
    let mut expected = Vec::new();
    for step in 0..300 {
        let more = &b"0123456789"[..step % 11];
        expected.extend_from_slice(more);
        text = heap.append(text, more);
        assert_eq!(*heap.str_bytes(text), expected);
        assert_eq!(text.is_small_str(), expected.len() <= 5);
    }
    assert_eq!(heap.live().strings, 1);
    let shared = heap.retain(text);
    text = heap.append(text, b"!");
    assert_ne!(text, shared);
    assert_eq!(*heap.str_bytes(shared), expected);

    let hello = heap.concat(
        Val::small_str(b"he").expect("short"),
        Val::small_str(b"llo").expect("short"),
    );
    assert_eq!(hello, Val::small_str(b"hello").expect("short"));
    let longer = heap.concat(hello, shared);
    assert_eq!(heap.str_bytes(longer).len(), expected.len() + 5);
    for val in [text, shared, longer] {
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}

/// A string's hash is remembered for lookups and forgotten when it changes.
#[test]
fn a_changed_string_is_another_key() {
    let mut heap = ValHeap::new();
    let key = heap.new_str(b"first key");
    let mut map = heap.array_set(Val::EMPTY_ARR, Key::Str(key), Val::small(1));
    // The map holds the key too, so the append makes a new string.
    let key = heap.append(key, b" and more");
    assert!(heap.array_get(map, Key::Str(key)).is_undef());
    assert_eq!(heap.array_get_bytes(map, b"first key"), Val::small(1));
    let key = heap.append(key, b"!");
    map = heap.array_set(map, Key::Str(key), Val::small(2));
    assert_eq!(
        heap.array_get_bytes(map, b"first key and more!"),
        Val::small(2)
    );
    free(&mut heap, key);
    free(&mut heap, map);
    assert_nothing_lives(&mut heap);
}

#[test]
fn integers_of_any_size_come_back() {
    let mut heap = ValHeap::new();
    for value in [0, -1, 1 << 47, -(1 << 47) - 1, i64::MAX, i64::MIN] {
        let val = heap.int(value);
        assert_eq!(heap.as_int(val), Some(value));
        assert_eq!(val.is_rc(), Val::int48(value).is_none());
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}

// ----- Objects ------------------------------------------------------------

#[test]
fn slots_tell_unset_from_null() {
    let mut heap = ValHeap::new();
    let text = heap.new_str(b"a default value");
    let template = ClassTemplate::new(3, [Val::UNDEF, Val::NULL, text, Val::small(7)], false);
    assert_eq!(template.rc_mask(), 0b100);
    let object = heap.instantiate(&template);
    let handle = object.handle();
    assert!(object.is_object() && !object.has_dtor());
    assert_eq!(heap.object(handle).class_id, 3);
    assert_eq!(heap.rc(text), 2);

    assert!(heap.peek_slot(handle, 0).is_undef());
    assert!(heap.peek_slot(handle, 1).is_null());
    assert_eq!(heap.peek_slot(handle, 2), text);
    assert!(heap.peek_slot(handle, 4).is_undef());
    assert_eq!(heap.read_slot(handle, 2), text);
    assert_eq!(heap.rc(text), 3);
    free(&mut heap, text);

    assert_eq!(
        heap.write_slot(handle, 2, Val::small(1)),
        DecRefOutcome::Alive
    );
    assert_eq!(heap.rc(text), 1);
    let list = heap.new_list(&[Val::NULL]);
    let _ = heap.write_slot(handle, 0, list);
    assert_eq!(heap.write_slot(handle, 0, Val::UNDEF), DecRefOutcome::Freed);
    assert!(heap.peek_slot(handle, 0).is_undef());

    // A bound slot is written through its reference.
    let reference = heap.bind_slot_ref(handle, 3);
    let _ = heap.write_slot(handle, 3, Val::small(8));
    assert_eq!(heap.ref_value(reference), Val::small(8));
    assert_eq!(heap.peek_slot(handle, 3), Val::small(8));
    // Unsetting the property leaves the variable alone.
    let _ = heap.write_slot(handle, 3, Val::UNDEF);
    assert_eq!(heap.ref_value(reference), Val::small(8));
    for val in [reference, object, text] {
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}

#[test]
fn a_template_of_any_size_counts_every_default() {
    let mut heap = ValHeap::new();
    for slots in [0_u32, 1, 63, 64, 65, 200] {
        let text = heap.new_str(b"shared by every slot");
        let defaults: Vec<Val> = (0..slots)
            .map(|slot| if slot % 2 == 0 { text } else { Val::NULL })
            .collect();
        let template = ClassTemplate::new(0, defaults.clone(), false);
        let objects = [
            heap.instantiate(&template),
            heap.instantiate_from_defaults(0, &defaults, false),
        ];
        let copies = heap.clone_object(objects[0].handle());
        let counted = slots.div_ceil(2);
        assert_eq!(heap.rc(text), 1 + 3 * counted);
        for object in objects {
            assert_eq!(heap.object(object.handle()).props(), defaults);
            free(&mut heap, object);
        }
        free(&mut heap, copies);
        assert_eq!(heap.rc(text), 1);
        free(&mut heap, text);
    }
    assert_nothing_lives(&mut heap);
}

#[test]
fn undeclared_properties_have_a_table_only_when_written() {
    let mut heap = ValHeap::new();
    let object = heap.instantiate_from_defaults(0, &[Val::small(1)], false);
    let handle = object.handle();
    let name = heap.new_str(b"not declared");
    let number = heap.intern(b"1234567");
    assert!(heap.dynamic_prop(handle, name).is_undef());
    assert_eq!(heap.object(handle).dynamic_props(), None);
    assert_eq!(heap.live().arrays, 0);

    heap.set_dynamic_prop(handle, name, Val::small(2));
    // A property name stays a string where an array key would not.
    heap.set_dynamic_prop(handle, number, Val::small(3));
    assert_eq!(heap.dynamic_prop(handle, name), Val::small(2));
    assert_eq!(heap.dynamic_prop(handle, number), Val::small(3));
    let table = Val::array(heap.object(handle).dynamic_props().expect("a table"));
    let keys: Vec<Key> = heap.array(table).iter().map(|(key, _)| key).collect();
    assert_eq!(keys, [Key::Str(name), Key::Str(number)]);

    let copy = heap.clone_object(handle);
    heap.set_dynamic_prop(copy.handle(), name, Val::small(4));
    heap.unset_dynamic_prop(handle, number);
    assert_eq!(heap.dynamic_prop(handle, name), Val::small(2));
    assert!(heap.dynamic_prop(handle, number).is_undef());
    assert_eq!(heap.dynamic_prop(copy.handle(), number), Val::small(3));
    for val in [name, object, copy] {
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}

/// Runs a batch of destructors, noting the ids.
fn destruct_all(heap: &mut ValHeap, ran: &mut Vec<u32>) {
    while let Some(object) = heap.take_due_destructor() {
        ran.push(heap.object(object).object_id);
        let outcome = heap.finish_destructor(object);
        if matches!(outcome, DecRefOutcome::NeedsDtor(_)) {
            destruct_all(heap, ran);
        }
    }
}

#[test]
fn destructors_wait_for_the_caller_and_run_in_order() {
    let mut heap = ValHeap::new();
    let new =
        |heap: &mut ValHeap, has_dtor| heap.instantiate_from_defaults(0, &[Val::UNDEF], has_dtor);
    // #1 is plain and holds #2, whose destructor is due; #3 holds #4, both
    // with one; #5 is plain.
    let objects = [false, true, true, true, false].map(|has_dtor| new(&mut heap, has_dtor));
    let _ = heap.write_slot(objects[0].handle(), 0, objects[1]);
    let _ = heap.write_slot(objects[2].handle(), 0, objects[3]);
    let list = heap.new_list(&[objects[0], objects[2], objects[4]]);

    let outcome = heap.dec_ref(list);
    assert_eq!(outcome, DecRefOutcome::NeedsDtor(objects[1].handle()));
    assert!(heap.has_due_destructors());
    // The ids of #1 and #5 are not free while destructors ahead still run.
    let probe = new(&mut heap, false);
    assert_eq!(heap.object(probe.handle()).object_id, 6);

    // #4 is released by #3's end and runs before anything older.
    let mut ran = Vec::new();
    destruct_all(&mut heap, &mut ran);
    assert_eq!(ran, [2, 3, 4]);
    free(&mut heap, probe);
    assert_nothing_lives(&mut heap);
}

#[test]
fn a_destructor_runs_once_even_if_the_object_survives_it() {
    let mut heap = ValHeap::new();
    let object = heap.instantiate_from_defaults(0, &[], true);
    assert_eq!(
        heap.release_rc_mask(&[Val::NULL, object], 0b10),
        DecRefOutcome::NeedsDtor(object.handle())
    );
    assert_eq!(heap.take_due_destructor(), Some(object.handle()));
    // `$GLOBALS['kept'] = $this;`
    let kept = heap.retain(object);
    assert_eq!(
        heap.finish_destructor(object.handle()),
        DecRefOutcome::Alive
    );
    assert_eq!(heap.take_due_destructor(), None);
    assert_eq!(heap.dec_ref(kept), DecRefOutcome::Freed);
    assert_nothing_lives(&mut heap);
}

/// A mask releases registers in ascending order, as one batch; an inner
/// release inside a destructor drains only its own.
#[test]
fn batches_of_destructors_nest() {
    let mut heap = ValHeap::new();
    let regs: Vec<Val> = (0..4)
        .map(|_| heap.instantiate_from_defaults(0, &[], true))
        .collect();
    let first = heap.release_rc_mask(&regs, 0b1011);
    assert_eq!(first, DecRefOutcome::NeedsDtor(regs[0].handle()));
    assert_eq!(heap.take_due_destructor(), Some(regs[0].handle()));
    // Inside the first destructor the last register's object goes too.
    assert_eq!(
        heap.dec_ref(regs[2]),
        DecRefOutcome::NeedsDtor(regs[2].handle())
    );
    assert_eq!(heap.take_due_destructor(), Some(regs[2].handle()));
    let _ = heap.finish_destructor(regs[2].handle());
    assert_eq!(heap.take_due_destructor(), None);
    let _ = heap.finish_destructor(regs[0].handle());
    for register in [1, 3] {
        assert_eq!(heap.take_due_destructor(), Some(regs[register].handle()));
        let _ = heap.finish_destructor(regs[register].handle());
    }
    assert_eq!(heap.take_due_destructor(), None);
    assert_nothing_lives(&mut heap);
}

#[test]
fn freeing_a_long_chain_does_not_recurse() {
    let mut heap = ValHeap::new();
    let mut head = Val::NULL;
    for link in 0..1_000_000 {
        head = match link % 3 {
            0 => {
                let object = heap.instantiate_from_defaults(0, &[Val::UNDEF], false);
                let _ = heap.write_slot(object.handle(), 0, head);
                object
            }
            1 => heap.new_list(&[head]),
            _ => heap.new_ref(head),
        };
    }
    free(&mut heap, head);
    assert_nothing_lives(&mut heap);
}

// ----- The life of a heap -------------------------------------------------

#[test]
fn a_reset_keeps_sealed_values_and_starts_handles_over() {
    let mut heap = ValHeap::new();
    let constant = heap.new_str(b"a constant of the process");
    let defaults = heap.new_list(&[constant, Val::small(1)]);
    heap.seal_persistent();
    for _ in 0..3 {
        // A request may release its last reference to a sealed value's copy,
        // and write to it: it gets a copy.
        let mine = heap.retain(defaults);
        let mine = heap.array_set_int(mine, 0, Val::NULL);
        assert_ne!(mine, defaults);
        let object = heap.instantiate_from_defaults(0, &[Val::UNDEF], false);
        let _ = heap.write_slot(object.handle(), 0, mine);
        assert_eq!(heap.object(object.handle()).object_id, 1);

        let left = heap.reset_request().expect_err("an object and its array");
        assert_eq!((left.objects, left.arrays, left.total()), (1, 1, 2));
        free(&mut heap, object);
        assert_eq!(heap.reset_request(), Ok(()));
        assert_eq!(*heap.str_bytes(constant), *b"a constant of the process");
        assert_eq!(heap.array_get_int(defaults, 0), constant);
    }
    // Two objects in a cycle survive any release; a purge ends them.
    let objects = [0, 1].map(|_| heap.instantiate_from_defaults(0, &[Val::UNDEF], true));
    let _ = heap.write_slot(objects[0].handle(), 0, objects[1]);
    let _ = heap.write_slot(objects[1].handle(), 0, objects[0]);
    let legacy = Rc::new(Resource::new(1, "stream", None));
    let held = from_legacy_value(&Value::Resource(legacy.clone()), &mut heap);
    assert!(held.is_resource() && Rc::strong_count(&legacy) == 2);
    assert!(heap.reset_request().is_err());
    heap.purge_request();
    assert_eq!(Rc::strong_count(&legacy), 1);
    assert_eq!(heap.reset_request(), Ok(()));
    heap.trim(0);
    assert_eq!(heap.array_get_int(defaults, 0), constant);
    let object = heap.instantiate_from_defaults(0, &[], false);
    assert_eq!(heap.object(object.handle()).object_id, 1);
}

#[test]
fn shutdown_gives_every_object_a_new_id() {
    let mut heap = ValHeap::new();
    let first = heap.instantiate_from_defaults(0, &[], false);
    free(&mut heap, first);
    heap.stop_id_reuse();
    let next = heap.instantiate_from_defaults(0, &[], false);
    assert_eq!(heap.object(next.handle()).object_id, 2);
    free(&mut heap, next);
    assert_nothing_lives(&mut heap);
}

// ----- The bridge ---------------------------------------------------------

/// Through the heap and back, and once more: a second trip shows that the
/// first lost nothing that only the heap's side can tell.
#[track_caller]
fn round_trip(heap: &mut ValHeap, value: &Value) -> Value {
    let val = from_legacy_value(value, heap);
    let back = to_legacy_value(val, heap);
    let again = from_legacy_value(&back, heap);
    free(heap, val);
    let twice = to_legacy_value(again, heap);
    free(heap, again);
    if let (Value::Array(first), Value::Array(second)) = (&back, &twice) {
        assert_eq!(first.next_free_index(), second.next_free_index());
        assert_eq!(first.key(), second.key());
    }
    back
}

#[test]
fn arrays_cross_with_their_next_key_and_pointer() {
    let mut twins = Twins::new(77);
    for step in 0..4_000 {
        twins.step(step % 2000 > 1000);
        let value = Value::Array(twins.legacy.clone());
        let Value::Array(back) = round_trip(&mut twins.heap, &value) else {
            panic!("an array stays an array")
        };
        assert_eq!(back.next_free_index(), twins.legacy.next_free_index());
        assert!(back.iter().eq(twins.legacy.iter()));
        assert_eq!(back.key(), twins.legacy.key());
    }
}

#[test]
fn shared_and_cyclic_graphs_keep_their_shape() {
    let mut heap = ValHeap::new();
    // $a = [1]; $a['self'] =& $a; $o->list = $a; $o->me = $o;
    let cell = Rc::new(RefCell::new(Value::Null));
    let mut array = PhpArray::new();
    array.push(Value::Int(1)).expect("a next key");
    array.insert(ArrayKey::interned(b"self"), Value::Reference(cell.clone()));
    let shared = Value::Array(Rc::new(array));
    *cell.borrow_mut() = shared.clone();

    let class = Class::handle("Node", &["list", "me", "unset"]);
    let object = Rc::new(Object::new(31, class));
    object.set(ArrayKey::interned(b"list"), shared.clone());
    object.set(ArrayKey::interned(b"me"), Value::Object(object.clone()));
    object.set(ArrayKey::property_name(b"77"), Value::from("dynamic"));
    let root = Value::from(PhpArray::from_values(
        [
            Value::Object(object.clone()),
            shared,
            Value::Object(object.clone()),
        ],
        3,
    ));

    let val = from_legacy_value(&root, &mut heap);
    let live = heap.live();
    assert_eq!((live.objects, live.arrays, live.others), (1, 3, 1));
    let first = heap.array_get_int(val, 0);
    assert_eq!(first, heap.array_get_int(val, 2));
    assert_eq!(heap.peek_slot(first.handle(), 1), first);
    assert!(heap.peek_slot(first.handle(), 2).is_undef());
    assert_eq!(heap.object(first.handle()).object_id, 31);

    let Value::Array(back) = to_legacy_value(val, &heap) else {
        panic!("an array")
    };
    let (Some(Value::Object(one)), Some(Value::Object(two))) = (back.get_int(0), back.get_int(2))
    else {
        panic!("two objects")
    };
    assert!(Rc::ptr_eq(one, two) && !Rc::ptr_eq(one, &object));
    assert_eq!(one.id, 31);
    let Some(Value::Object(me)) = one.get(&ArrayKey::interned(b"me")) else {
        panic!("$o->me")
    };
    assert!(Rc::ptr_eq(&me, one));
    assert!(!one.has(&ArrayKey::interned(b"unset")));
    assert_eq!(
        one.get(&ArrayKey::property_name(b"77")),
        Some(Value::from("dynamic"))
    );
    let (Some(Value::Array(list)), Some(Value::Array(direct))) =
        (one.get(&ArrayKey::interned(b"list")), back.get_int(1))
    else {
        panic!("two arrays")
    };
    assert!(Rc::ptr_eq(&list, direct));
    let Some(Value::Reference(inner)) = list.get(&ArrayKey::interned(b"self")) else {
        panic!("$a['self']")
    };
    assert!(matches!(&*inner.borrow(), Value::Array(same) if Rc::ptr_eq(same, &list)));

    // The cycles of both `Value` graphs, and of the heap.
    *inner.borrow_mut() = Value::Null;
    *cell.borrow_mut() = Value::Null;
    object.remove(&ArrayKey::interned(b"me"));
    one.remove(&ArrayKey::interned(b"me"));
    heap.purge_request();
    assert_nothing_lives(&mut heap);
}

#[test]
fn deep_graphs_cross_without_recursion() {
    let mut heap = ValHeap::new();
    let mut value = Value::Null;
    for level in 0..200_000 {
        value = if level % 5 == 4 {
            Value::Reference(Rc::new(RefCell::new(value)))
        } else {
            Value::from(PhpArray::from_values([value], 1))
        };
    }
    let val = from_legacy_value(&value, &mut heap);
    assert_eq!(heap.live().total(), 200_000);
    let back = to_legacy_value(val, &heap);
    free(&mut heap, val);
    assert_nothing_lives(&mut heap);
    drop(back);
}

/// An object that is more than its properties keeps its identity.
#[test]
fn objects_with_state_of_their_own_are_not_copied() {
    let mut heap = ValHeap::new();
    let class = Class::handle("Closure", &[]);
    let native = Rc::new(Object::new(1, class.clone()));
    *native.native.borrow_mut() = Some(Box::new(5_u8));
    let doomed = Rc::new(Object::new(2, class.clone()));
    doomed.expect_destructor();
    for object in [&native, &doomed] {
        let val = from_legacy_value(&Value::Object(object.clone()), &mut heap);
        assert!(val.is_legacy());
        let Value::Object(back) = to_legacy_value(val, &heap) else {
            panic!("an object")
        };
        assert!(Rc::ptr_eq(&back, object));
        free(&mut heap, val);
    }
    // In `Share` mode no object is copied.
    let plain = Value::Object(Rc::new(Object::new(3, class)));
    let mut bridge = Bridge::new(ObjectMode::Share);
    let val = bridge.import(&plain, &mut heap);
    assert!(val.is_legacy());
    free(&mut heap, val);
    assert_eq!(bridge.finish(&mut heap), DecRefOutcome::Freed);
    let converted = from_legacy_value(&plain, &mut heap);
    assert!(converted.is_object());
    free(&mut heap, converted);
    doomed.mark_destructed();
    assert_nothing_lives(&mut heap);
}

/// A native function gets an object and a by-reference argument, writes to
/// both, and returns the object.
#[test]
fn a_call_hands_objects_back_and_its_writes_over() {
    let mut heap = ValHeap::new();
    let class = Class::handle("Row", &["id", "name"]);
    let class_id = heap.register_class(&class);
    let text = heap.new_str(b"the old name of it");
    let object = heap.instantiate_from_defaults(class_id, &[Val::small(1), text], true);
    // `new` borrows the defaults: the object has a reference of its own.
    free(&mut heap, text);
    let matches = heap.new_ref(Val::NULL);

    let mut bridge = Bridge::new(ObjectMode::Share);
    let (argument, by_ref) = (
        bridge.export(object, &mut heap),
        bridge.export(matches, &mut heap),
    );
    let (Value::Object(row), Value::Reference(cell)) = (&argument, &by_ref) else {
        panic!("an object and a reference")
    };
    assert_eq!(
        row.get(&ArrayKey::interned(b"name")),
        Some(Value::from("the old name of it"))
    );

    // The function calls back: PHP code renames the row.
    let renamed = heap.new_str(b"a name set by PHP");
    let _ = heap.write_slot(object.handle(), 1, renamed);
    bridge.sync_to_legacy(&mut heap);
    assert_eq!(
        row.get(&ArrayKey::interned(b"name")),
        Some(Value::from("a name set by PHP"))
    );

    row.set(ArrayKey::interned(b"id"), Value::Int(2));
    row.set(ArrayKey::property_name(b"extra"), by_ref.clone());
    row.remove(&ArrayKey::interned(b"name"));
    *cell.borrow_mut() = Value::from(PhpArray::from_values([argument.clone()], 1));
    let returned = Value::from(PhpArray::from_values([argument.clone()], 1));

    let returned = bridge.import(&returned, &mut heap);
    assert_eq!(heap.array_get_int(returned, 0), object);
    let _ = bridge.finish(&mut heap);

    assert_eq!(heap.peek_slot(object.handle(), 0), Val::small(2));
    assert!(heap.peek_slot(object.handle(), 1).is_undef());
    let extra = Val::small_str(b"extra").expect("short");
    let list = heap.ref_value(matches);
    assert_eq!(heap.dynamic_prop(object.handle(), extra), list);
    assert_eq!(heap.array_get_int(list, 0), object);

    // Now a cycle through the reference: undo it, and all is freed.
    free(&mut heap, returned);
    let _ = heap.set_ref(matches, Val::NULL);
    free(&mut heap, matches);
    assert_eq!(
        heap.release(object),
        DecRefOutcome::NeedsDtor(object.handle())
    );
    destruct_all(&mut heap, &mut Vec::new());
    assert_nothing_lives(&mut heap);
}

// ----- What PHP's packed table shows --------------------------------------

/// The key the next `$a[]` would get.
fn next(heap: &ValHeap, array: Val) -> Option<i64> {
    heap.array(array).next_int_key()
}

/// Every number here is what PHP 8.5 gives.
#[test]
fn a_packed_table_lowers_the_next_key_and_a_hash_table_does_not() {
    let mut heap = ValHeap::new();
    let one = Val::small(1);

    let mut list = heap.new_list(&[one, one, one]);
    list = heap.array_unset(list, Key::Int(2));
    list = heap.array_unset(list, Key::Int(1));
    assert_eq!(next(&heap, list), Some(3));
    list = heap.array_set_int(list, 1, one);
    assert_eq!(next(&heap, list), Some(2));

    // 100 does not fit a table of 8, 7 does.
    let mut sparse = heap.array_set_int(Val::EMPTY_ARR, 0, one);
    sparse = heap.array_set_int(sparse, 100, one);
    sparse = heap.array_unset(sparse, Key::Int(100));
    sparse = heap.array_set_int(sparse, 50, one);
    assert_eq!(next(&heap, sparse), Some(101));
    let mut gaps = heap.array_set_int(Val::EMPTY_ARR, 0, one);
    gaps = heap.array_set_int(gaps, 7, one);
    gaps = heap.array_unset(gaps, Key::Int(7));
    gaps = heap.array_set_int(gaps, 5, one);
    assert_eq!(next(&heap, gaps), Some(6));

    // A copy of an emptied map has a new table; the map itself does not.
    let mut map = heap.array_set_bytes(Val::EMPTY_ARR, b"x", one);
    map = heap.array_set_int(map, 5, one);
    map = heap.array_unset(map, Key::Int(5));
    (map, _) = heap.array_pop(map);
    let shared = heap.retain(map);
    let copy = heap.array_set_int(shared, 0, one);
    map = heap.array_set_int(map, 0, one);
    assert_eq!(next(&heap, copy), Some(1));
    assert_eq!(next(&heap, map), Some(6));

    for array in [list, sparse, gaps, copy, map] {
        free(&mut heap, array);
    }
    assert_nothing_lives(&mut heap);
}

/// `prev()` before the first entry, then writes: 16 makes a hash table of the
/// packed one, which loses a hole that the pointer still counts.
#[test]
fn a_pointer_past_the_end_finds_the_entry_that_php_finds() {
    let mut heap = ValHeap::new();
    let mut array = heap.new_list(&[Val::small(1), Val::small(2), Val::small(3)]);
    array = heap.array_set_int(array, 4, Val::small(4));
    array = heap.array_move_pointer(array, ValArray::step_back);
    let current = |heap: &ValHeap, array: Val| {
        let array = heap.array(array);
        array.current_position().map(|at| array.key_at(at))
    };
    array = heap.array_set_int(array, 16, Val::small(5));
    assert_eq!(current(&heap, array), None);
    array = heap.array_set_int(array, 17, Val::small(6));
    assert_eq!(current(&heap, array), Some(Key::Int(17)));
    free(&mut heap, array);
    assert_nothing_lives(&mut heap);
}

/// `$a = [1]; $r = &$a[0]; $b = $a; unset($a[9]); unset($r); $b[0] = 2;`
/// prints 2 for `$a[0]` too: the `unset` that finds nothing still copies,
/// while `$r` holds the reference.
#[test]
fn an_unset_of_a_missing_key_copies_an_array_with_references() {
    let mut heap = ValHeap::new();
    let list = heap.new_list(&[Val::small(1)]);
    let (mut first, reference) = heap.array_bind_ref(list, Key::Int(0));
    let mut second = heap.retain(first);
    first = heap.array_unset(first, Key::Int(9));
    assert_ne!(first, second);
    free(&mut heap, reference);
    second = heap.array_set_int(second, 0, Val::small(2));
    let seen = heap.array_get_int(first, 0);
    assert_eq!(heap.deref(seen), Val::small(2));
    free(&mut heap, first);
    free(&mut heap, second);
    assert_nothing_lives(&mut heap);
}

#[test]
fn rehash_keeps_the_number_of_a_pointer_past_the_end() {
    let mut heap = ValHeap::new();
    let mut array = Val::EMPTY_ARR;
    for key in 20..28 {
        array = heap.array_set_int(array, key, Val::NULL);
    }
    array = heap.array_unset(array, Key::Int(21));
    array = heap.array_move_pointer(array, ValArray::step_back);
    // The full table loses a hole. Key 28 occupies slot 7, but prev()
    // left the pointer on slot 8.
    array = heap.array_set_int(array, 28, Val::NULL);
    assert_eq!(heap.array(array).current_position(), None);
    array = heap.array_set_int(array, 29, Val::NULL);
    let data = heap.array(array);
    assert_eq!(
        data.current_position().map(|at| data.key_at(at)),
        Some(Key::Int(29))
    );
    free(&mut heap, array);
    assert_nothing_lives(&mut heap);
}

#[test]
fn copying_a_hash_table_remaps_live_slots_but_keeps_a_deleted_pointer() {
    let mut heap = ValHeap::new();
    let mut array = Val::EMPTY_ARR;
    for key in 20..33 {
        array = heap.array_set_int(array, key, Val::small(key as i32));
    }
    array = heap.array_move_pointer(array, ValArray::advance);
    array = heap.array_move_pointer(array, ValArray::advance);
    array = heap.array_unset(array, Key::Int(20));
    array = heap.array_unset(array, Key::Int(22));
    let current = |heap: &ValHeap, array: Val| {
        let data = heap.array(array);
        data.current_position().map(|at| data.key_at(at))
    };
    assert_eq!(current(&heap, array), Some(Key::Int(23)));
    // PHP preserves slot 2 on the copy because the slot was deleted.
    let copy = heap.retain(array);
    let copy = heap.array_unset(copy, Key::Int(31));
    assert_eq!(current(&heap, copy), Some(Key::Int(24)));
    assert!(heap.array_get_int(copy, 31).is_undef());
    assert_eq!(heap.array_get_int(copy, 32), Val::small(32));
    let alias = heap.retain(array);
    let (alias, reference) = heap.array_bind_ref(alias, Key::Int(32));
    let _ = heap.set_ref(reference, Val::small(123));
    assert_eq!(heap.deref(heap.array_get_int(alias, 32)), Val::small(123));
    assert_eq!(heap.array_get_int(array, 32), Val::small(32));
    let other = heap.retain(array);
    let other = heap.array_put_ref(other, Key::Int(31), reference);
    assert_eq!(heap.deref(heap.array_get_int(other, 31)), Val::small(123));
    assert_eq!(heap.array_get_int(other, 32), Val::small(32));
    for val in [copy, alias, other, array] {
        free(&mut heap, val);
    }
    assert_nothing_lives(&mut heap);
}
