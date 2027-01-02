//! Every function a request can run, in one flat table addressed by number.
//!
//! When a file is loaded, its top-level code and each function it declares
//! get a [`FunctionIndex`]: consecutive numbers, top-level code first.
//!
//! ```php
//! <?php                      // a.php: {main} is function 0
//! function f($x) { ... }     //        f is function 1
//! function g() { ... }       //        g is function 2
//! include 'b.php';           // b.php: {main} is function 3, and so on
//! ```
//!
//! A frame, a declared function and a method all refer to their code by this
//! number. Nothing is reference-counted to make a call: the table owns the
//! compiled units for the whole request, and the facts a call needs on every
//! entry (how many registers, how many parameters, which are typed) sit in a
//! small [`FunctionFacts`] record next to the number.

use std::sync::Arc;

use phera_bytecode::{CompiledUnit, Function, FunctionSignature, Instruction};

pub(crate) use crate::function_facts::{ColdFacts, FunctionFacts, FunctionShape};

use crate::fast_tier::named_calls::BoundNames;
use crate::function_facts::FastState;
use crate::function_table::FunctionTable;
use crate::unit_caches::{CachedSite, Sites, UnitCache};

/// A function's position in the request's code table.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) struct FunctionIndex(pub(crate) u32);

/// A name, lowercased, as one number for the whole process: every file that
/// writes `->add(` gets the same key for `add` (see `phera_bytecode::name_keys`).
pub(crate) use phera_bytecode::NameKey;

/// A loaded file's position in the request's code table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UnitIndex(pub(crate) u32);

impl FunctionIndex {
    pub(crate) fn index(self) -> usize {
        self.0 as usize
    }
}

/// One loaded file: its bytecode and the request-local values made from it.
pub(crate) struct LoadedUnit {
    pub(crate) unit: Arc<CompiledUnit>,
    pub(crate) cache: UnitCache,
    /// The number of the file's top-level code; its functions follow it.
    first: FunctionIndex,
    /// The key of each of the file's names, lowercased; shared with the
    /// compiled file, which numbered them once.
    name_keys: Arc<[NameKey]>,
    /// The case-sensitive property key of each of the file's names.
    prop_keys: Arc<[phera_bytecode::PropKey]>,
    /// The key of each of the file's symbols (functions, classes, methods
    /// referred to by name), lowercased.
    symbol_keys: Arc<[NameKey]>,
    /// The key of each class the file declares, lowercased.
    class_keys: Arc<[NameKey]>,
    /// What running the file's top-level code does.
    top_level: TopLevel,
    /// Whether the worker gives the file the same numbers in every request.
    numbered: bool,
}

/// What the top-level code of a file does when it runs, once the functions
/// that PHP declares with the file are there.
///
/// ```php
/// <?php namespace App; final class Post extends Model { }    // One
/// <?php function title($post) { } function url($post) { }    // Nothing
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TopLevel {
    /// It returns 1.
    Nothing,
    /// It declares one class and returns 1.
    One(phera_bytecode::ClassId),
    /// It declares classes and returns 1.
    Several,
    /// Anything else.
    Code,
}

impl TopLevel {
    fn of(main: &Function) -> Self {
        let [
            declarations @ ..,
            Instruction::LoadInt { dst, value: 1 },
            Instruction::Return { src },
        ] = &main.instructions[..]
        else {
            return Self::Code;
        };
        if dst != src || !main.locals.is_empty() {
            return Self::Code;
        }
        match declarations {
            [] => Self::Nothing,
            [Instruction::DeclareClass { class }] => Self::One(*class),
            several => {
                let classes = |op: &Instruction| matches!(op, Instruction::DeclareClass { .. });
                match several.iter().all(classes) {
                    true => Self::Several,
                    false => Self::Code,
                }
            }
        }
    }
}

/// How many files the table keeps for requests that may load them again.
const MAX_FILES_ASIDE: usize = 4096;

/// Set in [`CodeTable::slots`] for a file that the running request has not
/// loaded: an earlier one did, and its entry waits in `units`. No request
/// comes near this many files.
const ASIDE: u32 = 1 << 31;

/// How many written site cells a request remembers. A property read that
/// keeps changing between two classes writes its cell each time, so a long
/// loop reaches this, and then the request's end discards every cell.
const MAX_WRITTEN_SITES: usize = 1 << 16;

/// The code of one request: every loaded file and every function in them.
pub(crate) struct CodeTable {
    /// The files of this request, and in a fork those that earlier requests
    /// loaded and this one has not (yet): see [`CodeTable::set_files_aside`].
    units: Vec<LoadedUnit>,
    /// The facts of every function by its number, which the worker gives
    /// (see `crate::worker_code`). It covers every number up to the highest
    /// this request uses, so it also holds placeholders for functions of
    /// files this request has not loaded: whether a function is declared in
    /// the request is the answer of `names`, never this vector's.
    ///
    /// A fork has its own copy, a vector read as it always was: sharing it
    /// with the snapshot (an `Rc<[FunctionFacts]>`) made every read of the
    /// facts dearer than a `Vec`'s, by more than the copy costs a fork (see
    /// the decision file of 2026-11-22).
    functions: Vec<FunctionFacts>,
    /// What fewer calls read about each function, at the same numbers as
    /// `functions` and always as long (see `crate::function_facts`).
    cold: Vec<ColdFacts>,
    worker: std::rc::Rc<crate::worker_code::WorkerCode>,
    /// The numbers this request leased, and those of the snapshot it was
    /// forked from, which it keeps alive.
    leases: Vec<std::rc::Rc<crate::worker_code::Leases>>,
    /// Where each loaded file is, by its process number
    /// (`UnitMetadata::id`): its position in `units` plus one, with [`ASIDE`]
    /// if only an earlier request loaded it, 0 if none has.
    slots: Vec<u32>,
    /// How many files of `units` have [`ASIDE`] set.
    aside: usize,
    /// Whether the request loaded another compile of a file in `units` that
    /// an earlier one left there: the file was edited.
    replaced_file: bool,
    /// Forked tables can be recycled. Only the original table may fold
    /// request bindings into facts inherited by every subsequent fork.
    forked: bool,
    /// Per-request site cells, allocated lazily only when a request writes a
    /// site not already satisfied by `base_sites`. Empty on warmed forks.
    sites: std::cell::RefCell<Vec<Option<Sites>>>,
    /// The cells of `sites` this request wrote, for its end (see
    /// [`CodeTable::keep_sites`]).
    written_sites: std::cell::RefCell<Vec<(FunctionIndex, u32)>>,
    /// How many PHP functions the snapshot has declared, once a request has
    /// left its cells in `sites`: with as many in this request, a name
    /// means what it meant then.
    settled_functions: Option<usize>,
    /// Fast guard so reads on warmed forks skip `sites.borrow()` completely
    /// and read directly from immutable `base_sites`.
    has_local_sites: std::cell::Cell<bool>,
    /// What the snapshot's functions had filled: immutable, shared by every
    /// fork via `Rc::clone`, read directly with zero `RefCell` borrows.
    base_sites: Option<std::rc::Rc<[Option<Sites>]>>,
    /// The name of each trait method composed into a class, which can differ
    /// from the name of the body it runs (`use T { foo as bar }`), by the
    /// method's number, sorted. Read only to name a function in an error or
    /// a trace, so it is a sorted array searched by number, held like the
    /// facts by a snapshot and its forks.
    trait_method_names: std::rc::Rc<Vec<(u32, std::rc::Rc<str>)>>,
    /// While a class links: the trait methods composed into it.
    imports: Option<Vec<crate::classes::worker_classes::Import>>,
    /// Lazily lowered Tier-2 compact functions indexed by `FunctionIndex`.
    fast_tier: std::cell::RefCell<Vec<crate::fast_tier::FastEntry>>,
    /// Guard so HTTP forks/rollbacks never touch `fast_tier.borrow()`.
    has_fast_tier: std::cell::Cell<bool>,
    /// The functions whose Tier-2 code calls others by name: what a name
    /// means can change between requests (see `fast_tier::named_calls`).
    fast_names: std::cell::RefCell<Vec<FunctionIndex>>,
    /// Per native function number, what the interpreter loop answers for a
    /// call prepared by `InitCall` (see `calls::fast_natives`): `0` not
    /// looked at yet, `1` nothing, `2` `strlen`, `3 + n` the pure built-in
    /// `n`.
    native_answers: std::cell::RefCell<Vec<u8>>,
    /// By function, its rests from Tier 2 (see [`Self::rest_from_fast`]) and
    /// from native code. They stay from one request to the next, which would
    /// find out the same again. They decide only when something is tried, so
    /// a number that another function has by then does no harm.
    fast_rests: std::cell::RefCell<Vec<Rest>>,
    /// Optional process-shared native AOT registry keyed by unit source hash.
    native_registry: Option<Arc<crate::native_aot::NativeAotRegistry>>,
    /// Flat table of AOT-compiled native Rust bodies indexed by `FunctionIndex`.
    /// Stays empty when no loaded unit matches `native_registry`.
    compiled_bodies: Vec<Option<crate::native_aot::CompiledBodyPair>>,
    /// Fast single-byte guard checked by `Machine::run`: false whenever no
    /// native AOT bodies are registered for this request.
    has_compiled_bodies: bool,
    /// Whether any of those bodies has a guarded form; without one the
    /// guarded loop runs as plain interpretation.
    has_guarded_bodies: bool,
    /// The build's AOT 2.0 program, as far as this request has loaded it.
    aot2: Option<Box<crate::aot2::Aot2Code>>,
    hot_recorder: Option<Box<std::cell::RefCell<crate::hot_profile::HotRecorder>>>,
    /// The functions that this request has declared, by name.
    pub(crate) names: FunctionTable,
}

impl Drop for CodeTable {
    fn drop(&mut self) {
        if self.records_hot() {
            self.collect_hot();
        }
    }
}

impl Default for CodeTable {
    /// A table with a numbering of its own (a command-line run, a test).
    fn default() -> Self {
        Self::for_worker(&std::rc::Rc::default())
    }
}

impl CodeTable {
    pub(crate) fn loaded_units(&self) -> impl Iterator<Item = &CompiledUnit> {
        self.units
            .iter()
            .filter(|loaded| !self.is_aside(loaded))
            .map(|loaded| loaded.unit.as_ref())
    }

    /// A request's table, numbered by its worker.
    pub(crate) fn for_worker(worker: &std::rc::Rc<crate::worker_code::WorkerCode>) -> Self {
        CodeTable {
            units: Vec::new(),
            functions: Vec::new(),
            cold: Vec::new(),
            worker: worker.clone(),
            leases: vec![crate::worker_code::Leases::new(worker)],
            slots: Vec::new(),
            aside: 0,
            replaced_file: false,
            forked: false,
            sites: std::cell::RefCell::new(Vec::new()),
            written_sites: std::cell::RefCell::new(Vec::new()),
            settled_functions: None,
            has_local_sites: std::cell::Cell::new(false),
            base_sites: None,
            trait_method_names: Default::default(),
            imports: None,
            fast_tier: std::cell::RefCell::new(Vec::new()),
            has_fast_tier: std::cell::Cell::new(false),
            fast_names: std::cell::RefCell::new(Vec::new()),
            native_answers: std::cell::RefCell::new(Vec::new()),
            fast_rests: std::cell::RefCell::new(Vec::new()),
            native_registry: None,
            compiled_bodies: Vec::new(),
            has_compiled_bodies: false,
            has_guarded_bodies: false,
            aot2: None,
            hot_recorder: None,
            names: FunctionTable::new(),
        }
    }

    pub(crate) fn set_hot_profile(
        &mut self,
        worker: std::rc::Rc<crate::hot_profile::HotProfileWorker>,
    ) {
        self.hot_recorder = Some(Box::new(std::cell::RefCell::new(
            crate::hot_profile::HotRecorder::new(worker),
        )));
    }

    pub(crate) fn records_hot(&self) -> bool {
        self.hot_recorder.is_some()
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn record_hot(&self, function: FunctionIndex) {
        self.hot_recorder
            .as_ref()
            .expect("profile enabled")
            .borrow_mut()
            .of(function)
            .calls += 1;
    }

    /// An instruction of `function` that is about to run.
    #[cold]
    #[inline(never)]
    pub(crate) fn record_step(
        &self,
        function: FunctionIndex,
        class_name: impl FnOnce(crate::classes::ClassIndex) -> String,
    ) {
        let Some(recorder) = &self.hot_recorder else {
            return;
        };
        let mut recorder = recorder.borrow_mut();
        let work = recorder.of(function);
        work.steps += 1;
        if work.steps == 1
            && self.is_from_trait(function)
            && let Some(class) = self.facts(function).class()
        {
            recorder.classes.insert(function.0, class_name(class));
        }
    }

    /// Whether this is the method of a trait in a class that uses it.
    fn is_from_trait(&self, function: FunctionIndex) -> bool {
        self.trait_method_names
            .binary_search_by_key(&function.0, |(method, _)| *method)
            .is_ok()
    }

    pub(crate) fn record_hot_if_enabled(&self, function: FunctionIndex) {
        if self.records_hot() {
            self.record_hot(function);
        }
    }

    #[cold]
    fn collect_hot(&mut self) {
        let Some(mut recorder) = self.hot_recorder.take() else {
            return;
        };
        let recorder_mut = recorder.get_mut();
        recorder_mut.worker.collect(|profile| {
            for (index, work) in recorder_mut.counts.drain(..).enumerate() {
                if work.calls == 0 {
                    continue;
                }
                let function = FunctionIndex(index as u32);
                let unit = self.unit(function);
                if let Some(source_hash) = unit.source_hash {
                    let ordinal = self.local(function).map_or(0, |local| local as u32 + 1);
                    profile.add(
                        source_hash,
                        ordinal,
                        work,
                        &self.function(function).name,
                        &unit.file,
                        recorder_mut
                            .classes
                            .remove(&function.0)
                            .map(|class| (class, work.calls)),
                    );
                }
            }
        });
        recorder_mut.classes.clear();
        self.hot_recorder = Some(recorder);
    }

    /// Attaches a native AOT registry and binds any units already loaded.
    pub(crate) fn set_native_registry(
        &mut self,
        registry: Arc<crate::native_aot::NativeAotRegistry>,
    ) {
        self.aot2 = registry
            .aot2()
            .map(|program| Box::new(crate::aot2::Aot2Code::new(program.clone())));
        self.native_registry = Some(registry);
        if !self.units.is_empty() {
            let loaded: Vec<(Arc<CompiledUnit>, FunctionIndex)> = self
                .units
                .iter()
                .map(|u| (u.unit.clone(), u.first))
                .collect();
            for (unit, first) in loaded {
                self.bind_unit_compiled_bodies(&unit, first);
            }
            if self
                .compiled_bodies
                .iter()
                .flatten()
                .any(|body| !body.defers_to_fast_tier && !body.hosted)
            {
                for loaded in &mut self.units {
                    loaded.cache.forget_leaf_sites();
                }
                self.fast_tier.get_mut().clear();
                self.has_fast_tier.set(false);
            }
        }
    }

    /// Returns the attached native AOT registry, if any.
    #[inline]
    pub(crate) fn native_registry(&self) -> Option<&Arc<crate::native_aot::NativeAotRegistry>> {
        self.native_registry.as_ref()
    }

    /// Whether any loaded function in this request has a native AOT body.
    #[inline(always)]
    pub(crate) fn has_compiled_bodies(&self) -> bool {
        self.has_compiled_bodies
    }

    /// Whether any loaded function has a native AOT body for the guarded
    /// loop.
    #[inline(always)]
    pub(crate) fn has_guarded_bodies(&self) -> bool {
        self.has_guarded_bodies
    }

    /// Looks up the native AOT compiled body for `function`, if registered.
    #[inline(always)]
    pub(crate) fn compiled_body(
        &self,
        function: FunctionIndex,
    ) -> Option<crate::native_aot::CompiledBodyPair> {
        self.compiled_bodies
            .get(function.index())
            .copied()
            .flatten()
    }

    /// Whether the loop with guard `G` enters a native AOT body for
    /// `function` at `ip` (see
    /// [`crate::native_aot::CompiledBodyPair::entered_at`]).
    #[inline(always)]
    pub(crate) fn runs_compiled<const G: bool>(&self, function: FunctionIndex, ip: usize) -> bool {
        self.compiled_body(function)
            .is_some_and(|body| body.entered_at::<G>(ip))
    }

    /// Populates `compiled_bodies` for all functions in `unit` whose source
    /// hash matches the attached [`NativeAotRegistry`].
    #[cold]
    #[inline(never)]
    fn bind_unit_compiled_bodies(&mut self, unit: &CompiledUnit, first: FunctionIndex) {
        let Some(registry) = &self.native_registry else {
            return;
        };
        let Some(source_hash) = unit.source_hash else {
            return;
        };
        let total = 1 + unit.functions.len();
        let start = first.index();
        if let Some(aot2) = &mut self.aot2 {
            aot2.bind(&source_hash, first, total);
            let end = start + total;
            if (start..end).any(|index| aot2.enters(FunctionIndex(index as u32))) {
                self.compiled_bodies
                    .resize(end.max(self.compiled_bodies.len()), None);
                for index in start..end {
                    if aot2.enters(FunctionIndex(index as u32)) {
                        self.compiled_bodies[index] =
                            Some(crate::native_aot::CompiledBodyPair::HOSTED);
                        self.has_compiled_bodies = true;
                    }
                }
            }
        }
        let Some(entries) = registry.unit_entries(&source_hash) else {
            return;
        };
        let end = start + total;
        if self.compiled_bodies.len() < end {
            self.compiled_bodies.resize(end, None);
        }
        for entry in entries {
            let ordinal = entry.ordinal as usize;
            if ordinal < total {
                let index = start + ordinal;
                if self.compiled_bodies[index].is_some_and(|body| body.hosted) {
                    continue;
                }
                self.compiled_bodies[index] = Some(entry.body);
                // A hand-written ABI body owns entry even when its PHP source
                // is a leaf. Generated bodies may defer to the interpreter.
                if !entry.body.defers_to_fast_tier {
                    self.functions[index].leaf = crate::function_facts::FunctionLeaf::None;
                    let flags = &self.functions[index].call_flags;
                    flags.set(flags.get() & !FunctionFacts::CALL_DIRECT_LEAF);
                }
                self.has_compiled_bodies = true;
                self.has_guarded_bodies |= entry.body.guarded.is_some();
            }
        }
    }

    #[inline(always)]
    pub(crate) fn aot2(&self) -> Option<&crate::aot2::Aot2Code> {
        self.aot2.as_deref()
    }

    #[inline(always)]
    pub(crate) fn enters_aot2(&self) -> bool {
        self.aot2.as_ref().is_some_and(|code| !code.is_off())
    }

    /// Gives the methods `class` got from traits their own AOT 2.0 bodies.
    #[cold]
    pub(crate) fn host_copies(
        &mut self,
        class: &crate::classes::Class,
        copies: &[crate::aot2::CopyRow],
    ) {
        for method in class.methods.values() {
            let crate::classes::MethodBody::User(function) = method.body else {
                continue;
            };
            let original = self.original_function(function);
            if original == function || self.facts(function).class() != Some(class.index) {
                continue;
            }
            let Some(code) = &mut self.aot2 else { return };
            let Some(source) = code.number(original) else {
                continue;
            };
            let Ok(found) = copies.binary_search_by_key(&source, |copy| copy.source) else {
                continue;
            };
            if code.bind_copy(copies[found].function, function) {
                let index = function.index();
                if self.compiled_bodies.len() <= index {
                    self.compiled_bodies.resize(index + 1, None);
                }
                self.compiled_bodies[index] = Some(crate::native_aot::CompiledBodyPair::HOSTED);
                self.has_compiled_bodies = true;
            }
        }
    }

    /// Something was declared that the AOT 2.0 bodies rule out.
    #[cold]
    pub(crate) fn stop_aot2(&mut self) {
        if let Some(code) = &mut self.aot2 {
            code.turn_off();
        }
        for index in 0..self.compiled_bodies.len() {
            if self.compiled_bodies[index].is_some_and(|body| body.hosted) {
                self.compiled_bodies[index] = None;
                self.allow_fast_tier(index);
            }
        }
    }

    /// The interpreter has to run a frame of `function`, which has an AOT 2.0
    /// body: from now on Tier 2 may help it.
    #[inline]
    pub(crate) fn share_with_fast_tier(&mut self, function: FunctionIndex) {
        if let Some(Some(body)) = self.compiled_bodies.get_mut(function.index())
            && body.hosted
            && !body.defers_to_fast_tier
        {
            body.defers_to_fast_tier = true;
            self.allow_fast_tier(function.index());
        }
    }

    /// Takes back that the function's compiled body kept Tier 2 away. What
    /// Tier 2 itself cannot run is [`FastState::Disabled`] as well.
    #[cold]
    fn allow_fast_tier(&mut self, index: usize) {
        use crate::fast_tier::FastEntry;
        let facts = self.functions.get(index);
        let gave_up = facts.is_some_and(|facts| facts.fast_state.get() == FastState::Disabled);
        if let Some(entry) = self.fast_tier.get_mut().get_mut(index)
            && matches!(entry, FastEntry::Ineligible)
            && !gave_up
        {
            *entry = FastEntry::Unchecked;
        }
    }

    /// The interpreter runs this function from now on.
    #[cold]
    pub(crate) fn disable_aot2(&mut self, function: FunctionIndex) {
        if let Some(code) = &mut self.aot2 {
            code.disable(function);
        }
        if let Some(body) = self.compiled_bodies.get_mut(function.index())
            && body.is_some_and(|body| body.hosted)
        {
            *body = None;
            self.allow_fast_tier(function.index());
        }
    }

    /// Starts recording the trait methods composed into a class being linked.
    pub(crate) fn begin_imports(&mut self) {
        self.imports = Some(Vec::new());
    }

    /// The trait methods composed since [`CodeTable::begin_imports`].
    pub(crate) fn end_imports(&mut self) -> Vec<crate::classes::worker_classes::Import> {
        self.imports.take().unwrap_or_default()
    }

    /// Keeps the number of a composed trait method for every request of the
    /// worker, instead of giving it back with this request.
    pub(crate) fn keep_import(&self, number: u32) {
        self.own_leases().keep(number);
    }

    /// Writes the facts of a trait method another request composed into a
    /// class this request now declares.
    pub(crate) fn write_import(
        &mut self,
        (number, source, name): &crate::classes::worker_classes::Import,
        scope: crate::classes::ClassIndex,
    ) {
        let index = *number as usize;
        self.copy_facts(FunctionIndex(*source), index, scope);
        self.name_trait_method(*number, name);
    }

    /// Records the name of the trait method `number`, unless it has it.
    fn name_trait_method(&mut self, number: u32, name: &str) {
        let position = self
            .trait_method_names
            .binary_search_by_key(&number, |(method, _)| *method);
        match position {
            Ok(found) if &*self.trait_method_names[found].1 == name => {}
            Ok(found) => std::rc::Rc::make_mut(&mut self.trait_method_names)[found].1 = name.into(),
            Err(at) => std::rc::Rc::make_mut(&mut self.trait_method_names)
                .insert(at, (number, name.into())),
        }
    }

    /// The worker's numbering this table uses.
    pub(crate) fn worker(&self) -> std::rc::Rc<crate::worker_code::WorkerCode> {
        self.worker.clone()
    }

    /// The general call path's description of a native function (see
    /// [`crate::worker_code::WorkerCode::native_callee`]).
    pub(crate) fn native_callee(
        &self,
        entry: phera_extension_api::FunctionEntry,
    ) -> crate::calls::call_state::Callee {
        self.worker.native_callee(entry)
    }

    /// The leases of this request, the last of `leases`.
    fn own_leases(&self) -> &crate::worker_code::Leases {
        self.leases
            .last()
            .expect("a code table always has its own leases")
    }

    pub(crate) fn next_unit_index(&self) -> UnitIndex {
        UnitIndex(self.units.len() as u32)
    }

    pub(crate) fn units_len(&self) -> usize {
        self.units.len()
    }

    pub(crate) fn functions_len(&self) -> usize {
        self.functions.len()
    }

    /// Extend only the snapshot's literal tables. A decline executes the
    /// original expression, including any class loading and diagnostics.
    pub(crate) fn link_string_arguments(
        &mut self,
        classes: &crate::classes::ClassTable,
        states: &crate::classes::class_state::ClassStates,
        cases: &crate::classes::enums::EnumCases,
    ) {
        use phera_bytecode::{ConstId, PathBase};
        let mut remaining = 64 * 1024usize;
        for loaded in &mut self.units {
            let constants = &loaded.cache.constants;
            let mut added = Vec::new();
            for (index, function) in loaded.unit.functions.iter().enumerate() {
                if function.instructions.len() < 11
                    || function.dynamic_scope
                    || function.is_generator
                {
                    continue;
                }
                let facts = &mut self.functions[loaded.first.index() + 1 + index];
                facts.instructions.link_string_arguments(|arg| {
                    let path = function.paths.get(arg.call.path.index())?;
                    let PathBase::Register(local) = path.base else {
                        return None;
                    };
                    if !path.steps.is_empty() || local.index() >= function.locals.len() {
                        return None;
                    }
                    let key = *loaded.symbol_keys.get(arg.class.index())?;
                    if key.is_relative() {
                        return None;
                    }
                    let linked = classes.by_key(key)?;
                    let property = *loaded.prop_keys.get(arg.name.index())?;
                    let reader = crate::calls::fast_class_constants::ConstantReader {
                        classes,
                        states,
                        cases,
                    };
                    let value = reader.read(None, linked, property)?;
                    let left = constants.get(arg.prefix.index())?.as_str_bytes()?;
                    let middle = value.as_str_bytes()?;
                    let right = constants.get(arg.suffix.index())?.as_str_bytes()?;
                    if left.is_empty() || middle.is_empty() || right.is_empty() {
                        return None;
                    }
                    let budget = remaining.checked_sub(left.len() + middle.len() + right.len())?;
                    for r in arg.scratch {
                        if !phera_compiler::string_scratch_dead(function, arg.call.next.into(), r) {
                            return None;
                        }
                    }
                    let id = ConstId((constants.len() + added.len()).try_into().ok()?);
                    remaining = budget;
                    added.push(phera_value::Value::String(
                        [left, middle, right].concat().into(),
                    ));
                    Some(id)
                });
            }
            if !added.is_empty() {
                let mut all = Vec::with_capacity(constants.len() + added.len());
                all.extend_from_slice(constants);
                all.append(&mut added);
                loaded.cache.constants = all.into();
            }
        }
        // Composition copied the original Code handle before snapshot
        // linking. Share the replacement plan as well. Relative class
        // names were excluded above, so this preserves the imported scope.
        for &(number, _) in self.trait_method_names.iter() {
            let source = self.original_function(FunctionIndex(number));
            let code = &self.facts(source).instructions;
            if !std::ptr::eq(
                code.as_ptr(),
                self.functions[number as usize].instructions.as_ptr(),
            ) {
                self.functions[number as usize].instructions = code.clone();
            }
        }
    }

    pub(crate) fn trait_method_names(&self) -> std::rc::Rc<Vec<(u32, std::rc::Rc<str>)>> {
        self.trait_method_names.clone()
    }

    /// Leaves the site cells this request wrote to the next one, as far as
    /// they say something about the snapshot only. `user_functions` is how
    /// many PHP functions the snapshot has, and `new_functions` whether the
    /// request has others. Must run while the request's files are still
    /// loaded.
    ///
    /// ```php
    /// namespace App;
    /// $user->name;       // the class and its slot: true in every request
    /// strlen($name);     // the global strlen, until a request declares
    ///                    // App\strlen before this call runs
    /// ```
    ///
    /// The second kind stays as [`CachedSite::GlobalBuiltin`] or
    /// [`CachedSite::Settled`], which a request confirms when it first gets
    /// to the site.
    fn keep_sites(
        &mut self,
        (units_len, functions_len): (usize, usize),
        (user_functions, new_functions): (usize, bool),
        classes: &crate::classes::ClassTable,
        new_aliases: bool,
    ) {
        use crate::builtin_guards::Resolution;
        use crate::calls::pending::LinkedFunction;
        let mut written = std::mem::take(self.written_sites.get_mut());
        let mut sites = std::mem::take(self.sites.get_mut());
        let is_kept = |function: FunctionIndex| {
            function.index() < functions_len
                && self.functions.get(function.index()).is_some_and(|facts| {
                    // A trait's method in a class of the request is
                    // code of the trait's file.
                    (facts.unit.0 as usize) < units_len
                        && facts.class().is_none_or(|class| !classes.is_own(class))
                })
        };
        for &(function, ip) in &written {
            if !is_kept(function) {
                sites[function.index()] = None;
                continue;
            }
            let Some(cell) = sites[function.index()]
                .as_deref_mut()
                .and_then(|cells| cells.get_mut(ip as usize))
            else {
                continue;
            };
            let value = std::mem::replace(cell, CachedSite::Empty);
            if let CachedSite::Function(_) = value {
                let facts = self.facts(function);
                self.cache(function).forget_site_call(facts, ip as usize);
            }
            // Another name for a class can stand in any of them.
            if new_aliases {
                continue;
            }
            *cell = match value {
                CachedSite::Property(entry) if !entry.names_own_class(classes) => {
                    CachedSite::Property(entry)
                }
                CachedSite::StaticCall(call)
                    if is_kept(call.function) && !classes.is_own(call.called) =>
                {
                    CachedSite::StaticCall(call)
                }
                CachedSite::BuiltinGuard(Resolution::Builtin) => CachedSite::GlobalBuiltin,
                CachedSite::Function(linked) => match &*linked {
                    // A function of the snapshot's files can still be one
                    // that this request declared: `if ($x) { function f() {} }`.
                    LinkedFunction::Php(target) if !new_functions && is_kept(*target) => {
                        CachedSite::Settled(linked)
                    }
                    LinkedFunction::Other(callee) if callee.is_built_in() => {
                        CachedSite::Settled(linked)
                    }
                    _ => CachedSite::Empty,
                },
                _ => CachedSite::Empty,
            };
        }
        if written.len() == MAX_WRITTEN_SITES {
            sites.clear();
        }
        written.clear();
        sites.truncate(functions_len);
        self.sites = std::cell::RefCell::new(sites);
        self.written_sites = std::cell::RefCell::new(written);
        self.settled_functions = Some(user_functions);
    }

    /// What the call before `ip` of `function` found in an earlier request.
    pub(crate) fn settled_function(
        &self,
        function: FunctionIndex,
        ip: usize,
    ) -> Option<crate::calls::pending::LinkedFunction> {
        self.read_site(function, ip, |site| match site {
            CachedSite::Settled(linked) => Some((**linked).clone()),
            _ => None,
        })
        .flatten()
    }

    /// Whether the names that earlier requests bound still mean the same,
    /// with `declared` PHP functions in this request.
    pub(crate) fn names_are_settled(&self, declared: usize) -> bool {
        self.settled_functions == Some(declared)
    }

    /// Rolls back request-local units, function facts, leases, and dirty caches
    /// to the originating snapshot's boundary so the table can be recycled.
    /// Answers whether a file was edited since another request loaded it.
    pub(crate) fn rollback_to_snapshot(
        &mut self,
        units_len: usize,
        functions_len: usize,
        trait_names: &std::rc::Rc<Vec<(u32, std::rc::Rc<str>)>>,
        (user_functions, new_functions): (usize, bool),
        classes: &crate::classes::ClassTable,
        (declared_classes, new_aliases): (usize, bool),
    ) -> bool {
        if self.records_hot() {
            self.collect_hot();
        }
        let discarded = self.written_sites.get_mut().len() == MAX_WRITTEN_SITES;
        self.keep_sites(
            (units_len, functions_len),
            (user_functions, new_functions),
            classes,
            new_aliases,
        );
        let replaced_file = self.replaced_file;
        let ending = crate::unit_caches::Ending::of(classes, declared_classes);
        if self.units.len() > units_len {
            self.set_files_aside(units_len, functions_len, &ending);
            if let Some(own) = self.leases.last_mut() {
                *own = crate::worker_code::Leases::new(&self.worker);
            }
        }
        if self.has_compiled_bodies && self.compiled_bodies.len() > functions_len {
            self.compiled_bodies.truncate(functions_len);
            self.has_compiled_bodies = self.compiled_bodies.iter().any(Option::is_some);
        }
        if let Some(code) = &mut self.aot2 {
            code.truncate(functions_len);
        }
        if self.has_fast_tier.get() {
            let mut fast = self.fast_tier.borrow_mut();
            if fast.len() > functions_len {
                fast.truncate(functions_len);
            }
        }
        self.forget_fast_names(new_functions);
        if self.trait_method_names.len() != trait_names.len() {
            self.trait_method_names = trait_names.clone();
        }
        // A function or another name for a class may be in any cell; a new
        // class is only in the files marked with it.
        let all = new_functions || new_aliases || discarded;
        for loaded in &mut self.units[..units_len] {
            loaded.cache.end_request(all, &ending);
        }
        replaced_file
    }

    /// Keeps the files that the finished request loaded, which the next one
    /// probably loads as well, with what their method and property sites
    /// found:
    ///
    /// ```php
    /// require 'Post.php';   // not loaded in the next request until it does this
    /// $post->save();        // the site then still knows Post and its save()
    /// ```
    ///
    /// The records of their functions stay as well, for [`CodeTable::load`]
    /// to renew: nothing reads them until then.
    ///
    /// Such a cell names classes by address and number, which stay theirs
    /// while something holds the compiled files that declare them. The table
    /// does: all those files are here, so the cells go when any of the files
    /// does.
    fn set_files_aside(
        &mut self,
        units_len: usize,
        functions_len: usize,
        ending: &crate::unit_caches::Ending,
    ) {
        let full = self.units.len() - units_len > MAX_FILES_ASIDE;
        if full || std::mem::take(&mut self.replaced_file) {
            self.forget_files_aside(units_len, functions_len);
            return;
        }
        let mut index = units_len;
        while let Some(loaded) = self.units.get_mut(index) {
            let slot = loaded
                .unit
                .metadata
                .as_ref()
                .filter(|_| loaded.numbered)
                .and_then(|metadata| self.slots.get_mut(metadata.id as usize));
            match slot {
                Some(slot) => {
                    if *slot & ASIDE == 0 {
                        loaded.cache.set_aside(ending);
                    }
                    *slot = (index as u32 + 1) | ASIDE;
                    index += 1;
                }
                // Code of an `eval()`: its numbers were this request's.
                None => {
                    self.units.swap_remove(index);
                }
            }
        }
        self.aside = self.units.len() - units_len;
    }

    /// Drops the files that earlier requests loaded, beyond the snapshot's
    /// `units_len`, with every cell that names a class of theirs, and the
    /// functions beyond its `functions_len`.
    pub(crate) fn forget_files_aside(&mut self, units_len: usize, functions_len: usize) {
        self.aside = 0;
        self.functions.truncate(functions_len);
        self.cold.truncate(functions_len);
        for loaded in self.units.drain(units_len..) {
            if let Some(metadata) = &loaded.unit.metadata
                && let Some(slot) = self.slots.get_mut(metadata.id as usize)
            {
                *slot = 0;
            }
        }
        for loaded in &mut self.units {
            loaded.cache.drop_receivers();
        }
    }

    /// Whether only an earlier request loaded the file.
    fn is_aside(&self, loaded: &LoadedUnit) -> bool {
        loaded
            .unit
            .metadata
            .as_ref()
            .and_then(|metadata| self.slots.get(metadata.id as usize))
            .is_some_and(|slot| slot & ASIDE != 0)
    }

    /// The position of a file that an earlier request left in `units`, which
    /// is this request's from now on.
    fn take_from_aside(&mut self, unit: &Arc<CompiledUnit>) -> Option<UnitIndex> {
        let slot = self.slots.get_mut(unit.metadata.as_ref()?.id as usize)?;
        let index = (*slot & !ASIDE).checked_sub(1)?;
        if *slot & ASIDE == 0 || !Arc::ptr_eq(&self.units.get(index as usize)?.unit, unit) {
            return None;
        }
        *slot = index + 1;
        self.aside -= 1;
        Some(UnitIndex(index))
    }

    /// Drops the Tier-2 code that is not right for another request, one that
    /// has not declared the functions that this one declared if there are
    /// `new_functions`.
    fn forget_fast_names(&mut self, new_functions: bool) {
        let names = self.fast_names.get_mut();
        if names.is_empty() {
            return;
        }
        let table = self.fast_tier.get_mut();
        let functions = &self.functions;
        names.retain(|function| {
            use crate::fast_tier::FastEntry;
            let index = function.index();
            let Some(entry) = table.get_mut(index) else {
                return false;
            };
            let stays = match entry {
                FastEntry::Compiled(fast) => match fast.bound_names {
                    BoundNames::None => return false,
                    BoundNames::Declared => !new_functions,
                    BoundNames::Request => false,
                },
                _ => return false,
            };
            if !stays {
                *entry = FastEntry::Unchecked;
                // By the time a loop has run for a while, its calls have
                // found their functions again.
                let facts = &functions[index];
                facts.reset_state();
            }
            stays
        });
    }

    /// Empty placeholder table with zero heap allocations, used when moving a
    /// clean `CodeTable` out of a dropping `Vm` back into a snapshot pool.
    pub(crate) fn detached(&self) -> Self {
        CodeTable {
            units: Vec::new(),
            functions: Vec::new(),
            cold: Vec::new(),
            worker: self.worker.clone(),
            leases: Vec::new(),
            slots: Vec::new(),
            aside: 0,
            replaced_file: false,
            forked: false,
            sites: std::cell::RefCell::new(Vec::new()),
            written_sites: std::cell::RefCell::new(Vec::new()),
            settled_functions: None,
            has_local_sites: std::cell::Cell::new(false),
            base_sites: None,
            trait_method_names: Default::default(),
            imports: None,
            fast_tier: std::cell::RefCell::new(Vec::new()),
            has_fast_tier: std::cell::Cell::new(false),
            fast_names: std::cell::RefCell::new(Vec::new()),
            native_answers: std::cell::RefCell::new(Vec::new()),
            fast_rests: std::cell::RefCell::new(Vec::new()),
            native_registry: None,
            compiled_bodies: Vec::new(),
            has_compiled_bodies: false,
            has_guarded_bodies: false,
            aot2: None,
            hot_recorder: None,
            names: self.names.forked(),
        }
    }

    /// Adds a compiled file and numbers its functions, or finds it when it
    /// was loaded before. Returns the number of its top-level code.
    pub(crate) fn load(&mut self, unit: &Arc<CompiledUnit>) -> FunctionIndex {
        // The table holds every unit it has: one with a single owner, the
        // code of an `eval()`, is new.
        if Arc::strong_count(unit) > 1
            && let Some(loaded) = self.find(unit)
        {
            return loaded.first;
        }
        let known = self.take_from_aside(unit);
        let index = known.unwrap_or_else(|| self.next_unit_index());
        let (parts, numbered) = self.worker.load(unit, self.own_leases());
        let first = parts.first;
        let start = first.index();
        // A compiled body can have changed the records of an earlier request.
        if known.is_some() && self.native_registry.is_none() {
            for facts in &mut self.functions[start..start + parts.facts.len()] {
                facts.renew(index);
            }
            return first;
        }
        // Units usually arrive in numbering order. Only gaps need dummy
        // facts. Clone into the final slots, keeping mutable cells local.
        self.cover(start);
        let overlap = (self.functions.len() - start).min(parts.facts.len());
        let (existing, new) = parts.facts.split_at(overlap);
        for (offset, (mut facts, cold)) in existing.iter().cloned().enumerate() {
            facts.unit = index;
            self.put_facts(start + offset, (facts, cold));
        }
        self.functions.reserve(new.len());
        self.cold.reserve(new.len());
        for (mut facts, cold) in new.iter().cloned() {
            facts.unit = index;
            self.functions.push(facts);
            self.cold.push(cold);
        }
        if known.is_none() {
            self.add_unit(unit, &parts, numbered);
        }
        if self.native_registry.is_some() {
            self.bind_unit_compiled_bodies(unit, first);
        }
        first
    }

    /// The entry of a file that no request of this table loaded before.
    fn add_unit(&mut self, unit: &Arc<CompiledUnit>, parts: &LoadParts, numbered: bool) {
        // The code of an `eval()` has no metadata and is never set aside.
        if let Some(metadata) = &unit.metadata {
            if self.aside > 0 {
                let edited = |old: &LoadedUnit| old.unit.file == unit.file && self.is_aside(old);
                self.replaced_file |= self.units.iter().any(edited);
            }
            // A copy of a numbered file: its classes do not last either.
            self.replaced_file |= !numbered;
            let id = metadata.id as usize;
            if self.slots.len() <= id {
                self.slots.resize(id + 1, 0);
            }
            self.slots[id] = self.next_unit_index().0 + 1;
        }
        self.units.push(LoadedUnit {
            unit: unit.clone(),
            cache: parts.cache.without_cells(),
            first: parts.first,
            name_keys: parts.name_keys.clone(),
            prop_keys: parts.prop_keys.clone(),
            symbol_keys: parts.symbol_keys.clone(),
            class_keys: parts.class_keys.clone(),
            top_level: parts.top_level,
            numbered,
        });
    }

    /// The key of symbol `symbol` of the file `function` belongs to.
    #[inline]
    pub(crate) fn unit_symbol_key(
        &self,
        function: FunctionIndex,
        symbol: phera_bytecode::SymbolId,
    ) -> NameKey {
        self.loaded(function).symbol_keys[symbol.index()]
    }

    /// The request's class identity for an absolute bytecode operand.
    #[inline]
    pub(crate) fn unit_symbol_class_index(
        &self,
        function: FunctionIndex,
        symbol: phera_bytecode::SymbolId,
        classes: &crate::classes::ClassTable,
    ) -> Option<crate::classes::ClassIndex> {
        let loaded = self.loaded(function);
        loaded.cache.class_links.resolve(
            symbol.index(),
            &loaded.symbol_keys,
            classes,
            &loaded.cache.marks,
        )
    }

    #[inline]
    pub(crate) fn unit_symbol_class<'c>(
        &self,
        function: FunctionIndex,
        symbol: phera_bytecode::SymbolId,
        classes: &'c crate::classes::ClassTable,
    ) -> Option<&'c std::rc::Rc<crate::classes::Class>> {
        self.unit_symbol_class_index(function, symbol, classes)
            .map(|index| classes.class(index))
    }

    /// A named member of a compiled class-type declaration.
    #[inline]
    pub(crate) fn unit_type_class_index(
        &self,
        function: FunctionIndex,
        name: phera_bytecode::NameId,
        classes: &crate::classes::ClassTable,
    ) -> Option<crate::classes::ClassIndex> {
        let loaded = self.loaded(function);
        loaded.cache.type_class_links.resolve(
            name.index(),
            &loaded.name_keys,
            classes,
            &loaded.cache.marks,
        )
    }

    /// The key of the name of class `class` of the file `function` belongs to.
    #[inline]
    pub(crate) fn unit_class_key(
        &self,
        function: FunctionIndex,
        class: phera_bytecode::ClassId,
    ) -> NameKey {
        self.loaded(function).class_keys[class.index()]
    }

    /// The key of name `name` of the file `function` belongs to.
    #[inline]
    pub(crate) fn unit_name_key(
        &self,
        function: FunctionIndex,
        name: phera_bytecode::NameId,
    ) -> NameKey {
        self.loaded(function).name_keys[name.index()]
    }

    /// The case-sensitive property key of name `name` of the file `function` belongs to.
    #[inline]
    pub(crate) fn unit_prop_key(
        &self,
        function: FunctionIndex,
        name: phera_bytecode::NameId,
    ) -> phera_bytecode::PropKey {
        self.loaded(function).prop_keys[name.index()]
    }

    /// What the top-level code of `function`'s file does.
    pub(crate) fn top_level(&self, function: FunctionIndex) -> TopLevel {
        self.loaded(function).top_level
    }

    /// The number of function `local` of the file whose top-level code is `first`.
    pub(crate) fn declared(&self, first: FunctionIndex, local: usize) -> FunctionIndex {
        FunctionIndex(first.0 + 1 + local as u32)
    }

    /// The file, if this request loaded it: by its process number, or for a
    /// file compiled without metadata (command line, `eval`) by a search.
    fn find(&self, unit: &Arc<CompiledUnit>) -> Option<&LoadedUnit> {
        match &unit.metadata {
            Some(metadata) => {
                let slot = *self.slots.get(metadata.id as usize)?;
                if slot & ASIDE != 0 {
                    return None;
                }
                let loaded = self.units.get(slot.checked_sub(1)? as usize)?;
                Arc::ptr_eq(&loaded.unit, unit).then_some(loaded)
            }
            None => self
                .units
                .iter()
                .rev()
                .find(|loaded| Arc::ptr_eq(&loaded.unit, unit)),
        }
    }

    /// The number of a body of an already loaded unit; `None` is top-level code.
    pub(crate) fn index_in(&self, unit: &Arc<CompiledUnit>, local: Option<usize>) -> FunctionIndex {
        let first = self
            .find(unit)
            .map_or(FunctionIndex(0), |loaded| loaded.first);
        match local {
            Some(local) => self.declared(first, local),
            None => first,
        }
    }

    /// Function `local` of the file whose top-level code is `first`, with its
    /// facts; `None` if the file has no such function.
    #[inline]
    pub(crate) fn declared_facts(
        &self,
        first: FunctionIndex,
        local: usize,
    ) -> Option<(FunctionIndex, &FunctionFacts)> {
        let function = self.declared(first, local);
        let facts = self.functions.get(function.index())?;
        (facts.unit_first == first).then_some((function, facts))
    }

    /// Record that `function` is a method of `class`, once the class is linked.
    pub(crate) fn set_declaring_class(
        &mut self,
        function: FunctionIndex,
        class: crate::classes::ClassIndex,
    ) {
        self.functions[function.index()].set_class(class);
    }

    /// Flattened methods share immutable instructions and own their scope and static cells.
    fn import_trait_body(
        &mut self,
        source: FunctionIndex,
        scope: crate::classes::ClassIndex,
    ) -> FunctionIndex {
        let function = FunctionIndex(self.worker.lease_one(self.own_leases()));
        self.copy_facts(source, function.index(), scope);
        function
    }

    pub(crate) fn import_trait_method(
        &mut self,
        source: FunctionIndex,
        scope: crate::classes::ClassIndex,
        name: String,
    ) -> FunctionIndex {
        let function = self.import_trait_body(source, scope);
        if let Some(imports) = &mut self.imports {
            imports.push((function.0, source.0, name.clone()));
        }
        self.name_trait_method(function.0, &name);
        function
    }

    pub(crate) fn function_name(&self, function: FunctionIndex) -> &str {
        match self
            .trait_method_names
            .binary_search_by_key(&function.0, |(method, _)| *method)
        {
            Ok(found) => &self.trait_method_names[found].1,
            Err(_) => self.function(function).name.as_str(),
        }
    }

    /// Whether `function` is a copy of a trait's method, with a name of its own.
    #[inline]
    pub(crate) fn has_trait_name(&self, function: FunctionIndex) -> bool {
        !self.trait_method_names.is_empty()
            && self
                .trait_method_names
                .binary_search_by_key(&function.0, |(method, _)| *method)
                .is_ok()
    }

    /// Composed methods reached through multiple traits can share the original body.
    pub(crate) fn original_function(&self, source: FunctionIndex) -> FunctionIndex {
        let facts = self.facts(source);
        facts.local().map_or(facts.unit_first, |local| {
            self.declared(facts.unit_first, local as usize)
        })
    }

    #[inline]
    pub(crate) fn facts(&self, function: FunctionIndex) -> &FunctionFacts {
        &self.functions[function.index()]
    }

    /// What fewer calls read about `function`: its parameters' type masks
    /// and by-reference bits.
    #[inline]
    pub(crate) fn cold_facts(&self, function: FunctionIndex) -> &ColdFacts {
        &self.cold[function.index()]
    }

    /// The declared built-in types of each parameter of `function`.
    #[inline]
    pub(crate) fn parameter_masks(&self, function: FunctionIndex) -> &[phera_bytecode::TypeMask] {
        &self.cold[function.index()].parameter_masks
    }

    /// Whether parameter `index` of `function` is declared, by reference and
    /// not variadic.
    pub(crate) fn takes_reference(&self, function: FunctionIndex, index: usize) -> bool {
        self.cold_facts(function)
            .takes_reference(self.facts(function), index)
    }

    /// The first 64 parameters of `function` that take a reference and are
    /// not variadic, a bit for each.
    #[inline]
    pub(crate) fn references(&self, function: FunctionIndex) -> u64 {
        self.cold_facts(function).by_reference
    }

    /// Writes both records of a function at `index`.
    fn put_facts(&mut self, index: usize, (facts, cold): (FunctionFacts, ColdFacts)) {
        self.functions[index] = facts;
        self.cold[index] = cold;
    }

    /// Copies the records of `source` to `index`, as a method of `scope`.
    fn copy_facts(
        &mut self,
        source: FunctionIndex,
        index: usize,
        scope: crate::classes::ClassIndex,
    ) {
        let mut facts = self.facts(source).clone();
        facts.set_class(scope);
        facts.bound_groups.set(0);
        let cold = self.cold_facts(source).clone();
        self.cover(index + 1);
        self.put_facts(index, (facts, cold));
        if self.has_compiled_bodies
            && let Some(compiled) = self.compiled_body(source)
            && !compiled.hosted
        {
            if self.compiled_bodies.len() <= index {
                self.compiled_bodies.resize(index + 1, None);
            }
            self.compiled_bodies[index] = Some(compiled);
        }
    }

    /// Makes room for numbers up to `end`, with placeholders.
    fn cover(&mut self, end: usize) {
        if self.functions.len() < end {
            let (facts, cold) = FunctionFacts::placeholder();
            self.functions.resize(end, facts);
            self.cold.resize(end, cold);
        }
    }

    /// Reads the cached site for `function` at `ip`.
    ///
    /// On warmed forks (`!has_local_sites`), reads directly from immutable
    /// `base_sites` with zero `RefCell` borrows and zero allocations.
    #[inline(always)]
    pub(crate) fn read_site<R>(
        &self,
        function: FunctionIndex,
        ip: usize,
        visit: impl FnOnce(&CachedSite) -> R,
    ) -> Option<R> {
        if !self.has_local_sites.get() {
            let site = self
                .base_sites
                .as_ref()?
                .get(function.index())?
                .as_deref()?
                .get(ip)?;
            return Some(visit(site));
        }
        self.read_site_local(function, ip, visit)
    }

    #[inline]
    fn read_site_local<R>(
        &self,
        function: FunctionIndex,
        ip: usize,
        visit: impl FnOnce(&CachedSite) -> R,
    ) -> Option<R> {
        if let Ok(sites) = self.sites.try_borrow()
            && let Some(cells) = sites.get(function.index()).and_then(Option::as_deref)
        {
            return cells.get(ip).map(visit);
        }
        let site = self
            .base_sites
            .as_ref()?
            .get(function.index())?
            .as_deref()?
            .get(ip)?;
        Some(visit(site))
    }

    /// Keep PHP's first binding per instruction. Once every guard in a
    /// group has resolved globally, later declarations cannot change any of
    /// them. A recycled fork may inherit this fact but must not publish one.
    #[cold]
    pub(crate) fn write_builtin_site(
        &self,
        function: FunctionIndex,
        ip: usize,
        resolution: crate::builtin_guards::Resolution,
    ) {
        use crate::builtin_guards::Resolution;
        self.write_site(function, ip, CachedSite::BuiltinGuard(resolution));
        if self.forked || !matches!(resolution, Resolution::Builtin) {
            return;
        }
        let facts = self.facts(function);
        // A first hit scans at most one small body. Keep generated files
        // with thousands of distinct guards on the constant-time site path.
        if facts.instructions.len() > 1024 {
            return;
        }
        let sites = self.sites.borrow();
        let Some(cells) = sites.get(function.index()).and_then(Option::as_deref) else {
            return;
        };
        let bit = FunctionFacts::builtin_bit(ip);
        if facts
            .instructions
            .iter()
            .enumerate()
            .skip((ip - 1) % FunctionFacts::GUARD_GROUPS)
            .step_by(FunctionFacts::GUARD_GROUPS)
            .all(|(index, op)| {
                !matches!(op, Instruction::GuardBuiltin { .. })
                    || matches!(
                        cells.get(index + 1),
                        Some(CachedSite::BuiltinGuard(Resolution::Builtin))
                    )
            })
        {
            facts.bound_groups.set(facts.bound_groups.get() | bit);
        }
    }

    /// Stores `value` in the request-local site cell for `function` at `ip`,
    /// initializing that function's site slice lazily on its first write.
    #[cold]
    #[inline(never)]
    pub(crate) fn write_site(&self, function: FunctionIndex, ip: usize, value: CachedSite) {
        let index = function.index();
        if index >= self.functions.len() {
            return;
        }
        let mut sites = self.sites.borrow_mut();
        if sites.len() <= index {
            sites.resize_with(index + 1, || None);
        }
        let cells = sites[index].get_or_insert_with(|| self.make_sites(function));
        if let Some(cell) = cells.get_mut(ip) {
            *cell = value;
            self.has_local_sites.set(true);
            if self.forked {
                let mut written = self.written_sites.borrow_mut();
                if written.len() < MAX_WRITTEN_SITES {
                    written.push((function, ip as u32));
                }
            }
        }
    }

    /// The cells of a function on its first local site write: those the
    /// snapshot filled that a request may use, else empty ones.
    #[cold]
    #[inline(never)]
    fn make_sites(&self, function: FunctionIndex) -> Sites {
        let instructions = self.facts(function).instructions.len();
        let known = self
            .base_sites
            .as_ref()
            .and_then(|base| base.get(function.index()))
            .and_then(Option::as_deref);
        match known {
            Some(cells) if cells.len() == instructions + 1 => {
                crate::unit_caches::frozen_sites(cells)
            }
            _ => crate::unit_caches::empty_sites(instructions),
        }
    }

    fn loaded(&self, function: FunctionIndex) -> &LoadedUnit {
        &self.units[self.facts(function).unit.0 as usize]
    }

    /// Roughly what a request needs for a file it runs: the code, and the
    /// request's own tables for it.
    pub(crate) fn bytes_to_run(unit: &CompiledUnit) -> u64 {
        let functions = std::iter::once(&unit.main).chain(&unit.functions);
        let tables = functions
            .map(|function| {
                size_of::<FunctionFacts>()
                    + size_of::<ColdFacts>()
                    + function.instructions.len() * size_of::<CachedSite>()
            })
            .sum::<usize>();
        unit.memory_bytes() + (size_of::<LoadedUnit>() + tables) as u64
    }

    /// The compiled file a function belongs to.
    pub(crate) fn unit(&self, function: FunctionIndex) -> &Arc<CompiledUnit> {
        &self.loaded(function).unit
    }

    pub(crate) fn known_unit(&self, function: FunctionIndex) -> Option<&Arc<CompiledUnit>> {
        let facts = self.functions.get(function.index())?;
        self.units.get(facts.unit.0 as usize).map(|unit| &unit.unit)
    }

    /// The request-local values made from that file (names, literals, sites).
    #[inline]
    pub(crate) fn cache(&self, function: FunctionIndex) -> &UnitCache {
        &self.loaded(function).cache
    }

    /// The dispatch loop already holds the active function's facts.
    #[inline]
    pub(crate) fn unit_cache(&self, facts: &FunctionFacts) -> &UnitCache {
        &self.units[facts.unit.0 as usize].cache
    }

    /// The function's number within its file; `None` for top-level code.
    pub(crate) fn local(&self, function: FunctionIndex) -> Option<usize> {
        self.facts(function).local().map(|local| local as usize)
    }

    /// The function's bytecode, its file's request-local cache and its
    /// facts, from one lookup of the facts.
    #[inline(always)]
    pub(crate) fn function_parts(
        &self,
        function: FunctionIndex,
    ) -> (&Function, &UnitCache, &FunctionFacts) {
        let facts = self.facts(function);
        let loaded = &self.units[facts.unit.0 as usize];
        let local = facts.local().map(|local| local as usize);
        (body(&loaded.unit, local), &loaded.cache, facts)
    }

    /// The function's bytecode.
    pub(crate) fn function(&self, function: FunctionIndex) -> &Function {
        body(self.unit(function), self.local(function))
    }

    /// The bytecode of the function that `facts` belongs to.
    #[inline(always)]
    pub(crate) fn function_of(&self, facts: &FunctionFacts) -> &Function {
        let unit = &self.units[facts.unit.0 as usize].unit;
        body(unit, facts.local().map(|local| local as usize))
    }

    /// The function's instructions, which the interpreter loop borrows.
    /// They are read from the function's facts, not through its file, on
    /// every call and return.
    #[inline]
    pub(crate) fn instructions(&self, function: FunctionIndex) -> &[Instruction] {
        &self.facts(function).instructions
    }

    /// Borrow the Tier-2 compiled function table, lazily lowering `function`
    /// (and its direct callees) on first encounter. Returns `None` if `function`
    /// is ineligible for Tier 2.
    pub(crate) fn ensure_fast(
        &self,
        function: FunctionIndex,
    ) -> Option<std::cell::Ref<'_, [crate::fast_tier::FastEntry]>> {
        use crate::fast_tier::FastEntry;
        let idx = function.index();
        {
            let table = self.fast_tier.borrow();
            match table.get(idx) {
                Some(FastEntry::Compiled(_)) => {
                    return Some(std::cell::Ref::map(table, Vec::as_slice));
                }
                Some(FastEntry::Ineligible) => return None,
                _ => {}
            }
        }
        self.compile_fast_transitive(function);
        let table = self.fast_tier.borrow();
        if matches!(table.get(idx), Some(FastEntry::Compiled(_))) {
            Some(std::cell::Ref::map(table, Vec::as_slice))
        } else {
            None
        }
    }

    /// Tier 2 stopped in a loop of `function` for native code to go on with
    /// it, which it did if `accepted`.
    pub(crate) fn handed_over(&self, function: FunctionIndex, accepted: bool) {
        if let Some(crate::fast_tier::FastEntry::Compiled(fast)) =
            self.fast_tier.borrow().get(function.index())
            && let Some(hand_over) = &fast.hand_over
        {
            hand_over.done(accepted);
        }
    }

    /// Tier 2 offered a loop to native code: whether it `ran`, and for long.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    pub(crate) fn offered(
        &self,
        offered: crate::fast_tier::stack::Offered,
        ran: bool,
        long_enough: bool,
    ) {
        if let Some(crate::fast_tier::FastEntry::Compiled(fast)) =
            self.fast_tier.borrow().get(offered.function.index())
        {
            use crate::fast_tier::stack::OfferPlace;
            match offered.place {
                OfferPlace::Numbers(index) => {
                    if let Some(offer) = &fast.offers[index] {
                        offer.done(long_enough);
                    }
                }
                OfferPlace::Calls(index) => fast.loop_offers[index].done(ran, long_enough),
            }
        }
    }

    /// A counter or array kernel handles the whole loop in Tier 2. Prefer it
    /// over native code that would call Rust for each individual operation.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    pub(crate) fn has_loop_kernel(&self, function: FunctionIndex, ip: usize) -> bool {
        match self.fast_tier.borrow().get(function.index()) {
            Some(crate::fast_tier::FastEntry::Compiled(fast)) => {
                use crate::fast_tier::Op;
                fast.counts_at_once(ip)
                    || fast
                        .bc_to_fast
                        .get(ip)
                        .and_then(|&at| fast.ops.get(usize::from(at)))
                        .is_some_and(|op| {
                            matches!(
                                op.op,
                                Op::ArrAddFromArrLoop
                                    | Op::ArrSetRegStepLoop
                                    | Op::Arr2DMulAddLoop
                                    | Op::ArrUnsetStepLoop
                            )
                        })
            }
            _ => false,
        }
    }

    /// Lazily compile a newly reached Tier-2 callee (e.g. a cross-unit method
    /// or constructor) without requiring it to contain its own hot loop.
    #[cold]
    #[inline(never)]
    pub(crate) fn compile_fast_callee(&self, function: FunctionIndex) {
        self.compile_fast_transitive_with(function, false);
    }

    /// Whether no compiled body always runs in the place of `function`.
    pub(crate) fn is_for_fast_tier(&self, function: FunctionIndex) -> bool {
        !self.has_compiled_bodies
            || self
                .compiled_body(function)
                .is_none_or(|body| body.defers_to_fast_tier)
    }

    #[cold]
    #[inline(never)]
    fn compile_fast_transitive(&self, root: FunctionIndex) {
        self.compile_fast_transitive_with(root, true);
    }

    #[cold]
    #[inline(never)]
    fn compile_fast_transitive_with(&self, root: FunctionIndex, require_root_hot: bool) {
        use crate::fast_tier::FastEntry;
        let mut queue = std::collections::VecDeque::new();
        queue.push_back((root, require_root_hot));
        while let Some((func_idx, require_hot)) = queue.pop_front() {
            let idx = func_idx.index();
            if idx >= self.functions.len() || self.functions[idx].unit.0 == u32::MAX {
                continue;
            }
            // A hand-written compiled body always runs, so Tier 2 never
            // compiles its function. A lowered one leaves the function to
            // Tier 2 when Tier 2 takes it.
            if !self.is_for_fast_tier(func_idx) {
                let mut table = self.fast_tier.borrow_mut();
                if table.len() <= idx {
                    table.resize(idx + 1, FastEntry::Unchecked);
                }
                table[idx] = FastEntry::Ineligible;
                self.has_fast_tier.set(true);
                continue;
            }
            {
                let table = self.fast_tier.borrow();
                if matches!(
                    table.get(idx),
                    Some(FastEntry::Compiled(_) | FastEntry::Ineligible)
                ) {
                    continue;
                }
            }
            let lowered = self.lower_for_request(func_idx, require_hot);
            let mut table = self.fast_tier.borrow_mut();
            if table.len() <= idx {
                table.resize(idx + 1, FastEntry::Unchecked);
            }
            self.has_fast_tier.set(true);
            match lowered {
                Some((fast, callees)) => {
                    if fast.bound_names != BoundNames::None {
                        self.fast_names.borrow_mut().push(func_idx);
                    }
                    table[idx] = FastEntry::Compiled(fast);
                    drop(table);
                    for callee in callees {
                        queue.push_back((callee, false));
                    }
                }
                None => {
                    table[idx] = FastEntry::Ineligible;
                    if let Some(facts) = self.functions.get(idx) {
                        facts.fast_state.set(FastState::Disabled);
                    }
                }
            }
        }
    }

    /// Share only code that names no request binding. A direct callee
    /// belongs to the same numbered unit and is checked in this request's
    /// queue. Closures have mutable binding scope and trait copies have
    /// leased numbers. Neither may write a body into the file template.
    fn lower_for_request(&self, function: FunctionIndex, require_hot: bool) -> Option<Lowered> {
        use crate::fast_tier::lower::lower_function;
        use crate::function_facts::FastCandidate;
        let unit = self.unit(function);
        let Some(metadata) = &unit.metadata else {
            return lower_function(self, function, require_hot);
        };
        if self.forked
            || self.native_registry.is_some()
            || self.original_function(function) != function
            || self.function(function).name.starts_with("{closure:")
            // Only reuse a late loop as a root if it passed the extra
            // candidate checks when lowered as a root.
            || (require_hot && self.facts(function).fast_candidate == FastCandidate::None)
            || (!require_hot && self.facts(function).fast_candidate == FastCandidate::Late)
        {
            return lower_function(self, function, require_hot);
        }
        let Some(parts) = self.worker.template(metadata.id) else {
            return lower_function(self, function, require_hot);
        };
        if parts.first != self.facts(function).unit_first {
            return lower_function(self, function, require_hot);
        }
        let mut bodies = parts.lowered.borrow_mut();
        match bodies.binary_search_by_key(&function.0, |(fast, _)| fast.index.0) {
            Ok(slot) => Some(bodies[slot].clone()),
            Err(slot) => {
                let body = lower_function(self, function, require_hot)?;
                if body.0.bound_names == BoundNames::None {
                    bodies.insert(slot, body.clone());
                }
                Some(body)
            }
        }
    }

    /// What the loop answers for a prepared call of native function `id`
    /// (`0` when it has not looked yet; see the field `native_answers`).
    #[inline]
    pub(crate) fn native_answer(&self, id: phera_extension_api::NativeId) -> u8 {
        self.native_answers
            .try_borrow()
            .ok()
            .and_then(|answers| answers.get(id.0 as usize).copied())
            .unwrap_or(0)
    }

    /// Records [`Self::native_answer`] for native function `id`.
    #[cold]
    #[inline(never)]
    pub(crate) fn set_native_answer(&self, id: phera_extension_api::NativeId, answer: u8) {
        if let Ok(mut answers) = self.native_answers.try_borrow_mut() {
            let index = id.0 as usize;
            if answers.len() <= index {
                answers.resize(index + 1, 0);
            }
            answers[index] = answer;
        }
    }

    /// The rounds that a function with only `foreach` loops runs before Tier 2
    /// compiles it, which costs as much as some hundreds of rounds.
    const LATE_AFTER: u16 = 1024;

    /// Tier 2 left `function` soon after it took over `entry`, which is the
    /// same one or a caller, and not for the first time. Both rest: `entry`
    /// too, as its loop would otherwise come straight back. Each rest is twice
    /// as long as the one before, so a loop that leaves every round soon pays
    /// for going in and out once in some thousands of rounds.
    #[cold]
    #[inline(never)]
    pub(crate) fn rest_from_fast(&self, function: FunctionIndex, entry: FunctionIndex) {
        let mut rests = self.fast_rests.borrow_mut();
        let length = (Rest::of(&mut rests, function).length * 2).clamp(64, 4096);
        for resting in [function, entry] {
            let rest = Rest::of(&mut rests, resting);
            (rest.length, rest.left) = (length, length);
            self.facts(resting).fast_state.set(FastState::Resting);
        }
    }

    /// Whether `function` still rests from Tier 2 after `rounds` more rounds
    /// of a loop in the interpreter. One that is `late` starts with a rest.
    #[cold]
    pub(crate) fn still_rests(&self, function: FunctionIndex, rounds: usize, late: bool) -> bool {
        let mut rests = self.fast_rests.borrow_mut();
        let rest = Rest::of(&mut rests, function);
        if late && rest.length == 0 {
            (rest.length, rest.left) = (32, Self::LATE_AFTER);
        }
        let left = &mut rest.left;
        *left = left.saturating_sub(u16::try_from(rounds).unwrap_or(u16::MAX));
        *left > 0
    }
}

#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
impl CodeTable {
    /// Whether `function` stays out of native code this time, because its
    /// loops were too short to pay for the way in and out. It is asked when
    /// the function is called, and apart from that inside a loop that has been
    /// `looping` for a while.
    pub(crate) fn rests_from_native(&self, function: FunctionIndex, looping: bool) -> bool {
        let mut rests = self.fast_rests.borrow_mut();
        let left = &mut Rest::of(&mut rests, function).native[usize::from(looping)].1;
        let rests = *left > 0;
        *left = left.saturating_sub(1);
        rests
    }

    /// Native code ran for `function`. After a short time the function is left
    /// out, twice as long as the time before. A loop that is running already
    /// comes by only every 64 rounds or more, so that one waits less often.
    pub(crate) fn native_ran(&self, function: FunctionIndex, looping: bool, long_enough: bool) {
        let mut rests = self.fast_rests.borrow_mut();
        let rest = &mut Rest::of(&mut rests, function).native[usize::from(looping)];
        let most = if looping { 32 } else { 1024 };
        let length = match long_enough {
            true => 0,
            false => (rest.0 * 2).clamp(8, most),
        };
        *rest = (length, length);
    }
}

/// How long a function that Tier 2 kept leaving stays with the interpreter, in
/// rounds of its loops.
#[derive(Clone, Copy, Default)]
struct Rest {
    /// Its last rest, 0 when it had none.
    length: u16,
    /// What is left of it.
    left: u16,
    /// The same for native code, in times that it could have been entered: by
    /// a call, and from inside a loop.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    native: [(u16, u16); 2],
}

impl Rest {
    fn of(rests: &mut Vec<Self>, function: FunctionIndex) -> &mut Self {
        let index = function.index();
        if rests.len() <= index {
            rests.resize(index + 1, Self::default());
        }
        &mut rests[index]
    }
}

/// Function `local` of a file, or its top-level code for `None`.
pub(crate) fn body(unit: &CompiledUnit, local: Option<usize>) -> &Function {
    match local {
        Some(local) => &unit.functions[local],
        None => &unit.main,
    }
}

impl CodeTable {
    /// What a fork's copy of this table holds on the heap, by structure, in
    /// bytes (see `crate::snapshot::footprint`).
    #[cfg(debug_assertions)]
    pub(crate) fn fork_footprint(&self) -> Vec<(&'static str, usize)> {
        use std::mem::size_of;
        let mut sums = [0; 2];
        for loaded in &self.units {
            for (sum, bytes) in sums.iter_mut().zip(loaded.cache.fork_bytes()) {
                *sum += bytes;
            }
        }
        let [functions, closures] = sums;
        let sites = self.sites.borrow();
        let cells = sites
            .iter()
            .map(|entry| entry.as_deref().map_or(0, <[CachedSite]>::len))
            .sum::<usize>()
            * size_of::<CachedSite>();
        let boxes = sites.capacity() * size_of::<Option<Sites>>();
        vec![
            ("site cells", cells),
            ("per-function site boxes", boxes),
            ("per-symbol function links", functions),
            ("closure signatures", closures),
            (
                "function facts",
                self.functions.capacity() * size_of::<FunctionFacts>()
                    + self.cold.capacity() * size_of::<ColdFacts>(),
            ),
            (
                "loaded-file records",
                self.units.capacity() * size_of::<LoadedUnit>()
                    + self.slots.capacity() * size_of::<u32>(),
            ),
        ]
    }
}

/// What loading a file makes: its function facts and the values made from
/// its names and literals. None of it depends on the request except the
/// facts' file number ([`FunctionFacts::unit`]), which a load sets.
///
/// The worker owns these templates. Only the request's copies can acquire
/// a class scope, site bindings, or a request-local unit number.
pub(crate) struct LoadParts {
    pub(crate) source: std::sync::Weak<CompiledUnit>,
    pub(crate) first: FunctionIndex,
    lowered: std::cell::RefCell<Vec<Lowered>>,
    cache: UnitCache,
    facts: Box<[(FunctionFacts, ColdFacts)]>,
    name_keys: Arc<[NameKey]>,
    prop_keys: Arc<[phera_bytecode::PropKey]>,
    symbol_keys: Arc<[NameKey]>,
    class_keys: Arc<[NameKey]>,
    top_level: TopLevel,
}

type Lowered = (Arc<crate::fast_tier::FastFunction>, Vec<FunctionIndex>);

/// Whether a call of `body` gives what its `return` says, and not a generator
/// or a reference.
fn returns_value(body: &phera_bytecode::Function) -> bool {
    !body.is_generator && !body.returns_reference
}

// Only the request's execution signature drops a redundant check. The
// declaration, the shared metadata and the general VM keep the PHP type.
fn execution_signature(
    unit: &CompiledUnit,
    body: &Function,
    mut signature: FunctionSignature,
) -> FunctionSignature {
    if signature.return_mask.is_some() && phera_compiler::return_type_proven(unit, body) {
        signature.return_mask = None;
    }
    signature
}

impl LoadParts {
    pub(crate) fn make(unit: &Arc<CompiledUnit>, first: FunctionIndex) -> Self {
        let index = UnitIndex(u32::MAX);
        let mut facts = Vec::with_capacity(1 + unit.functions.len());
        let (name_keys, prop_keys, symbol_keys, class_keys) = if let Some(metadata) = &unit.metadata
        {
            facts.extend(metadata.functions.iter().cloned().enumerate().map(
                |(offset, signature)| {
                    let local = offset.checked_sub(1).map(|local| local as u32);
                    let body = body(unit, local.map(|local| local as usize));
                    FunctionFacts::bind(
                        (index, first, local),
                        execution_signature(unit, body, signature),
                        (
                            body.instructions.clone(),
                            body.strict_types,
                            returns_value(body),
                        ),
                    )
                },
            ));
            (
                metadata.name_keys.clone(),
                metadata.prop_keys.clone(),
                metadata.symbol_keys.clone(),
                metadata.class_keys.clone(),
            )
        } else {
            let bodies = std::iter::once(&unit.main).chain(&unit.functions);
            facts.extend(bodies.enumerate().map(|(offset, body)| {
                let local = offset.checked_sub(1).map(|local| local as u32);
                FunctionFacts::bind(
                    (index, first, local),
                    execution_signature(unit, body, FunctionSignature::new(body, &unit.types)),
                    (
                        body.instructions.clone(),
                        body.strict_types,
                        returns_value(body),
                    ),
                )
            }));
            let names: Vec<String> = unit
                .names
                .iter()
                .map(|name| name.to_ascii_lowercase())
                .collect();
            let symbols: Vec<String> = unit
                .symbols
                .iter()
                .map(|symbol| symbol.name.to_ascii_lowercase())
                .collect();
            (
                phera_bytecode::name_keys::keys(names.iter().map(String::as_str)),
                phera_bytecode::name_keys::prop_keys(unit.names.iter().map(String::as_str)),
                phera_bytecode::name_keys::keys(symbols.iter().map(String::as_str)),
                phera_bytecode::class_keys(unit),
            )
        };
        let candidates = crate::worker_code::FastCandidates::scan(unit);
        let (mut first_site, mut first_path) = (0, 0);
        for (offset, ((facts, _), body)) in facts
            .iter_mut()
            .zip(std::iter::once(&unit.main).chain(&unit.functions))
            .enumerate()
        {
            if !candidates.is_none() {
                facts.set_candidate(candidates.get(offset));
            }
            facts.first_site = first_site;
            first_site += body.method_sites.len() as u32;
            facts.first_path = first_path;
            first_path += body.paths.len() as u32;
        }
        LoadParts {
            source: Arc::downgrade(unit),
            first,
            lowered: Default::default(),
            cache: UnitCache::new(unit),
            facts: facts.into_boxed_slice(),
            name_keys,
            prop_keys,
            symbol_keys,
            class_keys,
            top_level: TopLevel::of(&unit.main),
        }
    }
}

/// A fork has the snapshot's files with the same numbers, and its own
/// copies of their caches (see `crate::snapshot`).
impl crate::snapshot::ForkCopy for CodeTable {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let mut table = CodeTable {
            units: self
                .units
                .iter()
                .map(|loaded| LoadedUnit {
                    unit: loaded.unit.clone(),
                    cache: loaded.cache.fork_copy(fork),
                    first: loaded.first,
                    name_keys: loaded.name_keys.clone(),
                    prop_keys: loaded.prop_keys.clone(),
                    symbol_keys: loaded.symbol_keys.clone(),
                    class_keys: loaded.class_keys.clone(),
                    top_level: loaded.top_level,
                    numbered: loaded.numbered,
                })
                .collect(),
            functions: self.functions.clone(),
            cold: self.cold.clone(),
            worker: self.worker.clone(),
            // The snapshot's leases stay given out while this fork lives.
            leases: self
                .leases
                .iter()
                .cloned()
                .chain([crate::worker_code::Leases::new(&self.worker)])
                .collect(),
            slots: self.slots.clone(),
            aside: 0,
            replaced_file: false,
            forked: true,
            sites: std::cell::RefCell::new(Vec::new()),
            written_sites: std::cell::RefCell::new(Vec::new()),
            settled_functions: None,
            has_local_sites: std::cell::Cell::new(false),
            base_sites: match &self.base_sites {
                Some(base) => Some(base.clone()),
                None => {
                    let local = self.sites.borrow();
                    if local.is_empty() {
                        None
                    } else {
                        Some(
                            local
                                .iter()
                                .map(|entry| entry.as_deref().map(crate::unit_caches::frozen_sites))
                                .collect(),
                        )
                    }
                }
            },
            trait_method_names: self.trait_method_names.clone(),
            imports: None,
            fast_tier: std::cell::RefCell::new(if self.has_fast_tier.get() {
                self.fast_tier.borrow().clone()
            } else {
                Vec::new()
            }),
            has_fast_tier: std::cell::Cell::new(self.has_fast_tier.get()),
            fast_names: std::cell::RefCell::new(self.fast_names.borrow().clone()),
            native_answers: std::cell::RefCell::new(Vec::new()),
            fast_rests: std::cell::RefCell::new(Vec::new()),
            native_registry: self.native_registry.clone(),
            compiled_bodies: if self.has_compiled_bodies {
                self.compiled_bodies.clone()
            } else {
                Vec::new()
            },
            has_compiled_bodies: self.has_compiled_bodies,
            has_guarded_bodies: self.has_guarded_bodies,
            aot2: self.aot2.clone(),
            hot_recorder: self.hot_recorder.as_ref().map(|recorder| {
                Box::new(std::cell::RefCell::new(
                    crate::hot_profile::HotRecorder::new(recorder.borrow().worker.clone()),
                ))
            }),
            names: self.names.forked(),
        };
        table.forget_fast_names(false);
        table
    }
}

#[cfg(test)]
mod tests {
    use super::CodeTable;
    use std::sync::Arc;

    /// Loaded units stay alive for the request after every frame has returned.
    #[test]
    fn cached_units_stay_alive() {
        let unit = Arc::new(phera_compiler::compile("<?php", "cache.php").unwrap());
        let weak = Arc::downgrade(&unit);
        let mut code = CodeTable::default();
        code.load(&unit);
        drop(unit);
        assert!(weak.upgrade().is_some());
    }

    /// Each short run in native code keeps the function out for longer. A long
    /// one lets it in again at once.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    #[test]
    fn short_native_loops_rest() {
        let code = CodeTable::default();
        let function = super::FunctionIndex(3);
        for (looping, most) in [(false, 1024), (true, 32)] {
            let chances_lost = || {
                (0..5000)
                    .take_while(|_| code.rests_from_native(function, looping))
                    .count()
            };
            assert_eq!(chances_lost(), 0);
            for expected in [8, 16, 32, 64, 128, 256, 512, 1024, 2048] {
                code.native_ran(function, looping, false);
                assert_eq!(chances_lost(), expected.min(most));
            }
            code.native_ran(function, looping, true);
            assert_eq!(chances_lost(), 0);
            code.native_ran(function, looping, false);
            assert_eq!(chances_lost(), 8);
        }
    }

    /// A function kept from an earlier request starts as one just loaded,
    /// whatever that request made of it.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    #[test]
    fn renewed_functions_look_for_native_code_like_new_ones() {
        use crate::function_facts::FastState;
        // Tier 2 does not run functions with a `try`, so only native code runs
        // `rows`, and only from inside its loop. Tier 2 runs `sum`.
        let php = r#"<?php
            function rows(array $rows): void {
                try {
                    foreach ($rows as $row) { echo $row, "\n"; }
                } finally {
                    echo 'end';
                }
            }
            function sum($n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i; } return $s; }
        "#;
        let unit = Arc::new(phera_compiler::compile(php, "renew.php").unwrap());
        let mut code = CodeTable::default();
        let first = code.load(&unit).index();
        let mut only_loops = 0;
        for facts in &mut code.functions[first..first + 1 + unit.functions.len()] {
            only_loops += usize::from(facts.only_loops_native());
            let (state, starts) = (facts.fast_state.get(), facts.starts_native());
            for left in [
                FastState::Active,
                FastState::Resting,
                FastState::Looping,
                FastState::Disabled,
            ] {
                facts.fast_state.set(left);
                facts.renew(facts.unit);
                assert_eq!(
                    (facts.fast_state.get(), facts.starts_native()),
                    (state, starts)
                );
            }
        }
        let expected = usize::from(phera_jit::runtime_enabled());
        assert_eq!(only_loops, expected, "only `rows`, and only with the JIT");
    }

    #[tokio::test]
    async fn classic_requests_share_code_only_until_the_file_changes() {
        use crate::fast_tier::FastEntry;
        let native = crate::NativeTables::new(Arc::new(phera_extension_api::Registry::new()));
        let compile = |step: u32| {
            let php = r#"<?php
                function count_up() {
                    $n = 0;
                    for ($i = 0; $i < 200; $i++) $n += STEP;
                    return $n;
                }
                function next_value() {
                    static $total = 0;
                    return $total += count_up();
                }
                echo next_value(), ':', next_value();
            "#
            .replace("STEP", &step.to_string());
            let mut unit = phera_compiler::compile(&php, "calls.php").unwrap();
            unit.metadata = Some(Arc::new(phera_bytecode::UnitMetadata::new(&unit)));
            Arc::new(unit)
        };
        let mut unit = compile(1);
        let mut previous = None;
        for version in [1, 1, 2, 3] {
            if version == 2 {
                // A host can copy the metadata along with a compiled unit
                // and replace the body without changing the signature.
                let mut copy = (*compile(2)).clone();
                copy.metadata = unit.metadata.clone();
                unit = Arc::new(copy);
            } else if version == 3 {
                unit = compile(3);
            }
            let mut vm = crate::Vm::with_native_tables(&native);
            assert_eq!(vm.run(unit.clone()).await, 0);
            let expected = format!("{}:{}", version * 200, version * 400);
            assert_eq!(vm.output, expected.as_bytes());
            let function = vm.code.names.get(b"count_up").unwrap();
            let table = vm.code.ensure_fast(function).unwrap();
            let FastEntry::Compiled(fast) = &table[function.index()] else {
                unreachable!()
            };
            if let Some(old) = &previous {
                assert_eq!(Arc::ptr_eq(old, fast), version == 1);
            }
            previous = Some(fast.clone());
        }
    }
}
