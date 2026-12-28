//! Times the 8-byte values beside what they are to replace, in pairs:
//!
//! ```text
//! cargo test --release -p phera-value --test val8_bench -- --ignored --nocapture
//! ```
//!
//! With `VAL8_CASE=<name>` and `VAL8_SIDE=legacy|val8|none` it runs one side
//! of one case a fixed number of times, for `perf stat`; `none` only sets up.

use phera_value::Shared;
use std::any::Any;
use std::hint::black_box;
use std::rc::Rc;
use std::time::Instant;

use phera_value::val8::{ClassTemplate, Key, Val, ValHeap};
use phera_value::{
    ArrayKey, ClassHandle, InternedStr, Object, ObjectIds, PhpArray, PhpString, Properties,
    PropertyLayout, SlotRead, Value,
};

/// What one side of a counted run does in total.
const COUNTED_OPERATIONS: u32 = 20_000_000;

type Work = Box<dyn FnMut()>;

struct Case {
    name: &'static str,
    /// Operations in one call of either closure.
    operations: u32,
    legacy: Work,
    val8: Work,
}

struct Class(Rc<PropertyLayout>);

impl ClassHandle for Class {
    fn name(&self) -> &str {
        "Row"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property_layout(&self) -> Option<Rc<PropertyLayout>> {
        Some(self.0.clone())
    }
}

fn interned(text: &str) -> &'static InternedStr {
    InternedStr::try_intern(text.as_bytes()).expect("room in the interner")
}

fn array_of(value: &mut Value) -> &mut PhpArray {
    match value {
        Value::Array(array) => Shared::make_mut(array),
        _ => unreachable!("an array"),
    }
}

/// The column names of a database row: literals, two of them short.
const COLUMNS: [&str; 8] = [
    "id",
    "name",
    "created_at",
    "updated_at",
    "user_id",
    "message",
    "deleted_at",
    "status",
];

/// The same row on both sides, with the keys for each.
fn row(heap: &mut ValHeap) -> (PhpArray, Val) {
    let mut legacy = PhpArray::new();
    let mut row = Val::EMPTY_ARR;
    for (index, name) in COLUMNS.iter().enumerate() {
        legacy.insert(ArrayKey::Interned(interned(name)), Value::Int(index as i64));
        let key = heap.intern(name.as_bytes());
        row = heap.array_set(row, Key::Str(key), Val::small(index as i32));
    }
    (legacy, row)
}

fn list_cases(cases: &mut Vec<Case>) {
    const LEN: i64 = 1000;
    let mut heap = ValHeap::new();
    cases.push(Case {
        name: "list_build_int",
        operations: LEN as u32,
        legacy: Box::new(|| {
            let mut list = Value::empty_array();
            for index in 0..LEN {
                let _ = array_of(&mut list).push(Value::Int(index));
            }
            black_box(list);
        }),
        val8: Box::new(move || {
            let mut list = Val::EMPTY_ARR;
            for index in 0..LEN {
                let val = heap.int(index);
                list = heap.array_push(list, val).expect("a next key");
            }
            let _ = heap.release(black_box(list));
        }),
    });

    let vals: Vec<Val> = (0..LEN as i32).map(Val::small).collect();
    let legacy = Value::from(PhpArray::from_values((0..LEN).map(Value::Int), 1000));
    let mut heap = ValHeap::new();
    let list = heap.new_list(&vals);
    cases.push(Case {
        name: "list_read_int",
        operations: LEN as u32,
        legacy: Box::new(move || {
            let mut sum = 0_i64;
            for index in 0..LEN {
                if let Value::Array(array) = black_box(&legacy)
                    && let Some(Value::Int(value)) = array.get_int(black_box(index))
                {
                    sum += value;
                }
            }
            black_box(sum);
        }),
        val8: Box::new(move || {
            let mut sum = 0_i64;
            for index in 0..LEN {
                let val = heap.array_get_int(black_box(list), black_box(index));
                if val.is_int48() {
                    sum += val.small_int();
                }
            }
            black_box(sum);
        }),
    });

    let mut legacy = Value::from(PhpArray::from_values((0..LEN).map(Value::Int), 1000));
    let mut heap = ValHeap::new();
    let mut list = heap.new_list(&vals);
    cases.push(Case {
        name: "list_write_int",
        operations: LEN as u32,
        legacy: Box::new(move || {
            for index in 0..LEN {
                array_of(&mut legacy).insert_int(black_box(index), Value::Int(index + 1));
            }
        }),
        val8: Box::new(move || {
            for index in 0..LEN {
                let val = heap.int(index + 1);
                list = heap.array_set_int(list, black_box(index), val);
            }
        }),
    });
}

fn map_cases(cases: &mut Vec<Case>) {
    let names = COLUMNS.map(interned);
    let mut heap = ValHeap::new();
    let keys = COLUMNS.map(|name| heap.intern(name.as_bytes()));
    cases.push(Case {
        name: "row_build_8_keys",
        operations: 8,
        legacy: Box::new(move || {
            let mut row = Value::empty_array();
            for (index, name) in names.iter().enumerate() {
                array_of(&mut row).insert(ArrayKey::Interned(name), Value::Int(index as i64));
            }
            black_box(row);
        }),
        val8: Box::new(move || {
            let mut row = Val::EMPTY_ARR;
            for (index, &name) in keys.iter().enumerate() {
                let key = heap.plain_key(name).expect("a string");
                row = heap.array_set(row, key, Val::small(index as i32));
            }
            let _ = heap.release(black_box(row));
        }),
    });

    let mut heap = ValHeap::new();
    let keys = COLUMNS.map(|name| heap.intern(name.as_bytes()));
    let (legacy, val) = row(&mut heap);
    cases.push(Case {
        name: "row_read_8_keys",
        operations: 8,
        legacy: Box::new(move || {
            for name in names {
                black_box(legacy.get_interned(black_box(name)).cloned());
            }
        }),
        val8: Box::new(move || {
            for name in keys {
                let found = heap.array_get_offset(val, black_box(name));
                black_box(heap.retain(found.expect("a string")));
            }
        }),
    });

    // Keys that come from data, not from the source.
    let texts: Vec<PhpString> = (0..1000)
        .map(|index| PhpString::from(format!("session-{index}").as_str()))
        .collect();
    let built = texts.clone();
    let mut heap = ValHeap::new();
    let keys: Vec<Val> = texts.iter().map(|text| heap.new_str(text)).collect();
    cases.push(Case {
        name: "map_build_1000_keys",
        operations: 1000,
        legacy: Box::new(move || {
            let mut map = Value::empty_array();
            for text in &built {
                array_of(&mut map).insert(ArrayKey::from_string(text.clone()), Value::Int(1));
            }
            black_box(map);
        }),
        val8: Box::new(move || {
            let mut map = Val::EMPTY_ARR;
            for &text in &keys {
                let key = heap.plain_key(text).expect("a string");
                map = heap.array_set(map, key, Val::small(1));
            }
            let _ = heap.release(black_box(map));
        }),
    });

    let mut heap = ValHeap::new();
    let keys: Vec<Val> = texts.iter().map(|text| heap.new_str(text)).collect();
    let mut legacy = PhpArray::new();
    let mut map = Val::EMPTY_ARR;
    for (text, &key) in texts.iter().zip(&keys) {
        legacy.insert(ArrayKey::String(text.clone()), Value::Int(1));
        map = heap.array_set(map, Key::Str(key), Val::small(1));
    }
    cases.push(Case {
        name: "map_read_1000_keys",
        operations: 1000,
        legacy: Box::new(move || {
            for text in &texts {
                black_box(legacy.get_str(black_box(text)));
            }
        }),
        val8: Box::new(move || {
            for &text in &keys {
                black_box(heap.array_get_offset(map, black_box(text)));
            }
        }),
    });

    let mut legacy = PhpArray::new();
    let mut heap = ValHeap::new();
    let mut map = Val::EMPTY_ARR;
    for index in 0..1000_i64 {
        legacy.insert_int(index * 7919, Value::Int(index));
        map = heap.array_set_int(map, index * 7919, Val::small(index as i32));
    }
    cases.push(Case {
        name: "map_read_int_keys",
        operations: 1000,
        legacy: Box::new(move || {
            for index in 0..1000_i64 {
                black_box(legacy.get_int(black_box(index * 7919)));
            }
        }),
        val8: Box::new(move || {
            for index in 0..1000_i64 {
                black_box(heap.array_get_int(map, black_box(index * 7919)));
            }
        }),
    });
}

/// Copies an array by writing to a second reference to it, and frees it.
fn copy_case(name: &'static str, legacy: PhpArray, heap: ValHeap, list: Val) -> Case {
    let legacy = Value::from(legacy);
    let mut heap = heap;
    Case {
        name,
        operations: 1,
        legacy: Box::new(move || {
            let mut copy = black_box(&legacy).clone();
            array_of(&mut copy).insert_int(5, Value::Null);
            black_box(copy);
        }),
        val8: Box::new(move || {
            let copy = heap.retain(black_box(list));
            let copy = heap.array_set_int(copy, 5, Val::NULL);
            let _ = heap.release(black_box(copy));
        }),
    }
}

fn copy_cases(cases: &mut Vec<Case>) {
    let mut heap = ValHeap::new();
    let vals: Vec<Val> = (0..100).map(Val::small).collect();
    let list = heap.new_list(&vals);
    let legacy = PhpArray::from_values((0..100).map(Value::Int), 100);
    cases.push(copy_case("cow_100_ints", legacy, heap, list));

    let text = |index: i64| format!("string number {index}");
    let mut heap = ValHeap::new();
    let vals: Vec<Val> = (0..100)
        .map(|index| heap.new_str(text(index).as_bytes()))
        .collect();
    let list = heap.new_list(&vals);
    let strings = (0..100).map(|index| Value::from(text(index)));
    let legacy = PhpArray::from_values(strings, 100);
    cases.push(copy_case("cow_100_strings", legacy, heap, list));

    // The write adds a ninth entry, which is when both build an index.
    let mut heap = ValHeap::new();
    let (legacy, val) = row(&mut heap);
    cases.push(copy_case("cow_row_8_keys_add", legacy, heap, val));
}

struct LegacyClass {
    ids: Rc<ObjectIds>,
    class: Rc<dyn ClassHandle>,
    template: Properties,
}

impl LegacyClass {
    fn new(defaults: &[Value]) -> Self {
        let keys = COLUMNS[..defaults.len()]
            .iter()
            .map(|name| ArrayKey::interned_str(name.as_bytes()));
        let layout = Rc::new(PropertyLayout::new(keys));
        let slots: Box<[Option<Value>]> = defaults.iter().cloned().map(Some).collect();
        Self {
            ids: ObjectIds::new(),
            class: Rc::new(Class(layout.clone())),
            template: Properties::with_layout(layout, slots),
        }
    }

    fn instantiate(&self) -> Shared<Object> {
        Shared::new(Object::allocate_with(
            &self.ids,
            self.class.clone(),
            self.template.clone(),
        ))
    }
}

fn object_cases(cases: &mut Vec<Case>) {
    for (name, slots) in [("object_new_4_props", 4), ("object_new_8_props", 8)] {
        // As a model has them: scalars, a literal and an empty array.
        let mut defaults = vec![Value::Null; slots];
        defaults[1] = Value::interned(b"pending");
        defaults[2] = Value::empty_array();
        let legacy = LegacyClass::new(&defaults);
        let mut heap = ValHeap::new();
        let mut vals = vec![Val::NULL; slots];
        vals[1] = heap.intern(b"pending");
        vals[2] = Val::EMPTY_ARR;
        let template = ClassTemplate::new(0, vals, false);
        cases.push(Case {
            name,
            operations: 1,
            legacy: Box::new(move || {
                // A constructor writes the first property.
                let object = legacy.instantiate();
                let _ = object.write_slot_plain_fast(0, Value::Int(1), true);
                black_box(object);
            }),
            val8: Box::new(move || {
                let object = heap.instantiate(&template);
                let _ = heap.write_slot(object.handle(), 0, Val::small(1));
                let _ = heap.release(black_box(object));
            }),
        });
    }

    let object =
        || LegacyClass::new(&[Value::Int(1), Value::from("a name"), Value::Int(3)]).instantiate();
    let val = |heap: &mut ValHeap| {
        let text = heap.new_str(b"a name");
        heap.instantiate_from_defaults(0, &[Val::small(1), text, Val::small(3)], false)
    };
    let legacy = object();
    let mut heap = ValHeap::new();
    let this = val(&mut heap);
    cases.push(Case {
        name: "prop_read_int",
        operations: 100,
        legacy: Box::new(move || {
            for _ in 0..100 {
                if let SlotRead::Int(value) = black_box(&legacy).read_slot_fast(black_box(2)) {
                    black_box(value);
                }
            }
        }),
        val8: Box::new(move || {
            for _ in 0..100 {
                let read = heap.read_slot(black_box(this).handle(), black_box(2));
                if read.is_int48() {
                    black_box(read.small_int());
                }
            }
        }),
    });

    let legacy = object();
    let mut heap = ValHeap::new();
    let this = val(&mut heap);
    cases.push(Case {
        name: "prop_read_string",
        operations: 100,
        legacy: Box::new(move || {
            for _ in 0..100 {
                if let SlotRead::Value(value) = black_box(&legacy).read_slot_fast(black_box(1)) {
                    black_box(value);
                }
            }
        }),
        val8: Box::new(move || {
            for _ in 0..100 {
                let read = heap.read_slot(black_box(this).handle(), black_box(1));
                let _ = heap.release(black_box(read));
            }
        }),
    });

    let legacy = object();
    let mut heap = ValHeap::new();
    let this = val(&mut heap);
    cases.push(Case {
        name: "prop_write_int",
        operations: 100,
        legacy: Box::new(move || {
            for value in 0..100 {
                let _ = black_box(&legacy).write_slot_plain_fast(2, Value::Int(value), true);
            }
        }),
        val8: Box::new(move || {
            for value in 0..100 {
                let _ = heap.write_slot(black_box(this).handle(), 2, Val::small(value));
            }
        }),
    });
}

/// A collection of 1000 models, each with a row of attributes and a text.
fn release_cases(cases: &mut Vec<Case>) {
    let names = COLUMNS.map(interned);
    let class = LegacyClass::new(&[Value::Null, Value::Null, Value::Null]);
    let mut heap = ValHeap::new();
    let keys = COLUMNS.map(|name| Key::Str(heap.intern(name.as_bytes())));
    let template = ClassTemplate::new(0, [Val::NULL; 3], false);
    cases.push(Case {
        name: "models_1000_build_drop",
        operations: 1000,
        legacy: Box::new(move || {
            let mut list = Value::empty_array();
            for index in 0..1000 {
                let mut row = Value::empty_array();
                for name in &names[..4] {
                    array_of(&mut row).insert(ArrayKey::Interned(name), Value::Int(index));
                }
                let text = Value::from_bytes(b"some text of this model");
                array_of(&mut row).insert(ArrayKey::Interned(names[5]), text.clone());
                let object = class.instantiate();
                let _ = object.write_slot_plain_fast(0, row, true);
                let _ = object.write_slot_plain_fast(1, text, true);
                let _ = array_of(&mut list).push(Value::Object(object));
            }
            black_box(list);
        }),
        val8: Box::new(move || {
            let mut list = Val::EMPTY_ARR;
            for index in 0..1000 {
                let mut row = Val::EMPTY_ARR;
                for &key in &keys[..4] {
                    row = heap.array_set(row, key, Val::small(index));
                }
                let text = heap.new_str(b"some text of this model");
                heap.inc_ref(text);
                row = heap.array_set(row, keys[5], text);
                let object = heap.instantiate(&template);
                let _ = heap.write_slot(object.handle(), 0, row);
                let _ = heap.write_slot(object.handle(), 1, text);
                list = heap.array_push(list, object).expect("a next key");
            }
            let _ = heap.release(black_box(list));
        }),
    });

    let mut heap = ValHeap::new();
    cases.push(Case {
        name: "string_new_drop_20b",
        operations: 1,
        legacy: Box::new(|| {
            black_box(Value::from_bytes(black_box(b"twenty bytes of text")));
        }),
        val8: Box::new(move || {
            let text = heap.new_str(black_box(b"twenty bytes of text"));
            let _ = heap.release(black_box(text));
        }),
    });
}

/// Nanoseconds per operation over `calls` calls.
fn time(work: &mut Work, calls: u32, operations: u32) -> f64 {
    let start = Instant::now();
    for _ in 0..calls {
        work();
    }
    start.elapsed().as_nanos() as f64 / f64::from(calls) / f64::from(operations)
}

#[test]
#[ignore = "a benchmark"]
fn paired_benchmark() {
    let mut cases = Vec::new();
    list_cases(&mut cases);
    map_cases(&mut cases);
    copy_cases(&mut cases);
    object_cases(&mut cases);
    release_cases(&mut cases);

    if let (Ok(only), Ok(side)) = (std::env::var("VAL8_CASE"), std::env::var("VAL8_SIDE")) {
        let case = cases
            .iter_mut()
            .find(|case| case.name == only)
            .expect("a case of that name");
        let work = match side.as_str() {
            "legacy" => &mut case.legacy,
            "val8" => &mut case.val8,
            "none" => return,
            side => panic!("no side {side}"),
        };
        for _ in 0..COUNTED_OPERATIONS / case.operations {
            work();
        }
        return;
    }

    println!(
        "{:<24}{:>10}{:>10}{:>9}",
        "ns/op", "legacy", "val8", "speedup"
    );
    for case in &mut cases {
        let warm = time(&mut case.legacy, 50, case.operations) * f64::from(case.operations);
        // About 10 ms per round.
        let calls = (10_000_000.0 / warm.max(1.0)).clamp(20.0, 5_000_000.0) as u32;
        let (mut legacy, mut val8) = (Vec::new(), Vec::new());
        for round in 0..15 {
            // Alternate who goes first.
            let order: [(&mut Work, &mut Vec<f64>); 2] = if round % 2 == 0 {
                [(&mut case.legacy, &mut legacy), (&mut case.val8, &mut val8)]
            } else {
                [(&mut case.val8, &mut val8), (&mut case.legacy, &mut legacy)]
            };
            for (work, times) in order {
                times.push(time(work, calls, case.operations));
            }
        }
        legacy.sort_by(f64::total_cmp);
        val8.sort_by(f64::total_cmp);
        let (legacy, val8) = (legacy[7], val8[7]);
        println!(
            "{:<24}{legacy:>10.2}{val8:>10.2}{:>8.2}x",
            case.name,
            legacy / val8
        );
    }
}
