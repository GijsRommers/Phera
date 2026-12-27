//! A small PHP machine that hosts AOT 2.0 code: the mock [`Aot2Runtime`].
//!
//! It exists to check the generator's bookkeeping, so it is strict where a
//! real runtime is fast. Every counted value is a cell with an exact count,
//! a released cell is gone, and reading an empty register is a panic. With
//! [`Plan::refuse`] any single helper call can be made to decline, which
//! sends the body to the interpreter from that very instruction.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::{BinaryOp, CastKind, CompiledUnit, Function, TypeId, TypeMask, UnaryOp};
use phera_native_gen::aot2::abi::*;

use crate::classes::{self, CODE, Class, LINE, MESSAGE, TRACE};
use crate::interpreter::{Frame, Start};
use crate::program::Program;
use crate::values::{Heap, Key, Table};

/// An exception is pending in [`Machine::exception`].
#[derive(Debug)]
pub struct Thrown;

pub type Run<T> = Result<T, Thrown>;

pub type Entry<'p> = fn(&mut Machine<'p>, u32, &[Aot2Val]) -> Aot2Exit;

/// How a run treats compiled code.
#[derive(Debug, Clone, Copy, Default)]
pub struct Plan {
    /// The helper call with this number declines.
    pub refuse: Option<u64>,
    /// A callee that is not compiled does not run inside a slow call: its
    /// frame waits for the interpreter and the caller's is rebuilt behind it.
    pub suspend: bool,
}

/// What a method name on an object, or a static call, leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    Body {
        function: u32,
        this: u32,
    },
    Native(String),
    /// A method of the built-in throwables.
    Throwable(String),
    /// `__call` with the name that was asked for.
    Magic {
        function: u32,
        name: String,
    },
    /// A class without a constructor.
    Nothing,
}

pub struct Machine<'p> {
    pub unit: &'p CompiledUnit,
    pub heap: Heap,
    pub classes: Vec<Class>,
    /// The class each function belongs to, by dense function number.
    pub scopes: Vec<Option<u32>>,
    pub constants: Vec<Aot2Val>,
    joined: BTreeMap<(u32, u32), Aot2Val>,
    natives: Vec<String>,
    entries: Vec<Option<Entry<'p>>>,
    defaults: BTreeMap<u32, Vec<Aot2Val>>,
    statics: BTreeMap<(u32, String), Aot2Val>,
    class_constants: BTreeMap<(u32, String), Aot2Val>,
    pub exception: Option<Aot2Val>,
    /// Every activation, the running one last, whoever runs it.
    pub stack: Vec<ShadowFrame>,
    /// Frames on their way to the interpreter, innermost first.
    pub suspended: Vec<Frame>,
    pub output: Vec<u8>,
    plan: Plan,
    /// Helper calls that could have declined.
    pub asked: u64,
    /// Entries into compiled code.
    pub entered: u64,
    /// Completed matches that borrowed both inputs from the caller.
    pub borrowed_matches: u64,
    /// Exits to the interpreter: function, instruction and frame flags.
    pub exits: BTreeSet<(u32, u32, u32)>,
}

impl<'p> Machine<'p> {
    pub fn new(program: &'p Program, registry: &[(u32, Entry<'p>)], plan: Plan) -> Self {
        let unit = program.unit();
        let classes = classes::link(unit, &program.world.program_facts);
        let mut scopes = vec![None; unit.functions.len() + 1];
        for (index, class) in classes.iter().enumerate() {
            let Some(declaration) = class.declaration else {
                continue;
            };
            let methods = unit.classes[declaration].methods.iter();
            for function in methods.map(|method| method.function.index() + 1) {
                scopes[function] = Some(index as u32);
            }
        }
        let mut heap = Heap::new(
            classes
                .iter()
                .map(|class| class.methods.contains_key("__destruct"))
                .collect(),
        );
        let constants = unit.constants.iter().map(|c| heap.constant(c)).collect();
        let mut entries = vec![None; scopes.len()];
        for &(function, entry) in registry {
            entries[function as usize] = Some(entry);
        }
        Self {
            unit,
            heap,
            classes,
            scopes,
            constants,
            joined: BTreeMap::new(),
            natives: program
                .natives
                .iter()
                .map(|native| native.name.clone())
                .collect(),
            entries,
            defaults: BTreeMap::new(),
            statics: BTreeMap::new(),
            class_constants: BTreeMap::new(),
            exception: None,
            stack: Vec::new(),
            suspended: Vec::new(),
            output: Vec::new(),
            plan,
            asked: 0,
            entered: 0,
            borrowed_matches: 0,
            exits: BTreeSet::new(),
        }
    }

    /// Runs the script and releases everything the request held.
    pub fn run_script(&mut self) {
        let exit = self.enter_body(0, NO_THIS, Vec::new(), false);
        match exit {
            Aot2Exit::Return(value) => self.give_up(value),
            Aot2Exit::Exception => {
                let exception = self.exception.take().expect("the uncaught exception");
                let message = self.heap.slots(exception)[MESSAGE];
                panic!(
                    "uncaught: {:?}",
                    self.heap
                        .bytes(message)
                        .map(|text| String::from_utf8_lossy(&text).into_owned())
                );
            }
            Aot2Exit::Deopt { .. } => panic!("the script did not finish"),
        }
        let roots = std::mem::take(&mut self.statics)
            .into_values()
            .chain(std::mem::take(&mut self.class_constants).into_values())
            .chain(std::mem::take(&mut self.defaults).into_values().flatten())
            .chain(std::mem::take(&mut self.joined).into_values())
            .chain(std::mem::take(&mut self.constants));
        for value in roots.collect::<Vec<_>>() {
            self.give_up(value);
        }
        assert!(self.stack.is_empty(), "frames left: {:?}", self.stack);
        assert!(self.suspended.is_empty(), "suspended frames left");
        assert!(self.exception.is_none(), "an exception is still pending");
    }

    pub fn function(&self, function: u32) -> &'p Function {
        match function {
            0 => &self.unit.main,
            index => &self.unit.functions[index as usize - 1],
        }
    }

    fn refuses(&mut self) -> bool {
        self.asked += 1;
        self.plan.refuse == Some(self.asked - 1)
    }

    // References.

    pub fn own(&mut self, value: Aot2Val) -> Aot2Val {
        self.heap.own(value)
    }

    /// Gives up one reference, running the destructors that are due.
    pub fn give_up(&mut self, value: Aot2Val) {
        if !value.is_rc() {
            return;
        }
        if self.heap.count(value) > 1 {
            return self.heap.decrement(value);
        }
        if self.heap.destructs(value) {
            self.heap.finish(value);
            let class = self.heap.class(value).expect("an object");
            let function = self.classes[class as usize].methods["__destruct"].function;
            let pending = self.exception.take();
            let exit = self.enter_body(function, value.handle(), Vec::new(), false);
            assert_eq!(
                exit,
                Aot2Exit::Return(Aot2Val::NULL),
                "a destructor returns"
            );
            self.exception = pending;
            return self.give_up(value);
        }
        for child in self.heap.dismantle(value) {
            self.give_up(child);
        }
    }

    fn give_up_taken(&mut self, args: &[Aot2Val], take: u32) {
        for (index, &arg) in args.iter().enumerate() {
            if take >> index & 1 != 0 {
                self.give_up(arg);
            }
        }
    }

    // Classes.

    pub fn class_named(&self, name: &str) -> Option<u32> {
        let found = |class: &Class| class.name.eq_ignore_ascii_case(name);
        self.classes
            .iter()
            .position(found)
            .map(|index| index as u32)
    }

    /// A class operand of generated code.
    fn operand(&self, class: u32) -> Option<u32> {
        if class & DENSE_CLASS != 0 {
            return Some(class & !DENSE_CLASS);
        }
        self.class_named(&self.unit.symbols[class as usize].name)
    }

    pub fn is_a(&self, value: Aot2Val, class: &str) -> bool {
        self.heap.class(value).is_some_and(|at| {
            let supers = &self.classes[at as usize].supers;
            supers.contains(&class.to_ascii_lowercase())
        })
    }

    fn is_static(&self, function: u32) -> bool {
        self.scopes[function as usize].is_some_and(|class| {
            let methods = &self.classes[class as usize].methods;
            methods
                .values()
                .any(|m| m.function == function && m.is_static)
        })
    }

    pub fn this(&self, this: u32) -> Aot2Val {
        self.heap.object_word(this)
    }

    /// The class `static` means in a frame.
    pub fn called_class(&self, function: u32, this: u32) -> u32 {
        if self.is_static(function) {
            return this;
        }
        self.heap
            .class(Aot2Val::object(this, false))
            .expect("$this is an object")
    }

    pub fn find_method(&self, object: Aot2Val, name: &str) -> Option<Callee> {
        let name = name.to_ascii_lowercase();
        let class = &self.classes[self.heap.class(object)? as usize];
        if let Some(method) = class
            .methods
            .get(&name)
            .filter(|method| !method.is_abstract)
        {
            return Some(Callee::Body {
                function: method.function,
                this: object.handle(),
            });
        }
        if let Some(method) = throwable_method(class, &name) {
            return Some(method);
        }
        let magic = class.methods.get("__call")?;
        Some(Callee::Magic {
            function: magic.function,
            name,
        })
    }

    /// `class::name()` from a frame whose class is known to be related.
    pub fn find_static(&self, class: u32, name: &str, called: u32, this: u32) -> Option<Callee> {
        let name = name.to_ascii_lowercase();
        let found = &self.classes[class as usize];
        match found
            .methods
            .get(&name)
            .filter(|method| !method.is_abstract)
        {
            Some(method) => Some(Callee::Body {
                function: method.function,
                this: if method.is_static { called } else { this },
            }),
            None => throwable_method(found, &name),
        }
    }

    pub fn find_function(&self, symbol: u32) -> Option<Callee> {
        let symbol = &self.unit.symbols[symbol as usize];
        let name = |name: &str| {
            let declared = self.unit.functions.iter().zip(&self.scopes[1..]);
            declared
                .enumerate()
                .find(|(_, (f, scope))| scope.is_none() && f.name.eq_ignore_ascii_case(name))
                .map(|(index, _)| index as u32 + 1)
        };
        for candidate in std::iter::once(&symbol.name).chain(&symbol.fallback) {
            if let Some(function) = name(candidate) {
                return Some(Callee::Body {
                    function,
                    this: NO_THIS,
                });
            }
        }
        let native = symbol.fallback.as_ref().unwrap_or(&symbol.name);
        Some(Callee::Native(native.to_ascii_lowercase()))
    }

    /// A new object with its defaults, its constructor not yet called.
    pub fn allocate(&mut self, class: u32) -> Run<Aot2Val> {
        if !self.defaults.contains_key(&class) {
            let mut values = Vec::new();
            for property in self.classes[class as usize].slots.clone() {
                values.push(match property.default {
                    Some(initializer) => self.initial(initializer)?,
                    None if property.ty.is_some() => Aot2Val::UNDEF,
                    None => Aot2Val::NULL,
                });
            }
            self.defaults.insert(class, values);
        }
        let slots = self.defaults[&class].clone();
        for &value in &slots {
            self.own(value);
        }
        let object = self.heap.object(class, slots);
        if self.classes[class as usize].is_throwable {
            let top = *self.stack.last().expect("a running frame");
            let line = Aot2Val::small(self.line(top) as i32);
            let trace = self.trace();
            let slots = self.heap.slots_mut(object);
            slots[MESSAGE] = Aot2Val(Aot2Val::TAG_INTERNED);
            slots[CODE] = Aot2Val::small(0);
            slots[LINE] = line;
            slots[TRACE] = trace;
            let empty = self.heap.intern(b"");
            self.heap.slots_mut(object)[MESSAGE] = empty;
        }
        Ok(object)
    }

    fn line(&self, frame: ShadowFrame) -> u32 {
        self.function(frame.func_id).lines[frame.resume_pc as usize]
    }

    /// `[['function' => name, 'line' => line of the call], ...]`
    fn trace(&mut self) -> Aot2Val {
        let frames = self.stack.clone();
        let mut entries = Vec::new();
        for pair in frames.windows(2).rev() {
            let name = &self.function(pair[1].func_id).name;
            let name = name.rsplit("::").next().unwrap_or_default().as_bytes();
            let mut table = Table::default();
            *table.entry(Some(Key::Text(b"function".to_vec()))) = self.heap.text(name);
            let line = Aot2Val::small(self.line(pair[0]) as i32);
            *table.entry(Some(Key::Text(b"line".to_vec()))) = line;
            entries.push(self.heap.array(table));
        }
        self.heap.list(entries)
    }

    pub fn raise(&mut self, class: &str, message: &str) -> Thrown {
        let class = self.class_named(class).expect("a built-in class");
        let Ok(object) = self.allocate(class) else {
            return Thrown;
        };
        let message = self.heap.text(message.as_bytes());
        self.heap.slots_mut(object)[MESSAGE] = message;
        assert!(self.exception.replace(object).is_none());
        Thrown
    }

    fn initial(&mut self, initializer: phera_bytecode::Initializer) -> Run<Aot2Val> {
        match initializer {
            phera_bytecode::Initializer::Literal(constant) => Ok(self.literal(constant.index())),
            phera_bytecode::Initializer::Function(function) => {
                self.call(function.index() as u32 + 1, NO_THIS, Vec::new())
            }
        }
    }

    /// The class a static property or constant is declared in, and its
    /// initializer.
    fn declared_in<T>(
        &self,
        class: u32,
        find: impl Fn(&phera_bytecode::ClassDeclaration) -> Option<T>,
    ) -> Option<(u32, T)> {
        let supers = &self.classes[class as usize].supers;
        let mut at = Some(class);
        while let Some(class) = at {
            let declaration = self.classes[class as usize].declaration;
            if let Some(found) = declaration.and_then(|index| find(&self.unit.classes[index])) {
                return Some((class, found));
            }
            at = self.classes[class as usize].parent;
        }
        supers.iter().find_map(|name| {
            let class = self.class_named(name)?;
            let declaration = self.classes[class as usize].declaration?;
            Some((class, find(&self.unit.classes[declaration])?))
        })
    }

    /// The storage of a static property. Borrowed.
    pub fn static_value(&mut self, class: u32, name: &str) -> Run<((u32, String), Aot2Val)> {
        let unit = self.unit;
        let (owner, default) = self
            .declared_in(class, |class| {
                let mut statics = class.properties.iter().filter(|p| p.is_static);
                statics
                    .find(|property| unit.names[property.name.index()] == name)
                    .map(|property| property.default)
            })
            .unwrap_or_else(|| panic!("no static property ${name}"));
        let key = (owner, name.to_owned());
        if !self.statics.contains_key(&key) {
            let value = match default {
                Some(initializer) => self.initial(initializer)?,
                None => Aot2Val::NULL,
            };
            self.statics.insert(key.clone(), value);
        }
        let value = self.statics[&key];
        Ok((key, value))
    }

    /// Replaces a static property; `value` is moved in.
    pub fn set_static(&mut self, key: (u32, String), value: Aot2Val) {
        if let Some(old) = self.statics.insert(key, value) {
            self.give_up(old);
        }
    }

    /// Borrowed.
    pub fn class_constant_value(&mut self, class: u32, name: &str) -> Run<Aot2Val> {
        let unit = self.unit;
        let (owner, function) = self
            .declared_in(class, |class| {
                let mut constants = class.constants.iter();
                constants
                    .find(|constant| unit.names[constant.name.index()] == name)
                    .map(|constant| constant.initializer)
            })
            .unwrap_or_else(|| panic!("no class constant {name}"));
        let key = (owner, name.to_owned());
        if !self.class_constants.contains_key(&key) {
            let value = self.call(function.index() as u32 + 1, NO_THIS, Vec::new())?;
            self.class_constants.insert(key.clone(), value);
        }
        Ok(self.class_constants[&key])
    }

    /// A constant as the interpreter loads it. Its texts are counted, unlike
    /// the ones compiled code gets, so that none goes missing unnoticed.
    pub fn literal(&mut self, constant: usize) -> Aot2Val {
        let value = self.constants[constant];
        self.counted(value)
    }

    fn counted(&mut self, value: Aot2Val) -> Aot2Val {
        if let Some(text) = self.heap.bytes(value) {
            let text = text.to_vec();
            return self.heap.text(&text);
        }
        let Some(table) = self
            .heap
            .table(value)
            .filter(|table| !table.entries.is_empty())
        else {
            return self.own(value);
        };
        let mut copy = table.clone();
        for (_, value) in &mut copy.entries {
            *value = self.counted(*value);
        }
        self.heap.array(copy)
    }

    // Types.

    /// `function` is the one whose signature has the type: where `self` is
    /// its class, and `called` what `static` means.
    fn matches(&self, value: Aot2Val, ty: TypeId, function: u32, called: Option<u32>) -> bool {
        let ty = &self.unit.types[ty.index()];
        let mask = self.heap.type_mask(value);
        if ty.mask.contains(mask)
            || ty.mask.intersects(TypeMask::VOID) && value.is_null()
            || ty.mask.intersects(TypeMask::ITERABLE) && value.is_array()
        {
            return true;
        }
        let is_a = |name: &phera_bytecode::NameId| {
            let scope = self.scopes[function as usize];
            let class = match self.unit.names[name.index()].as_str() {
                "self" => scope,
                "static" => called,
                "parent" => self.classes[scope.expect("in a class") as usize].parent,
                name => return self.is_a(value, name),
            };
            let class = class.expect("a class for a relative name") as usize;
            self.is_a(value, &self.classes[class].name)
        };
        if ty.intersection {
            ty.classes.iter().all(is_a)
        } else {
            ty.classes.iter().any(is_a)
        }
    }

    /// The value as a declared type takes it. Consumes it.
    pub fn coerce(
        &mut self,
        value: Aot2Val,
        ty: Option<TypeId>,
        function: u32,
        called: Option<u32>,
    ) -> Aot2Val {
        let Some(ty) = ty else { return value };
        if self.matches(value, ty, function, called) {
            return value;
        }
        let declared = &self.unit.types[ty.index()];
        match self.heap.int(value) {
            Some(number) if declared.mask.intersects(TypeMask::FLOAT) => {
                self.give_up(value);
                Aot2Val::float(number as f64)
            }
            _ => panic!(
                "{} does not take {}",
                declared.display,
                self.heap.describe(value)
            ),
        }
    }

    // Arrays. `store` and `remove` consume the array and answer the new one.

    /// Whether `array[keys...]` can be replaced without running PHP code.
    fn storable(&self, array: Aot2Val, keys: &[Aot2Val]) -> bool {
        let Some((&key, rest)) = keys.split_first() else {
            return !self.heap.would_destruct(&[array]);
        };
        let key = match self.heap.key(key) {
            None if !key.is_undef() => return false,
            key => key,
        };
        if array.is_unset() {
            return rest
                .iter()
                .all(|&key| key.is_undef() || self.heap.key(key).is_some());
        }
        let Some(table) = self.heap.table(array) else {
            return false;
        };
        let child = key
            .and_then(|key| table.find(&key))
            .map(|at| table.entries[at].1);
        match child {
            Some(child) => self.storable(child, rest),
            None => self.storable(Aot2Val::NULL, rest),
        }
    }

    /// `array[keys...] = value`, all moved. An `UNDEF` key appends.
    pub fn store(&mut self, array: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Val {
        let Some((&key, rest)) = keys.split_first() else {
            self.give_up(array);
            return value;
        };
        let array = if array.is_unset() {
            Aot2Val::EMPTY_ARR
        } else {
            array
        };
        assert!(
            array.is_array(),
            "only arrays have elements here: {array:?}"
        );
        let array = self.heap.separate(array);
        let key = (!key.is_undef()).then(|| self.heap.key(key).expect("an array key"));
        let key = key.unwrap_or(Key::Int(self.heap.table_mut(array).next));
        let table = self.heap.table_mut(array);
        let child = std::mem::replace(table.entry(Some(key.clone())), Aot2Val::NULL);
        let child = self.store(child, rest, value);
        *self.heap.table_mut(array).entry(Some(key)) = child;
        array
    }

    /// `unset(array[keys...])`.
    pub fn remove(&mut self, array: Aot2Val, keys: &[Aot2Val]) -> Aot2Val {
        let Some(table) = self.heap.table(array) else {
            return array;
        };
        let key = self.heap.key(keys[0]).expect("an array key");
        let Some(index) = table.find(&key) else {
            return array;
        };
        let array = self.heap.separate(array);
        if let [_, rest @ ..] = keys
            && !rest.is_empty()
        {
            let table = self.heap.table_mut(array);
            let child = std::mem::replace(&mut table.entries[index].1, Aot2Val::NULL);
            let child = self.remove(child, rest);
            self.heap.table_mut(array).entries[index].1 = child;
            return array;
        }
        let (_, old) = self.heap.table_mut(array).entries.remove(index);
        self.give_up(old);
        array
    }

    /// Whether `unset` finds only arrays on its way and nothing to destruct.
    fn removable(&self, array: Aot2Val, keys: &[Aot2Val]) -> bool {
        let Some((&key, rest)) = keys.split_first() else {
            return !self.heap.would_destruct(&[array]);
        };
        let (Some(key), Some(table)) = (self.heap.key(key), self.heap.table(array)) else {
            return array.is_unset();
        };
        table
            .find(&key)
            .is_none_or(|at| self.removable(table.entries[at].1, rest))
    }

    /// `base[key]`, borrowed. Text offsets are left out: nothing here needs
    /// them.
    pub fn element(&self, base: Aot2Val, key: Aot2Val, mode: u32) -> Option<Aot2Val> {
        const READ: u32 = phera_bytecode::FetchMode::Read as u32;
        const DESTRUCTURE: u32 = phera_bytecode::FetchMode::Destructure as u32;
        let warns = mode == READ || mode == DESTRUCTURE;
        if base.is_unset() {
            return (!warns || mode == DESTRUCTURE && base.is_null()).then_some(Aot2Val::NULL);
        }
        let key = self.heap.key(key)?;
        let table = self.heap.table(base)?;
        match table.find(&key) {
            Some(index) => Some(table.entries[index].1),
            None => (!warns).then_some(Aot2Val::NULL),
        }
    }

    // Properties.

    /// `$object->name`, borrowed; `None` when PHP code or a warning is due.
    pub fn property(&self, object: Aot2Val, name: &str, quiet: bool) -> Option<Aot2Val> {
        if object.is_unset() {
            return quiet.then_some(Aot2Val::NULL);
        }
        let class = &self.classes[self.heap.class(object)? as usize];
        let value = class.slot(name).map(|slot| self.heap.slots(object)[slot]);
        match value {
            Some(value) if !value.is_undef() => Some(value),
            _ => {
                let magic = ["__get", "__isset"]
                    .iter()
                    .any(|&m| class.methods.contains_key(m));
                (quiet && !magic).then_some(Aot2Val::NULL)
            }
        }
    }

    /// Replaces a slot; `value` is moved in.
    pub fn set_slot(&mut self, object: Aot2Val, slot: usize, value: Aot2Val) {
        let old = std::mem::replace(&mut self.heap.slots_mut(object)[slot], value);
        self.give_up(old);
    }

    // Calls.

    /// A call whose arguments are moved in.
    pub fn call(&mut self, function: u32, this: u32, args: Vec<Aot2Val>) -> Run<Aot2Val> {
        match self.enter_body(function, this, args, false) {
            Aot2Exit::Return(value) => Ok(value),
            Aot2Exit::Exception => Err(Thrown),
            Aot2Exit::Deopt { .. } => panic!("a call that may not suspend did"),
        }
    }

    /// Calls what a lookup found. Everything in `args` is moved in. With
    /// `suspend` the callee may be left in [`Self::suspended`].
    pub fn invoke(
        &mut self,
        callee: &Callee,
        receiver: Aot2Val,
        args: Vec<Aot2Val>,
        suspend: bool,
    ) -> Aot2Exit {
        match callee {
            &Callee::Body { function, this } => self.enter_body(function, this, args, suspend),
            Callee::Magic { function, name } => {
                let list = self.heap.list(args);
                let name = self.heap.text(name.as_bytes());
                self.enter_body(*function, receiver.handle(), vec![name, list], suspend)
            }
            Callee::Nothing => {
                for arg in args {
                    self.give_up(arg);
                }
                Aot2Exit::Return(Aot2Val::NULL)
            }
            Callee::Throwable(name) => Aot2Exit::Return(self.throwable(receiver, name, args)),
            Callee::Native(name) => {
                let result = self.native(name, &args);
                let result = result.unwrap_or_else(|| panic!("{name}({args:?}) is not modelled"));
                for arg in args {
                    self.give_up(arg);
                }
                Aot2Exit::Return(result)
            }
        }
    }

    fn enter_body(
        &mut self,
        function: u32,
        this: u32,
        mut args: Vec<Aot2Val>,
        suspend: bool,
    ) -> Aot2Exit {
        let f = self.function(function);
        let called = self.scopes[function as usize]
            .filter(|_| this != NO_THIS)
            .map(|_| self.called_class(function, this));
        if f.parameters
            .last()
            .is_some_and(|parameter| parameter.variadic)
        {
            let fixed = f.parameters.len() - 1;
            let rest = args.split_off(fixed.min(args.len()));
            let rest = rest
                .into_iter()
                .map(|value| self.coerce(value, f.parameters[fixed].ty, function, called))
                .collect();
            args.push(self.heap.list(rest));
        }
        for (parameter, arg) in f.parameters.iter().zip(&mut args) {
            if parameter.by_reference {
                if !arg.is_ref() {
                    *arg = self.heap.reference(*arg);
                }
                let content = self.own(self.heap.within(*arg));
                let content = self.coerce(content, parameter.ty, function, called);
                let old = self.heap.replace_within(*arg, content);
                self.give_up(old);
            } else if !parameter.variadic {
                *arg = self.plain(*arg);
                *arg = self.coerce(*arg, parameter.ty, function, called);
            }
        }
        while args.len() > f.parameters.len() {
            let surplus = args.pop().expect("an argument");
            self.give_up(surplus);
        }
        while let Some(parameter) = f.parameters.get(args.len()) {
            assert!(parameter.has_default, "too few arguments for {}", f.name);
            args.push(Aot2Val::UNDEF);
        }
        if let Some(entry) = self.entries[function as usize] {
            let (depth, base) = (self.stack.len(), self.suspended.len());
            self.entered += 1;
            let exit = entry(self, this, &args);
            assert_eq!(self.stack.len(), depth, "shadow frames of {}", f.name);
            let handed_over = self.suspended.len() - base;
            match exit {
                Aot2Exit::DECLINED => assert_eq!(handed_over, 0, "{} declined", f.name),
                Aot2Exit::Deopt { .. } => {
                    assert!(handed_over > 0, "{} left without a frame", f.name);
                    if suspend {
                        return exit;
                    }
                    let frames = self.suspended.split_off(base);
                    return self.resume(frames);
                }
                _ => {
                    assert_eq!(handed_over, 0, "{} returned", f.name);
                    return exit;
                }
            }
        }
        let frame = Frame::new(f, function, this, args);
        if suspend {
            self.suspended.push(frame);
            return Aot2Exit::Deopt { pc: 0 };
        }
        self.resume(vec![frame])
    }

    fn throwable(&mut self, object: Aot2Val, name: &str, args: Vec<Aot2Val>) -> Aot2Val {
        if name == "__construct" {
            for (slot, value) in [MESSAGE, CODE].into_iter().zip(args) {
                self.set_slot(object, slot, value);
            }
            return Aot2Val::NULL;
        }
        let slot = match name {
            "getmessage" => MESSAGE,
            "getcode" => CODE,
            "getline" => LINE,
            _ => TRACE,
        };
        self.own(self.heap.slots(object)[slot])
    }

    // Built-in functions, with borrowed arguments. `None` where PHP warns or
    // throws.

    pub fn native(&mut self, name: &str, args: &[Aot2Val]) -> Option<Aot2Val> {
        let heap = &mut self.heap;
        Some(match (name, args) {
            ("strlen", &[text]) => Aot2Val::small(heap.bytes(text)?.len() as i32),
            ("count", &[array]) => Aot2Val::small(heap.table(array)?.entries.len() as i32),
            ("abs", &[value]) if value.is_float() => Aot2Val::float(value.as_float().abs()),
            ("abs", &[value]) => {
                let value = heap.int(value)?.checked_abs()?;
                heap.integer(value)
            }
            ("str_repeat", &[text, times]) => {
                let times = usize::try_from(heap.int(times)?).ok()?;
                let text = heap.bytes(text)?.repeat(times);
                heap.text(&text)
            }
            ("strtoupper", &[text]) => {
                let text = heap.bytes(text)?.to_ascii_uppercase();
                heap.text(&text)
            }
            ("str_starts_with", &[text, prefix]) => {
                Aot2Val::bool(heap.bytes(text)?.starts_with(&heap.bytes(prefix)?))
            }
            ("implode", &[glue, list]) => {
                let glue = heap.bytes(glue)?;
                let parts: Option<Vec<_>> = heap
                    .table(list)?
                    .entries
                    .iter()
                    .map(|&(_, value)| heap.to_text(value))
                    .collect();
                let text = parts?.join(&*glue);
                heap.text(&text)
            }
            ("max\0two", &[a, b]) => {
                let less = heap.binary(BinaryOp::Less, a, b)?.is_true();
                heap.own(if less { b } else { a })
            }
            ("sprintf", &[format, float, a, b]) if *heap.bytes(format)? == *b"%.2f|%d|%d" => {
                let (a, b) = (heap.int(a)?, heap.int(b)?);
                heap.text(format!("{:.2}|{a}|{b}", float.as_float()).as_bytes())
            }
            _ => return None,
        })
    }

    /// `preg_match($pattern, $subject, $matches)`: the answer and the matches.
    pub fn preg_match(&mut self, pattern: Aot2Val, subject: Aot2Val) -> (Aot2Val, Aot2Val) {
        let pattern = self.heap.bytes(pattern).expect("a pattern");
        let inner = std::str::from_utf8(&pattern[1..pattern.len() - 1]).expect("UTF-8");
        let regex = regex::bytes::Regex::new(inner).expect("a pattern both engines know");
        let subject = self.heap.bytes(subject).expect("a text").to_vec();
        let Some(found) = regex.captures(&subject) else {
            return (Aot2Val::small(0), Aot2Val::EMPTY_ARR);
        };
        let groups: Vec<&[u8]> = found
            .iter()
            .flatten()
            .map(|group| group.as_bytes())
            .collect();
        let groups = groups
            .into_iter()
            .map(|group| self.heap.text(group))
            .collect();
        (Aot2Val::small(1), self.heap.list(groups))
    }

    fn frameless(&mut self, native: u32, args: &[Aot2Val], take: u32) -> Aot2Res {
        let taken: Vec<Aot2Val> = args
            .iter()
            .enumerate()
            .filter(|(index, _)| take >> index & 1 != 0)
            .map(|(_, &arg)| arg)
            .collect();
        if self.refuses() || self.heap.would_destruct(&taken) {
            return Aot2Res::DECLINED;
        }
        let name = self.natives[native as usize].clone();
        let Some(result) = self.native(&name, args) else {
            return Aot2Res::DECLINED;
        };
        self.give_up_taken(args, take);
        Aot2Res::new(result)
    }

    /// The parameters by reference, a bit for each.
    pub fn references_of(&self, callee: &Callee) -> u64 {
        let &Callee::Body { function, .. } = callee else {
            return 0;
        };
        let parameters = self.function(function).parameters.iter().enumerate();
        parameters.fold(0, |bits, (index, parameter)| {
            bits | u64::from(parameter.by_reference) << index
        })
    }

    /// The value in a reference, for a parameter that wants no more.
    pub fn plain(&mut self, value: Aot2Val) -> Aot2Val {
        if !value.is_ref() {
            return value;
        }
        let content = self.own(self.heap.within(value));
        self.give_up(value);
        content
    }

    /// A slow call from compiled code, its lookup done.
    fn slow(
        &mut self,
        callee: Option<Callee>,
        receiver: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let refuses = self.refuses();
        let Some(callee) = callee.filter(|_| !refuses) else {
            return Aot2Exit::DECLINED;
        };
        if callee == Callee::Native("preg_match".to_owned()) {
            return Aot2Exit::DECLINED;
        }
        let referenced = self.references_of(&callee);
        for (index, arg) in args.iter().enumerate() {
            if referenced >> index & 1 != 0 && !arg.is_ref() {
                return Aot2Exit::DECLINED;
            }
        }
        let mut given = Vec::with_capacity(args.len());
        for (index, &arg) in args.iter().enumerate() {
            let moved = take >> index & 1 != 0;
            given.push(if moved { arg } else { self.own(arg) });
        }
        self.invoke(&callee, receiver, given, self.plan.suspend)
    }

    fn answer(&mut self, value: Option<Aot2Val>) -> Aot2Res {
        value.map_or(Aot2Res::DECLINED, Aot2Res::new)
    }

    fn name(&self, name: u32) -> &'p str {
        &self.unit.names[name as usize]
    }
}

fn throwable_method(class: &Class, name: &str) -> Option<Callee> {
    let known = [
        "__construct",
        "getmessage",
        "getcode",
        "getline",
        "gettrace",
    ];
    (class.is_throwable && known.contains(&name)).then(|| Callee::Throwable(name.to_owned()))
}

fn quiet(mode: u32) -> bool {
    mode != phera_bytecode::FetchMode::Read as u32
        && mode != phera_bytecode::FetchMode::Destructure as u32
}

pub const BINARY: [BinaryOp; 23] = {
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

/// Every leaving body takes its callers along, as a runtime may always do.
impl Aot2Finish for Machine<'_> {}

impl Aot2Runtime for Machine<'_> {
    fn inc_ref(&mut self, value: Aot2Val) {
        self.heap.own(value);
    }
    fn dec_ref(&mut self, value: Aot2Val) -> bool {
        let last = self.heap.count(value) == 1 && (value.is_object() || value.is_array());
        if last && self.refuses() || self.heap.would_destruct(&[value]) {
            return false;
        }
        self.give_up(value);
        true
    }
    fn release_rc_mask(&mut self, regs: &[Aot2Val], rc_mask: SlotMask) -> bool {
        let owned = regs
            .iter()
            .enumerate()
            .filter(|(index, _)| rc_mask.has(*index));
        let owned: Vec<Aot2Val> = owned.map(|(_, &value)| value).collect();
        if self.refuses() || self.heap.would_destruct(&owned) {
            return false;
        }
        for value in owned {
            self.give_up(value);
        }
        true
    }
    fn box_wide_int(&mut self, value: i64) -> Aot2Val {
        self.heap.integer(value)
    }
    fn wide_int(&mut self, value: Aot2Val) -> i64 {
        self.heap.int(value).expect("an integer")
    }
    fn take_wide_int(&mut self, value: Aot2Val) -> i64 {
        let number = self.heap.int(value).expect("an integer");
        self.give_up(value);
        number
    }

    fn type_mask(&mut self, value: Aot2Val) -> u32 {
        self.heap.type_mask(value).0.into()
    }
    fn class_of(&mut self, value: Aot2Val) -> u32 {
        let program = self.heap.class(value).filter(|&class| {
            let class = &self.classes[class as usize];
            class.declaration.is_some()
        });
        program.unwrap_or(NO_CLASS)
    }
    fn instance_of(&mut self, value: Aot2Val, class: u32) -> bool {
        let Some(class) = self.operand(class) else {
            return false;
        };
        let name = self.classes[class as usize].name.clone();
        self.is_a(value, &name)
    }
    fn instance_of_value(&mut self, _value: Aot2Val, _class: Aot2Val) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn type_matches(&mut self, value: Aot2Val, type_id: u32) -> bool {
        // Function 0 has no class, so a relative name is a panic.
        self.matches(value, TypeId(type_id), 0, None)
    }

    fn constant(&mut self, constant: u32) -> Aot2Val {
        self.heap.own(self.constants[constant as usize])
    }
    fn collect(&mut self, args: &[Aot2Val], take: u32) -> Aot2Val {
        let mut array = Aot2Val::EMPTY_ARR;
        for (index, &arg) in args.iter().enumerate() {
            let value = match take >> index & 1 {
                0 => self.own(arg),
                _ => arg,
            };
            array = self.store(array, &[Aot2Val::UNDEF], value);
        }
        array
    }
    fn assertions_off(&mut self) -> bool {
        false
    }
    fn named_constant(&mut self, _symbol: u32) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn class_constant(&mut self, class: u32, name: u32, _func: u32) -> Aot2Res {
        let (true, Some(class)) = (!self.refuses(), self.operand(class)) else {
            return Aot2Res::DECLINED;
        };
        match self.class_constant_value(class, self.name(name)) {
            Ok(value) => Aot2Res::new(self.heap.own(value)),
            Err(Thrown) => panic!("a class constant threw"),
        }
    }
    fn class_constant_of(&mut self, _class: Aot2Val, _name: u32, _func: u32) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn key_exists(&mut self, _array: Aot2Val, _key: Aot2Val) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn in_literal(&mut self, _haystack: Aot2Val, _needle: Aot2Val, _strict: bool) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn static_variable(&mut self, _func: u32, _variable: u32) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn joined(&mut self, func: u32, pc: u32) -> Aot2Val {
        let known = self.joined.get(&(func, pc));
        known.copied().unwrap_or(Aot2Val::UNDEF)
    }
    fn join(&mut self, func: u32, pc: u32, text: Aot2Val) -> Aot2Val {
        assert!(self.joined.insert((func, pc), text).is_none());
        text
    }
    fn symbol_name(&mut self, symbol: u32) -> Aot2Val {
        let name = &self.unit.symbols[symbol as usize].name;
        self.heap.intern(name.as_bytes())
    }
    fn class_name(&mut self, class: u32) -> Aot2Val {
        let class = self.operand(class).expect("a linked class");
        let name = self.classes[class as usize].name.clone();
        self.heap.text(name.as_bytes())
    }
    fn this_value(&mut self, this: u32) -> Aot2Val {
        self.this(this)
    }

    fn read_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res {
        let value = self.peek_prop_slot(this, slot);
        if !value.declined() {
            self.heap.own(value.val());
        }
        value
    }
    fn peek_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res {
        let object = self.this(this);
        let value = self.heap.slots(object)[slot as usize];
        if self.refuses() || value.is_undef() {
            return Aot2Res::DECLINED;
        }
        Aot2Res::new(value)
    }
    fn write_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool {
        let object = self.this(this);
        let old = self.heap.slots(object)[slot as usize];
        if self.refuses() || self.heap.would_destruct(&[old]) {
            return false;
        }
        let class = self.heap.class(object).expect("an object");
        if let Some(ty) = self.classes[class as usize].slots[slot as usize].ty {
            assert!(self.matches(value, ty, 0, None), "{value:?} in slot {slot}");
        }
        let value = self.own(value);
        self.set_slot(object, slot as usize, value);
        true
    }
    fn change_prop_slot(
        &mut self,
        _symbol: u32,
        _this: u32,
        _slot: u32,
        _args: &[Aot2Val],
        _take: u32,
    ) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn append_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool {
        let object = self.this(this);
        let old = self.heap.slots(object)[slot as usize];
        if self.refuses() || !old.is_string() {
            return false;
        }
        let Some(text) = self.heap.binary(BinaryOp::Concat, old, value) else {
            return false;
        };
        self.set_slot(object, slot as usize, text);
        true
    }
    fn write_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val], value: Aot2Val) -> bool {
        let object = self.this(this);
        let array = self.heap.slots(object)[slot as usize];
        if self.refuses() || !array.is_array() || !self.storable(array, keys) {
            return false;
        }
        let value = self.own(value);
        self.heap.slots_mut(object)[slot as usize] = Aot2Val::NULL;
        let array = self.store(array, keys, value);
        self.heap.slots_mut(object)[slot as usize] = array;
        true
    }
    fn unset_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val]) -> bool {
        let object = self.this(this);
        let array = self.heap.slots(object)[slot as usize];
        if self.refuses() || !self.removable(array, keys) {
            return false;
        }
        self.heap.slots_mut(object)[slot as usize] = Aot2Val::NULL;
        let array = self.remove(array, keys);
        self.heap.slots_mut(object)[slot as usize] = array;
        true
    }

    fn peek_prop(&mut self, object: Aot2Val, name: u32, mode: u32, _func: u32) -> Aot2Res {
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = self.property(object, self.name(name), quiet(mode));
        self.answer(value)
    }
    fn write_prop(&mut self, object: Aot2Val, name: u32, value: Aot2Val, _func: u32) -> bool {
        if self.refuses() || !object.is_object() {
            return false;
        }
        let class = &self.classes[self.heap.class(object).expect("an object") as usize];
        let Some(slot) = class.slot(self.name(name)) else {
            return false;
        };
        let property = &class.slots[slot];
        let old = self.heap.slots(object)[slot];
        if property
            .ty
            .is_some_and(|ty| !self.matches(value, ty, 0, None))
            || property.readonly && !old.is_undef()
            || self.heap.would_destruct(&[old])
        {
            return false;
        }
        let value = self.own(value);
        self.set_slot(object, slot, value);
        true
    }
    fn static_prop(&mut self, class: u32, name: u32, _func: u32) -> Aot2Res {
        let (true, Some(class)) = (!self.refuses(), self.operand(class)) else {
            return Aot2Res::DECLINED;
        };
        match self.static_value(class, self.name(name)) {
            Ok((_, value)) => Aot2Res::new(self.heap.own(value)),
            Err(Thrown) => panic!("a static initializer threw"),
        }
    }
    fn peek_static_prop(&mut self, class: u32, name: u32, _func: u32) -> Aot2Res {
        let (true, Some(class)) = (!self.refuses(), self.operand(class)) else {
            return Aot2Res::DECLINED;
        };
        match self.static_value(class, self.name(name)) {
            Ok((_, value)) => Aot2Res::new(value),
            Err(Thrown) => panic!("a static initializer threw"),
        }
    }
    fn peek_prop_of(&mut self, object: Aot2Val, name: Aot2Val, mode: u32, _func: u32) -> Aot2Res {
        let name = self.heap.bytes(name).map(Cow::into_owned);
        let (true, Some(name)) = (!self.refuses(), name) else {
            return Aot2Res::DECLINED;
        };
        let name = String::from_utf8_lossy(&name).into_owned();
        let value = self.property(object, &name, quiet(mode));
        self.answer(value)
    }
    fn write_static_prop(&mut self, class: u32, name: u32, value: Aot2Val, _func: u32) -> bool {
        let (true, Some(class)) = (!self.refuses(), self.operand(class)) else {
            return false;
        };
        let Ok((key, old)) = self.static_value(class, self.name(name)) else {
            panic!("a static initializer threw");
        };
        if self.heap.would_destruct(&[old]) {
            return false;
        }
        let value = self.own(value);
        self.set_static(key, value);
        true
    }

    fn dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res {
        let value = self.peek_dim(base, key, mode);
        if !value.declined() {
            self.heap.own(value.val());
        }
        value
    }
    fn peek_dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res {
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = self.element(base, key, mode);
        self.answer(value)
    }
    fn byte_at(&mut self, text: Aot2Val, index: i64, mode: u32) -> Aot2Res {
        let value = self.peek_dim(text, Aot2Val::small(index as i32), mode);
        if value.declined() || !value.val().is_string() {
            return value;
        }
        let byte = Aot2Val::small_str(&self.heap.bytes(value.val()).unwrap());
        byte.map_or(Aot2Res::DECLINED, Aot2Res::new)
    }
    fn strlen(&mut self, text: Aot2Val) -> i64 {
        self.heap.bytes(text).unwrap().len() as i64
    }
    fn count(&mut self, array: Aot2Val) -> i64 {
        self.heap
            .table(array)
            .map_or(0, |table| table.entries.len() as i64)
    }
    fn make_closure(
        &mut self,
        _function: u32,
        _place: (u32, u32),
        _flags: u32,
        _captures: &[Aot2Val],
    ) -> Aot2Res {
        Aot2Res::DECLINED
    }
    fn new_map(&mut self, _: u32) -> Aot2Val {
        self.heap.array(Table::default())
    }
    fn new_array(&mut self, capacity: u32) -> Aot2Val {
        if capacity == 0 {
            return Aot2Val::EMPTY_ARR;
        }
        self.heap.array(Table::default())
    }
    fn array_push(&mut self, array: Aot2Val, value: Aot2Val) -> Aot2Res {
        self.write_dims(array, &[Aot2Val::UNDEF], value)
    }
    fn array_set(&mut self, array: Aot2Val, key: Aot2Val, value: Aot2Val) -> Aot2Res {
        self.write_dims(array, &[key], value)
    }
    fn array_fill(&mut self, array: Aot2Val, position: usize, value: Aot2Val) -> Aot2Res {
        let value = self.own(value);
        let array = self.heap.separate(array);
        self.heap.table_mut(array).entries[position].1 = value;
        Aot2Res::new(array)
    }
    fn write_dims(&mut self, base: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Res {
        if self.refuses() || !self.storable(base, keys) {
            return Aot2Res::DECLINED;
        }
        let value = self.own(value);
        Aot2Res::new(self.store(base, keys, value))
    }
    fn unset_dims(&mut self, base: Aot2Val, keys: &[Aot2Val]) -> Aot2Res {
        if self.refuses() || !self.removable(base, keys) {
            return Aot2Res::DECLINED;
        }
        Aot2Res::new(self.remove(base, keys))
    }
    fn new_cell(&mut self, value: Aot2Val) -> Aot2Val {
        let value = match value.is_undef() {
            true => Aot2Val::NULL,
            false => value,
        };
        self.heap.reference(value)
    }
    fn load_cell(&mut self, cell: Aot2Val) -> Aot2Val {
        self.own(self.heap.within(cell))
    }
    fn store_cell(&mut self, cell: Aot2Val, value: Aot2Val) {
        let old = self.heap.within(cell);
        assert!(!self.heap.would_destruct(&[old]), "{old:?} is guarded");
        let old = self.heap.replace_within(cell, value);
        self.give_up(old);
    }
    fn guards_cell(&mut self, cell: Aot2Val) -> bool {
        self.refuses() || self.heap.would_destruct(&[self.heap.within(cell)])
    }
    fn write_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> bool {
        let base = self.heap.within(cell);
        if self.refuses() || !base.is_unset() && !base.is_array() || !self.storable(base, keys) {
            return false;
        }
        let value = self.own(value);
        let base = self.heap.replace_within(cell, Aot2Val::NULL);
        let base = self.store(base, keys, value);
        self.heap.replace_within(cell, base);
        true
    }
    fn unset_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val]) -> bool {
        if self.refuses() || !self.removable(self.heap.within(cell), keys) {
            return false;
        }
        let base = self.heap.replace_within(cell, Aot2Val::NULL);
        let base = self.remove(base, keys);
        self.heap.replace_within(cell, base);
        true
    }
    fn append_cell(&mut self, cell: Aot2Val, value: Aot2Val) -> bool {
        let text = self.concat(self.heap.within(cell), value);
        if !text.declined() {
            let old = self.heap.replace_within(cell, text.val());
            self.give_up(old);
        }
        !text.declined()
    }
    fn iter_start(&mut self, subject: Aot2Val) -> Aot2Res {
        if self.refuses() || !subject.is_array() {
            return Aot2Res::DECLINED;
        }
        let array = self.own(subject);
        Aot2Res::new(self.heap.iterator(array))
    }
    fn iter_next(&mut self, iterator: Aot2Val) -> Aot2Val {
        self.heap.advance(iterator).unwrap_or(Aot2Val::UNDEF)
    }
    fn iter_key(&mut self, iterator: Aot2Val) -> Aot2Val {
        self.heap.current_key(iterator)
    }

    fn binary(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res {
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = self.heap.binary(BINARY[op as usize], lhs, rhs);
        self.answer(value)
    }
    fn unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res {
        const OPS: [UnaryOp; 4] = [
            UnaryOp::Plus,
            UnaryOp::Negate,
            UnaryOp::Not,
            UnaryOp::BitwiseNot,
        ];
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = self.heap.unary(OPS[op as usize], value);
        self.answer(value)
    }
    fn cast(&mut self, kind: u32, value: Aot2Val) -> Aot2Res {
        const KINDS: [CastKind; 5] = [
            CastKind::Bool,
            CastKind::Int,
            CastKind::Float,
            CastKind::String,
            CastKind::Array,
        ];
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = KINDS
            .get(kind as usize)
            .and_then(|&kind| self.heap.cast(kind, value));
        self.answer(value)
    }
    fn inc_dec(&mut self, value: Aot2Val, delta: i32) -> Aot2Res {
        if value.is_null() || value.is_bool() {
            return Aot2Res::DECLINED;
        }
        self.binary(BinaryOp::Add as u32, value, Aot2Val::small(delta))
    }
    fn compare(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> u32 {
        let answer = self.binary(op, lhs, rhs);
        if answer.declined() {
            return COMPARE_DECLINED;
        }
        answer.val().is_true().into()
    }
    fn identical(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> bool {
        self.heap.identical(lhs, rhs)
    }
    fn truthy(&mut self, value: Aot2Val) -> bool {
        self.heap.truthy(value)
    }
    fn concat(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res {
        self.binary(BinaryOp::Concat as u32, lhs, rhs)
    }
    fn append(&mut self, target: Aot2Val, value: Aot2Val) -> Aot2Res {
        let result = self.concat(target, value);
        if !result.declined() {
            self.give_up(target);
        }
        result
    }
    fn builtin_unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res {
        if self.refuses() {
            return Aot2Res::DECLINED;
        }
        let value = self.builtin(op, value);
        self.answer(value)
    }

    fn call_frameless_0(&mut self, native: u32) -> Aot2Res {
        self.frameless(native, &[], 0)
    }
    fn call_frameless_1(&mut self, native: u32, a: Aot2Val, take: u32) -> Aot2Res {
        self.frameless(native, &[a], take)
    }
    fn call_frameless_2(&mut self, native: u32, a: Aot2Val, b: Aot2Val, take: u32) -> Aot2Res {
        self.frameless(native, &[a, b], take)
    }
    fn call_frameless_3(
        &mut self,
        native: u32,
        a: Aot2Val,
        b: Aot2Val,
        c: Aot2Val,
        take: u32,
    ) -> Aot2Res {
        self.frameless(native, &[a, b, c], take)
    }

    fn call_method_slow(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let callee = self.find_method(receiver, self.name(name));
        self.slow(callee, receiver, args, take)
    }
    fn call_named_slow(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let name = self
            .heap
            .bytes(name)
            .map(Cow::into_owned)
            .unwrap_or_default();
        let callee = self.find_method(receiver, &String::from_utf8_lossy(&name));
        self.slow(callee, receiver, args, take)
    }
    fn call_function_slow(&mut self, symbol: u32, args: &[Aot2Val], take: u32) -> Aot2Exit {
        let callee = self.find_function(symbol);
        self.slow(callee, Aot2Val::UNDEF, args, take)
    }
    fn call_body_slow(
        &mut self,
        function: u32,
        this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let function = function & !Aot2Site::STATIC_CALLEE;
        self.slow(
            Some(Callee::Body { function, this }),
            Aot2Val::UNDEF,
            args,
            take,
        )
    }
    fn call_static_slow(
        &mut self,
        class: u32,
        method_symbol: u32,
        this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let name = &self.unit.symbols[method_symbol as usize].name;
        let callee = self
            .operand(class)
            .and_then(|class| self.find_static(class, name, class, this));
        let receiver = match callee {
            Some(Callee::Throwable(_)) => self.this(this),
            _ => Aot2Val::UNDEF,
        };
        self.slow(callee, receiver, args, take)
    }
    fn call_value_slow(&mut self, _callee: Aot2Val, _args: &[Aot2Val], _take: u32) -> Aot2Exit {
        Aot2Exit::DECLINED
    }
    fn construct_slow(&mut self, object: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit {
        let callee = self
            .find_method(object, "__construct")
            .unwrap_or(Callee::Nothing);
        let exit = self.slow(Some(callee), object, args, take);
        if exit == Aot2Exit::Exception {
            self.heap.finish(object);
        }
        exit
    }
    fn interpret(&mut self, _: u32, _: usize, _: &[u16], _: &mut [Aot2Val]) -> Aot2Exit {
        // Only the VM has an interpreter: the body leaves.
        Aot2Exit::DECLINED
    }
    fn call_function_refs(
        &mut self,
        symbol: u32,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit {
        assert_eq!(refs, 0b100, "only preg_match takes a reference here");
        assert_eq!(
            self.find_function(symbol),
            Some(Callee::Native("preg_match".to_owned()))
        );
        if self.refuses() {
            return Aot2Exit::DECLINED;
        }
        if take & 0b11 == 0 {
            self.borrowed_matches += 1;
        }
        let (answer, matches) = self.preg_match(args[0], args[1]);
        let old = match args[2].is_ref() {
            true => self.heap.replace_within(args[2], matches),
            false => std::mem::replace(&mut args[2], matches),
        };
        self.give_up(old);
        self.give_up_taken(&args[..2], take);
        if args[2].is_ref() {
            self.give_up_taken(args, take & 0b100);
        }
        Aot2Exit::Return(answer)
    }
    fn can_call_method(&mut self, receiver: Aot2Val, name: u32, _func: u32) -> bool {
        let found = self.find_method(receiver, self.name(name));
        !self.refuses() && found.is_some_and(|it| self.references_of(&it) == 0)
    }
    fn can_call_function(&mut self, symbol: u32) -> bool {
        let found = self.find_function(symbol);
        !self.refuses() && found.is_some_and(|it| self.references_of(&it) == 0)
    }
    fn can_call_static(&mut self, class: u32, _method_symbol: u32, _func: u32) -> bool {
        !self.refuses() && self.operand(class).is_some()
    }
    fn class_loaded(&mut self, class: u32) -> bool {
        !self.refuses() && self.operand(class).is_some()
    }
    fn can_call_value(&mut self, _callee: Aot2Val) -> bool {
        false
    }
    fn is_builtin(&mut self, _symbol: u32) -> bool {
        !self.refuses()
    }
    fn can_call_named(&mut self, receiver: Aot2Val, name: Aot2Val, _func: u32) -> bool {
        let name = self
            .heap
            .bytes(name)
            .map(Cow::into_owned)
            .unwrap_or_default();
        !self.refuses()
            && self
                .find_method(receiver, &String::from_utf8_lossy(&name))
                .is_some_and(|it| self.references_of(&it) == 0)
    }
    fn spread(&mut self, _: Aot2Val, _: &mut [Aot2Val], _: usize) -> Option<usize> {
        // No fixture has a spread argument: its interpreter cannot run one.
        None
    }
    fn clone_object(&mut self, _: Aot2Val) -> Aot2Exit {
        Aot2Exit::DECLINED
    }
    fn instantiate(&mut self, class: u32, _func: u32) -> Aot2Res {
        let (true, Some(class)) = (!self.refuses(), self.operand(class)) else {
            return Aot2Res::DECLINED;
        };
        let Ok(object) = self.allocate(class) else {
            panic!("a property default threw");
        };
        Aot2Res::new(object)
    }
    fn constructor_failed(&mut self, object: Aot2Val) {
        self.heap.finish(object);
    }

    fn push_shadow(&mut self, frame: ShadowFrame, params: ShadowParams<'_>) -> bool {
        if self.refuses() {
            return false;
        }
        for (slot, &raw) in params.regs.iter().enumerate() {
            // A trace reads every parameter: none may have been released.
            if let SlotValue::Boxed(value) = params.reps.read(slot, raw)
                && value.is_rc()
            {
                self.heap.data(value);
            }
        }
        self.stack.push(frame);
        true
    }
    fn pop_shadow(&mut self) {
        self.stack.pop().expect("a shadow frame");
    }
    fn throw(&mut self, value: Aot2Val) -> bool {
        if self.refuses() || !self.is_a(value, "Throwable") {
            return false;
        }
        let value = self.own(value);
        assert!(self.exception.replace(value).is_none());
        true
    }
    fn take_exception(&mut self) -> Aot2Val {
        self.exception.take().expect("a pending exception")
    }
    fn echo(&mut self, value: Aot2Val) -> bool {
        if self.refuses() {
            return false;
        }
        let Some(text) = self.heap.to_text(value) else {
            return false;
        };
        self.output.extend(text);
        true
    }
    fn passes(&mut self, _site: u32) {}
    fn interrupted(&mut self) -> bool {
        self.refuses()
    }
    fn materialize(&mut self, deopt: DeoptFrame<'_>) {
        let shadow = deopt.frame;
        self.exits
            .insert((shadow.func_id, shadow.resume_pc, shadow.flags));
        let f = self.function(shadow.func_id);
        let registers = usize::from(f.registers) + usize::from(f.iterators);
        let mut frame = Frame::new(f, shadow.func_id, shadow.this_handle, Vec::new());
        assert_eq!(
            shadow.flags & ShadowFrame::STATIC_CLASS != 0,
            self.is_static(shadow.func_id)
        );
        frame.pc = shadow.resume_pc as usize;
        let mut waiting = BTreeMap::new();
        for &(register, value) in deopt.regs {
            if register & CELL != 0 {
                if !value.is_undef() {
                    assert!(value.is_ref());
                    let slot = &mut frame.regs[usize::from(register & !CELL)];
                    // The copy that an instruction was reading.
                    let copy = std::mem::replace(slot, value);
                    assert!(copy.is_undef() || copy == self.heap.within(value));
                    self.give_up(copy);
                }
                continue;
            }
            let register = usize::from(register);
            if register < registers {
                if !frame.regs[register].is_ref() {
                    frame.regs[register] = value;
                }
            } else if !value.is_undef() {
                waiting.insert(register, value);
            }
        }
        for call in deopt.pending {
            let mut read = |machine: &mut Self, frame: &mut Frame, place: PendingValue| match place
            {
                PendingValue::None => Aot2Val::UNDEF,
                PendingValue::Copy(register) => machine.own(frame.regs[usize::from(register)]),
                PendingValue::Move(register) => {
                    std::mem::replace(&mut frame.regs[usize::from(register)], Aot2Val::UNDEF)
                }
                PendingValue::Slot(slot) => {
                    waiting.remove(&usize::from(slot)).unwrap_or(Aot2Val::UNDEF)
                }
                PendingValue::Constant(id) => machine.own(machine.constants[id as usize]),
            };
            let receiver = read(self, &mut frame, call.receiver);
            let mut args: Vec<_> = call
                .args
                .iter()
                .map(|&arg| read(self, &mut frame, arg))
                .collect();
            let init = f.instructions[call.init_pc as usize];
            let mut pending = self.prepare(&frame, init, receiver, Vec::new());
            let referenced = self.references_of(&pending.callee);
            for (index, arg) in args.iter_mut().enumerate() {
                if referenced >> index & 1 == 0 {
                    *arg = self.plain(*arg);
                } else {
                    assert!(
                        // Nothing: the call was made, and took it along.
                        arg.is_ref() || arg.is_undef(),
                        "{} calls {:?}, argument {index} is {arg:?} at {call:?}",
                        f.name,
                        pending.callee
                    );
                }
            }
            pending.args = args;
            frame.calls.push(pending);
        }
        assert!(
            waiting.is_empty(),
            "slots of no call in {}: {waiting:?}",
            f.name
        );
        let has = |flag: u32| shadow.flags & flag != 0;
        frame.start = if has(ShadowFrame::PENDING_EXCEPTION) {
            assert!(
                self.exception.is_some(),
                "no exception pending in {}",
                f.name
            );
            Start::Raise
        } else if has(ShadowFrame::RESULT_READY) {
            Start::Store(deopt.result)
        } else if has(ShadowFrame::AWAIT_RESULT) {
            Start::Await
        } else {
            Start::Run
        };
        self.suspended.push(frame);
    }
}
