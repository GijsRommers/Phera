//! Methods of the classes PHP itself has: exceptions, `ArrayIterator` and
//! `Closure`.

use phera_bytecode::{TypeMask, Visibility};

use super::array::WordArray;
use super::calls::Callee;
use super::classes::{Method, exception_slot as slot, is};
use super::frameless::{HostCall, HostMethod, HostMethodEntry};
use super::heap::Payload;
use super::places::Place;
use super::val::WordVal;
use super::{Res, WordVm};

/// The methods of `Exception` and `Error`.
const EXCEPTION: &[(&str, HostMethod)] = &[
    ("__construct", exception_construct),
    ("getMessage", |vm, this, _| {
        vm.exception_field(this, slot::MESSAGE)
    }),
    ("getCode", |vm, this, _| {
        vm.exception_field(this, slot::CODE)
    }),
    ("getFile", |vm, this, _| {
        vm.exception_field(this, slot::FILE)
    }),
    ("getLine", |vm, this, _| {
        vm.exception_field(this, slot::LINE)
    }),
    ("getTrace", |vm, this, _| {
        vm.exception_field(this, slot::TRACE)
    }),
    ("getPrevious", |vm, this, _| {
        vm.exception_field(this, slot::PREVIOUS)
    }),
    ("getTraceAsString", |vm, this, _| {
        let trace = vm.heap.object(this).slots[slot::TRACE];
        let text = vm.render_trace(trace);
        Ok(vm.heap.strings.create(text.as_bytes()))
    }),
    ("__toString", |vm, this, _| {
        let text = vm.describe_chain(this);
        let text = vm.heap.strings.create(text.as_bytes());
        // PHP keeps it in the private property `string`.
        vm.heap.own(text);
        vm.store(Place::Slot(this.handle(), slot::STRING as u32), text)?;
        Ok(text)
    }),
];

const ARRAY_ITERATOR: &[(&str, HostMethod)] = &[
    ("__construct", array_iterator_construct),
    ("current", |vm, this, _| {
        let value = vm
            .cursor_entry(this)
            .map_or(WordVal::NULL, |(_, value)| value);
        let value = vm.heap.deref(value);
        Ok(vm.heap.own(value))
    }),
    ("key", |vm, this, _| match vm.cursor_entry(this) {
        Some((key, _)) => Ok(vm.key_value(key)),
        None => Ok(WordVal::NULL),
    }),
    ("next", |vm, this, _| {
        vm.move_cursor(this, |cursor| cursor + 1);
        Ok(WordVal::NULL)
    }),
    ("rewind", |vm, this, _| {
        vm.move_cursor(this, |_| 0);
        Ok(WordVal::NULL)
    }),
    ("valid", |vm, this, _| {
        Ok(WordVal::bool(vm.cursor_entry(this).is_some()))
    }),
    ("count", |vm, this, _| {
        let array = vm.payload_array(this);
        Ok(WordVal::small(vm.heap.array_len(array) as i32))
    }),
    ("offsetExists", |vm, this, arguments| {
        let array = vm.payload_array(this);
        let index = arguments.first().copied().unwrap_or(WordVal::NULL);
        let key = vm.key_of(index)?;
        let found = key
            .zip(vm.heap.array_ref(array))
            .is_some_and(|(key, array)| array.find(key, &vm.heap.strings).is_some());
        Ok(WordVal::bool(found))
    }),
    ("offsetGet", |vm, this, arguments| {
        let array = vm.payload_array(this);
        let index = arguments.first().copied().unwrap_or(WordVal::NULL);
        vm.fetch_dimension(array, index, phera_bytecode::FetchMode::Read)
    }),
    ("offsetSet", array_iterator_set),
    ("offsetUnset", |vm, _, _| {
        vm.unsupported("unset on an ArrayIterator")
    }),
    ("getArrayCopy", |vm, this, _| {
        let array = vm.payload_array(this);
        Ok(vm.heap.own(array))
    }),
];

const CLOSURE: &[(&str, HostMethod)] = &[
    ("bindTo", |vm, this, arguments| match *arguments {
        [receiver] => vm.bind_closure(this, receiver, None),
        [receiver, scope] => vm.bind_closure(this, receiver, Some(scope)),
        _ => vm.unsupported("bindTo() with these arguments"),
    }),
    ("call", |vm, this, arguments| {
        let Some((&receiver, arguments)) = arguments.split_first() else {
            return vm.unsupported("call() without arguments");
        };
        let bound = vm.bind_closure(this, receiver, Some(receiver))?;
        if bound.is_null() {
            return Ok(bound);
        }
        let result = vm.call_value(bound, arguments);
        vm.drop_quietly(bound);
        result
    }),
];

const CLOSURE_STATIC: &[(&str, HostMethod)] = &[
    ("bind", |vm, _, arguments| match *arguments {
        [closure, receiver] => vm.bind_closure(closure, receiver, None),
        [closure, receiver, scope] => vm.bind_closure(closure, receiver, Some(scope)),
        _ => vm.unsupported("Closure::bind() with these arguments"),
    }),
    ("fromCallable", |vm, _, arguments| {
        let &[callable] = arguments else {
            return vm.unsupported("Closure::fromCallable() with these arguments");
        };
        let callable = vm.heap.deref(callable);
        match vm.resolve_callable(callable)? {
            Some(pending) => {
                vm.begin_call(pending);
                vm.call_to_closure()
            }
            None => vm.unsupported("Closure::fromCallable() of something not callable"),
        }
    }),
];

/// What an interface asks of a class.
const CONTRACTS: &[(&str, &[&str])] = &[
    ("Iterator", &["current", "next", "key", "valid", "rewind"]),
    ("IteratorAggregate", &["getIterator"]),
    (
        "ArrayAccess",
        &["offsetExists", "offsetGet", "offsetSet", "offsetUnset"],
    ),
    ("Countable", &["count"]),
    ("Stringable", &["__toString"]),
    ("JsonSerializable", &["jsonSerialize"]),
];

impl WordVm<'_> {
    /// Gives the built-in classes their methods. They were declared before,
    /// so every class that inherits one gets it too.
    pub(super) fn add_native_methods(&mut self) {
        for base in ["Exception", "Error"] {
            self.add_native_table(base, EXCEPTION, false);
        }
        self.add_native_table(
            "ErrorException",
            &[("getSeverity", |vm, this, _| {
                let severity = vm.heap.object(this).slots[slot::PREVIOUS + 1];
                Ok(vm.heap.own(severity))
            })],
            false,
        );
        self.add_native_table("ArrayIterator", ARRAY_ITERATOR, false);
        self.add_native_table("Closure", CLOSURE, false);
        self.add_native_table("Closure", CLOSURE_STATIC, true);
        for (interface, methods) in CONTRACTS {
            let id = self.known_class(interface);
            for name in *methods {
                let name = self.heap.strings.intern(name.as_bytes());
                self.add_method(
                    id,
                    Method {
                        name,
                        callee: Callee::None,
                        visibility: Visibility::Public,
                        is_static: false,
                        is_abstract: true,
                        is_final: false,
                        declaring: id,
                        root: id,
                    },
                );
            }
        }
    }

    /// Adds methods to a class and to every class under it.
    fn add_native_table(
        &mut self,
        class: &str,
        methods: &[(&'static str, HostMethod)],
        is_static: bool,
    ) {
        let base = self.known_class(class);
        for &(name, call) in methods {
            let callee = Callee::Native(self.native_methods.len() as u32);
            self.native_methods.push(HostMethodEntry {
                name,
                call: HostCall::Method(call),
                kernel: None,
                is_static,
            });
            let method = Method {
                name: self.heap.strings.intern(name.as_bytes()),
                callee,
                visibility: Visibility::Public,
                is_static,
                is_abstract: false,
                is_final: matches!(class, "Exception" | "Error")
                    && name != "__construct"
                    && name != "__toString",
                declaring: base,
                root: base,
            };
            for id in base..self.classes.len() as u32 {
                if self.is_subclass(id, base) {
                    self.add_method(id, method);
                }
            }
        }
    }

    /// A copy of a closure with another `$this` and, when given, another
    /// scope: an object's class or a class name.
    fn bind_closure(
        &mut self,
        closure: WordVal,
        receiver: WordVal,
        scope: Option<WordVal>,
    ) -> Res<WordVal> {
        let closure = self.heap.deref(closure);
        let receiver = self.heap.deref(receiver);
        let mut bound = match closure
            .is_object()
            .then(|| &self.heap.object(closure).payload)
        {
            Some(Payload::Closure(bound)) => bound.clone(),
            _ => return self.unsupported("Closure::bind() of something else"),
        };
        if !matches!(bound.callee, Callee::User(_))
            || !(receiver.is_null() || receiver.is_object())
            || receiver.is_object() && bound.is_static
        {
            return self.unsupported("binding this closure");
        }
        match scope.map(|scope| self.heap.deref(scope)) {
            Some(scope) if scope.is_object() => bound.scope = self.heap.object(scope).class,
            Some(scope) if scope.is_string() => {
                let name = self.text(scope);
                if name != "static" {
                    let lower = name.trim_start_matches('\\').to_ascii_lowercase();
                    self.refuse_lacking_class_named(lower.as_bytes())?;
                    let Some(class) = self.class_number(&name) else {
                        self.warn(&format!("Class \"{name}\" not found"))?;
                        return Ok(WordVal::NULL);
                    };
                    bound.scope = class;
                }
            }
            Some(_) => return self.unsupported("this scope of a closure"),
            None => {}
        }
        if let Some(class) = self.classes.get(bound.scope as usize)
            && !class.is(is::USER)
            && scope.is_some()
        {
            let message = format!(
                "Cannot bind closure to scope of internal class {}, this will be an error in PHP 9",
                class.display
            );
            self.warn(&message)?;
            return Ok(WordVal::NULL);
        }
        if !receiver.is_object() && bound.this.is_object() {
            // PHP refuses when the code uses `$this`.
            return self.unsupported("taking `$this` from a closure");
        }
        bound.called_class = match receiver.is_object() {
            true => self.heap.object(receiver).class,
            false => bound.scope,
        };
        bound.this = if receiver.is_object() {
            receiver
        } else {
            WordVal::UNDEF
        };
        self.heap.own(bound.this);
        for &capture in &bound.captures {
            self.heap.own(capture);
        }
        self.create_closure(*bound)
    }

    /// An argument of a built-in method converted to a string or an integer,
    /// or `None` when it cannot be. The caller owns the result.
    fn weak_argument(
        &mut self,
        value: WordVal,
        text: bool,
        convertible: bool,
    ) -> Res<Option<WordVal>> {
        if !convertible {
            return Ok(None);
        }
        let mask = if text {
            TypeMask::STRING
        } else {
            TypeMask::INT
        };
        let value = self.heap.own(value);
        if value.is_array() {
            self.drop_quietly(value);
            return Ok(None);
        }
        match self.coerce_scalar(value, mask)? {
            Ok(converted) => Ok(Some(converted)),
            Err(value) => {
                self.drop_quietly(value);
                Ok(None)
            }
        }
    }

    fn exception_field(&mut self, this: WordVal, field: usize) -> Res<WordVal> {
        let value = self.heap.object(this).slots[field];
        let value = self.heap.deref(value).or_null();
        Ok(self.heap.own(value))
    }

    /// The element an `ArrayIterator` is at.
    fn cursor_entry(&self, this: WordVal) -> Option<(super::WordKey, WordVal)> {
        let array = self.heap.array_ref(self.payload_array(this))?;
        let at = array.cursor as usize;
        (at < array.end()).then(|| (array.key_at(at), array.at(at)))
    }

    /// Moves to a position, past elements that were removed.
    fn move_cursor(&mut self, this: WordVal, to: impl FnOnce(u32) -> u32) {
        let array = self.payload_array(this);
        if !array.is_heap_array() {
            return;
        }
        let own = self.own_payload(this, array);
        let array = &mut self.heap.arrays.data[own.handle() as usize];
        let mut cursor = to(array.cursor);
        while (cursor as usize) < array.end() && array.at(cursor as usize).is_undef() {
            cursor += 1;
        }
        array.cursor = cursor;
    }

    /// The iterator's array as one that nothing else holds: the position is
    /// part of the array.
    fn own_payload(&mut self, this: WordVal, array: WordVal) -> WordVal {
        let own = self.heap.separate(array);
        self.heap.object_mut(this).payload = Payload::Array(own);
        own
    }
}

/// `new Exception($message, $code, $previous)`. Arguments that are not given
/// leave the class's own defaults.
fn exception_construct(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let class = vm.heap.object(this).class;
    let error_exception = vm.known_class("ErrorException");
    let has_severity = vm.is_subclass(class, error_exception);
    let order: &[usize] = if has_severity {
        &[
            slot::MESSAGE,
            slot::CODE,
            slot::PREVIOUS + 1,
            slot::FILE,
            slot::LINE,
            slot::PREVIOUS,
        ]
    } else {
        &[slot::MESSAGE, slot::CODE, slot::PREVIOUS]
    };
    // The messages name the class whose constructor this is.
    let owner = if has_severity {
        "ErrorException"
    } else if vm.is_subclass(class, vm.known_class("Exception")) {
        "Exception"
    } else {
        "Error"
    };
    if arguments.len() > order.len() {
        let message = format!(
            "{owner}::__construct() expects at most {} arguments, {} given",
            order.len(),
            arguments.len()
        );
        return vm.throw_error("ArgumentCountError", message);
    }
    for (at, (&field, &value)) in order.iter().zip(arguments).enumerate() {
        let value = vm.heap.deref(value);
        let nullable = !matches!(field, slot::MESSAGE | slot::CODE);
        if value.is_undef() || value.is_null() && nullable {
            continue;
        }
        let fits = match field {
            slot::MESSAGE | slot::FILE => value.is_string(),
            slot::PREVIOUS => vm.is_throwable(value),
            _ => value.is_int(),
        };
        let value = if fits {
            vm.heap.own(value)
        } else {
            let (name, wanted) = match field {
                slot::MESSAGE => ("message", "string"),
                slot::CODE => ("code", "int"),
                slot::PREVIOUS => ("previous", "?Throwable"),
                _ => return vm.unsupported("these arguments of ErrorException"),
            };
            let position = at + 1;
            let strict = vm.strict_types();
            if value.is_null() && !strict {
                let message = format!(
                    "{owner}::__construct(): Passing null to parameter #{position} (${name}) of \
                     type {wanted} is deprecated"
                );
                vm.deprecated(&message)?;
                continue;
            }
            let convertible = !strict && matches!(field, slot::MESSAGE | slot::CODE);
            match vm.weak_argument(value, field == slot::MESSAGE, convertible)? {
                Some(value) => value,
                None => {
                    let message = format!(
                        "{owner}::__construct(): Argument #{position} (${name}) must be of type \
                         {wanted}, {} given",
                        vm.type_name(value)
                    );
                    return vm.throw_error("TypeError", message);
                }
            }
        };
        vm.store(Place::Slot(this.handle(), field as u32), value)?;
    }
    Ok(WordVal::NULL)
}

fn array_iterator_construct(
    vm: &mut WordVm<'_>,
    this: WordVal,
    arguments: &[WordVal],
) -> Res<WordVal> {
    let source = arguments
        .first()
        .map_or(WordVal::EMPTY_ARR, |&value| vm.heap.deref(value));
    if !source.is_array() {
        return vm.unsupported("an ArrayIterator over an object");
    }
    let array = vm.heap.copy_array(source);
    let array = vm.heap.array(array);
    vm.heap.object_mut(this).payload = Payload::Array(array);
    vm.move_cursor(this, |_| 0);
    Ok(WordVal::NULL)
}

fn array_iterator_set(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let &[index, value] = arguments else {
        return vm.unsupported("offsetSet with these arguments");
    };
    let array = vm.payload_array(this);
    let own = vm.own_payload(this, array);
    let value = vm.heap.own(vm.heap.deref(value));
    let index = vm.heap.deref(index);
    let target = own.handle() as usize;
    if index.is_null() {
        vm.heap.arrays.data[target].append(value);
        return Ok(WordVal::NULL);
    }
    let Some(key) = vm.key_of(index)? else {
        return vm.unsupported("this key of an ArrayIterator");
    };
    let array: &mut WordArray = &mut vm.heap.arrays.data[target];
    match array.find(key, &vm.heap.strings) {
        Some(at) => {
            let old = std::mem::replace(array.at_mut(at), value);
            vm.release(old)?;
        }
        None => {
            array.insert_new(key, value);
            if let Some(key) = key.owned() {
                vm.heap.own(key);
            }
        }
    }
    Ok(WordVal::NULL)
}
