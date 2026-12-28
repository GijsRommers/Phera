//! The program of a build, linked to what one VM has loaded.
//!
//! Generated code relies on two things it cannot see change: a class or
//! function name of the program means the program's declaration, and a class
//! of the program has the property slots the build computed. Both are checked
//! when a file adds declarations ([`Vm::aot2_world_holds`]). When one fails,
//! the VM stops entering compiled bodies; everything still runs, interpreted.

use phera_value::Shared;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use phera_bytecode::{NameId, SymbolId, TypeId};
use phera_extension_api::NativeId;
use phera_value::{InternedStr, Value};

use super::abi::{Aot2Val, DENSE_CLASS, NO_CLASS};
use super::frames::{Leave, Lifted, Recorded, Shadow};
use super::heap::Heap;
use super::program::{Aot2Program, CompiledBody, Kind};
use crate::Vm;
use crate::class_function::ClassFunction;
use crate::classes::class::ClassOrigin;
use crate::classes::{Class, ClassIndex};
use crate::code_table::FunctionIndex;

/// The part of the program one request's code table has loaded.
/// Forks share the integer maps until a declaration, rollback or deopt
/// changes the mapping in one request.
#[derive(Clone)]
pub(crate) struct Aot2Code {
    pub(super) program: Arc<Aot2Program>,
    /// By file of the program: the number of its top-level code plus one.
    units: Rc<Vec<u32>>,
    /// By function: its number in the program plus one, and [`HAS_BODY`].
    ids: Rc<Vec<u32>>,
    /// By number past those of the files: the copy of a trait method in the
    /// class it was numbered for, plus one.
    copies: Rc<Vec<u32>>,
    /// No body is entered any more.
    off: bool,
}

const HAS_BODY: u32 = 1 << 31;

impl Aot2Code {
    pub(crate) fn new(program: Arc<Aot2Program>) -> Self {
        Self {
            units: Rc::new(vec![0; program.tables().units.len()]),
            ids: Rc::default(),
            copies: Rc::new(vec![0; program.copies()]),
            off: program.bodies() == 0 && program.tables().loops.is_empty(),
            program,
        }
    }

    /// The file with this source was loaded, `first` being its top-level code
    /// and `count` the number of its functions with that.
    pub(crate) fn bind(&mut self, hash: &[u8; 16], first: FunctionIndex, count: usize) {
        let Some(unit) = self.program.unit(hash) else {
            return;
        };
        let home = self.units[unit as usize];
        if home != 0 {
            // Two files with the same text: the numbers would mean both.
            self.off |= home != first.0 + 1;
            return;
        }
        Rc::make_mut(&mut self.units)[unit as usize] = first.0 + 1;
        let end = first.index() + count;
        let ids = Rc::make_mut(&mut self.ids);
        if ids.len() < end {
            ids.resize(end, 0);
        }
        let number = self.program.first_function(unit);
        for offset in 0..count as u32 {
            let number = number + offset;
            let body = match self.program.entry(number) {
                Some(_) if !self.program.is_off(number) => HAS_BODY,
                _ => 0,
            };
            ids[first.index() + offset as usize] = (number + 1) | body;
        }
    }

    /// Forgets the functions from `len` on.
    ///
    /// Every function in the other two tables is in the first one too. So
    /// they are the snapshot's own, still shared with it, when a request
    /// loaded nothing new, as most do.
    pub(crate) fn truncate(&mut self, len: usize) {
        if self.ids.len() <= len {
            return;
        }
        Rc::make_mut(&mut self.ids).truncate(len);
        for copy in Rc::make_mut(&mut self.copies) {
            if *copy as usize > len {
                *copy = 0;
            }
        }
        for home in Rc::make_mut(&mut self.units) {
            if *home as usize > len {
                *home = 0;
            }
        }
    }

    #[inline(always)]
    pub(crate) fn enters(&self, function: FunctionIndex) -> bool {
        self.ids
            .get(function.index())
            .is_some_and(|id| id & HAS_BODY != 0)
            && !self.off
    }

    /// The program's number of a function.
    #[inline(always)]
    pub(crate) fn number(&self, function: FunctionIndex) -> Option<u32> {
        (self.ids.get(function.index())? & !HAS_BODY).checked_sub(1)
    }

    #[inline(always)]
    pub(super) fn entry(&self, function: FunctionIndex) -> Option<(u32, CompiledBody)> {
        if !self.enters(function) {
            return None;
        }
        let number = self.number(function)?;
        // Switched off in another VM, or before this world was copied: its
        // prologue would send the call straight back here.
        if self.program.switched_off(number) {
            return None;
        }
        Some((number, self.program.entry(number)?))
    }

    /// The bodies that start at a loop of `function`.
    pub(super) fn loops(&self, function: FunctionIndex) -> &'static [super::LoopRow] {
        match self.number(function) {
            Some(number) if !self.off => self.program.loops_of(number),
            _ => &[],
        }
    }

    pub(crate) fn has_loops(&self) -> bool {
        !self.off && !self.program.tables().loops.is_empty()
    }

    pub(crate) fn is_off(&self) -> bool {
        self.off
    }

    pub(crate) fn turn_off(&mut self) {
        self.off = true;
    }

    /// The body left too often to be worth entering.
    pub(crate) fn disable(&mut self, function: FunctionIndex) {
        if let Some(id) = Rc::make_mut(&mut self.ids).get_mut(function.index()) {
            *id &= !HAS_BODY;
        }
    }

    /// The function with this number in the program.
    #[inline(always)]
    pub(super) fn function(&self, number: u32) -> Option<FunctionIndex> {
        if let Some(copy) = self.program.copy_at(number) {
            let function = self.copies.get(copy)?.checked_sub(1)?;
            return Some(FunctionIndex(function));
        }
        let (unit, local) = self.program.place(Kind::Function, number)?;
        Some(FunctionIndex(self.first(unit)?.0 + local))
    }

    /// The VM made `function` of a trait method that has a body of its own
    /// for this class.
    pub(crate) fn bind_copy(&mut self, number: u32, function: FunctionIndex) -> bool {
        let Some(copy) = self.program.copy_at(number) else {
            return false;
        };
        let ids = Rc::make_mut(&mut self.ids);
        if ids.len() <= function.index() {
            ids.resize(function.index() + 1, 0);
        }
        Rc::make_mut(&mut self.copies)[copy] = function.0 + 1;
        let enters = self.program.entry(number).is_some() && !self.program.is_off(number);
        ids[function.index()] = (number + 1) | if enters { HAS_BODY } else { 0 };
        enters
    }

    #[inline(always)]
    fn first(&self, unit: u32) -> Option<FunctionIndex> {
        self.units[unit as usize].checked_sub(1).map(FunctionIndex)
    }

    /// The top-level code of the file a number belongs to, and the index
    /// there. The file is loaded: its code is running.
    #[inline(always)]
    pub(super) fn place(&self, kind: Kind, number: u32) -> Option<(FunctionIndex, u32)> {
        let (unit, local) = self.program.place(kind, number)?;
        Some((self.first(unit)?, local))
    }
}

/// What a function symbol of the program calls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Php(FunctionIndex),
    Native(NativeId),
    /// An intrinsic that does not look at its caller's variables.
    Intrinsic(Query),
    /// Nothing yet, or something the interpreter has to call.
    None,
}

/// A built-in the VM answers itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Query {
    Class(ClassFunction),
    FunctionExists,
    ArrayMap,
    /// Asked only of a prepared call.
    Other,
}

/// What AOT 2.0 code has under way in one VM.
#[derive(Default)]
pub(crate) struct Aot2State {
    pub(super) heap: Heap,
    /// By constant number: the complement of the value's word, so that a
    /// fresh table of zeros means "not made yet".
    pub(super) constants: Vec<u64>,
    /// By constant number: the ones made so far that are interned strings.
    /// A key is looked up by the string itself, not by its word. They are the
    /// same in every request, so all forks share them.
    pub(super) literals: Rc<[Cell<Option<&'static InternedStr>>]>,
    /// By class index: the program's class number plus one.
    dense: Rc<Vec<u32>>,
    /// By class number of the program: its index plus one.
    linked: Rc<Vec<u32>>,
    /// By class index: the ones `new` was found to need nothing but the
    /// property template for, one bit each.
    plain: Vec<u64>,
    /// Those of them whose template this request evaluated, which another
    /// one has to do for itself.
    evaluated: Vec<ClassIndex>,
    /// The sites that ran in compiled code (`Aot2Runtime::passes`), one bit
    /// each.
    pub(super) passed: Vec<u64>,
    /// By symbol number.
    pub(super) symbols: Vec<Option<Target>>,
    pub(super) targets: super::targets::Targets,
    /// By frameless number.
    pub(super) natives: Arc<[super::natives::Frameless]>,
    /// The other natives called so far.
    pub(super) links: Vec<Option<crate::calls::sync_native::NativeLink>>,
    /// By number of a native: its place in `links` plus one.
    pub(super) link_places: Vec<u16>,
    /// What nested interpreter runs have used of the work budget.
    pub(super) work: usize,
    /// Waiting compiled activations, outermost first.
    pub(super) shadows: Vec<Shadow>,
    pub(super) params: Vec<Aot2Val>,
    /// The closure objects whose functions run compiled, outermost first,
    /// each with the place its frame has in `shadows` while it waits.
    pub(super) closures: Vec<(usize, Shared<phera_value::Object>)>,
    /// How many of `shadows` have a frame on the call stack.
    pub(super) flushed: usize,
    /// How many of `shadows` were there when the interpreter last entered a
    /// body. The next one is that body's, whose frame the interpreter made.
    pub(super) entry: usize,
    /// Interpreter entries that have not returned.
    pub(crate) nested: u32,
    /// What leaving bodies handed over, innermost first.
    pub(super) recorded: Vec<Recorded>,
    pub(super) lifted: Option<Box<Lifted>>,
    pub(super) exception: Option<Value>,
    pub(super) leave: Option<Leave>,
    /// What the call the next filled frame waits for has answered.
    pub(super) answer: Option<Value>,
    /// Where the innermost leaving body's frame stopped in the interpreter,
    /// when it was bridging (`super::bridge`), and the base it had.
    pub(super) resume: Option<(usize, usize)>,
    /// The next call's last arguments came from an array.
    pub(super) spread: bool,
    /// The next step of a built-in whose callback just returned, when it has
    /// taken what that answered ([`super::callbacks`]).
    pub(super) turn: Option<crate::calls::native_loop_steps::LoopTurn>,
    /// Declarations seen so far: classes, aliases, functions.
    seen: (usize, usize, usize),
    pub(super) rounds: u32,
    /// See [`crate::Vm::note_reason`].
    pub(super) reason: String,
    /// See [`Aot2Program::count_entry`].
    pub(super) until_count: u32,
    /// See [`Aot2Program::count_call`].
    pub(super) until_call: u32,
    /// The next entry of compiled code is skipped: the interpreter has to
    /// run the instruction it left at.
    pub(crate) skip: bool,
    pub(super) left: super::loops::LeftLoop,
    /// By function: how often in a row going back to its loop was in vain.
    pub(super) in_vain: Vec<u8>,
    ready: bool,
}

impl Aot2State {
    /// The state of a fork: what was linked stays linked, and nothing is
    /// under way. Its heap is its own, so a constant that needs a cell is
    /// made again.
    pub(crate) fn forked(&self) -> Self {
        if !self.ready {
            return Self::default();
        }
        let constants = self.constants.iter().map(|&word| {
            let value = Aot2Val(!word);
            let has_cell = word != 0 && (value.is_rc() || Heap::is_pinned_string(value));
            if has_cell { 0 } else { word }
        });
        let mut plain = self.plain.clone();
        for class in &self.evaluated {
            let class = class.number() as usize;
            plain[class / 64] &= !(1 << (class % 64));
        }
        Self {
            constants: constants.collect(),
            literals: self.literals.clone(),
            dense: self.dense.clone(),
            linked: self.linked.clone(),
            plain,
            passed: self.passed.clone(),
            symbols: self.symbols.clone(),
            targets: self.targets.clone(),
            natives: self.natives.clone(),
            links: self.links.clone(),
            link_places: self.link_places.clone(),
            seen: self.seen,
            ready: true,
            ..Self::default()
        }
    }

    #[inline(always)]
    pub(super) fn is_plain(&self, class: ClassIndex) -> bool {
        let class = class.number() as usize;
        let word = self.plain.get(class / 64);
        word.is_some_and(|word| word >> (class % 64) & 1 != 0)
    }

    #[cold]
    pub(super) fn note_plain(&mut self, class: ClassIndex, evaluated: bool) {
        if evaluated {
            self.evaluated.push(class);
        }
        let class = class.number() as usize;
        if self.plain.len() <= class / 64 {
            self.plain.resize(class / 64 + 1, 0);
        }
        self.plain[class / 64] |= 1 << (class % 64);
    }

    /// The program's number of a class, or [`NO_CLASS`].
    #[inline(always)]
    pub(super) fn class_number(&self, class: ClassIndex) -> u32 {
        // Zero, "not in the program", wraps to `NO_CLASS`.
        const _: () = assert!(NO_CLASS == 0u32.wrapping_sub(1));
        self.dense
            .get(class.number() as usize)
            .map_or(NO_CLASS, |number| number.wrapping_sub(1))
    }

    #[inline(always)]
    pub(super) fn class_index(&self, number: u32) -> Option<ClassIndex> {
        self.linked
            .get(number as usize)?
            .checked_sub(1)
            .map(ClassIndex::from_number)
    }
}

impl Vm {
    /// Links what is declared now to the program, if there is one.
    pub(crate) fn link_aot2(&mut self) {
        if self.code.enters_aot2() {
            let _ = self.aot2_world_holds();
        }
    }

    /// Whether compiled bodies may run: links what was declared since the
    /// last look, and turns them off for good when a declaration breaks what
    /// they rely on.
    #[inline(always)]
    pub(super) fn aot2_world_holds(&mut self) -> bool {
        let now = (
            self.classes.declared_len(),
            self.classes.aliases_len(),
            self.code.names.user_len(),
        );
        if now == self.aot2.seen && self.aot2.ready {
            return self.code.enters_aot2();
        }
        self.link_world(now)
    }

    #[cold]
    #[inline(never)]
    fn link_world(&mut self, now: (usize, usize, usize)) -> bool {
        let Some(code) = self.code.aot2() else {
            return false;
        };
        let program = code.program.clone();
        if !self.aot2.ready {
            let totals = program.tables().totals;
            self.aot2.ready = true;
            self.aot2.constants = vec![0; totals.constants as usize];
            self.aot2.literals = vec![Cell::new(None); totals.constants as usize].into();
            self.aot2.symbols = vec![None; totals.symbols as usize];
            self.aot2.passed = vec![0; program.sites().div_ceil(64) as usize];
            self.aot2.linked = Rc::new(vec![0; program.tables().classes.len()]);
            self.aot2.natives = program.natives(&self.registry, |names| self.link_frameless(names));
            self.link_builtin_classes(&program);
        }
        self.aot2.targets.clear();
        let (classes, aliases, functions) = std::mem::replace(&mut self.aot2.seen, now);
        let mut holds = true;
        for class in self.classes.local_classes().skip(classes) {
            match self.program_class(&program, class) {
                Ok(Some(number)) => {
                    let index = class.index.number();
                    let dense = Rc::make_mut(&mut self.aot2.dense);
                    if dense.len() <= index as usize {
                        dense.resize(index as usize + 1, 0);
                    }
                    dense[index as usize] = number + 1;
                    Rc::make_mut(&mut self.aot2.linked)[number as usize] = index + 1;
                    let copies = program.copies_in(number);
                    if !copies.is_empty() {
                        self.code.host_copies(class, copies);
                    }
                }
                Ok(None) => {}
                Err(()) => {
                    program.note_stop(|| class.name.to_string());
                    holds = false;
                }
            }
        }
        if aliases != now.1 {
            // `class_alias(Foreign::class, 'App\Known')`.
            let mut names = self.classes.alias_names();
            let known = names.find(|name| program.class_named(name).is_some());
            if let Some(name) = known {
                program.note_stop(|| format!("an alias {name}"));
                holds = false;
            }
        }
        if functions != now.2 {
            for function in self.code.names.declaration_order().skip(functions) {
                let name = self.code.function(function).name.to_ascii_lowercase();
                let home = program.function_home(&name);
                let unit = self
                    .code
                    .aot2()
                    .and_then(|code| code.number(function))
                    .and_then(|number| program.place(Kind::Function, number))
                    .map(|(unit, _)| unit);
                let expected = match home {
                    Some(_) => home == unit,
                    None => !program.is_fallback(&name),
                };
                if !expected {
                    program.note_stop(|| format!("{name}()"));
                    holds = false;
                }
            }
            // A name may now find a function of its own namespace.
            self.aot2.symbols.fill(None);
        }
        if !holds {
            self.bind_passed_sites();
            self.code.stop_aot2();
        }
        self.code.enters_aot2()
    }

    /// Built-in classes are there from the start, so `parent::` and
    /// `instanceof` can name them by number. Objects of them still have no
    /// class number: their slots are not laid out by the program.
    fn link_builtin_classes(&mut self, program: &Aot2Program) {
        let linked = Rc::make_mut(&mut self.aot2.linked);
        for (row, place) in program.tables().classes.iter().zip(linked) {
            if row.unit == u32::MAX
                && let Some(class) = self.classes.get_ref(row.name)
                && class.origin == ClassOrigin::Native
            {
                *place = class.index.number() + 1;
            }
        }
    }

    /// Tells compiled code of a declaration before anything else runs: what
    /// ran before it keeps the functions it found ([`Self::bind_passed_sites`]).
    #[inline]
    pub(crate) fn functions_declared(&mut self) {
        if self.aot2.ready {
            self.link_aot2();
        }
    }

    /// The interpreter takes over. Calls in a namespace that ran in compiled
    /// code mean the global function from then on, as they would had they run
    /// in the interpreter.
    fn bind_passed_sites(&mut self) {
        let passed = std::mem::take(&mut self.aot2.passed);
        for (index, mut word) in passed.into_iter().enumerate() {
            while word != 0 {
                let site = index as u32 * 64 + word.trailing_zeros();
                word &= word - 1;
                if let Some((function, pc)) = self.passed_site(site) {
                    self.bind_global_function(function, pc as usize);
                }
            }
        }
    }

    /// The function and instruction with this number.
    fn passed_site(&self, site: u32) -> Option<(FunctionIndex, u32)> {
        use super::program::fallback_sites;
        if let Some((first, local)) = self.aot2_place(Kind::Site, site) {
            let (index, pc) = fallback_sites(self.code.unit(first)).nth(local as usize)?;
            return Some((FunctionIndex(first.0 + index), pc));
        }
        let code = self.code.aot2()?;
        let copies = code.program.tables().copies.iter();
        let copy = copies
            .filter(|copy| copy.sites <= site)
            .max_by_key(|copy| copy.sites)?;
        let (first, index) = code.place(Kind::Function, copy.source)?;
        let mut sites = fallback_sites(self.code.unit(first)).filter(|&(at, _)| at == index);
        let (_, pc) = sites.nth((site - copy.sites) as usize)?;
        Some((code.function(copy.function)?, pc))
    }

    /// The program's number of a loaded class, `None` when the program does
    /// not know it, `Err` when it contradicts the program.
    fn program_class(&self, program: &Aot2Program, class: &Class) -> Result<Option<u32>, ()> {
        let named = program.class_named(&class.name.to_ascii_lowercase());
        let placed = class.declaration.and_then(|(function, id)| {
            let first = self.code.facts(function).unit_first;
            let (unit, _) = program.place(Kind::Function, self.code.aot2()?.number(first)?)?;
            program.class_at(unit, id.0)
        });
        // The name of an anonymous class says where its file is now.
        let named = named.or_else(|| placed.filter(|_| class.name.contains('\0')));
        let Some(number) = named else {
            // Slots of a program class that a foreign subclass gave hooks
            // would be read past them.
            let hooked = class
                .defaults
                .iter()
                .any(|property| property.hooks.is_some());
            let mut at = class.parent.as_ref();
            while let Some(parent) = at
                && hooked
            {
                if self.aot2.class_number(parent.index) != NO_CLASS {
                    return Err(());
                }
                at = parent.parent.as_ref();
            }
            return Ok(None);
        };
        if placed != Some(number) {
            return Err(());
        }
        let expected = program.tables().classes[number as usize].layout;
        if expected != 0 && expected != layout_hash(class) {
            return Err(());
        }
        Ok(Some(number))
    }

    /// The class an operand of generated code names, if it is loaded.
    #[inline(always)]
    pub(super) fn aot2_class(&self, operand: u32) -> Option<ClassIndex> {
        if operand & DENSE_CLASS != 0 {
            return self.aot2.class_index(operand & !DENSE_CLASS);
        }
        let (first, local) = self.aot2_place(Kind::Symbol, operand)?;
        let key = self.code.unit_symbol_key(first, SymbolId(local));
        self.classes.by_key(key).map(|class| class.index)
    }

    #[inline(always)]
    pub(super) fn aot2_place(&self, kind: Kind, number: u32) -> Option<(FunctionIndex, u32)> {
        self.code.aot2()?.place(kind, number)
    }

    #[inline(always)]
    pub(super) fn aot2_function(&self, number: u32) -> Option<FunctionIndex> {
        self.code.aot2()?.function(number)
    }

    /// The class scope of a function by its number.
    #[inline(always)]
    pub(super) fn aot2_scope(&self, number: u32) -> Option<ClassIndex> {
        let scope = self.code.facts(self.aot2_function(number)?).class();
        scope.or_else(|| self.closure_scope(number))
    }

    /// The class around the closure expression with this function.
    #[inline(never)]
    fn closure_scope(&self, number: u32) -> Option<ClassIndex> {
        let row = self.code.aot2()?.program.entry(number)?.closure?;
        self.aot2.class_index(row.scope?)
    }

    pub(super) fn aot2_name(&self, number: u32) -> Option<(FunctionIndex, NameId)> {
        let (first, local) = self.aot2_place(Kind::Name, number)?;
        Some((first, NameId(local)))
    }

    pub(super) fn aot2_type(&self, number: u32) -> Option<(FunctionIndex, TypeId)> {
        let (first, local) = self.aot2_place(Kind::Type, number)?;
        Some((first, TypeId(local)))
    }

    /// What a function symbol calls now.
    #[inline(always)]
    pub(super) fn aot2_target(&mut self, symbol: u32) -> Target {
        match self.aot2.symbols.get(symbol as usize) {
            Some(Some(target)) => *target,
            _ => self.find_target(symbol),
        }
    }

    #[cold]
    #[inline(never)]
    fn find_target(&mut self, symbol: u32) -> Target {
        let target = self.look_up_function(symbol).unwrap_or(Target::None);
        // A function that does not exist may be declared later, which clears
        // the table.
        if let Some(slot) = self.aot2.symbols.get_mut(symbol as usize) {
            *slot = Some(target);
        }
        target
    }

    fn look_up_function(&self, symbol: u32) -> Option<Target> {
        use crate::intrinsics::Intrinsic;
        let (first, local) = self.aot2_place(Kind::Symbol, symbol)?;
        let symbol = self.code.unit(first).symbols.get(local as usize)?;
        for name in std::iter::once(&symbol.name).chain(&symbol.fallback) {
            let lower = phera_extension_api::folded_name(name.trim_start_matches('\\'));
            if let Some(function) = self.code.names.get(lower.as_bytes()) {
                return Some(Target::Php(function));
            }
            if let Some(entry) = self.registry.get_called_function(&lower) {
                return Some(Target::Native(entry.id));
            }
            if let Some(intrinsic) = Intrinsic::resolve_folded(&lower) {
                return Some(match intrinsic {
                    Intrinsic::Class(function) => Target::Intrinsic(Query::Class(function)),
                    Intrinsic::FunctionExists => Target::Intrinsic(Query::FunctionExists),
                    Intrinsic::ArrayMap => Target::Intrinsic(Query::ArrayMap),
                    Intrinsic::IsCallable => Target::Intrinsic(Query::Other),
                    _ => Target::None,
                });
            }
        }
        None
    }
}

/// The instance property slots of a class in one number, as
/// `phera-native-gen` computes it from the facts.
fn layout_hash(class: &Class) -> u64 {
    match &class.layout {
        Some(layout) => super::program::layout_hash(
            layout
                .keys()
                .iter()
                .map(|key| key.as_str_bytes().unwrap_or_default()),
        ),
        None => super::program::layout_hash(std::iter::empty()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::program::{CopyRow, ProgramTables, UnitRow};
    use super::*;

    #[test]
    fn forks_share_links_but_do_not_inherit_heap_handles_or_rebind_siblings() {
        let parent = Aot2State {
            ready: true,
            dense: Rc::new(vec![2]),
            linked: Rc::new(vec![0, 1]),
            constants: vec![!Aot2Val::array(7).0, !Aot2Val::NULL.0],
            ..Default::default()
        };
        let mut child = parent.forked();
        assert!(Rc::ptr_eq(&parent.dense, &child.dense));
        assert!(Rc::ptr_eq(&parent.linked, &child.linked));
        assert!(Arc::ptr_eq(&parent.natives, &child.natives));
        assert_eq!(child.constants, [0, !Aot2Val::NULL.0]);
        Rc::make_mut(&mut child.linked)[1] = 3;
        assert_eq!(parent.linked[1], 1);
    }

    #[test]
    fn a_request_gives_back_only_the_functions_it_loaded() {
        const fn first(hash: u8, functions: u32) -> UnitRow {
            UnitRow {
                hash: [hash; 16],
                constants: 0,
                names: 0,
                symbols: 0,
                types: 0,
                functions,
                sites: 0,
            }
        }
        // Two files of two functions, and a copy of a trait method.
        let program = Aot2Program::new(ProgramTables {
            units: const { &[first(1, 0), first(2, 2)] },
            totals: first(0, 4),
            sites: 0,
            classes: &[],
            copies: &[CopyRow {
                class: 0,
                source: 0,
                function: 4,
                sites: 0,
            }],
            functions: &[],
            fallbacks: &[],
            natives: &[],
            entries: &[],
            observers: &[],
            loops: &[],
            wants: &[],
            collectors: &[],
            closures: &[],
        });
        let mut snapshot = Aot2Code::new(Arc::new(program));
        snapshot.bind(&[1; 16], FunctionIndex(0), 2);

        let mut request = snapshot.clone();
        request.truncate(2);
        assert!(Rc::ptr_eq(&snapshot.units, &request.units));
        assert!(Rc::ptr_eq(&snapshot.copies, &request.copies));

        request.bind(&[2; 16], FunctionIndex(2), 2);
        request.bind_copy(4, FunctionIndex(4));
        let known = |code: &Aot2Code| [0, 1, 2, 3, 4].map(|number| code.function(number));
        assert_eq!(
            known(&request),
            [0, 1, 2, 3, 4].map(|index| Some(FunctionIndex(index)))
        );
        request.truncate(2);
        assert_eq!(known(&request), known(&snapshot));
        assert_eq!(known(&snapshot)[2..], [None; 3]);
    }

    #[test]
    fn a_fork_evaluates_the_defaults_of_properties_for_itself() {
        let mut parent = Aot2State {
            ready: true,
            ..Default::default()
        };
        let [literal, evaluated] = [70, 71].map(ClassIndex::from_number);
        parent.note_plain(literal, false);
        parent.note_plain(evaluated, true);
        assert!(parent.is_plain(evaluated));
        let child = parent.forked();
        assert!(child.is_plain(literal) && !child.is_plain(evaluated));
    }
}
