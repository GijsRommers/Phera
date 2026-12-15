//! `ValArray` against PHP 8.5 itself: random programs over a few array
//! variables run in both, and print the same after every statement.

use std::fmt::Write;
use std::process::Command;

use phera_value::NoDiagnostics;
use phera_value::val8::{DecRefOutcome, Key, Val, ValArray, ValHeap};

const VARIABLES: usize = 4;

/// Prints an array as `key=value` pairs, then the key `next()` stands on and
/// whether it is a list. Reads through references, and into nested arrays.
const PRINT: &str = r#"<?php
function show($v) {
    if (is_array($v)) return '[' . implode(',', array_map(
        fn($k, $e) => (is_int($k) ? "i$k" : 's' . bin2hex($k)) . '=' . show($e),
        array_keys($v), $v)) . ']';
    return $v === null ? 'null' : (is_int($v) ? "i$v" : 's' . bin2hex($v));
}
function state($v) {
    $k = key($v);
    echo show($v), '|', $k === null ? '-' : (is_int($k) ? "i$k" : 's' . bin2hex($k)),
        '|', array_is_list($v) ? 'list' : 'map', "\n";
}
$v0 = $v1 = $v2 = $v3 = [];
"#;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::from("s"), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn show_key(heap: &ValHeap, key: Key) -> String {
    match key {
        Key::Int(index) => format!("i{index}"),
        Key::Str(string) => hex(&heap.str_bytes(string)),
    }
}

fn show(heap: &ValHeap, val: Val) -> String {
    let val = heap.deref(val);
    if val.is_array() {
        let entries: Vec<String> = heap
            .array(val)
            .iter()
            .map(|(key, element)| format!("{}={}", show_key(heap, key), show(heap, element)))
            .collect();
        return format!("[{}]", entries.join(","));
    }
    match heap.as_int(val) {
        Some(value) => format!("i{value}"),
        None if val.is_unset() => "null".into(),
        None => hex(&heap.str_bytes(val)),
    }
}

fn state(heap: &ValHeap, val: Val) -> String {
    let array = heap.array(val);
    let current = array
        .current_position()
        .map_or("-".into(), |at| show_key(heap, array.key_at(at)));
    let kind = if array.is_list() { "list" } else { "map" };
    format!("{}|{current}|{kind}", show(heap, val))
}

struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % bound
    }
}

/// An offset as PHP source, and as a value the caller owns. With `near`, an
/// integer around it, as programs on packed arrays use: the rules for the
/// next key of those depend on the size of PHP's table.
fn offset(random: &mut Random, heap: &mut ValHeap, near: Option<i64>) -> (String, Val) {
    const STRINGS: [&str; 18] = [
        "0",
        "7",
        "-3",
        "-0",
        "01",
        "",
        "a",
        "name",
        "1.5",
        " 2",
        "longer key",
        "12345678901",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "another long key",
        "key a",
        "key b",
    ];
    if let Some(near) = near {
        let index = match random.below(4) {
            0 => random.below(40) as i64,
            _ => (near + random.below(6) as i64 - 4).max(0),
        };
        return (format!("{index}"), heap.int(index));
    }
    match random.below(10) {
        0..=3 => {
            let text = STRINGS[random.below(STRINGS.len())];
            (format!("'{text}'"), heap.new_str(text.as_bytes()))
        }
        4 => {
            let wide = (random.below(5) as i64 - 2) * (1 << 48);
            (format!("{wide}"), heap.int(wide))
        }
        5 => ("true".into(), Val::TRUE),
        6 => {
            let index = random.below(6) as i64 - 6;
            (format!("{index}"), heap.int(index))
        }
        _ => {
            let index = random.below(14) as i64;
            (format!("{index}"), heap.int(index))
        }
    }
}

fn element(random: &mut Random, heap: &mut ValHeap) -> (String, Val) {
    match random.below(6) {
        0 => ("null".into(), Val::NULL),
        1 => {
            let text = format!("text with number {}", random.below(50));
            (format!("'{text}'"), heap.new_str(text.as_bytes()))
        }
        2 => {
            let number = random.below(9);
            let list = heap.new_list(&[Val::small(number as i32), Val::NULL]);
            (format!("[{number}, null]"), list)
        }
        _ => {
            let number = random.below(1000);
            (format!("{number}"), Val::small(number as i32))
        }
    }
}

fn release(heap: &mut ValHeap, val: Val) {
    assert!(!matches!(heap.release(val), DecRefOutcome::NeedsDtor(_)));
}

/// One random statement, as PHP source and done on the heap. `$r` is the one
/// variable that is bound to elements by reference.
fn statement(
    random: &mut Random,
    heap: &mut ValHeap,
    vars: &mut [Val; VARIABLES],
    bound: &mut Option<Val>,
    dense: bool,
) -> String {
    let at = random.below(VARIABLES);
    let near = dense.then(|| heap.array(vars[at]).next_int_key().unwrap_or(0));
    let key = |heap: &ValHeap, offset: Val| {
        heap.normalize_key(offset, &mut NoDiagnostics)
            .expect("a valid offset")
    };
    match random.below(22) {
        0..=3 => {
            let (source, val) = element(random, heap);
            match heap.array_push(vars[at], val) {
                Ok(array) => vars[at] = array,
                Err((array, _)) => {
                    vars[at] = array;
                    release(heap, val)
                }
            }
            format!("try {{ $v{at}[] = {source}; }} catch (Error) {{}}")
        }
        4..=8 => {
            let (offset_source, offset) = offset(random, heap, near);
            let (source, val) = element(random, heap);
            let normalized = key(heap, offset);
            vars[at] = heap.array_set(vars[at], normalized, val);
            release(heap, offset);
            format!("$v{at}[{offset_source}] = {source};")
        }
        9..=11 => {
            let (source, offset) = offset(random, heap, near);
            let normalized = key(heap, offset);
            vars[at] = heap.array_unset(vars[at], normalized);
            release(heap, offset);
            format!("unset($v{at}[{source}]);")
        }
        12 => {
            let (array, val) = heap.array_pop(vars[at]);
            release(heap, val);
            // `array_pop` and `array_shift` also reset the pointer.
            vars[at] = heap.array_move_pointer(array, ValArray::reset_pointer);
            format!("array_pop($v{at});")
        }
        13 => {
            let (array, val) = heap.array_shift(vars[at]);
            release(heap, val);
            vars[at] = heap.array_move_pointer(array, ValArray::reset_pointer);
            format!("array_shift($v{at});")
        }
        14..=15 => {
            let from = random.below(VARIABLES);
            let val = heap.retain(vars[from]);
            let old = std::mem::replace(&mut vars[at], val);
            release(heap, old);
            format!("$v{at} = $v{from};")
        }
        16 => {
            let (source, offset) = offset(random, heap, near);
            let normalized = key(heap, offset);
            let (array, reference) = heap.array_bind_ref(vars[at], normalized);
            vars[at] = array;
            release(heap, offset);
            if let Some(old) = bound.replace(reference) {
                release(heap, old);
            }
            format!("$r =& $v{at}[{source}];")
        }
        17 => match bound {
            Some(reference) => {
                let (source, val) = element(random, heap);
                let _ = heap.set_ref(*reference, val);
                format!("$r = {source};")
            }
            None => String::new(),
        },
        18 => {
            if let Some(old) = bound.take() {
                release(heap, old);
            }
            "unset($r);".into()
        }
        19 if !dense => {
            let nested = heap.retain(vars[(at + 1) % VARIABLES]);
            if show(heap, nested).len() > 2_000 {
                // Copies of copies would grow without end.
                release(heap, nested);
                return String::new();
            }
            vars[at] = heap.array_set_bytes(vars[at], b"nested", nested);
            format!("$v{at}['nested'] = $v{};", (at + 1) % VARIABLES)
        }
        20 => {
            vars[at] = heap.array_move_pointer(vars[at], ValArray::advance);
            format!("next($v{at});")
        }
        _ => {
            vars[at] = heap.array_move_pointer(vars[at], ValArray::step_back);
            format!("prev($v{at});")
        }
    }
}

/// Runs a script and compares its first lines with `expected`; `sources`
/// tells which statement printed each.
fn compare_with_php(name: &str, script: &str, expected: &[String], sources: &[String]) {
    let Some(php) = phera_extension_api::testing::oracle::find_php() else {
        println!("no PHP 8.5 found: skipped");
        return;
    };
    let dir = std::env::temp_dir().join("phera-value-oracle");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join(name);
    std::fs::write(&file, script).expect("write oracle script");
    let output = Command::new(php)
        .args(["-n", "-d", "error_reporting=0", "-d", "memory_limit=-1"])
        .arg(&file)
        .output()
        .expect("run php");
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{printed}");
    let mut lines = printed.lines();
    for (at, ours) in expected.iter().enumerate() {
        assert_eq!(
            ours,
            lines.next().unwrap_or("nothing"),
            "after\n{}",
            sources[at.saturating_sub(12)..=at].join("\n")
        );
    }
    assert_eq!(lines.next(), Some("end"));
}

#[test]
fn random_array_programs_print_what_php_prints() {
    let mut script = String::from(PRINT);
    let mut expected = Vec::new();
    let mut sources = Vec::new();
    for seed in 1..=100 {
        // Every other program leaves the arrays packed when it can.
        let dense = seed % 2 == 0;
        let mut random = Random(seed * 7919);
        let mut heap = ValHeap::new();
        let mut vars = [Val::EMPTY_ARR; VARIABLES];
        let mut bound = None;
        let mut stood: [Option<String>; VARIABLES] = Default::default();
        script.push_str("$v0 = $v1 = $v2 = $v3 = []; unset($r);\n");
        for _ in 0..400 {
            let mut resets = String::new();
            let last = sources
                .last()
                .map_or("", |source: &String| source.split_once(": ").unwrap().1);
            for (at, val) in vars.iter_mut().enumerate() {
                // See `ValArray::pointer_is_past` for what differs: the
                // pointer of a hash table, past its end or on an entry that
                // was removed.
                let array = heap.array(*val);
                let current = array.current_position().map(|at| array.key_at(at));
                let current = current.map(|key| show_key(&heap, key));
                let past = !array.is_empty() && current.is_none();
                let removed = last.starts_with(&format!("unset($v{at}[")) && stood[at] != current;
                stood[at] = current;
                if (past || removed) && !array.is_packed_in_php() {
                    *val = heap.array_move_pointer(*val, ValArray::reset_pointer);
                    let _ = write!(resets, "reset($v{at}); ");
                }
            }
            let source = statement(&mut random, &mut heap, &mut vars, &mut bound, dense);
            let _ = writeln!(script, "{resets}{source}");
            for (at, &val) in vars.iter().enumerate() {
                let _ = writeln!(script, "state($v{at});");
                expected.push(state(&heap, val));
                sources.push(format!("seed {seed}: {source} // $v{at}"));
            }
        }
        for val in vars.into_iter().chain(bound) {
            release(&mut heap, val);
        }
        assert_eq!(heap.reset_request(), Ok(()));
    }
    script.push_str("echo \"end\\n\";");
    compare_with_php("val8-arrays.php", &script, &expected, &sources);
}

/// `D`'s destructor shows its object's id and the one a new object gets in
/// it, which tells what is freed already and what is not.
const CLASSES: &str = r#"<?php
class N { public $a; public $b; }
class D extends N {
    function __destruct() { echo '~', spl_object_id($this), ' new ', spl_object_id(new N), ';'; }
}
"#;

/// Gives up a variable's value and runs the destructors that are due.
fn drop_object(heap: &mut ValHeap, val: Val, printed: &mut String) {
    if matches!(heap.release(val), DecRefOutcome::NeedsDtor(_)) {
        run_destructors(heap, printed);
    }
}

fn run_destructors(heap: &mut ValHeap, printed: &mut String) {
    while let Some(object) = heap.take_due_destructor() {
        let temporary = heap.instantiate_from_defaults(0, &[Val::NULL; 2], false);
        let _ = write!(
            printed,
            "~{} new {};",
            heap.object(object).object_id,
            heap.object(temporary.handle()).object_id
        );
        release(heap, temporary);
        if matches!(heap.finish_destructor(object), DecRefOutcome::NeedsDtor(_)) {
            run_destructors(heap, printed);
        }
    }
}

/// Objects that hold each other in properties and arrays are freed in PHP's
/// order: the ids that new objects get, and the moments destructors run.
#[test]
fn random_object_programs_print_what_php_prints() {
    const OBJECTS: usize = 6;
    let mut script = String::from(CLASSES);
    let mut expected = Vec::new();
    let mut sources = Vec::new();
    // One heap for all, as PHP has: what a cycle keeps alive stays.
    let mut heap = ValHeap::new();
    let mut vars = [Val::NULL; OBJECTS];
    let mut random = Random(4242);
    script.push_str("$v0 = $v1 = $v2 = $v3 = $v4 = $v5 = null;\n");
    for _ in 0..12_000 {
        let mut printed = String::new();
        let at = random.below(OBJECTS);
        let from = random.below(OBJECTS);
        let source = match random.below(10) {
            0..=4 => {
                let has_dtor = random.below(3) == 0;
                let object = heap.instantiate_from_defaults(0, &[Val::NULL; 2], has_dtor);
                let _ = write!(printed, "{};", heap.object(object.handle()).object_id);
                let old = std::mem::replace(&mut vars[at], object);
                drop_object(&mut heap, old, &mut printed);
                let class = if has_dtor { 'D' } else { 'N' };
                // The id first: the assignment may run a destructor.
                format!("$n = new {class}; echo spl_object_id($n), ';'; $v{at} = $n; unset($n);")
            }
            // Only an older object goes into a newer one, so most graphs
            // are trees; the ids repeat, so now and then one is a cycle.
            5..=7
                if vars[at].is_object()
                    && vars[from].is_object()
                    && vars[from].handle() < vars[at].handle() =>
            {
                let slot = random.below(2);
                let mut val = heap.retain(vars[from]);
                let in_array = random.below(3) == 0;
                if in_array {
                    val = heap.new_list(&[Val::small(1), val]);
                }
                if let DecRefOutcome::NeedsDtor(_) = heap.write_slot(vars[at].handle(), slot, val) {
                    run_destructors(&mut heap, &mut printed);
                }
                let property = ["a", "b"][slot];
                if in_array {
                    format!("$v{at}->{property} = [1, $v{from}];")
                } else {
                    format!("$v{at}->{property} = $v{from};")
                }
            }
            8 => {
                let val = heap.retain(vars[from]);
                let old = std::mem::replace(&mut vars[at], val);
                drop_object(&mut heap, old, &mut printed);
                format!("$v{at} = $v{from};")
            }
            _ => {
                let old = std::mem::replace(&mut vars[at], Val::NULL);
                drop_object(&mut heap, old, &mut printed);
                format!("$v{at} = null;")
            }
        };
        let _ = writeln!(script, "{source} echo \"\\n\";");
        expected.push(printed);
        sources.push(source);
    }
    let destructors = expected.iter().filter(|line| line.contains('~')).count();
    assert!(destructors > 1_000, "only {destructors} destructors ran");
    script.push_str("echo \"end\\n\"; exit;");
    // PHP destroys what is left after `exit`, on the line behind `end`.
    compare_with_php("val8-objects.php", &script, &expected, &sources);
}
