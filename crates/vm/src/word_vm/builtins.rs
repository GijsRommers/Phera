//! Built-in functions that belong to the VM rather than to an extension:
//! they call PHP code, or they look at classes, frames or objects.

use std::cmp::Ordering;
use std::ops::RangeInclusive;

use phera_bytecode::Visibility;
use phera_extension_api::zend_sort;

use super::array::{WordArray, WordKey};
use super::classes::is;
use super::convert::DEEPEST;
use super::cursor;
use super::errors::Severity;
use super::frame::NONE;
use super::places::Gather;
use super::properties::Found;
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

pub(super) struct Builtin {
    pub name: &'static str,
    /// How many arguments it takes.
    arity: RangeInclusive<usize>,
    /// One bit per parameter that takes a reference.
    pub by_reference: u32,
    run: Run,
}

/// A key and its value.
type Element = (WordKey, WordVal);

type Run = fn(&mut WordVm<'_>, &[WordVal]) -> Res<WordVal>;

/// Any number of arguments.
const MANY: usize = usize::MAX;

const fn builtin(name: &'static str, arity: RangeInclusive<usize>, run: Run) -> Builtin {
    Builtin {
        name,
        arity,
        by_reference: 0,
        run,
    }
}

/// A built-in whose first argument is the variable it changes.
const fn on_variable(name: &'static str, arity: RangeInclusive<usize>, run: Run) -> Builtin {
    Builtin {
        name,
        arity,
        by_reference: 1,
        run,
    }
}

impl Builtin {
    pub fn call(&self, vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
        let (least, most) = (*self.arity.start(), *self.arity.end());
        let given = arguments.len();
        if self.arity.contains(&given) {
            return (self.run)(vm, arguments);
        }
        let (bound, wanted) = match given < least {
            _ if least == most => ("exactly", least),
            true => ("at least", least),
            false => ("at most", most),
        };
        let plural = if wanted == 1 { "" } else { "s" };
        let message = format!(
            "{}() expects {bound} {wanted} argument{plural}, {given} given",
            self.name
        );
        vm.throw_error("ArgumentCountError", message)
    }
}

/// Sorted by name, for [`find`].
pub(super) static BUILTINS: &[Builtin] = &[
    builtin("array_filter", 1..=3, array_filter),
    builtin("array_map", 2..=MANY, array_map),
    builtin("array_reduce", 2..=3, array_reduce),
    on_variable("array_walk", 2..=3, array_walk),
    builtin("call_user_func", 1..=MANY, call_user_func),
    builtin("call_user_func_array", 2..=2, call_user_func_array),
    builtin("class_exists", 1..=2, class_exists),
    builtin("class_implements", 1..=2, class_implements),
    builtin("class_parents", 1..=2, class_parents),
    builtin("class_uses", 1..=2, class_uses),
    builtin("constant", 1..=1, constant),
    builtin("count", 1..=2, count),
    builtin("current", 1..=1, cursor::current),
    builtin("debug_backtrace", 0..=2, debug_backtrace),
    builtin("define", 2..=3, define),
    builtin("defined", 1..=1, defined),
    on_variable("end", 1..=1, cursor::end),
    builtin("func_get_arg", 1..=1, func_get_arg),
    builtin("func_get_args", 0..=0, func_get_args),
    builtin("func_num_args", 0..=0, func_num_args),
    builtin("function_exists", 1..=1, function_exists),
    builtin("gc_collect_cycles", 0..=0, gc_collect_cycles),
    builtin("get_called_class", 0..=0, get_called_class),
    builtin("get_class", 0..=1, get_class),
    builtin("get_class_methods", 1..=1, get_class_methods),
    builtin("get_debug_type", 1..=1, get_debug_type),
    builtin("get_object_vars", 1..=1, get_object_vars),
    builtin("get_parent_class", 0..=1, get_parent_class),
    builtin("gettype", 1..=1, gettype),
    builtin("interface_exists", 1..=2, interface_exists),
    builtin("is_a", 2..=3, is_a),
    builtin("is_callable", 1..=3, is_callable),
    builtin("is_countable", 1..=1, is_countable),
    builtin("is_iterable", 1..=1, is_iterable),
    builtin("is_subclass_of", 2..=3, is_subclass_of),
    builtin("iterator_count", 1..=1, iterator_count),
    builtin("iterator_to_array", 1..=2, iterator_to_array),
    builtin("key", 1..=1, cursor::key),
    builtin("method_exists", 2..=2, method_exists),
    on_variable("next", 1..=1, cursor::next),
    builtin("pos", 1..=1, cursor::current),
    on_variable("prev", 1..=1, cursor::prev),
    builtin("print_r", 1..=2, print_r),
    builtin("property_exists", 2..=2, property_exists),
    on_variable("reset", 1..=1, cursor::reset),
    builtin("restore_error_handler", 0..=0, restore_error_handler),
    builtin("set_error_handler", 1..=2, set_error_handler),
    builtin("sizeof", 1..=2, sizeof),
    builtin("spl_object_hash", 1..=1, spl_object_hash),
    builtin("spl_object_id", 1..=1, spl_object_id),
    builtin("trigger_error", 1..=2, trigger_error),
    on_variable("uasort", 2..=2, uasort),
    on_variable("uksort", 2..=2, uksort),
    on_variable("usort", 2..=2, usort),
    builtin("var_dump", 1..=MANY, var_dump),
    builtin("var_export", 1..=2, var_export),
];

/// The built-in with this lowercase name.
pub(super) fn find(name: &str) -> Option<u32> {
    BUILTINS
        .binary_search_by_key(&name, |builtin| builtin.name)
        .ok()
        .map(|at| at as u32)
}

impl WordVm<'_> {
    /// A string argument as text, converted as PHP does for a parameter of
    /// a built-in.
    fn string_argument(
        &mut self,
        arguments: &[WordVal],
        at: usize,
        name: &str,
        parameter: &str,
    ) -> Res<String> {
        let value = self.heap.deref(arguments[at]);
        if value.is_string() {
            return Ok(self.text(value));
        }
        let strict = self.strict_types();
        if value.is_null() && !strict {
            self.deprecated(&format!(
                "{name}(): Passing null to parameter #{} (${parameter}) of type string is deprecated",
                at + 1
            ))?;
            return Ok(String::new());
        }
        let converts = match value.is_object() {
            true => {
                let class = self.heap.object(value).class;
                self.classes[class as usize].magic.to_string.is_some()
            }
            false => !value.is_null() && !value.is_array() && !value.is_resource(),
        };
        if strict || !converts {
            return self.wrong_argument(name, at + 1, parameter, "string", value);
        }
        let text = self.to_string_value(value)?;
        let result = self.text(text);
        self.release(text)?;
        Ok(result)
    }

    pub(super) fn wrong_argument<T>(
        &mut self,
        name: &str,
        position: usize,
        parameter: &str,
        wanted: &str,
        given: WordVal,
    ) -> Res<T> {
        let given = match self.heap.deref(given) {
            WordVal::TRUE => "true".to_owned(),
            WordVal::FALSE => "false".to_owned(),
            value => self.type_name(value),
        };
        let message = format!(
            "{name}(): Argument #{position} (${parameter}) must be of type {wanted}, {given} given"
        );
        self.throw_error("TypeError", message)
    }

    fn array_argument(
        &mut self,
        arguments: &[WordVal],
        at: usize,
        name: &str,
        parameter: &str,
    ) -> Res<WordVal> {
        let value = self.heap.deref(arguments[at]);
        if value.is_array() {
            return Ok(value);
        }
        self.wrong_argument(name, at + 1, parameter, "array", value)
    }

    /// The elements of an array as they are now. They stay the array's.
    pub(super) fn elements(&self, array: WordVal) -> Vec<(WordKey, WordVal)> {
        let array = self.heap.array_ref(array);
        array.into_iter().flat_map(WordArray::iter).collect()
    }

    /// Calls back with a value, and releases arguments made for the call.
    fn invalid_callback<T>(&mut self, name: &str, position: usize, callable: WordVal) -> Res<T> {
        let reason = self.not_callable_reason(callable)?;
        let kind = if name == "array_map" || name == "array_filter" {
            " or null"
        } else {
            ""
        };
        let message = format!(
            "{name}(): Argument #{position} ($callback) must be a valid callback{kind}, {reason}"
        );
        self.throw_error("TypeError", message)
    }

    fn check_callback(&mut self, name: &str, position: usize, callable: WordVal) -> Res {
        if self.is_callable(callable)? {
            return Ok(());
        }
        self.invalid_callback(name, position, callable)
    }

    /// Adds an element with a key of another array to a new one.
    fn add_element(&mut self, array: &mut WordArray, key: WordKey, value: WordVal) {
        if let Some(key) = key.owned() {
            self.heap.own(key);
        }
        array.has_refs |= value.is_ref();
        array.insert_new(key, value);
    }

    /// Releases what a function that failed had already built.
    fn abandon<T>(&mut self, array: WordArray, error: super::Unwind) -> Res<T> {
        let array = self.heap.array(array);
        self.drop_quietly(array);
        Err(error)
    }

    /// The class an object is of or a string names, if there is one.
    pub(super) fn class_argument(&mut self, value: WordVal) -> Res<Option<u32>> {
        if value.is_object() {
            return Ok(Some(self.heap.object(value).class));
        }
        if !value.is_string() {
            return Ok(None);
        }
        let name = self.heap.strings.bytes(value).to_vec();
        self.class_named(&name)
    }

    pub(super) fn class_named(&mut self, name: &[u8]) -> Res<Option<u32>> {
        let name = name.to_ascii_lowercase();
        let name = name.strip_prefix(b"\\").unwrap_or(&name);
        let known = self.heap.strings.find_interned(name);
        let class = known.and_then(|name| self.class_names.get(&name).copied());
        if class.is_none() {
            self.refuse_lacking_class_named(name)?;
        }
        Ok(class)
    }

    fn string_value(&mut self, text: &str) -> WordVal {
        self.heap.strings.create(text.as_bytes())
    }
}

fn array_map(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let callback = vm.heap.deref(arguments[0]);
    if !callback.is_null() {
        vm.check_callback("array_map", 1, callback)?;
    }
    let first = vm.array_argument(arguments, 1, "array_map", "array")?;
    if arguments.len() > 2 {
        return array_map_many(vm, callback, &arguments[1..]);
    }
    if callback.is_null() {
        return Ok(vm.heap.own(first));
    }
    let mut mapped = WordArray::with_capacity(vm.heap.array_len(first));
    for (key, value) in vm.elements(first) {
        let value = vm.heap.deref(value);
        match vm.call_value(callback, &[value]) {
            Ok(result) => vm.add_element(&mut mapped, key, result),
            Err(error) => return vm.abandon(mapped, error),
        }
    }
    Ok(vm.heap.array(mapped))
}

/// `array_map($f, $a, $b)`: a list, as long as the longest array.
fn array_map_many(vm: &mut WordVm<'_>, callback: WordVal, arrays: &[WordVal]) -> Res<WordVal> {
    let mut columns = Vec::new();
    for (at, &array) in arrays.iter().enumerate() {
        let array = vm.heap.deref(array);
        if !array.is_array() {
            return vm.wrong_argument("array_map", at + 2, "arrays", "array", array);
        }
        columns.push(vm.elements(array));
    }
    let length = columns.iter().map(Vec::len).max().unwrap_or_default();
    let mut mapped = WordArray::with_capacity(length);
    for at in 0..length {
        let row: Vec<WordVal> = columns
            .iter()
            .map(|column| {
                column
                    .get(at)
                    .map_or(WordVal::NULL, |&(_, value)| vm.heap.deref(value))
            })
            .collect();
        let result = if callback.is_null() {
            let row = row.into_iter().map(|value| vm.heap.own(value)).collect();
            Ok(vm.heap.array(WordArray::list(row)))
        } else {
            vm.call_value(callback, &row)
        };
        match result {
            Ok(result) => {
                mapped.append(result);
            }
            Err(error) => return vm.abandon(mapped, error),
        }
    }
    Ok(vm.heap.array(mapped))
}

fn array_filter(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    /// `ARRAY_FILTER_USE_KEY` and `ARRAY_FILTER_USE_BOTH`.
    const USE_KEY: i64 = 2;
    const USE_BOTH: i64 = 1;

    let array = vm.array_argument(arguments, 0, "array_filter", "array")?;
    let callback = arguments
        .get(1)
        .map_or(WordVal::NULL, |&c| vm.heap.deref(c));
    if !callback.is_null() {
        vm.check_callback("array_filter", 2, callback)?;
    }
    let mode = match arguments.get(2).map(|&mode| vm.heap.deref(mode)) {
        None => 0,
        Some(mode) => match vm.heap.as_int(mode) {
            Some(mode) => mode,
            None => return vm.unsupported("array_filter() with a mode that is no integer"),
        },
    };
    let mut kept = WordArray::default();
    for (key, element) in vm.elements(array) {
        let value = vm.heap.deref(element);
        let keep = if callback.is_null() {
            Ok(vm.is_truthy(value))
        } else {
            let name = vm.key_value(key);
            let result = match mode {
                USE_KEY => vm.call_value(callback, &[name]),
                USE_BOTH => vm.call_value(callback, &[value, name]),
                _ => vm.call_value(callback, &[value]),
            };
            vm.drop_quietly(name);
            result.and_then(|result| {
                let keep = vm.truthy(result);
                vm.drop_quietly(result);
                keep
            })
        };
        match keep {
            Ok(true) => {
                let value = vm.heap.own(value);
                vm.add_element(&mut kept, key, value);
            }
            Ok(false) => {}
            Err(error) => return vm.abandon(kept, error),
        }
    }
    Ok(vm.heap.array(kept))
}

fn array_reduce(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let array = vm.array_argument(arguments, 0, "array_reduce", "array")?;
    let callback = vm.heap.deref(arguments[1]);
    vm.check_callback("array_reduce", 2, callback)?;
    let initial = arguments
        .get(2)
        .map_or(WordVal::NULL, |&value| vm.heap.deref(value));
    let mut carry = vm.heap.own(initial);
    for (_, value) in vm.elements(array) {
        let value = vm.heap.deref(value);
        let result = vm.call_value(callback, &[carry, value]);
        vm.drop_quietly(carry);
        carry = result?;
    }
    Ok(carry)
}

fn array_walk(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let array = vm.array_argument(arguments, 0, "array_walk", "array")?;
    let callback = vm.heap.deref(arguments[1]);
    vm.check_callback("array_walk", 2, callback)?;
    let cell = arguments[0];
    for at in 0..vm.heap.array_ref(array).map_or(0, WordArray::end) {
        let held = vm.heap.deref(cell);
        let Some(current) = vm.heap.array_ref(held) else {
            break;
        };
        if current.at(at).is_undef() {
            continue;
        }
        let key = current.key_at(at);
        let own = vm.heap.separate(held);
        *vm.heap.referent_mut(cell) = own;
        // The callback can take the element by reference.
        let element = vm.bind_cell(super::places::Place::Element(own.handle(), at as u32))?;
        let element = vm.heap.own(element);
        let key = vm.key_value(key);
        let extra = arguments.get(2).copied();
        let mut values = vec![element, key];
        values.extend(extra);
        let result = vm.call_value(callback, &values);
        vm.drop_quietly(key);
        vm.drop_quietly(element);
        let result = result?;
        vm.release(result)?;
    }
    Ok(WordVal::TRUE)
}

fn call_user_func(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let callback = vm.heap.deref(arguments[0]);
    vm.check_callback("call_user_func", 1, callback)?;
    let values: Vec<WordVal> = arguments[1..]
        .iter()
        .map(|&value| vm.heap.deref(value))
        .collect();
    vm.call_value(callback, &values)
}

fn call_user_func_array(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let callback = vm.heap.deref(arguments[0]);
    vm.check_callback("call_user_func_array", 1, callback)?;
    let array = vm.array_argument(arguments, 1, "call_user_func_array", "args")?;
    let elements = vm.elements(array);
    if elements.iter().any(|(key, _)| key.is_string()) {
        return vm.unsupported("named arguments of a dynamic call_user_func_array");
    }
    let values: Vec<WordVal> = elements.into_iter().map(|(_, value)| value).collect();
    vm.call_value(callback, &values)
}

/// Sorts the elements behind a reference with a PHP function.
fn sort_with(
    vm: &mut WordVm<'_>,
    name: &str,
    arguments: &[WordVal],
    by_key: bool,
    keeps_keys: bool,
) -> Res<WordVal> {
    let array = vm.array_argument(arguments, 0, name, "array")?;
    let callback = vm.heap.deref(arguments[1]);
    vm.check_callback(name, 2, callback)?;
    let array = vm.heap.own(array);
    let elements = vm.elements(array);
    let has_refs = vm.heap.array_ref(array).is_some_and(|array| array.has_refs);
    let mut comparison = Comparison {
        name,
        callback,
        by_key,
        warned: false,
        failed: None,
    };
    // The callback sees which pairs are compared, and in which order.
    let order = zend_sort::order(elements.len(), |left, right| {
        Ok(comparison
            .order(vm, elements[left], elements[right])
            .then(left.cmp(&right)))
    });
    let failed = comparison.failed;
    let elements = order.unwrap_or_default().into_iter().map(|at| elements[at]);
    let mut sorted = WordArray::with_capacity(elements.len());
    sorted.has_refs = has_refs;
    for (key, value) in elements {
        let value = vm.heap.own(value);
        if keeps_keys {
            vm.add_element(&mut sorted, key, value);
        } else {
            sorted.append(value);
        }
    }
    let sorted = vm.heap.array(sorted);
    let old = std::mem::replace(vm.heap.referent_mut(arguments[0]), sorted);
    vm.drop_quietly(old);
    vm.release(array)?;
    match failed {
        Some(error) => Err(error),
        None => Ok(WordVal::TRUE),
    }
}

/// The comparisons of one `usort`, `uasort` or `uksort`.
struct Comparison<'a> {
    name: &'a str,
    callback: WordVal,
    by_key: bool,
    /// The warning about a callback that returns a boolean is given once.
    warned: bool,
    /// What ended the sort. The rest of it takes everything as equal.
    failed: Option<Unwind>,
}

impl Comparison<'_> {
    fn order(&mut self, vm: &mut WordVm<'_>, left: Element, right: Element) -> Ordering {
        if self.failed.is_some() {
            return Ordering::Equal;
        }
        self.ask(vm, left, right).unwrap_or_else(|error| {
            self.failed = Some(error);
            Ordering::Equal
        })
    }

    fn ask(&mut self, vm: &mut WordVm<'_>, left: Element, right: Element) -> Res<Ordering> {
        let answer = self.call(vm, left, right)?;
        if answer.is_bool() && !self.warned {
            self.warned = true;
            vm.deprecated(&format!(
                "{}(): Returning bool from comparison function is deprecated, return an integer \
                 less than, equal to, or greater than zero",
                self.name
            ))?;
        }
        if answer == WordVal::FALSE {
            // `$a > $b` says nothing about `$a < $b`: PHP asks again.
            let swapped = self.call(vm, right, left)?;
            return self.sign(vm, swapped).map(Ordering::reverse);
        }
        self.sign(vm, answer)
    }

    fn call(&self, vm: &mut WordVm<'_>, left: Element, right: Element) -> Res<WordVal> {
        let operands = [left, right].map(|(key, value)| match self.by_key {
            true => vm.key_value(key),
            false => vm.heap.own(vm.heap.deref(value)),
        });
        let result = vm.call_value(self.callback, &operands);
        for operand in operands {
            vm.drop_quietly(operand);
        }
        result
    }

    /// The sign of the answer as an integer. The answer is released.
    fn sign(&self, vm: &mut WordVm<'_>, answer: WordVal) -> Res<Ordering> {
        let number = vm.cast(phera_bytecode::CastKind::Int, answer);
        vm.drop_quietly(answer);
        Ok(vm.heap.as_int(number?).unwrap_or_default().cmp(&0))
    }
}

fn usort(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    sort_with(vm, "usort", arguments, false, false)
}

fn uasort(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    sort_with(vm, "uasort", arguments, false, true)
}

fn uksort(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    sort_with(vm, "uksort", arguments, true, true)
}

/// Functions that describe the caller read the frame on top, because a
/// built-in has none.
fn func_get_args(vm: &mut WordVm<'_>, _: &[WordVal]) -> Res<WordVal> {
    if vm.frames.len() == 1 {
        let message = "func_get_args() cannot be called from the global scope";
        return vm.throw_error("Error", message.into());
    }
    let values = vm
        .frame_arguments(vm.frames.len() - 1)
        .into_iter()
        .map(|value| {
            let value = vm.heap.deref(value).or_null();
            vm.heap.own(value)
        })
        .collect();
    Ok(vm.heap.array(WordArray::list(values)))
}

fn func_get_arg(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let position = vm.heap.deref(arguments[0]);
    let Some(position) = vm.heap.as_int(position) else {
        return vm.unsupported("func_get_arg() with this position");
    };
    if position < 0 {
        let message = "func_get_arg(): Argument #1 ($position) must be greater than or equal to 0";
        return vm.throw_error("ValueError", message.into());
    }
    if vm.frames.len() == 1 {
        let message = "func_get_arg() cannot be called from the global scope";
        return vm.throw_error("Error", message.into());
    }
    let passed = vm.frame_arguments(vm.frames.len() - 1);
    match usize::try_from(position).ok().and_then(|at| passed.get(at)) {
        Some(&value) => {
            let value = vm.heap.deref(value).or_null();
            Ok(vm.heap.own(value))
        }
        None => {
            let message = "func_get_arg(): Argument #1 ($position) must be less than the number \
                           of the arguments passed to the currently executed function";
            vm.throw_error("ValueError", message.into())
        }
    }
}

fn func_num_args(vm: &mut WordVm<'_>, _: &[WordVal]) -> Res<WordVal> {
    if vm.frames.len() == 1 {
        let message = "func_num_args() must be called from a function context";
        return vm.throw_error("Error", message.into());
    }
    Ok(WordVal::small(vm.frame().argc.into()))
}

fn get_called_class(vm: &mut WordVm<'_>, _: &[WordVal]) -> Res<WordVal> {
    match vm.frame().called_class {
        NONE => {
            let message = "get_called_class() must be called from within a class".into();
            vm.throw_error("Error", message)
        }
        class => Ok(vm.classes[class as usize].name),
    }
}

fn function_exists(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let name = vm.string_argument(arguments, 0, "function_exists", "function")?;
    let lower = name
        .strip_prefix('\\')
        .unwrap_or(&name)
        .to_ascii_lowercase();
    let found = vm.named_function(&lower).is_some()
        || crate::intrinsics::Intrinsic::resolve_folded(&lower).is_some();
    Ok(WordVal::bool(found))
}

fn is_callable(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if arguments.len() > 1 {
        return vm.unsupported("is_callable() with more than a value");
    }
    vm.is_callable(value).map(WordVal::bool)
}

fn is_countable(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let countable =
        value.is_object() && vm.classes[vm.heap.object(value).class as usize].is(is::COUNTABLE);
    Ok(WordVal::bool(value.is_array() || countable))
}

fn is_iterable(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let traversable = value.is_object()
        && vm.classes[vm.heap.object(value).class as usize].is(is::ITERATOR | is::AGGREGATE);
    Ok(WordVal::bool(value.is_array() || traversable))
}

fn count(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    count_as(vm, "count", arguments)
}

fn sizeof(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    count_as(vm, "sizeof", arguments)
}

/// `count` under the name messages are to use.
pub(super) fn count_as(vm: &mut WordVm<'_>, function: &str, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let mode = match arguments.get(1).map(|&mode| vm.heap.deref(mode)) {
        None | Some(WordVal::FALSE) => Some(0),
        Some(WordVal::TRUE) => Some(1),
        Some(mode) => vm.heap.as_int(mode),
    };
    if !matches!(mode, Some(0 | 1)) {
        let message = format!(
            "{function}(): Argument #2 ($mode) must be either COUNT_NORMAL or COUNT_RECURSIVE"
        );
        return vm.throw_error("ValueError", message);
    }
    let recursive = mode == Some(1);
    if value.is_array() {
        return match count_elements(vm, value, recursive, 0) {
            Some(total) => Ok(WordVal::small(total)),
            None => vm.unsupported("counting an array nested this deep"),
        };
    }
    if value.is_object() {
        let class = vm.heap.object(value).class;
        let name = vm.heap.strings.intern(b"count");
        let linked = &vm.classes[class as usize];
        if linked.is(is::COUNTABLE)
            && let Some(method) = linked.methods.get(&name).copied()
        {
            let result = vm.call_magic(method, value, &[])?;
            let converted = vm.cast(phera_bytecode::CastKind::Int, result)?;
            vm.release(result)?;
            return Ok(converted);
        }
    }
    vm.wrong_argument(function, 1, "value", "Countable|array", value)
}

/// The elements of an array, and with `recursive` those of the arrays in it.
/// `None` when they are nested too deep, as in an array that holds itself.
fn count_elements(vm: &WordVm<'_>, array: WordVal, recursive: bool, depth: u32) -> Option<i32> {
    let mut total = vm.heap.array_len(array) as i32;
    if !recursive {
        return Some(total);
    }
    if depth > DEEPEST {
        return None;
    }
    for (_, value) in vm.elements(array) {
        let value = vm.heap.deref(value);
        if value.is_array() {
            total += count_elements(vm, value, true, depth + 1)?;
        }
    }
    Some(total)
}

fn get_class(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    if arguments.is_empty() {
        return vm.unsupported("get_class() without an argument");
    }
    let value = vm.heap.deref(arguments[0]);
    if !value.is_object() {
        return vm.wrong_argument("get_class", 1, "object", "object", value);
    }
    let class = vm.heap.object(value).class;
    Ok(vm.classes[class as usize].name)
}

fn get_parent_class(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let class = match arguments.first() {
        Some(&value) => {
            let value = vm.heap.deref(value);
            let class = vm.class_argument(value)?;
            if class.is_none() {
                let message = format!(
                    "get_parent_class(): Argument #1 ($object_or_class) must be an object or a \
                     valid class name, {} given",
                    vm.type_name(value)
                );
                return vm.throw_error("TypeError", message);
            }
            class
        }
        None => Some(vm.scope()).filter(|&scope| scope != NONE),
    };
    let parent = class.map_or(NONE, |class| vm.classes[class as usize].parent);
    Ok(match parent {
        NONE => WordVal::FALSE,
        parent => vm.classes[parent as usize].name,
    })
}

fn get_object_vars(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if !value.is_object() {
        return vm.wrong_argument("get_object_vars", 1, "object", "object", value);
    }
    vm.refuse_host_object(value, "the properties of an object of an extension")?;
    let visible = vm.visible_properties(value, vm.scope());
    Ok(vm.heap.array(visible))
}

fn get_class_methods(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let Some(class) = vm.class_argument(value)? else {
        let message = "get_class_methods(): Argument #1 ($object_or_class) must be an object or \
                       a valid class name"
            .to_owned();
        return vm.throw_error(
            "TypeError",
            message + &format!(", {} given", vm.type_name(value)),
        );
    };
    let scope = vm.scope();
    let linked = &vm.classes[class as usize];
    let names = linked
        .method_order
        .iter()
        .filter_map(|name| linked.methods.get(name))
        .filter(|method| vm.may_call(method, scope))
        .map(|method| method.name)
        .collect();
    Ok(vm.heap.array(WordArray::list(names)))
}

fn method_exists(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let name = vm
        .string_argument(arguments, 1, "method_exists", "method")?
        .to_ascii_lowercase();
    if !value.is_object() && !value.is_string() {
        return vm.wrong_argument(
            "method_exists",
            1,
            "object_or_class",
            "object|string",
            value,
        );
    }
    let Some(class) = vm.class_argument(value)? else {
        return Ok(WordVal::FALSE);
    };
    let linked = &vm.classes[class as usize];
    if linked.is(is::CLOSURE) && name == "__invoke" {
        return Ok(WordVal::TRUE);
    }
    let known = vm.heap.strings.find_interned(name.as_bytes());
    let found = known.and_then(|name| linked.methods.get(&name));
    // A private method of a parent is one of the object, not of the class.
    let exists = found.is_some_and(|method| {
        value.is_object() || method.visibility != Visibility::Private || method.declaring == class
    });
    if !exists {
        vm.refuse_lacking_method(class)?;
    }
    Ok(WordVal::bool(exists))
}

fn property_exists(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let name = vm.heap.deref(arguments[1]);
    if !value.is_object() && !value.is_string() {
        let wanted = "object|string";
        return vm.wrong_argument("property_exists", 1, "object_or_class", wanted, value);
    }
    let Some(class) = vm.class_argument(value)? else {
        return Ok(WordVal::FALSE);
    };
    let word = vm.interned_name(name);
    let reachable = value.is_object()
        && match vm.find_property(class, name, vm.scope()) {
            Found::Slot(slot) => !vm.heap.object(value).slots[slot as usize].is_undef(),
            _ => false,
        };
    let linked = &vm.classes[class as usize];
    let declared = linked.slots.get(&word).is_some_and(|&slot| {
        let property = &linked.properties[slot as usize];
        property.visibility != Visibility::Private || property.declaring == class
    });
    let dynamic = value.is_object()
        && vm
            .heap
            .object(value)
            .dynamic
            .as_ref()
            .is_some_and(|dynamic| {
                dynamic
                    .find(vm.heap.strings.name_key(name), &vm.heap.strings)
                    .is_some()
            });
    Ok(WordVal::bool(
        declared || reachable || dynamic || linked.statics.contains_key(&word),
    ))
}

fn exists(
    vm: &mut WordVm<'_>,
    arguments: &[WordVal],
    name: &str,
    parameter: &str,
    interface: bool,
) -> Res<WordVal> {
    let written = vm.string_argument(arguments, 0, name, parameter)?;
    let found = vm.class_named(written.as_bytes())?;
    Ok(WordVal::bool(found.is_some_and(|class| {
        vm.classes[class as usize].is(is::INTERFACE) == interface
    })))
}

fn class_exists(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    exists(vm, arguments, "class_exists", "class", false)
}

fn interface_exists(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    exists(vm, arguments, "interface_exists", "interface", true)
}

/// `is_a` and `is_subclass_of`, which differ in what a string and the class
/// itself mean.
fn related(vm: &mut WordVm<'_>, arguments: &[WordVal], proper: bool) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let of = vm.heap.deref(arguments[1]);
    let allows_string = match arguments.get(2) {
        Some(&allow) => vm.is_truthy(vm.heap.deref(allow)),
        None => proper,
    };
    if !value.is_object() && !allows_string {
        return Ok(WordVal::FALSE);
    }
    let (Some(class), Some(of)) = (vm.class_argument(value)?, vm.class_argument(of)?) else {
        return Ok(WordVal::FALSE);
    };
    Ok(WordVal::bool(
        vm.is_subclass(class, of) && !(proper && class == of),
    ))
}

fn is_a(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    related(vm, arguments, false)
}

fn is_subclass_of(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    related(vm, arguments, true)
}

/// `['App\Model' => 'App\Model', ...]`, or `false` for an unknown class.
fn class_list(
    vm: &mut WordVm<'_>,
    arguments: &[WordVal],
    name: &str,
    list: impl FnOnce(&WordVm<'_>, u32) -> Vec<u32>,
) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let Some(class) = vm.class_argument(value)? else {
        let text = vm.text(value);
        // The second argument is whether to try autoloading.
        let loads = match arguments.get(1) {
            Some(&autoload) => vm.truthy(vm.heap.deref(autoload))?,
            None => true,
        };
        let tried = if loads {
            " and could not be loaded"
        } else {
            ""
        };
        let message = format!("{name}(): Class {text} does not exist{tried}");
        vm.warn(&message)?;
        return Ok(WordVal::FALSE);
    };
    let mut names = WordArray::default();
    for class in list(vm, class) {
        let name = vm.classes[class as usize].name;
        names.insert_new(vm.heap.strings.key(name), name);
    }
    Ok(vm.heap.array(names))
}

fn class_parents(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    class_list(vm, arguments, "class_parents", |vm, class| {
        let parent = |class: u32| Some(vm.classes[class as usize].parent).filter(|&p| p != NONE);
        std::iter::successors(parent(class), |&class| parent(class)).collect()
    })
}

fn class_implements(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if let Some(class) = vm.class_argument(value)?
        && vm.classes[class as usize].is(is::PARTIAL)
    {
        return vm.unsupported("the interfaces of this built-in class");
    }
    class_list(vm, arguments, "class_implements", |vm, class| {
        vm.classes[class as usize].interfaces.clone()
    })
}

/// Files with traits are refused, so no class uses one.
fn class_uses(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    class_list(vm, arguments, "class_uses", |_, _| Vec::new())
}

fn spl_object_id(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if !value.is_object() {
        return vm.wrong_argument("spl_object_id", 1, "object", "object", value);
    }
    Ok(WordVal::small(value.handle() as i32 + 1))
}

fn spl_object_hash(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if !value.is_object() {
        return vm.wrong_argument("spl_object_hash", 1, "object", "object", value);
    }
    let hash = format!("{:016x}{:016x}", value.handle() + 1, 0);
    Ok(vm.string_value(&hash))
}

fn iterator_to_array(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let source = vm.heap.deref(arguments[0]);
    let keeps_keys = arguments
        .get(1)
        .is_none_or(|&keep| vm.is_truthy(vm.heap.deref(keep)));
    if !source.is_array() && !source.is_object() {
        let wanted = "Traversable|array";
        return vm.wrong_argument("iterator_to_array", 1, "iterator", wanted, source);
    }
    let gather = if keeps_keys {
        Gather::Pairs
    } else {
        Gather::Values
    };
    let elements = vm.collect(source, gather)?;
    if keeps_keys {
        return vm.array_of_pairs(elements);
    }
    let mut values = Vec::with_capacity(elements.len());
    for (key, value) in elements {
        vm.drop_quietly(key);
        values.push(value);
    }
    Ok(vm.heap.array(WordArray::list(values)))
}

fn iterator_count(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let source = vm.heap.deref(arguments[0]);
    if !source.is_array() && !source.is_object() {
        let wanted = "Traversable|array";
        return vm.wrong_argument("iterator_count", 1, "iterator", wanted, source);
    }
    let elements = vm.collect(source, Gather::Count)?;
    let length = elements.len() as i32;
    for (key, value) in elements {
        vm.drop_quietly(key);
        vm.drop_quietly(value);
    }
    Ok(WordVal::small(length))
}

fn define(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let name = vm.string_argument(arguments, 0, "define", "constant_name")?;
    let value = vm.heap.deref(arguments[1]);
    if name.contains("::") {
        let message = "define(): Argument #1 ($constant_name) cannot be a class constant";
        return vm.throw_error("ValueError", message.into());
    }
    if arguments.len() > 2 {
        return vm.unsupported("define() of a case-insensitive constant");
    }
    let name = vm.heap.strings.intern(name.as_bytes());
    let value = vm.heap.own(value);
    vm.define_constant(name, value).map(WordVal::bool)
}

fn defined(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let name = vm.string_argument(arguments, 0, "defined", "constant_name")?;
    if name.contains("::") {
        return vm.unsupported("defined() of a class constant");
    }
    Ok(WordVal::bool(vm.constant_by_name(&name)?.is_some()))
}

fn constant(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let name = vm.string_argument(arguments, 0, "constant", "name")?;
    let found = match name.split_once("::") {
        Some((class, constant)) => {
            let class = vm.heap.strings.intern(class.as_bytes());
            let class = vm.class_by_name(class)?;
            let constant = vm.heap.strings.intern(constant.as_bytes());
            Some(vm.class_constant(class, constant)?)
        }
        None => vm.constant_by_name(&name)?,
    };
    match found {
        Some(value) => Ok(vm.heap.own(value)),
        None => {
            vm.refuse_omitted_constant(&name)?;
            vm.throw_error("Error", format!("Undefined constant \"{name}\""))
        }
    }
}

fn gettype(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let name = if value.is_object() {
        "object"
    } else {
        match vm.type_name(value).as_str() {
            "null" => "NULL",
            "bool" => "boolean",
            "int" => "integer",
            "float" => "double",
            "string" => "string",
            "array" => "array",
            _ if vm.heap.resource(value).is_some_and(|it| it.is_closed()) => "resource (closed)",
            _ => "resource",
        }
    };
    Ok(vm.heap.strings.intern(name.as_bytes()))
}

fn get_debug_type(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let name = match vm.heap.resource(value) {
        Some(resource) if resource.is_closed() => "resource (closed)".to_owned(),
        Some(resource) => format!("resource ({})", resource.kind),
        None => vm.type_name(value),
    };
    Ok(vm.string_value(&name))
}

fn set_error_handler(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let handler = vm.heap.deref(arguments[0]);
    if !handler.is_null() {
        vm.check_callback("set_error_handler", 1, handler)?;
    }
    if arguments.len() > 1 {
        return vm.unsupported("an error handler for some levels only");
    }
    let before = vm.error_handlers.last().copied().unwrap_or(WordVal::NULL);
    let before = vm.heap.own(before);
    let handler = vm.heap.own(handler);
    vm.error_handlers.push(handler);
    Ok(before)
}

fn restore_error_handler(vm: &mut WordVm<'_>, _: &[WordVal]) -> Res<WordVal> {
    if let Some(handler) = vm.error_handlers.pop() {
        vm.release(handler)?;
    }
    Ok(WordVal::TRUE)
}

fn trigger_error(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    /// `E_USER_WARNING`, `E_USER_NOTICE` and `E_USER_DEPRECATED`.
    const WARNING: i64 = 512;
    const NOTICE: i64 = 1024;
    const DEPRECATED: i64 = 16384;

    let message = vm.string_argument(arguments, 0, "trigger_error", "message")?;
    let level = match arguments.get(1) {
        Some(&level) => vm.heap.as_int(vm.heap.deref(level)),
        None => Some(NOTICE),
    };
    let severity = match level {
        Some(WARNING) => Severity::UserWarning,
        Some(NOTICE) => Severity::UserNotice,
        Some(DEPRECATED) => Severity::UserDeprecated,
        _ => return vm.unsupported("trigger_error with this level"),
    };
    vm.diagnose(severity, &message)?;
    Ok(WordVal::TRUE)
}

fn debug_backtrace(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    /// `DEBUG_BACKTRACE_PROVIDE_OBJECT` and `DEBUG_BACKTRACE_IGNORE_ARGS`.
    const OBJECTS: i64 = 1;
    const NO_ARGUMENTS: i64 = 2;

    let number = |vm: &WordVm<'_>, at: usize| arguments.get(at).and_then(|&v| vm.heap.as_int(v));
    let options = number(vm, 0).unwrap_or(OBJECTS);
    let limit = number(vm, 1).unwrap_or_default().max(0) as usize;
    // The call of this function itself is not part of the answer.
    let own = vm.native_calls.pop();
    let trace = vm.backtrace(options & OBJECTS != 0, options & NO_ARGUMENTS == 0, limit);
    vm.native_calls.extend(own);
    Ok(trace)
}

/// Cycles are freed at the end of the request, so there is nothing to count.
fn gc_collect_cycles(vm: &mut WordVm<'_>, _: &[WordVal]) -> Res<WordVal> {
    vm.unsupported("gc_collect_cycles")
}

fn var_dump(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    for &value in arguments {
        let value = vm.heap.deref(value);
        vm.var_dump(value)?;
    }
    Ok(WordVal::NULL)
}

/// Prints a text, or returns it when the second argument asks for that.
fn shown(
    vm: &mut WordVm<'_>,
    arguments: &[WordVal],
    text: &[u8],
    printed: WordVal,
) -> Res<WordVal> {
    if arguments
        .get(1)
        .is_some_and(|&returns| vm.is_truthy(vm.heap.deref(returns)))
    {
        return Ok(vm.heap.strings.create(text));
    }
    vm.output.extend_from_slice(text);
    Ok(printed)
}

fn print_r(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let text = vm.print_r(value)?;
    shown(vm, arguments, &text, WordVal::TRUE)
}

fn var_export(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    let text = vm.var_export(value)?;
    shown(vm, arguments, &text, WordVal::NULL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_is_found_by_its_name() {
        for (at, builtin) in BUILTINS.iter().enumerate() {
            assert_eq!(find(builtin.name), Some(at as u32), "{}", builtin.name);
        }
        assert_eq!(find("no_such_function"), None);
    }
}
