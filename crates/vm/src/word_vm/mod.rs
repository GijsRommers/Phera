//! VM 2.0: an interpreter over 8-byte instruction words and 8-byte values.
//!
//! ```text
//! PHP file --compile--> CompiledUnit --lower_word_unit--> WordUnit
//!          --Program::link--> Program --WordVm::run--> output
//! ```
//!
//! How it is laid out, by module:
//!
//! - [`val`]: a PHP value is one `Copy` word. Copying one runs no code.
//! - [`heap`]: strings, arrays and objects are rows in slabs of flat columns,
//!   named by 32-bit indices, with their counts in a column of their own.
//! - [`frame`]: a call is a 40-byte record over one contiguous register
//!   stack. The caller evaluates arguments in the callee's window.
//! - `dispatch`: the hot loop. Every common case is handled in place; what
//!   is rare leaves the loop through one exit and is done by `general`,
//!   which implements the full PHP meaning of each instruction.
//! - [`frameless`]: built-ins called through a flat table without a frame.
//!
//! The engine runs one file to its end. It refuses a program that uses what
//! it does not implement ([`Unsupported`]) when it links it, before any
//! effect; the few cases that only show at run time end the run with
//! [`Outcome::Unsupported`]. A different answer than PHP's is a defect.

use std::borrow::Cow;
use std::cell::Cell;

use foldhash::HashMap;
use phera_bytecode::{Constant, ConstantKey};

mod array;
mod builtins;
mod calls;
mod classes;
mod convert;
mod cursor;
mod dispatch;
mod dump;
mod errors;
pub mod frame;
pub mod frameless;
mod general;
pub mod heap;
mod host_access;
mod inheritance;
mod iteration;
mod native_classes;
mod operators;
mod places;
mod program;
mod properties;
mod quick;
mod reflect;
mod release;
mod sites;
mod typed_refs;
mod types;
pub mod val;

pub use array::{WordArray, WordKey};
pub use calls::{Callee, Pending};
pub use classes::{Method, Property, WordClass};
pub use frameless::{
    FramelessFn, HostCall, HostClass, HostFunction, HostMethodEntry, NoHost, WordExit, WordHost,
};
pub use heap::{Heap, TypedSlab};
pub use inheritance::HostSignature;
pub use program::{LinkedFunction, Program, Unsupported};
pub use val::WordVal;

use classes::{ClassConstant, StaticProperty};
use frame::{FRAME_STOP, NONE, WINDOW, WordFrame};
use operators::Nesting;

/// Why PHP code did not finish normally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwind {
    /// The exception in `WordVm::thrown`.
    Throw,
    /// `exit()`, or a fatal error that was already printed.
    Exit,
    /// See [`Outcome::Unsupported`].
    Unsupported,
}

pub type Res<T = ()> = Result<T, Unwind>;

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// With this exit status.
    Finished(i32),
    /// It reached something this engine does not implement.
    Unsupported(String),
}

/// An inline cache: which class a word last saw, and what it found there,
/// for two classes. The second entry keeps a call site that alternates
/// between two classes from looking each up again.
#[derive(Clone, Copy, Debug)]
pub struct MethodSiteCache {
    pub class: [u32; 2],
    pub target: [u32; 2],
}

impl MethodSiteCache {
    const EMPTY: Self = Self {
        class: [NONE; 2],
        target: [sites::GENERAL; 2],
    };

    /// What the site found for `class`.
    #[inline(always)]
    pub fn get(&self, class: u32) -> Option<u32> {
        if self.class[0] == class {
            Some(self.target[0])
        } else if self.class[1] == class {
            Some(self.target[1])
        } else {
            None
        }
    }

    /// The newest entry goes first.
    pub fn put(&mut self, class: u32, target: u32) {
        self.class = [class, self.class[0]];
        self.target = [target, self.target[0]];
    }
}

/// Words the interpreter itself compares with.
struct Words {
    self_: WordVal,
    static_: WordVal,
    parent: WordVal,
    invoke: WordVal,
    construct: WordVal,
    to_string: WordVal,
    class: WordVal,
}

/// A built-in that is running, for `debug_backtrace` and exception traces.
#[derive(Clone, Copy)]
struct NativeCall {
    /// How many PHP frames were below it.
    depth: u32,
    name: WordVal,
    class: u32,
    is_static: bool,
    /// Its arguments, in the register stack.
    base: u32,
    argc: u32,
    /// Its arguments are converted, even under strict types.
    is_weak: bool,
}

pub struct WordVm<'p> {
    pub(crate) program: &'p Program<'p>,
    pub heap: Heap,
    stack: Vec<WordVal>,
    frames: Vec<WordFrame>,
    /// The first free slot of `stack`: where the next call's arguments go.
    top: usize,
    pending: Vec<Pending>,
    caches: Vec<MethodSiteCache>,
    /// Literals, in the order of the file's constant table.
    constants: Vec<WordVal>,
    names: Vec<WordVal>,
    lower_names: Vec<WordVal>,
    lower_symbols: Vec<WordVal>,
    symbol_classes: Vec<Cell<u32>>,
    classes: Vec<WordClass>,
    class_names: HashMap<WordVal, u32>,
    class_constants: Vec<ClassConstant>,
    static_properties: Vec<StaticProperty>,
    linked_classes: Vec<u32>,
    built_in_classes: usize,
    /// For each type with class names, the class of the last object that was
    /// of it.
    type_hits: Vec<Cell<u32>>,
    native_methods: Vec<HostMethodEntry>,
    /// The host's functions the program used, each once.
    host_functions: Vec<HostFunction>,
    /// Their names, in the same order.
    host_names: Vec<WordVal>,
    /// The names of this VM's built-ins, `UNDEF` until one is called.
    builtin_names: Vec<WordVal>,
    /// The class whose code each function is, for `self` and visibility.
    function_scopes: Vec<u32>,
    /// Functions that can be called by name, by lowercase name.
    functions: HashMap<WordVal, u32>,
    /// The references behind `static $x`, `UNDEF` before the first run.
    statics: Vec<WordVal>,
    /// `define()` and `const`.
    user_constants: HashMap<WordVal, WordVal>,
    /// Cells of global variables the file itself never mentions.
    other_globals: HashMap<WordVal, WordVal>,
    captures: Vec<WordVal>,
    /// Arguments past the parameters, by the depth of the frame they were
    /// passed to.
    extra_arguments: Vec<(u32, Vec<WordVal>)>,
    native_calls: Vec<NativeCall>,
    /// The built-in about to run was named by `call_user_func`.
    weak_call: bool,
    drops: Vec<release::Drop>,
    /// A buffer `destroy` reuses.
    scratch: Vec<WordVal>,
    /// The exception being thrown, or `UNDEF`.
    thrown: WordVal,
    /// What a destructor left for the code that released the object.
    deferred: Option<Unwind>,
    error_handlers: Vec<WordVal>,
    in_error_handler: bool,
    silence: u8,
    words: Words,
    /// Counts definitions of functions in a namespace; see
    /// [`Program::namespace_epoch`].
    pub namespace_epoch: u64,
    pub output: Vec<u8>,
    pub host_state: Box<dyn std::any::Any>,
    exit_status: i32,
    /// Set while an assignment is an expression: what it is worth is what
    /// the property or reference made of the value.
    keeps_converted: bool,
    converted: WordVal,
    /// The readonly properties each running `__clone` wrote: the object and
    /// the slot.
    reinitialized: Vec<(u32, u32)>,
    /// The `__get` and similar that run now: the object, the property and
    /// the method.
    guards: Vec<(u32, WordVal, properties::Guard)>,
    /// How many interpreter loops run inside each other.
    nested: u32,
    /// How many arrays and objects the comparison being made is inside of.
    nesting: u32,
    /// Set by a comparison that gave up; see [`convert::DEEPEST`].
    nests: Cell<Nesting>,
    /// The arrays whose elements are being compared now, outermost first.
    comparing: Vec<WordVal>,
    unsupported_feature: Option<String>,
    /// The arrays and objects `var_dump` is inside of: `__debugInfo` can
    /// call it again.
    shown: Vec<WordVal>,
    /// The number of the last loop by reference; see `WordArray::walks`.
    loops: u32,
    /// A message showed text that is not UTF-8. Messages are kept as UTF-8,
    /// so the program ends as unsupported and not with another text.
    lossy: Cell<bool>,
    started: bool,
    /// Cleared by a fatal error, after which PHP runs no destructors.
    run_destructors: bool,
    /// The program is over and its last objects are being destroyed.
    ending: bool,
    /// How many values only a reference cycle kept alive at the end.
    pub leaked: usize,
}

/// PHP code can call Rust code that calls PHP code (a callback of a
/// callback); each such level uses the Rust stack.
const NESTING_LIMIT: u32 = 150;

/// 64 MiB of registers: PHP reaches its memory limit before that.
const MOST_REGISTERS: usize = 1 << 23;

impl<'p> WordVm<'p> {
    pub fn new(program: &'p Program<'p>) -> Self {
        let mut heap = Heap::default();
        let unit = program.unit;
        let mut intern = |text: &str| heap.strings.intern(text.as_bytes());
        let names = unit.names.iter().map(|name| intern(name)).collect();
        let lower_names = unit
            .names
            .iter()
            .map(|name| intern(&name.to_ascii_lowercase()))
            .collect();
        let lower_symbols = unit
            .symbols
            .iter()
            .map(|symbol| intern(&symbol.name.to_ascii_lowercase()))
            .collect();
        let words = Words {
            self_: intern("self"),
            static_: intern("static"),
            parent: intern("parent"),
            invoke: intern("__invoke"),
            construct: intern("__construct"),
            to_string: intern("__tostring"),
            class: intern("class"),
        };
        let mut vm = Self {
            program,
            heap,
            stack: vec![WordVal::UNDEF; 64 * WINDOW],
            frames: Vec::with_capacity(256),
            top: 0,
            pending: Vec::new(),
            caches: vec![MethodSiteCache::EMPTY; program.caches],
            constants: Vec::new(),
            names,
            lower_names,
            lower_symbols,
            symbol_classes: vec![Cell::new(NONE); unit.symbols.len()],
            classes: Vec::new(),
            class_names: HashMap::default(),
            class_constants: Vec::new(),
            static_properties: Vec::new(),
            linked_classes: vec![NONE; unit.classes.len()],
            type_hits: vec![Cell::new(NONE); unit.types.len()],
            built_in_classes: 0,
            native_methods: Vec::new(),
            host_names: Vec::new(),
            builtin_names: vec![WordVal::UNDEF; builtins::BUILTINS.len()],
            host_functions: Vec::new(),
            function_scopes: vec![NONE; program.functions.len()],
            functions: HashMap::default(),
            statics: vec![WordVal::UNDEF; program.statics],
            user_constants: HashMap::default(),
            other_globals: HashMap::default(),
            captures: Vec::new(),
            extra_arguments: Vec::new(),
            native_calls: Vec::new(),
            weak_call: false,
            drops: Vec::new(),
            scratch: Vec::new(),
            run_destructors: true,
            ending: false,
            leaked: 0,
            thrown: WordVal::UNDEF,
            deferred: None,
            error_handlers: Vec::new(),
            in_error_handler: false,
            silence: 0,
            words,
            namespace_epoch: program.namespace_epoch,
            output: Vec::new(),
            host_state: program.host.state(),
            exit_status: 0,
            keeps_converted: false,
            converted: WordVal::UNDEF,
            reinitialized: Vec::new(),
            guards: Vec::new(),
            nested: 0,
            nesting: 0,
            nests: Cell::new(Nesting::Fine),
            comparing: Vec::new(),
            unsupported_feature: None,
            shown: Vec::new(),
            loops: 0,
            lossy: Cell::new(false),
            started: false,
        };
        vm.constants = unit
            .constants
            .iter()
            .map(|constant| vm.literal(constant))
            .collect();
        vm.declare_built_in_classes();
        for &function in &unit.hoisted {
            vm.declare_function(function.0 + 1);
        }
        vm
    }

    /// Runs the file from its first line to the end of the request: the
    /// destructors of what is left run, and everything is freed.
    pub fn execute(&mut self) -> Outcome {
        let result = self.run_main();
        self.finish(result)
    }

    fn run_main(&mut self) -> Res {
        let registers = self.program.functions[0].registers as usize;
        self.frames.push(WordFrame {
            rc_mask: 0,
            func_id: 0,
            base: 0,
            ip: 0,
            this_handle: NONE,
            called_class: NONE,
            dst: 0,
            flags: FRAME_STOP | frame::width(registers as u32),
            argc: 0,
            step: 0,
            silence: 0,
        });
        self.reserve(registers);
        self.top = registers;
        self.started = true;
        // The frame of the file stays for `finish`, which owns the globals.
        self.publish_compile_diagnostics();
        self.link_hoisted_classes()?;
        let result = self.run()?;
        self.release(result)
    }

    /// Makes room for a window of registers at `end` and one more behind it.
    #[inline(always)]
    fn reserve(&mut self, end: usize) {
        if end + 2 * WINDOW > self.stack.len() {
            self.grow_stack(end);
        }
    }

    #[cold]
    #[inline(never)]
    fn grow_stack(&mut self, end: usize) {
        self.stack
            .resize((end + 2 * WINDOW).max(self.stack.len() * 2), WordVal::UNDEF);
    }

    /// A literal as a value. The table owns it for the whole run.
    fn literal(&mut self, constant: &Constant) -> WordVal {
        match constant {
            Constant::Null => WordVal::NULL,
            Constant::Bool(value) => WordVal::bool(*value),
            Constant::Int(value) => self.heap.int(*value),
            Constant::Float(value) => WordVal::float(*value),
            Constant::String(bytes) => self.heap.strings.intern(bytes),
            Constant::Array(entries) => {
                let mut array = WordArray::with_capacity(entries.len());
                for (key, value) in entries {
                    let value = self.literal(value);
                    let key = match key {
                        ConstantKey::Next => {
                            array.append(value);
                            continue;
                        }
                        ConstantKey::Int(key) => WordKey::int(*key),
                        ConstantKey::String(bytes) => {
                            let word = self.heap.strings.intern(bytes);
                            self.heap.strings.key(word)
                        }
                    };
                    match array.find(key, &self.heap.strings) {
                        Some(at) => {
                            let old = std::mem::replace(array.at_mut(at), value);
                            self.drop_quietly(old);
                        }
                        None => {
                            array.insert_new(key, value);
                        }
                    }
                }
                self.heap.array(array)
            }
        }
    }

    /// Makes a function of the program callable by its name.
    fn declare_function(&mut self, function: u32) {
        let name = &self.program.functions[function as usize].source.name;
        let lower = self
            .heap
            .strings
            .intern(name.to_ascii_lowercase().as_bytes());
        self.functions.insert(lower, function);
        if name.contains('\\') && self.started {
            self.namespace_epoch += 1;
        }
    }

    #[inline(always)]
    fn frame(&self) -> &WordFrame {
        self.frames.last().expect("a function is running")
    }

    #[inline(always)]
    fn frame_mut(&mut self) -> &mut WordFrame {
        self.frames.last_mut().expect("a function is running")
    }

    fn function(&self) -> &'p LinkedFunction<'p> {
        &self.program.functions[self.frame().func_id as usize]
    }

    /// The class whose code is running, for `self` and private members.
    fn scope(&self) -> u32 {
        self.function_scopes[self.frame().func_id as usize]
    }

    /// A string as Rust text, for messages.
    pub fn text(&self, word: WordVal) -> String {
        match String::from_utf8_lossy(&self.heap.strings.bytes(word)) {
            Cow::Borrowed(text) => text.to_owned(),
            Cow::Owned(text) => {
                self.lossy.set(true);
                text
            }
        }
    }

    /// The value in a register, not looking through a reference.
    #[inline(always)]
    fn raw(&self, register: u16) -> WordVal {
        self.stack[self.frame().base as usize + register as usize]
    }

    /// The value in a register. It still belongs to the register.
    #[inline(always)]
    fn peek(&self, register: u16) -> WordVal {
        self.heap.deref(self.raw(register))
    }

    /// Replaces what a register holds, references included, and releases the
    /// old value. `value` becomes the register's.
    fn put(&mut self, register: u16, value: WordVal) -> Res {
        let old = self.swap(register, value);
        self.release(old)
    }

    fn swap(&mut self, register: u16, value: WordVal) -> WordVal {
        let frame = self.frame_mut();
        frame.rc_mask |= u64::from(value.is_rc()) << (register & 63);
        let at = frame.base as usize + register as usize;
        std::mem::replace(&mut self.stack[at], value)
    }

    /// Takes the value out of a register.
    fn take(&mut self, register: u16) -> WordVal {
        self.swap(register, WordVal::UNDEF)
    }

    /// Empties a register.
    fn clear(&mut self, register: u16) -> Res {
        self.put(register, WordVal::UNDEF)
    }
}

/// Per-request coverage of compact dispatch. Debugger, AOT, fast-tier and
/// instruction-counting loops are deliberately outside these totals.
#[cfg(feature = "word-vm-stats")]
#[derive(Default)]
pub(crate) struct WordCounts {
    windowed: u64,
    completed: u64,
}

#[cfg(feature = "word-vm-stats")]
impl WordCounts {
    #[inline(always)]
    pub(crate) fn record(&mut self, completed: bool) {
        self.windowed += 1;
        self.completed += u64::from(completed);
    }

    pub(crate) fn report(&self) {
        static REPORT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *REPORT.get_or_init(|| std::env::var_os("PHERA_WORD_VM_STATS").is_some()) {
            eprintln!(
                "word-vm windowed={} completed={}",
                self.windowed, self.completed
            );
        }
    }
}
