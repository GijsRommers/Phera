//! Request-local values made once per loaded file: names, literals, call
//! links and the per-instruction site caches.

use phera_value::Shared;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
    sync::Arc,
};

use phera_bytecode::{CompiledUnit, Constant, MethodSite, SiteArgument};
use phera_extension_api::reflection::FunctionDeclaration;
use phera_value::{PhpArray, Value};

use crate::calls::call_state::Callee;
use crate::calls::sync_native::NativeLink;
use crate::classes::{ClassIndex, ClassTable};
use crate::flat_paths::PathRecord;
use crate::function_facts::{FunctionFacts, FunctionLeaf};

/// Materialized immutable literals share PHP COW values across frame activations.
/// Keyed by constant/symbol index in a retained unit; populated at first unit use.
/// Bytecode literals never mutate, and VM-local ownership prevents cross-request reuse.
/// A name of a file, as text and as a property key.
pub(crate) struct UnitName {
    pub(crate) text: phera_value::PhpString,
    /// The name interned: the key of an undeclared property, and the
    /// `$name` given to `__get`, so that `$this->attributes[$name]` in that
    /// method finds its entry by its stored hash and by pointer.
    pub(crate) key: phera_value::ArrayKey,
}

impl UnitName {
    fn new(name: &str) -> Self {
        Self {
            text: name.into(),
            key: phera_value::ArrayKey::interned_str(name.as_bytes()),
        }
    }
}

/// A closure's reflected declaration and the class scope it was made for.
type ScopedDeclaration = (Option<crate::classes::ClassIndex>, Rc<FunctionDeclaration>);

pub(crate) struct UnitCache {
    /// Throwable properties and trace entries share the unit's immutable filename.
    trace_file: OnceCell<phera_value::Value>,
    /// What a trace shows of each function of the file, made when the first
    /// exception passes one of them.
    trace_names: OnceCell<Box<[OnceCell<TraceName>]>>,
    /// The file's names, literals and class names as PHP values: made once
    /// when the file is loaded, never changed, and shared by every fork of
    /// a snapshot that holds the file.
    pub(crate) names: Rc<[UnitName]>,
    /// What each function symbol of the file was linked to, once its first call
    /// resolved it.
    ///
    /// Empty until a symbol of the file is linked in this request: the
    /// links the snapshot made are in `base`, and a link is copied here
    /// when it is first asked for (see [`UnitCache::base_symbol`]).
    pub(crate) symbols: RefCell<Vec<Option<crate::calls::pending::LinkedFunction>>>,
    /// How many function symbols the file has.
    symbol_count: usize,
    direct_natives: OnceCell<Box<[OnceCell<NativeLink>]>>,
    /// What each constant symbol of the file (`FetchConstant`) last read,
    /// when that was a plain scalar: one cell per symbol, made at the
    /// file's first constant read in a request. Never copied from the
    /// snapshot.
    pub(crate) global_constants: OnceCell<Box<[Cell<Option<CachedConstant>>]>>,
    /// Where each name of the file that a `global $name` bound was found:
    /// the file-scope code and its register for the variable. One cell
    /// per name, made at the file's first `global` in a request.
    global_bindings: OnceCell<Box<[Cell<Option<GlobalBinding>>]>>,
    pub(crate) constants: Rc<[phera_value::Value]>,
    pub(crate) class_names: Rc<[phera_value::Value]>,
    /// Absolute class operands, keyed by SymbolId; and class names within
    /// type declarations, keyed by NameId.
    pub(crate) class_links: ClassLinks,
    pub(crate) type_class_links: ClassLinks,
    /// Keyed by immutable unit TypeId and made at first unit use; spelling cannot
    /// change, so scope classification needs no invalidation. Relative types resolve per call.
    pub(crate) type_scopes: Arc<[crate::types::DeclarationScope]>,
    /// Flat per-TypeId cache of a class index plus one, or a declaration-shape
    /// tag from `class_types` (0 means unresolved).
    /// Lazily allocated on the first class-type check in this unit.
    pub(crate) resolved_type_classes: OnceCell<Box<[Cell<u32>]>>,
    /// Flat per-SymbolId resolved plain user `ClassIndex` cache for `new Class`
    /// (`0` = unresolved, `n` = `ClassIndex(n - 1)`). Lazily allocated on first `new`.
    pub(crate) resolved_new_classes: OnceCell<Box<[Cell<u32>]>>,
    /// The static calls of Tier 2 (see [`StaticSlot`]).
    pub(crate) static_slots: OnceCell<Box<[Cell<StaticSlot>; 16]>>,
    /// What each method site (`CallMethod`) of the file found the last time
    /// it ran: one flat array for the whole file, one fixed entry per site,
    /// made when the first of the file's sites runs, so a file whose sites
    /// never run in a request costs nothing. As `method_sites`.
    records: Records,
    /// Allocated only for files with a polymorphic method site. Keep the
    /// first way contiguous for monomorphic callers and native code.
    alternate_records: Records,
    /// The method sites of every function of the file, one after the other:
    /// a function's start at its [`FunctionFacts::first_site`]. A call finds
    /// its site, the site's arguments and its record with that one number.
    /// Made with the file, shared by every fork.
    pub(crate) method_sites: Rc<[MethodSite]>,
    /// The arguments of `method_sites`, each at the site's own range.
    pub(crate) site_arguments: Rc<[SiteArgument]>,
    /// Flat per-path property site cache (`FetchProp` / `AssignProp` / `IncDecProp`),
    /// indexed by [`FunctionFacts::first_path`]` + path.index()`. Lazily allocated on
    /// first property access in the file; zero `RefCell` borrows.
    prop_sites: OnceCell<Box<[PropSiteCell]>>,
    /// The paths themselves, at the same numbers as `prop_sites`. Shared by
    /// every fork.
    paths: Rc<[PathRecord]>,
    closure_signatures: OnceCell<Box<[OnceCell<Rc<Callee>>]>>,
    /// What reflection says of each function of the file that made a
    /// closure, for the class scope of the first closure reflected.
    closure_declarations: OnceCell<Box<[OnceCell<ScopedDeclaration>]>>,
    /// What each function symbol of the file calls, as the interpreter
    /// loop prepares it (see [`NamedCalls`]). Made at the file's first
    /// linked call in a request; until then a fork reads its snapshot's.
    named_calls: OnceCell<NamedCalls>,
    /// Where each function's instructions start among the positions of the
    /// file's sites ([`NamedCalls::bound`], [`StaticSite::at`]): the
    /// top-level code's at 0, function `i`'s at `instruction_starts[i]`,
    /// the total last. Each function has one position past its last
    /// instruction, where the VM keys a site. Shared by every fork.
    instruction_starts: Rc<[u32]>,
    /// What each static call (`InitStaticCall`) of the file found, by its
    /// site (see [`StaticSite`]). Made at the file's first resolved static
    /// call in a request; until then a fork reads its snapshot's.
    static_sites: OnceCell<Box<[Cell<StaticSite>]>>,
    /// One rank directory shared by all requests, indexed by site position.
    static_index: Rc<[StaticBlock]>,
    /// What the snapshot this cache was forked from had filled in the same
    /// file, which this request reads and never changes: a cell of this
    /// cache that is empty is made from the snapshot's cell when it is
    /// first needed, never copied before. `None` in the snapshot's own
    /// cache and in a cache that was never forked.
    base: Option<Rc<UnitCache>>,
    /// What the cells this request filled say of it alone.
    pub(crate) marks: Marks,
}

/// Which of a file's cells the end of a request, a fork, must empty.
///
/// The cells of a method or property site compare the receiver's class before
/// anything else, so that they stay right for as long as that class is itself:
///
/// ```php
/// $post->save();   // Post, found at this address: save() is function 4120
/// new Post;        // Post is entry 91, declared in this request
/// ```
///
/// The second says something of the request, which the next one cannot know
/// before it has declared the class.
#[derive(Default)]
pub(crate) struct Marks(Cell<u8>);

impl Marks {
    /// A name resolved to a class that the request declared.
    const NAMES_OWN: u8 = 1;
    /// A receiver's class, or its caller's scope, is one that the request
    /// declared and that stays with its file.
    const RECEIVES_OWN: u8 = 1 << 1;
    /// The same of a class that ends with the request.
    const RECEIVES_ENDING: u8 = 1 << 2;
    /// A property site holds the place of a static property.
    const HAS_STATICS: u8 = 1 << 3;

    fn add(&self, marks: u8) {
        self.0.set(self.0.get() | marks);
    }

    fn has(&self, marks: u8) -> bool {
        self.0.get() & marks != 0
    }
}

/// Successful links are stable for the lifetime of the request's bindings:
/// declarations and aliases only add names, and a declared slot stays leased.
/// The end of a request clears the cells of a file that names one of its own
/// classes, before those slots can be reused. Fresh forks start empty. A
/// miss never hides a later declaration.
#[derive(Default)]
pub(crate) struct ClassLinks(OnceCell<Box<[Cell<ClassIndex>]>>);

/// The classes that a request declared for itself alone, as site cells know
/// them (see [`UnitCache::note_receiver`]). Few requests have any.
pub(crate) struct Ending {
    addresses: Vec<usize>,
    numbers: Vec<u32>,
}

impl Ending {
    pub(crate) fn of(classes: &ClassTable, declared: usize) -> Self {
        let (addresses, numbers) = classes
            .ending_with_request(declared)
            .map(|class| (Rc::as_ptr(class) as usize, class.index.number()))
            .unzip();
        Self { addresses, numbers }
    }

    fn has(&self, number: u32) -> bool {
        self.numbers.contains(&number)
    }
}

impl ClassLinks {
    #[inline]
    pub(crate) fn resolve(
        &self,
        offset: usize,
        keys: &[phera_bytecode::NameKey],
        classes: &ClassTable,
        marks: &Marks,
    ) -> Option<ClassIndex> {
        if let Some(cells) = self.0.get() {
            let index = cells[offset].get();
            if index.is_valid() {
                return Some(index);
            }
        }
        self.link(offset, keys, classes, marks)
    }

    #[cold]
    #[inline(never)]
    fn link(
        &self,
        offset: usize,
        keys: &[phera_bytecode::NameKey],
        classes: &ClassTable,
        marks: &Marks,
    ) -> Option<ClassIndex> {
        let key = keys[offset];
        if key.is_relative() {
            return None;
        }
        let index = classes.by_key(key)?.index;
        let cells = self.0.get_or_init(|| {
            (0..keys.len())
                .map(|_| Cell::new(ClassIndex::INVALID))
                .collect()
        });
        cells[offset].set(index);
        if classes.is_own(index) {
            marks.add(Marks::NAMES_OWN);
        }
        Some(index)
    }
}

/// A global constant's value as one `FetchConstant` site read it, valid
/// while the constant table is at the same epoch
/// ([`crate::constant_table::ConstantTable::epoch`]): no constant was
/// defined since, so the name still means the same constant. Only scalars
/// and interned strings, which are copied without a reference count, and
/// only constants without a deprecation, which PHP reports at every read.
#[derive(Clone, Copy)]
pub(crate) struct CachedConstant {
    pub(crate) epoch: u64,
    pub(crate) value: ScalarConstant,
}

/// A constant value the loop can store without touching a reference count.
#[derive(Clone, Copy)]
pub(crate) enum ScalarConstant {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Interned(&'static phera_value::InternedStr),
}

impl ScalarConstant {
    pub(crate) fn of(value: &Value) -> Option<Self> {
        Some(match value {
            Value::Null => Self::Null,
            Value::Boolean(value) => Self::Bool(value.get()),
            Value::Int(value) => Self::Int(*value),
            Value::Double(value) => Self::Float(value.get()),
            Value::InternedStr(value) => Self::Interned(value),
            _ => return None,
        })
    }

    #[inline]
    pub(crate) fn value(self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Bool(value) => Value::Bool(value),
            Self::Int(value) => Value::Int(value),
            Self::Float(value) => Value::Float(value),
            Self::Interned(value) => Value::InternedStr(value),
        }
    }
}

impl UnitCache {
    /// Remembers what constant symbol `symbol` of this file read at `epoch`.
    pub(crate) fn remember_constant(&self, symbol: usize, epoch: u64, value: &Value) {
        let Some(value) = ScalarConstant::of(value) else {
            return;
        };
        let cells = self
            .global_constants
            .get_or_init(|| (0..self.symbol_count).map(|_| Cell::new(None)).collect());
        if let Some(cell) = cells.get(symbol) {
            cell.set(Some(CachedConstant { epoch, value }));
        }
    }

    /// The value constant symbol `symbol` read at `epoch`, if it is known.
    #[inline]
    pub(crate) fn known_constant(&self, symbol: usize, epoch: u64) -> Option<Value> {
        let cached = self.global_constants.get()?.get(symbol)?.get()?;
        (cached.epoch == epoch).then(|| cached.value.value())
    }
}

/// Where a global variable lives, as a `global $name` found it.
#[derive(Clone, Copy)]
pub(crate) enum GlobalBinding {
    /// A declared variable of file-scope code, which keeps its register for
    /// as long as the code runs. Valid while the innermost file-scope frame
    /// at the bottom of the stack runs `function`.
    Register {
        function: crate::code_table::FunctionIndex,
        register: phera_bytecode::Reg,
    },
    /// An entry of the request's globals table that no frame holds: valid
    /// while the entry at `index` is still the variable's and holds its
    /// value (`crate::globals::Globals::reference_at`).
    Table { index: u32 },
}

impl UnitCache {
    /// Remembers where `global $name` (name `name` of this file) found the
    /// variable.
    pub(crate) fn remember_global(&self, name: usize, binding: GlobalBinding) {
        let cells = self
            .global_bindings
            .get_or_init(|| (0..self.names.len()).map(|_| Cell::new(None)).collect());
        if let Some(cell) = cells.get(name) {
            cell.set(Some(binding));
        }
    }

    /// Where `global $name` last found the variable, if it ran before.
    #[inline]
    pub(crate) fn known_global(&self, name: usize) -> Option<GlobalBinding> {
        self.global_bindings.get()?.get(name)?.get()
    }
}

/// A native getter's direct handler (`MethodEntry::direct`).
pub(crate) type Getter =
    fn(&phera_value::Object, &[Option<phera_value::Value>]) -> Option<phera_value::Value>;

/// The method site records of one file, one per site.
pub(crate) type Records = OnceCell<Box<[Cell<SiteRecord>]>>;

/// What a method site found for a receiver of class `class`: the method
/// depends only on the class and on the scope the site is written in, so
/// the next call with a receiver of the same class needs no lookup. A
/// second receiver can reuse the previous outcome in the alternate table.
///
/// The class is held as the address of the receiver's class handle, so
/// that a hit is one comparison. The record also holds the class scope it
/// was made in: the composed copies of a trait method share their records
/// but run in different scopes, and what a scope may call differs. A VM frees no class while it runs (the
/// class tables hold every class it linked until the VM ends, and the
/// records die with the VM), so an address cannot come to mean another
/// class.
#[derive(Clone, Copy)]
pub(crate) struct SiteRecord {
    /// 0 for a record not made yet.
    pub(crate) class: usize,
    /// The class scope of the code the record was made for.
    pub(crate) scope: Option<crate::classes::ClassIndex>,
    pub(crate) outcome: SiteOutcome,
}

impl SiteRecord {
    /// The address that identifies `class` in a record.
    #[inline(always)]
    pub(crate) fn address(class: &std::rc::Rc<dyn phera_value::ClassHandle>) -> usize {
        std::rc::Rc::as_ptr(class).cast::<()>() as usize
    }

    /// Whether this is the record of `object`'s class for a call in the
    /// class scope `scope`.
    #[inline(always)]
    pub(crate) fn holds_for(
        &self,
        object: &phera_value::Object,
        scope: Option<crate::classes::ClassIndex>,
    ) -> bool {
        self.class == Self::address(&object.class) && self.scope == scope
    }
}

/// What a single-property site (`FetchProp`, `AssignProp`, `IncDecProp`) found
/// for a receiver of class `class` in caller scope `scope`.
///
/// 16 bytes `Copy` (4 entries per 64-byte cache line), stored in a flat
/// `Box<[PropSiteCell]>` on [`UnitCache`] with zero `RefCell` borrows and
/// zero virtual calls on a hit.
#[derive(Clone, Copy)]
pub(crate) struct PropSite {
    /// Address of `Rc<dyn ClassHandle>` (`0` = empty). Safe because linked
    /// classes live for the entire VM request.
    pub(crate) class: usize,
    /// Low 23 bits: caller scope (`ClassIndex::number()` or `NO_SCOPE`).
    /// Bit 23: [`PropSite::PROP_MAGIC`]. Upper 8 bits: property access
    /// flags (`PROP_*`).
    pub(crate) scope_flags: u32,
    /// Declared property slot index in `Properties::slots`; for a
    /// `PROP_MAGIC` site, the low half of the method's function number;
    /// [`PropSite::UNDECLARED`] for a property that no class declares.
    pub(crate) slot: u16,
    /// Allowed built-in `TypeMask` for typed writes; for a `PROP_MAGIC`
    /// site, the high half of the method's function number.
    pub(crate) type_mask: phera_bytecode::TypeMask,
}

const _: () = assert!(std::mem::size_of::<PropSite>() == 16);

/// The place of a [`PropSite`], a cell per field: a hit compares or tests each
/// field where it is, instead of a copy of all 16 bytes that goes through
/// memory first.
pub(crate) struct PropSiteCell {
    class: Cell<usize>,
    scope_flags: Cell<u32>,
    slot: Cell<u16>,
    type_mask: Cell<phera_bytecode::TypeMask>,
}

const _: () = assert!(std::mem::size_of::<PropSiteCell>() == 16);

impl PropSiteCell {
    #[inline(always)]
    pub(crate) fn new(site: PropSite) -> Self {
        Self {
            class: Cell::new(site.class),
            scope_flags: Cell::new(site.scope_flags),
            slot: Cell::new(site.slot),
            type_mask: Cell::new(site.type_mask),
        }
    }

    #[inline(always)]
    pub(crate) fn get(&self) -> PropSite {
        PropSite {
            class: self.class.get(),
            scope_flags: self.scope_flags.get(),
            slot: self.slot.get(),
            type_mask: self.type_mask.get(),
        }
    }

    #[inline(always)]
    pub(crate) fn set(&self, site: PropSite) {
        self.class.set(site.class);
        self.scope_flags.set(site.scope_flags);
        self.slot.set(site.slot);
        self.type_mask.set(site.type_mask);
    }
}

impl PropSite {
    pub(crate) const SCOPE_MASK: u32 = 0x007F_FFFF;
    pub(crate) const NO_SCOPE: u32 = 0x007F_FFFF;
    /// The property is not one the receiver's class lets this scope access
    /// (undeclared, or private or protected out of scope), and the access
    /// calls a plain PHP `__get`, `__set` or `__unset` of the class, whose
    /// function the site holds ([`PropSite::magic`]). Such a site is neither
    /// readable nor writable, so every direct read, write and increment
    /// treats it as a miss.
    pub(crate) const PROP_MAGIC: u32 = 1 << 23;
    /// On a readable or writable site, which shares this bit with
    /// `PROP_MAGIC`: the path starts at `$this` and the class of the
    /// running method has the property too, in the same slot. The site then
    /// holds for `$this` of every class below that one
    /// ([`ClassHandle::inherits_plain_properties`](phera_value::ClassHandle::inherits_plain_properties)).
    pub(crate) const PROP_INHERITED: u32 = Self::PROP_MAGIC;
    pub(crate) const PROP_READABLE: u32 = 1 << 24;
    pub(crate) const PROP_QUIET_NULL: u32 = 1 << 25;
    pub(crate) const PROP_WRITABLE: u32 = 1 << 26;
    pub(crate) const PROP_UNTYPED: u32 = 1 << 27;
    pub(crate) const PROP_FILLS_MISSING: u32 = 1 << 28;
    pub(crate) const PROP_ALLOWS_INT: u32 = 1 << 29;
    pub(crate) const PROP_HAS_CLASS_TYPE: u32 = 1 << 30;
    pub(crate) const PROP_DIRECT_ASSIGN: u32 = 1 << 31;

    pub(crate) const EMPTY: Self = Self {
        class: 0,
        scope_flags: 0,
        slot: 0,
        type_mask: phera_bytecode::TypeMask(0),
    };

    /// Whether the site's class is `object`'s, or one that says the same of
    /// `$this` (`is_this`) for being below the running method's class.
    #[inline(always)]
    pub(crate) fn holds_for(self, object: &phera_value::Object, is_this: bool) -> bool {
        self.class == SiteRecord::address(&object.class)
            || is_this
                && self.scope_flags & Self::PROP_INHERITED != 0
                && object.class.inherits_plain_properties()
    }

    /// A site that calls `function`, the magic method `hook`, for receivers
    /// of the class at `class` accessed from scope `scope_bits`. The upper
    /// 8 bits, free on such a site, say which method it is.
    pub(crate) fn magic(
        class: usize,
        scope_bits: u32,
        hook: crate::magic_properties::PropertyHook,
        function: crate::code_table::FunctionIndex,
    ) -> Self {
        Self {
            class,
            scope_flags: scope_bits | Self::magic_bits(hook),
            slot: function.0 as u16,
            type_mask: phera_bytecode::TypeMask((function.0 >> 16) as u16),
        }
    }

    /// The slot of a site whose property the class does not declare
    /// (`$row->name` of a `stdClass`). It has no
    /// `PROP_*` flag; its type mask says what needs neither a magic method
    /// nor a message ([`PropSite::READS`], [`PropSite::WRITES`]), and above
    /// those bits where the property was last found among an object's
    /// undeclared ones: rows of one query, and objects made by the same code,
    /// have each at one place.
    pub(crate) const UNDECLARED: u16 = u16::MAX;
    pub(crate) const READS: u16 = 1;
    pub(crate) const WRITES: u16 = 2;

    pub(crate) fn undeclared(class: usize, scope_bits: u32, accesses: u16) -> Self {
        Self {
            class,
            scope_flags: scope_bits,
            slot: Self::UNDECLARED,
            type_mask: phera_bytecode::TypeMask(accesses),
        }
    }

    /// How far the position is above the access bits in the type mask, and
    /// the first position that does not fit.
    const POSITION_SHIFT: u32 = 2;
    const POSITIONS: usize = 1 << (u16::BITS - Self::POSITION_SHIFT);

    /// Where the property of an undeclared site was found last; 0 at first.
    #[inline(always)]
    pub(crate) fn position(self) -> usize {
        usize::from(self.type_mask.0 >> Self::POSITION_SHIFT)
    }

    /// Keeps in `cell`, which holds this undeclared site, that its property
    /// was found at `position`.
    #[inline(always)]
    pub(crate) fn note_position(self, cell: &PropSiteCell, position: usize) {
        if position != self.position() && position < Self::POSITIONS {
            let accesses = self.type_mask.0 & (Self::READS | Self::WRITES);
            cell.set(Self {
                type_mask: phera_bytecode::TypeMask(
                    accesses | (position as u16) << Self::POSITION_SHIFT,
                ),
                ..self
            });
        }
    }

    /// The `class` of a site whose path starts at a static property that it
    /// names for any called class (not `static::$name`, see
    /// [`PropSite::LATE_STATIC`]). No class has this address. `slot` is the
    /// property's storage in the request's
    /// [`ClassStates`](crate::classes::class_state::ClassStates), the type
    /// mask what a write may store without a look at the declaration.
    pub(crate) const STATIC: usize = 1;

    /// The `class` of a site whose path starts at `static::$name`: `slot` is
    /// that of the running method's own class. A called class has the same
    /// one unless
    /// [`ClassStates::varies_by_called`](crate::classes::class_state::ClassStates::varies_by_called).
    pub(crate) const LATE_STATIC: usize = 3;

    /// The `class` of a site in a closure whose path starts at
    /// `static::$name`. A closure can be bound to any class, so the rest of
    /// the site says nothing: each read asks the called class.
    pub(crate) const CLOSURE_STATIC: usize = 5;

    /// Whether a site with this `class` holds the place of a static property.
    fn is_static(class: usize) -> bool {
        matches!(class, Self::STATIC | Self::LATE_STATIC)
    }

    /// Whether this is the site of an undeclared property that each of
    /// `accesses` can reach directly, for an object of the class at `class`
    /// in the scope `scope_bits`.
    #[inline(always)]
    pub(crate) fn is_undeclared(self, class: usize, scope_bits: u32, accesses: u16) -> bool {
        self.class == class
            && self.slot == Self::UNDECLARED
            && self.scope_flags == scope_bits
            && self.type_mask.0 & accesses == accesses
    }

    /// Whether this is a [`PropSite::PROP_MAGIC`] site, not one of a
    /// property, on which that bit is [`PropSite::PROP_INHERITED`].
    #[inline(always)]
    pub(crate) fn is_magic(self) -> bool {
        self.scope_flags & (Self::PROP_MAGIC | Self::PROP_READABLE | Self::PROP_WRITABLE)
            == Self::PROP_MAGIC
    }

    /// What [`PropSite::scope_flags`] holds above the scope for a site that
    /// calls `hook`. Neither `PROP_READABLE` nor `PROP_WRITABLE` is among
    /// the bits used.
    pub(crate) fn magic_bits(hook: crate::magic_properties::PropertyHook) -> u32 {
        use crate::magic_properties::PropertyHook;
        Self::PROP_MAGIC
            | match hook {
                PropertyHook::Get => 0,
                PropertyHook::Set => Self::PROP_UNTYPED,
                PropertyHook::Isset => Self::PROP_FILLS_MISSING,
                PropertyHook::Unset => Self::PROP_ALLOWS_INT,
            }
    }

    /// The magic method of a [`PropSite::PROP_MAGIC`] site.
    #[inline]
    pub(crate) fn magic_function(self) -> crate::code_table::FunctionIndex {
        crate::code_table::FunctionIndex(u32::from(self.slot) | (u32::from(self.type_mask.0) << 16))
    }

    #[inline(always)]
    pub(crate) fn scope_bits(scope: Option<crate::classes::ClassIndex>) -> u32 {
        match scope {
            Some(index) => {
                let n = index.number();
                if n < Self::NO_SCOPE {
                    n
                } else {
                    Self::NO_SCOPE
                }
            }
            None => Self::NO_SCOPE,
        }
    }
}

/// A short path in the resolved method. Only immutable operands are bound
/// at resolution. Each call checks its current values before commit.
#[derive(Clone, Copy)]
pub(crate) enum MethodExpression {
    Constant(phera_bytecode::PropKey),
    /// Up to three literal or declared-property reads into a fresh list.
    List([u16; 3]),
    EmptyIteration(u16),
    Integers(IntegerMethod),
    /// One operator on properties and arguments, and one write.
    Step(crate::calls::method_steps::MethodStep),
    /// One whose types all take integers, which are tried first.
    IntegerStep(crate::calls::method_steps::MethodStep),
    /// The same for `return $this->count + 1;`, which
    /// [`crate::calls::method_steps::MethodStep::of_property`] computes.
    PropertyStep(crate::calls::method_steps::MethodStep),
    Unary {
        op: phera_bytecode::BuiltinUnary,
        input: phera_bytecode::TypeMask,
    },
    /// A wrapper forwarding each parameter to a proven expression.
    /// The enclosing site still names the wrapper for all fallback paths.
    Forward {
        target: crate::code_table::FunctionIndex,
        plan: ForwardedMethod,
    },
}

/// Validated inner operations that cannot observe the forwarding frame.
#[derive(Clone, Copy)]
pub(crate) enum ForwardedMethod {
    Integers(IntegerMethod),
    Write(IntegerWrite),
    Property(u8),
    /// A property sent to a one-argument leaf on the same receiver.
    Apply(u8),
    Builtin,
}

/// A single write to an initialized integer property. No operator means
/// assignment. The slot was resolved in the writing method's own scope.
#[derive(Clone, Copy)]
pub(crate) struct IntegerWrite {
    pub(crate) slot: u8,
    pub(crate) op: Option<phera_bytecode::BinaryOp>,
}

/// A reduction consumes the caller's arguments directly, in order.
/// Other arithmetic needs local registers for intermediate values.
#[derive(Clone, Copy)]
pub(crate) enum IntegerMethod {
    Fold(phera_bytecode::BinaryOp),
    FoldDefault(phera_bytecode::BinaryOp),
    /// Both remaining plans pack the first and end default-pair
    /// indices into the low and high nibbles respectively.
    Chain(u8),
    Registers(u8),
}

/// How a method site calls the method it found.
#[derive(Clone, Copy)]
pub(crate) enum SiteOutcome {
    /// A plain PHP method with compact inline facts (<= 255 params) so hot
    /// calls skip reading `CodeTable::facts(callee)`.
    EnterPlain {
        function: crate::code_table::FunctionIndex,
        /// How many registers its window has, at least one.
        registers: u16,
        param0_mask: phera_bytecode::TypeMask,
        parameters: u8,
        required: u8,
        flags: u8,
    },
    /// A plain PHP 0-arg property getter (`return $this->prop;`) verified for
    /// this receiver class and declaring scope: reads `slot` directly with
    /// zero frame push/pop or `$this` refcount traffic.
    PropGetter {
        function: crate::code_table::FunctionIndex,
        slot: u16,
        return_mask: phera_bytecode::TypeMask,
        parameters: u8,
        flags: u8,
    },
    /// Try a complete return path before allocating the method window.
    Expression {
        function: crate::code_table::FunctionIndex,
        expression: MethodExpression,
    },
    /// A one-argument method testing an element of a declared array property.
    /// The key operand belongs to the caller. Visibility is checked in the callee.
    IssetElement {
        function: crate::code_table::FunctionIndex,
        slot: u16,
        key: phera_bytecode::Reg,
        accepts: phera_bytecode::TypeMask,
    },
    /// A plain PHP 1-arg identity leaf (`return $x;`) evaluated in-place with
    /// zero frame push/pop or `$this` refcount traffic.
    LeafParam {
        function: crate::code_table::FunctionIndex,
        param0_mask: phera_bytecode::TypeMask,
        return_mask: phera_bytecode::TypeMask,
        parameters: u8,
        flags: u8,
    },
    /// A plain PHP 0-arg integer literal leaf (`return 42;`) evaluated in-place.
    LeafInt {
        function: crate::code_table::FunctionIndex,
        value: i32,
        return_mask: phera_bytecode::TypeMask,
        parameters: u8,
        flags: u8,
    },
    /// A method written in PHP the site's scope may call: entered from the
    /// site (general shape or > 255 parameters).
    Enter(crate::code_table::FunctionIndex),
    /// A public PHP `__call(string $name, array $arguments)` handler invoked
    /// directly from the site when the class does not declare the method.
    MagicCall(crate::code_table::FunctionIndex),
    /// A public native getter with no parameters and a direct handler
    /// (`$method->getName()`): the site runs it and stores its value.
    Getter(Getter),
    /// A public native method with a direct handler and a few arguments
    /// (`$property->getValue($object)`): the site runs the handler on the
    /// arguments it finds in their registers and stores its value.
    Direct(Getter, crate::calls::native_signature::DirectMasks),
    /// A public native method with a quiet handler, which the site runs
    /// (`$parameter->getAttributes()`).
    Quiet(
        phera_extension_api::QuietMethod,
        Option<crate::reflection::Indexed>,
    ),
    /// A public native method that needs the whole VM but waits for nothing
    /// (`$class->getConstructor()`): the batch loop calls it at the site
    /// (`crate::calls::native_sites`).
    Sync,
    /// A method of a generator that the loop answers or resumes the
    /// generator for (`crate::generators::looped`).
    Generator(crate::generators::MethodCall),
    /// Any other native method: the general sequence that follows prepares
    /// and calls it.
    Native,
    /// The VM prepares it (`__call`, an error, a closure, a generator).
    Vm,
    /// A plain PHP 0-arg method that returns a literal (`return true;`,
    /// `return 'id';`, `return null;`) its declared return type accepts as
    /// it is: the site stores the literal with no frame at all.
    LeafLiteral {
        function: crate::code_table::FunctionIndex,
        literal: LeafLiteral,
    },
    /// `__invoke`, `bindTo` or `call` of a closure
    /// (`crate::calls::closure_sites`).
    Closure(crate::calls::closure_sites::ClosureSite),
}

/// The literal a [`SiteOutcome::LeafLiteral`] method returns: `null`,
/// `false`, `true` (the three highest numbers) or a constant of the
/// method's own file (`UnitCache::constants`).
///
/// One plain number with no spare values, not an enum: an enum's tag byte
/// would give `SiteOutcome` a niche to keep its own discriminant in, and
/// every `match` on a site record in `call_method` would then decode it
/// (ten more instructions per entered method call, measured).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LeafLiteral(u32);

impl LeafLiteral {
    const NULL: u32 = u32::MAX;
    const FALSE: u32 = u32::MAX - 1;
    const TRUE: u32 = u32::MAX - 2;

    /// The literal a 0-parameter plain method returns, when its declared
    /// return type (if any) accepts that literal as it is, so a call can
    /// store it without entering the method: no coercion, no `TypeError`.
    /// `constants` are the method's own file's constants.
    ///
    /// A body that is only `ReturnNull` may be one that ends without a
    /// `return`, which a declared type other than `void` rejects ("none
    /// returned"), so that one is a leaf only for an untyped or `void`
    /// method.
    #[inline(never)]
    pub(crate) fn of(facts: &FunctionFacts, constants: &[Value]) -> Option<LeafLiteral> {
        use phera_bytecode::TypeMask;
        if facts.shape != phera_bytecode::FunctionShape::Plain || facts.parameters != 0 {
            return None;
        }
        let literal = match facts.leaf {
            FunctionLeaf::ReturnNull => {
                return facts
                    .return_mask
                    .is_none_or(|mask| mask.intersects(TypeMask::VOID))
                    .then_some(LeafLiteral(Self::NULL));
            }
            FunctionLeaf::ReturnExplicitNull => LeafLiteral(Self::NULL),
            FunctionLeaf::ReturnBool(false) => LeafLiteral(Self::FALSE),
            FunctionLeaf::ReturnBool(true) => LeafLiteral(Self::TRUE),
            FunctionLeaf::ReturnConst(constant) if constant.0 < Self::TRUE => {
                LeafLiteral(constant.0)
            }
            _ => return None,
        };
        let value = literal.value(constants)?;
        // The return type takes the value as it is (`Return` would not
        // convert it); `void` takes no literal but `null`.
        facts
            .return_mask
            .is_none_or(|mask| {
                mask.intersects(crate::types::own_type(&value))
                    || (mask.intersects(TypeMask::VOID) && value.is_null())
            })
            .then_some(literal)
    }

    /// The value, with `constants` the method's own file's constants.
    #[inline]
    pub(crate) fn value(self, constants: &[Value]) -> Option<Value> {
        match self.0 {
            Self::NULL => Some(Value::Null),
            Self::FALSE => Some(Value::Bool(false)),
            Self::TRUE => Some(Value::Bool(true)),
            constant => constants.get(constant as usize).cloned(),
        }
    }
}

// A record is copied out of its cell at every call of a method site: the
// outcome's variants, the direct one with the masks of its arguments
// included, stay in 16 bytes.
const _: () = assert!(std::mem::size_of::<SiteOutcome>() == 16);

impl SiteOutcome {
    pub(crate) const PLAIN_UNTYPED: u8 = 1 << 0;
    pub(crate) const PLAIN_VALUES_ONLY: u8 = 1 << 1;
    pub(crate) const PLAIN_FAST_RETURN: u8 = 1 << 2;
    pub(crate) const LEAF_UNTYPED_RETURN: u8 = 1 << 3;
    pub(crate) const LEAF_UNTYPED_PARAM0: u8 = 1 << 4;
    /// The next caller instruction can consume a getter result directly.
    pub(crate) const LEAF_CONSUMER: u8 = 1 << 6;
    /// Receiver's own class satisfies both `param0` and `return_type` on a
    /// class-typed `LeafParam`, so `arg.class == receiver.class` passes in 1 compare.
    pub(crate) const LEAF_ARG0_IS_SELF_CLASS: u8 = 1 << 5;
}

impl SiteRecord {
    const EMPTY: SiteRecord = SiteRecord {
        class: 0,
        scope: None,
        outcome: SiteOutcome::Vm,
    };
}

/// How a cached static call (`self::`, `parent::`, or `Class::`) passes
/// `$this` or late-static-binding `called` class.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StaticCallMode {
    /// Non-forwarding static method call (`Class::foo()`): called class is `called`.
    Static,
    /// Forwarding static method call (`self::foo()` / `parent::foo()`): forwards
    /// the caller's called class if present, else `called`.
    Forward,
    /// Instance method invoked through `self::foo()` / `parent::foo()` on `$this`.
    Instance,
}

/// Cached resolution for an `InitStaticCall` site whose target class is fixed
/// (`self::`, `parent::`, or a named class — never `static::`).
#[derive(Clone, Copy)]
pub(crate) struct StaticCallCache {
    pub(crate) function: crate::code_table::FunctionIndex,
    pub(crate) called: crate::classes::ClassIndex,
    pub(crate) mode: StaticCallMode,
}

/// What a static call (`InitStaticCall`) of a file found the last time it
/// ran: one cell per call site, in a flat direct-mapped table for the
/// file, read with no `RefCell` borrow and no lookup by name. It holds for
/// the same class scope and, for `static::`, the same called class:
///
/// ```php
/// self::boot();            // self: the scope decides the class
/// static::query();         // static: the called class decides it
/// Carbon::parse($value);   // a named class: the scope decides visibility
/// ```
///
/// Each static call has its own pair of cells, including calls in separate
/// functions with the same instruction offset: the record it made last and
/// the one before, for a `static::` call that two called classes reach (an
/// inherited `static::create()`) or a trait method that runs in two class
/// scopes.
#[derive(Clone, Copy)]
pub(crate) struct StaticSite {
    /// The site's position in the file (see [`UnitCache::site_position`])
    /// + 1; 0 for a cell not made yet.
    pub(crate) at: u32,
    /// The caller's class scope (`PropSite::scope_bits`), with
    /// [`StaticSite::LATE`] set for `static::` and
    /// [`StaticSite::IN_CLOSURE`] in a closure.
    pub(crate) scope: u32,
    /// What to call; for `static::`, `called` is the called class the
    /// record was made for.
    pub(crate) call: StaticCallCache,
}

const _: () = assert!(std::mem::size_of::<StaticSite>() == 20);

/// The static calls among 32 instruction positions. The rank of each
/// position is written out, so finding a site's record is two loads: a
/// population count of a bit set is twenty instructions on a processor
/// level without one.
#[derive(Clone, Copy)]
struct StaticBlock {
    /// How many static calls the file has before this block.
    first: u32,
    /// How many of the block's static calls are before each position.
    rank: [u8; 32],
    /// How many static calls the block has.
    count: u8,
}

impl StaticBlock {
    fn directory(unit: &CompiledUnit) -> Rc<[Self]> {
        let mut blocks = Vec::new();
        let mut first = 0;
        let mut start = 1;
        for body in std::iter::once(&unit.main).chain(&unit.functions) {
            for (ip, op) in body.instructions.iter().enumerate() {
                if matches!(op, phera_bytecode::Instruction::InitStaticCall { .. }) {
                    let at = start + ip;
                    let empty = Self {
                        first,
                        rank: [0; 32],
                        count: 0,
                    };
                    blocks.resize(at / 32 + 1, empty);
                    let block: &mut Self = &mut blocks[at / 32];
                    for rank in &mut block.rank[at % 32 + 1..] {
                        *rank += 1;
                    }
                    block.count += 1;
                    first += 1;
                }
            }
            start += body.instructions.len() + 1;
        }
        blocks.into()
    }
}

impl StaticSite {
    /// The record of a `static::` call.
    pub(crate) const LATE: u32 = 1 << 31;

    /// The record of a call in a closure. A closure's class scope is that of
    /// the object that runs, not of its function, so no reader that goes by
    /// the function may take one of these for its own.
    pub(crate) const IN_CLOSURE: u32 = 1 << 30;

    const EMPTY: Self = Self {
        at: 0,
        scope: 0,
        call: StaticCallCache {
            function: crate::code_table::FunctionIndex(0),
            called: crate::classes::ClassIndex::INVALID,
            mode: StaticCallMode::Static,
        },
    };

    /// The tag of the site at position `at`, `None` past what a record can
    /// name.
    #[inline]
    pub(crate) fn tag(at: usize) -> Option<u32> {
        u32::try_from(at).ok()?.checked_add(1)
    }
}

/// What a function symbol of a file calls, as the interpreter loop
/// prepares it without the VM: a copy of what [`crate::calls::pending::LinkedFunction`]
/// holds, in eight bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum NamedTarget {
    /// Not linked yet in this request.
    Unknown,
    /// A PHP function.
    Php(crate::code_table::FunctionIndex),
    /// A synchronous native function, and how many registers its
    /// arguments take.
    Native(phera_extension_api::NativeId, u32),
    /// The class query itself fits the existing symbol cell.
    Class(crate::class_function::ClassFunction),
    /// Anything else (a native function the loop does not prepare, an
    /// intrinsic): the loop reads the file's full record.
    Other,
    /// Sites of an unqualified name in a namespace that bound different
    /// functions: each keeps its own, which the loop reads at the site.
    Diverged,
}

/// One flat cell per function symbol of a file, and one bit per
/// instruction, so that `InitCall` is prepared with no `RefCell` borrow:
///
/// ```php
/// namespace App;
/// is_string($value);   // \is_string, unless App\is_string is declared first
/// \count($items);      // a qualified name: linked once for the file
/// ```
///
/// A qualified name (or one outside a namespace) means the same function
/// at every site of the file, so its cell holds for every site. An
/// unqualified name in a namespace is bound at each site when it first
/// runs (`App\is_string` if declared by then, else `\is_string`), and a
/// site keeps what it bound. Its cell holds for the sites whose bit in
/// `bound` is set: the VM sets the bit when the site binds, and keeps the
/// cell equal to what every such site bound, or marks it
/// [`NamedTarget::Diverged`] for good once two sites bound different
/// functions.
pub(crate) struct NamedCalls {
    pub(crate) links: Box<[Cell<NamedLink>]>,
    pub(crate) bound: Box<[Cell<u64>]>,
}

/// A symbol's cell in [`NamedCalls`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct NamedLink {
    pub(crate) target: NamedTarget,
    /// An unqualified name in a namespace: the cell holds only at the
    /// sites that bound it.
    pub(crate) per_site: bool,
}

// Four cells per cache line.
const _: () = assert!(std::mem::size_of::<NamedLink>() == 16);

impl NamedLink {
    const UNKNOWN: Self = Self {
        target: NamedTarget::Unknown,
        per_site: false,
    };
}

impl NamedCalls {
    fn new(symbols: usize, instructions: usize) -> Self {
        Self {
            links: (0..symbols)
                .map(|_| Cell::new(NamedLink::UNKNOWN))
                .collect(),
            bound: (0..instructions.div_ceil(64))
                .map(|_| Cell::new(0))
                .collect(),
        }
    }

    fn copy(&self) -> Self {
        Self {
            links: self
                .links
                .iter()
                .map(|cell| Cell::new(cell.get()))
                .collect(),
            bound: self
                .bound
                .iter()
                .map(|cell| Cell::new(cell.get()))
                .collect(),
        }
    }

    /// Whether the site at position `at` of the file bound its callee.
    #[inline]
    pub(crate) fn is_bound(&self, at: usize) -> bool {
        self.bound
            .get(at / 64)
            .is_some_and(|word| word.get() & (1 << (at % 64)) != 0)
    }
}

/// What a static call of Tier 2 enters, direct-mapped by function and
/// bytecode IP of its `InitStaticCall`.
#[derive(Clone, Copy)]
pub(crate) struct StaticSlot {
    pub(crate) key: u64,
    pub(crate) function: crate::code_table::FunctionIndex,
    pub(crate) entry: crate::fast_tier::oop::StaticEntry,
    /// The class of the caller's `$this` for which this holds
    /// ([`SiteRecord::address`]), or 0 when that makes no difference.
    pub(crate) class: usize,
}

impl StaticSlot {
    pub(crate) const EMPTY: Self = Self {
        key: u64::MAX,
        function: crate::code_table::FunctionIndex(0),
        entry: crate::fast_tier::oop::StaticEntry::Static,
        class: 0,
    };

    #[inline(always)]
    pub(crate) fn key(function: crate::code_table::FunctionIndex, init: usize) -> u64 {
        u64::from(function.0) << 32 | init as u64
    }

    /// The place of the call with this key.
    #[inline(always)]
    pub(crate) fn place(key: u64) -> usize {
        (key >> 32 ^ key) as usize & 15
    }
}

/// One cache cell per unit/function/instruction, not a hash lookup per access.
/// Cells start empty at first unit use. Their payload is made after successful
/// resolution; class/scope guards in each payload replace polymorphic entries.
/// Units are retained and immutable, so slot identity cannot be reused or missed.
pub(crate) enum CachedSite {
    Empty,
    Property(Rc<crate::property_sites::PropertyEntry>),
    /// What an unqualified built-in call in a namespace found when it first
    /// ran (see `crate::builtin_guards`).
    BuiltinGuard(crate::builtin_guards::Resolution),
    /// A named send's target and fixed parameter position. Request-local
    /// bindings are cleared by keep_sites before function numbers are reused.
    Parameter(crate::code_table::FunctionIndex, u16),
    Function(Box<crate::calls::pending::LinkedFunction>),
    /// The call found the global function in an earlier request. This one
    /// still has to look, but only whether it declared any function.
    GlobalBuiltin,
    /// What `Function` was in an earlier request, in the same way.
    Settled(Box<crate::calls::pending::LinkedFunction>),
    StaticCall(StaticCallCache),
}

const _: () = assert!(std::mem::size_of::<CachedSite>() == 16);

/// What every trace shows of a function that is not a closure.
pub(crate) struct TraceName {
    pub(crate) function: Value,
    pub(crate) class: Option<Value>,
    /// Whether a parameter is `#[SensitiveParameter]`.
    pub(crate) sensitive: bool,
}

impl TraceName {
    /// The names of `function`. `None` for a closure, whose class is the
    /// object's, and for a method that a trait gave a class, whose name
    /// belongs to that class.
    #[inline]
    pub(crate) fn of(
        code: &crate::code_table::CodeTable,
        function: crate::code_table::FunctionIndex,
    ) -> Option<&Self> {
        let local = code.local(function)?;
        let names = code
            .cache(function)
            .trace_name(code.unit(function).functions.len(), local)?;
        let name = match names.get() {
            Some(name) => name,
            None => {
                let made = Self::make(code, function)?;
                names.get_or_init(|| made)
            }
        };
        (!code.has_trait_name(function)).then_some(name)
    }

    #[cold]
    fn make(
        code: &crate::code_table::CodeTable,
        function: crate::code_table::FunctionIndex,
    ) -> Option<Self> {
        let body = code.function(function);
        if body.name.starts_with("{closure:") {
            return None;
        }
        let (class, name) = crate::exception_traces::split_method(&body.name);
        Some(Self {
            function: Value::interned(name.as_bytes()),
            class: class.map(|class| Value::interned(class.as_bytes())),
            sensitive: (0..body.parameters.len())
                .any(|index| crate::sensitive_parameters::is_sensitive_at(code, function, index)),
        })
    }
}

impl UnitCache {
    /// What a fork's copy of this cache holds on the heap, in bytes: the
    /// per-symbol and closure resolution slots. The shared literal tables
    /// cost a fork nothing. See `crate::snapshot::footprint`.
    #[cfg(debug_assertions)]
    pub(crate) fn fork_bytes(&self) -> [usize; 2] {
        use std::mem::size_of;
        let functions = self.symbols.borrow().len()
            * size_of::<Option<crate::calls::pending::LinkedFunction>>();
        let closures = self.closure_signatures.get().map_or(0, |cells| cells.len())
            * size_of::<OnceCell<Rc<Callee>>>();
        [functions, closures]
    }

    pub(crate) fn trace_file(&self, unit: &CompiledUnit) -> Value {
        self.trace_file
            .get_or_init(|| Value::interned(unit.file.as_bytes()))
            .clone()
    }

    /// The entry for function `local` of the file, for [`TraceName::of`].
    #[inline]
    fn trace_name(&self, functions: usize, local: usize) -> Option<&OnceCell<TraceName>> {
        self.trace_names
            .get_or_init(|| (0..functions).map(|_| OnceCell::new()).collect())
            .get(local)
    }

    /// A registry attached after execution may replace a previously elided
    /// method with a mandatory native body. Invalidate warmed forks locally.
    pub(crate) fn forget_leaf_sites(&mut self) {
        if let Some(records) = self.records.get_mut() {
            records.fill(Cell::new(SiteRecord::EMPTY));
        } else if let Some(inherited) = self.base.as_ref().and_then(|base| base.records.get()) {
            self.records = OnceCell::from(
                vec![Cell::new(SiteRecord::EMPTY); inherited.len()].into_boxed_slice(),
            );
        }
        // An empty local table masks inherited leaf outcomes as well.
        if let Some(records) = self.alternate_records.get_mut() {
            records.fill(Cell::new(SiteRecord::EMPTY));
        } else if let Some(inherited) = self
            .base
            .as_ref()
            .and_then(|base| base.alternate_records.get())
        {
            self.alternate_records = OnceCell::from(
                vec![Cell::new(SiteRecord::EMPTY); inherited.len()].into_boxed_slice(),
            );
        }
        self.static_slots.take();
    }

    /// The records of `method_sites`, at the same numbers, or none if no
    /// site of the file has run yet.
    #[inline(always)]
    pub(crate) fn made_site_records(&self) -> &[Cell<SiteRecord>] {
        self.records.get().map_or(&[], |records| records)
    }

    /// The records of `method_sites`, made if they are not there yet.
    #[inline(always)]
    pub(crate) fn site_records(&self) -> &[Cell<SiteRecord>] {
        self.records.get_or_init(|| self.make_records())
    }

    /// The record of method site `site` of the function `facts` describes.
    pub(crate) fn site_record(
        &self,
        facts: &FunctionFacts,
        site: phera_bytecode::MethodSiteId,
    ) -> Option<&Cell<SiteRecord>> {
        self.site_records()
            .get(facts.first_site as usize + site.index())
    }

    /// Look up the second way only on a primary miss. A fork reads the
    /// snapshot directly until its first eviction.
    #[inline(never)]
    pub(crate) fn alternate_record(
        &self,
        facts: &FunctionFacts,
        site: phera_bytecode::MethodSiteId,
    ) -> Option<&Cell<SiteRecord>> {
        let records = self
            .alternate_records
            .get()
            .or_else(|| self.base.as_ref()?.alternate_records.get())?;
        records.get(facts.first_site as usize + site.index())
    }

    pub(crate) fn remember_alternate(
        &self,
        facts: &FunctionFacts,
        site: phera_bytecode::MethodSiteId,
        previous: SiteRecord,
    ) {
        let records = self.alternate_records.get_or_init(|| {
            if let Some(inherited) = self
                .base
                .as_ref()
                .and_then(|base| base.alternate_records.get())
            {
                return inherited.clone();
            }
            vec![Cell::new(SiteRecord::EMPTY); self.method_sites.len()].into_boxed_slice()
        });
        records[facts.first_site as usize + site.index()].set(previous);
    }

    /// The records of the `sites` method sites of the function `facts`
    /// describes.
    #[inline(always)]
    pub(crate) fn site_records_slice(
        &self,
        facts: &FunctionFacts,
        sites: usize,
    ) -> &[Cell<SiteRecord>] {
        if sites == 0 {
            return &[];
        }
        let start = facts.first_site as usize;
        self.site_records().get(start..start + sites).unwrap_or(&[])
    }

    /// The property-site slice for `facts` (indexed by `PathId`, loaded once
    /// per frame switch). Empty slice when the function has no paths.
    #[inline(always)]
    pub(crate) fn prop_sites_slice(
        &self,
        facts: &crate::function_facts::FunctionFacts,
        paths: usize,
    ) -> &[PropSiteCell] {
        if paths == 0 {
            return &[];
        }
        let start = facts.first_path as usize;
        self.all_prop_sites()
            .get(start..start + paths)
            .unwrap_or(&[])
    }

    /// The property site of path `path` of the function `facts` describes.
    #[inline(always)]
    pub(crate) fn prop_site(
        &self,
        facts: &crate::function_facts::FunctionFacts,
        path: phera_bytecode::PathId,
    ) -> Option<&PropSiteCell> {
        self.all_prop_sites()
            .get(facts.first_path as usize + path.index())
    }

    #[inline(always)]
    fn all_prop_sites(&self) -> &[PropSiteCell] {
        self.prop_sites
            .get_or_init(|| self.make_prop_sites(self.paths.len()))
    }

    /// The paths of the file (see [`crate::flat_paths`]).
    #[inline(always)]
    pub(crate) fn paths(&self) -> &[PathRecord] {
        &self.paths
    }

    /// Flat per-SymbolId resolved plain-class slice for `new Class` sites.
    #[inline(always)]
    pub(crate) fn resolved_new_classes_slice(&self) -> &[Cell<u32>] {
        self.resolved_new_classes
            .get_or_init(|| (0..self.symbol_count).map(|_| Cell::new(0)).collect())
    }

    /// The static calls of Tier 2 (see [`StaticSlot`]).
    #[inline(always)]
    pub(crate) fn static_slots(&self) -> &[Cell<StaticSlot>; 16] {
        self.static_slots
            .get_or_init(|| Box::new([const { Cell::new(StaticSlot::EMPTY) }; 16]))
    }

    #[cold]
    #[inline(never)]
    fn make_prop_sites(&self, total: usize) -> Box<[PropSiteCell]> {
        let known = self.base.as_ref().and_then(|base| base.prop_sites.get());
        match known {
            Some(cells) if cells.len() == total => cells
                .iter()
                .map(|cell| PropSiteCell::new(cell.get()))
                .collect(),
            _ => (0..total)
                .map(|_| PropSiteCell::new(PropSite::EMPTY))
                .collect(),
        }
    }

    /// The records of a file whose first method site runs: a copy of the
    /// snapshot's, which stay true in every fork (the classes they name are
    /// the snapshot's, which a fork shares), or empty ones.
    #[cold]
    #[inline(never)]
    fn make_records(&self) -> Box<[Cell<SiteRecord>]> {
        let total = self.method_sites.len();
        let known = self.base.as_ref().and_then(|base| base.records.get());
        match known {
            Some(cells) if cells.len() == total => {
                cells.iter().map(|cell| Cell::new(cell.get())).collect()
            }
            _ => (0..total).map(|_| Cell::new(SiteRecord::EMPTY)).collect(),
        }
    }
}

/// The classes a cell for `object`, filled by code of class `scope`, names.
pub(crate) fn classes_of(
    object: &phera_value::Object,
    scope: Option<ClassIndex>,
) -> impl Iterator<Item = ClassIndex> {
    let class = object.class.class_index();
    (class != u32::MAX)
        .then(|| ClassIndex::from_number(class))
        .into_iter()
        .chain(scope)
}

impl UnitCache {
    /// Must be called with the classes of every cell that resolved a name:
    /// one the request declared itself means nothing, or another class, in
    /// the next request, which then must not find the cell.
    pub(crate) fn note_classes(
        &self,
        classes: &ClassTable,
        named: impl IntoIterator<Item = ClassIndex>,
    ) {
        if named.into_iter().any(|class| classes.is_own(class)) {
            self.marks.add(Marks::NAMES_OWN);
        }
    }

    /// Must be called with the receiver's class and the caller's scope of
    /// every method or property site that is filled (see [`Marks`]).
    pub(crate) fn note_receiver(
        &self,
        classes: &ClassTable,
        named: impl IntoIterator<Item = ClassIndex>,
    ) {
        for class in named {
            if classes.is_own(class) {
                self.marks.add(match classes.lasts(class) {
                    true => Marks::RECEIVES_OWN,
                    false => Marks::RECEIVES_ENDING,
                });
            }
        }
    }

    /// Must be called when a property site keeps the place of a static
    /// property, which is the request's.
    pub(crate) fn note_static_site(&self) {
        self.marks.add(Marks::HAS_STATICS);
    }

    /// The file's named-call cells: this request's, or until it changes
    /// one, its snapshot's.
    #[inline(always)]
    pub(crate) fn named_calls(&self) -> Option<&NamedCalls> {
        match self.named_calls.get() {
            Some(calls) => Some(calls),
            None => self.base.as_deref()?.named_calls.get(),
        }
    }

    /// The position in the file of the site at `ip` of the function
    /// `facts` describes: its bit in [`NamedCalls::bound`], its tag in a
    /// [`StaticSite`].
    #[inline(always)]
    pub(crate) fn site_position(
        &self,
        facts: &crate::function_facts::FunctionFacts,
        ip: usize,
    ) -> Option<usize> {
        let start = match facts.local() {
            Some(function) => *self.instruction_starts.get(function as usize)? as usize,
            None => 0,
        };
        Some(start + ip)
    }

    /// This request's named-call cells, made (from the snapshot's, if it
    /// has any) when it changes the first one.
    #[cold]
    fn own_named_calls(&self) -> &NamedCalls {
        self.named_calls.get_or_init(|| {
            match self.base.as_deref().and_then(|base| base.named_calls.get()) {
                Some(calls) => calls.copy(),
                None => NamedCalls::new(
                    self.symbol_count,
                    self.instruction_starts.last().copied().unwrap_or(0) as usize,
                ),
            }
        })
    }

    /// Remembers that symbol `symbol`, a name that means the same function
    /// at every site, calls `target`.
    pub(crate) fn remember_named_call(&self, symbol: usize, target: NamedTarget) {
        let link = NamedLink {
            target,
            per_site: false,
        };
        // Known already (also from the snapshot): a fork copies no cells.
        let known = self
            .named_calls()
            .and_then(|calls| calls.links.get(symbol))
            .map(Cell::get);
        if known == Some(link) {
            return;
        }
        if let Some(cell) = self.own_named_calls().links.get(symbol) {
            cell.set(link);
        }
    }

    /// Remembers that the site at position `at` of the file bound
    /// `bound` for symbol `symbol`, an unqualified name in a namespace,
    /// while a site binding now would bind `now`. The symbol's cell keeps
    /// what every bound site bound, or becomes [`NamedTarget::Diverged`].
    pub(crate) fn remember_site_call(
        &self,
        symbol: usize,
        at: usize,
        bound: NamedTarget,
        now: NamedTarget,
    ) {
        let calls = self.own_named_calls();
        let (Some(cell), Some(word)) = (calls.links.get(symbol), calls.bound.get(at / 64)) else {
            return;
        };
        let target = match cell.get().target {
            NamedTarget::Diverged => NamedTarget::Diverged,
            _ if bound != now => NamedTarget::Diverged,
            NamedTarget::Unknown => bound,
            old if old == bound => bound,
            _ => NamedTarget::Diverged,
        };
        cell.set(NamedLink {
            target,
            per_site: true,
        });
        word.set(word.get() | (1 << (at % 64)));
    }

    /// The site after instruction `ip` of the function `facts` describes has
    /// not bound its callee in the next request.
    pub(crate) fn forget_site_call(&self, facts: &crate::function_facts::FunctionFacts, ip: usize) {
        if let Some(calls) = self.named_calls.get()
            && let Some(at) = self.site_position(facts, ip)
            && let Some(word) = calls.bound.get(at / 64)
        {
            word.set(word.get() & !(1 << (at % 64)));
        }
    }

    /// The dense ordinal of the static call at position `at`. The tag check
    /// still rejects unrelated instruction positions.
    #[inline(always)]
    fn static_cell(&self, at: usize) -> Option<usize> {
        let block = self.static_index.get(at / 32)?;
        Some(block.first as usize + usize::from(block.rank[at % 32]))
    }

    /// What the static call at position `at` last found: this request's
    /// record, or until it makes one, its snapshot's.
    #[cfg(test)]
    pub(crate) fn static_site(&self, at: usize) -> Option<StaticSite> {
        self.static_sites_at(at).map(|(last, _)| last)
    }

    /// The records of the static call at position `at`: the last one it
    /// made, and the one before if there is one.
    #[inline(always)]
    pub(crate) fn static_sites_at(
        &self,
        at: usize,
    ) -> Option<(StaticSite, Option<&Cell<StaticSite>>)> {
        let cells = match self.static_sites.get() {
            Some(cells) => cells,
            None => self.base.as_deref()?.static_sites.get()?,
        };
        let first = 2 * self.static_cell(at)?;
        let [last, before] = cells.get(first..first + 2)? else {
            return None;
        };
        let site = last.get();
        if Some(site.at) != StaticSite::tag(at) {
            return None;
        }
        Some((
            site,
            Some(before).filter(|before| before.get().at == site.at),
        ))
    }

    /// Remembers what the static call at position `at` found.
    #[cold]
    pub(crate) fn remember_static_site(&self, at: usize, site: StaticSite) {
        let Some(index) = self.static_cell(at) else {
            return;
        };
        let cells = self.static_sites.get_or_init(|| {
            match self
                .base
                .as_deref()
                .and_then(|base| base.static_sites.get())
            {
                Some(cells) => cells.iter().map(|cell| Cell::new(cell.get())).collect(),
                None => {
                    let last = &self.static_index[self.static_index.len() - 1];
                    let count = last.first + u32::from(last.count);
                    (0..2 * count)
                        .map(|_| Cell::new(StaticSite::EMPTY))
                        .collect()
                }
            }
        });
        if let Some([last, before]) = cells.get(2 * index..2 * index + 2) {
            // The record it replaces stays as the one before, unless it was
            // for the same scope and called class.
            let kept = last.get();
            if kept.at == site.at
                && (kept.scope != site.scope || kept.call.called != site.call.called)
            {
                before.set(kept);
            }
            last.set(site);
        }
    }
}

/// The site cells of one function, made when it first writes one: a request
/// loads every function of a file but runs few of them, so most functions
/// never allocate any, and forks read immutable snapshot sites directly from
/// `base_sites` without copying or borrowing a `RefCell`.
pub(crate) type Sites = Box<[CachedSite]>;

/// An empty cell per instruction, and one past the last: a site is keyed by
/// the position after its instruction. What a site resolves to is allocated
/// when it is first written.
#[cold]
pub(crate) fn empty_sites(instructions: usize) -> Sites {
    (0..=instructions).map(|_| CachedSite::Empty).collect()
}

impl UnitCache {
    /// Make the request-local values of a file when the code table loads it.
    pub(crate) fn new(unit: &CompiledUnit) -> Self {
        Self {
            trace_file: OnceCell::new(),
            trace_names: OnceCell::new(),
            names: unit.names.iter().map(|name| UnitName::new(name)).collect(),
            symbols: RefCell::new(Vec::new()),
            symbol_count: unit.symbols.len(),
            direct_natives: OnceCell::new(),
            global_constants: OnceCell::new(),
            global_bindings: OnceCell::new(),
            constants: unit
                .constants
                .iter()
                .map(crate::unit_caches::value)
                .collect(),
            type_scopes: match &unit.metadata {
                Some(metadata) => metadata.type_scopes.clone(),
                None => unit
                    .types
                    .iter()
                    .map(crate::types::DeclarationScope::of)
                    .collect(),
            },
            resolved_type_classes: OnceCell::new(),
            resolved_new_classes: OnceCell::new(),
            class_links: ClassLinks::default(),
            type_class_links: ClassLinks::default(),
            static_slots: OnceCell::new(),
            records: Records::new(),
            alternate_records: Records::new(),
            method_sites: {
                let mut first_argument = 0;
                std::iter::once(&unit.main)
                    .chain(&unit.functions)
                    .flat_map(|function| {
                        let moved = first_argument;
                        first_argument += function.site_arguments.len() as u32;
                        function.method_sites.iter().map(move |site| MethodSite {
                            first_argument: moved + site.first_argument,
                            ..*site
                        })
                    })
                    .collect()
            },
            site_arguments: std::iter::once(&unit.main)
                .chain(&unit.functions)
                .flat_map(|function| function.site_arguments.iter().copied())
                .collect(),
            prop_sites: OnceCell::new(),
            paths: PathRecord::of(unit),
            closure_signatures: OnceCell::new(),
            closure_declarations: OnceCell::new(),
            named_calls: OnceCell::new(),
            instruction_starts: {
                let mut next = unit.main.instructions.len() as u32 + 1;
                let mut starts = Vec::with_capacity(unit.functions.len() + 1);
                for function in &unit.functions {
                    starts.push(next);
                    next += function.instructions.len() as u32 + 1;
                }
                starts.push(next);
                starts.into()
            },
            static_sites: OnceCell::new(),
            static_index: StaticBlock::directory(unit),
            class_names: unit
                .symbols
                .iter()
                .map(|symbol| phera_value::Value::interned(symbol.written.as_bytes()))
                .collect(),
            base: None,
            marks: Marks::default(),
        }
    }
}

/// Materialize bytecode constants as request-local PHP values.
pub(crate) fn value(constant: &Constant) -> Value {
    match constant {
        Constant::Null => Value::Null,
        Constant::Array(entries) if entries.is_empty() => Value::empty_array(),
        Constant::Array(entries) => {
            let mut array = PhpArray::new();
            for (key, constant) in entries {
                insert_literal(&mut array, key, value(constant));
            }
            Value::Array(Shared::new(array))
        }
        Constant::Bool(value) => Value::Bool(*value),
        Constant::Int(value) => Value::Int(*value),
        Constant::Float(value) => Value::Float(*value),
        Constant::String(value) => Value::interned(value),
    }
}

/// Adds an element under a key the compiler accepted for a constant array.
pub(crate) fn insert_literal(
    array: &mut PhpArray,
    key: &phera_bytecode::ConstantKey,
    value: Value,
) {
    match key {
        phera_bytecode::ConstantKey::Next => {
            let _ = array.push(value);
        }
        phera_bytecode::ConstantKey::Int(key) => {
            array.insert(phera_value::ArrayKey::Int(*key), value);
        }
        phera_bytecode::ConstantKey::String(key) => {
            array.insert(phera_value::ArrayKey::interned(key), value);
        }
    }
}

/// How many cells and links of a file's cache a request can use
/// without making them, which is a snapshot's decision: see
/// [`UnitCache`]'s `base`.
impl UnitCache {
    /// Empties the cells of a file that the snapshot loaded, as far as they
    /// would not be true in the next request. `names_changed`: a function or
    /// another name for a class may be in any cell.
    pub(crate) fn end_request(&mut self, names_changed: bool, ending: &Ending) {
        let mut kept = Marks::RECEIVES_OWN | Marks::HAS_STATICS;
        if names_changed || self.marks.has(Marks::NAMES_OWN) {
            self.reset_names();
            kept = Marks::RECEIVES_OWN;
        }
        self.drop_ending(ending);
        self.marks.0.set(self.marks.0.get() & kept);
    }

    /// The same for a file that the request loaded, which the next one may
    /// load again: only what receivers were found to be stays.
    pub(crate) fn set_aside(&mut self, ending: &Ending) {
        self.reset_names();
        self.drop_ending(ending);
        self.marks = Marks::default();
    }

    /// Empties the cells that name a class of a file which the table no
    /// longer holds: its number and its address may be given to another.
    pub(crate) fn drop_receivers(&mut self) {
        if self.marks.has(Marks::RECEIVES_OWN) {
            self.records.take();
            self.alternate_records.take();
            self.prop_sites.take();
            self.marks.0.set(self.marks.0.get() & Marks::NAMES_OWN);
        }
    }

    /// Empties the site cells made for a class that ends with the request.
    fn drop_ending(&mut self, ending: &Ending) {
        if !self.marks.has(Marks::RECEIVES_ENDING) {
            return;
        }
        for records in [&self.records, &self.alternate_records] {
            for cell in records.get().into_iter().flatten() {
                let record = cell.get();
                if ending.addresses.contains(&record.class)
                    || record.scope.is_some_and(|scope| ending.has(scope.number()))
                {
                    cell.set(SiteRecord::EMPTY);
                }
            }
        }
        for cell in self.prop_sites.get().into_iter().flatten() {
            if ending.addresses.contains(&cell.class.get())
                || ending.has(cell.scope_flags.get() & PropSite::SCOPE_MASK)
            {
                cell.set(PropSite::EMPTY);
            }
        }
    }

    /// Empties the cells that hold what a name, a constant or a variable is
    /// in this request.
    fn reset_names(&mut self) {
        let symbols = self.symbols.get_mut();
        if !symbols.is_empty() {
            symbols.clear();
        }
        if self.marks.has(Marks::HAS_STATICS) {
            for cell in self.prop_sites.get().into_iter().flatten() {
                if PropSite::is_static(cell.class.get()) {
                    cell.set(PropSite::EMPTY);
                }
            }
        }
        self.named_calls.take();
        self.static_sites.take();
        self.resolved_type_classes.take();
        self.resolved_new_classes.take();
        self.static_slots.take();
        self.class_links.0.take();
        self.type_class_links.0.take();
        self.global_constants.take();
        self.global_bindings.take();
        self.closure_signatures.take();
        self.closure_declarations.take();
    }

    /// A cache for the same file with nothing filled: the values made from
    /// the file are shared, every cell is empty.
    pub(crate) fn without_cells(&self) -> Self {
        UnitCache {
            trace_file: self.trace_file.clone(),
            trace_names: OnceCell::new(),
            names: self.names.clone(),
            symbols: RefCell::new(Vec::new()),
            symbol_count: self.symbol_count,
            direct_natives: OnceCell::new(),
            global_constants: OnceCell::new(),
            global_bindings: OnceCell::new(),
            constants: self.constants.clone(),
            class_names: self.class_names.clone(),
            type_scopes: self.type_scopes.clone(),
            resolved_type_classes: OnceCell::new(),
            resolved_new_classes: OnceCell::new(),
            class_links: ClassLinks::default(),
            type_class_links: ClassLinks::default(),
            static_slots: OnceCell::new(),
            records: Records::new(),
            alternate_records: Records::new(),
            method_sites: self.method_sites.clone(),
            site_arguments: self.site_arguments.clone(),
            prop_sites: OnceCell::new(),
            paths: self.paths.clone(),
            closure_signatures: OnceCell::new(),
            closure_declarations: OnceCell::new(),
            named_calls: OnceCell::new(),
            instruction_starts: self.instruction_starts.clone(),
            static_sites: OnceCell::new(),
            static_index: self.static_index.clone(),
            base: None,
            marks: Marks::default(),
        }
    }

    /// The cells of this cache that a request forked from the snapshot may
    /// use, in a cache of their own: everything that holds no object of the
    /// VM it was made in.
    fn frozen(&self) -> Self {
        let mut frozen = self.without_cells();
        if let Some(cells) = self.records.get() {
            let _ = frozen
                .records
                .set(cells.iter().map(|cell| Cell::new(cell.get())).collect());
        }
        if let Some(cells) = self.alternate_records.get() {
            let _ = frozen.alternate_records.set(cells.clone());
        }
        if let Some(cells) = self.prop_sites.get() {
            let _ = frozen.prop_sites.set(
                cells
                    .iter()
                    .map(|cell| PropSiteCell::new(cell.get()))
                    .collect(),
            );
        }
        if let Some(calls) = self.named_calls.get() {
            let _ = frozen.named_calls.set(calls.copy());
        }
        if let Some(cells) = self.static_sites.get() {
            let _ = frozen
                .static_sites
                .set(cells.iter().map(|cell| Cell::new(cell.get())).collect());
        }
        *frozen.symbols.get_mut() = self
            .symbols
            .borrow()
            .iter()
            .map(|linked| linked.as_ref().and_then(|linked| linked.shared()))
            .collect();
        if let Some(cells) = self.direct_natives.get() {
            let _ = frozen.direct_natives.set(cells.clone());
        }
        if let Some(signatures) = self.closure_signatures.get() {
            let _ = frozen.closure_signatures.set(signatures.clone());
        }
        frozen
    }

    /// What the snapshot linked function symbol `symbol` of this file to,
    /// stored in this request's cache as well so that the loop reads it
    /// from there from now on.
    pub(crate) fn base_symbol(
        &self,
        symbol: usize,
    ) -> Option<crate::calls::pending::LinkedFunction> {
        let linked = self
            .base
            .as_ref()?
            .symbols
            .borrow()
            .get(symbol)?
            .as_ref()?
            .clone();
        self.set_symbol(symbol, linked.clone());
        Some(linked)
    }

    /// Remembers what function symbol `symbol` of this file is linked to.
    pub(crate) fn set_symbol(&self, symbol: usize, linked: crate::calls::pending::LinkedFunction) {
        let mut symbols = self.symbols.borrow_mut();
        if symbols.len() < self.symbol_count {
            symbols.resize_with(self.symbol_count, || None);
        }
        if let Some(slot) = symbols.get_mut(symbol) {
            *slot = Some(linked);
        }
    }

    /// Read immutable native links in place until the first new binding
    /// makes a request-local copy.
    #[inline(always)]
    pub(crate) fn direct_native(&self, symbol: usize) -> Option<&NativeLink> {
        self.direct_natives
            .get()
            .or_else(|| self.base.as_ref()?.direct_natives.get())?
            .get(symbol)?
            .get()
    }

    /// Links native call symbol `symbol` of this file, unless it is, and
    /// gives its link. The file's own table is made at the first one, with
    /// the snapshot's links.
    pub(crate) fn link_native(
        &self,
        symbol: usize,
        link: impl FnOnce() -> Option<NativeLink>,
    ) -> Option<&NativeLink> {
        let cells = self.direct_natives.get_or_init(|| {
            let known = self
                .base
                .as_ref()
                .and_then(|base| base.direct_natives.get());
            known.cloned().unwrap_or_else(|| {
                std::iter::repeat_with(OnceCell::new)
                    .take(self.symbol_count)
                    .collect()
            })
        });
        let cell = cells.get(symbol)?;
        if cell.get().is_none()
            && let Some(link) = link()
        {
            let _ = cell.set(link);
        }
        cell.get()
    }

    /// The reflected declaration of function `local` for closures of the
    /// class `scope`, from `build` when it is not the one kept here.
    pub(crate) fn closure_declaration(
        &self,
        local: usize,
        scope: Option<crate::classes::ClassIndex>,
        build: impl Fn() -> Rc<FunctionDeclaration>,
    ) -> Rc<FunctionDeclaration> {
        let kept = self
            .closure_declarations
            .get_or_init(|| {
                (1..self.instruction_starts.len())
                    .map(|_| OnceCell::new())
                    .collect()
            })
            .get(local)
            .map(|kept| kept.get_or_init(|| (scope, build())));
        match kept {
            Some((known, declaration)) if *known == scope => Rc::clone(declaration),
            _ => build(),
        }
    }

    /// Lexical signatures contain code and argument metadata, with no request values.
    pub(crate) fn closure_signature(
        &self,
        local: usize,
        build: impl FnOnce() -> Rc<Callee>,
    ) -> Rc<Callee> {
        let signatures = self.closure_signatures.get_or_init(|| {
            (1..self.instruction_starts.len())
                .map(|_| OnceCell::new())
                .collect()
        });
        Rc::clone(signatures[local].get_or_init(|| {
            self.base
                .as_ref()
                .and_then(|base| base.closure_signatures.get())
                .and_then(|signatures| signatures[local].get())
                .cloned()
                .unwrap_or_else(build)
        }))
    }
}

/// What a fork does with the caches of its snapshot: the first copy of a
/// cache (the boot's, which becomes the snapshot) keeps what a request may
/// use as `base`; a fork of the snapshot starts with empty cells and the
/// same `base`. Nothing a request fills is ever in `base`.
impl crate::snapshot::ForkCopy for UnitCache {
    fn fork_copy(&self, _: &mut phera_value::Fork<'_>) -> Self {
        let mut copy = self.without_cells();
        copy.base = match &self.base {
            Some(base) => Some(base.clone()),
            None => Some(Rc::new(self.frozen())),
        };
        copy
    }
}

/// The cells of one function that a request forked from the snapshot may
/// use: the cells that were filled, without those that hold an object of
/// the VM they were made in.
pub(crate) fn frozen_sites(sites: &[CachedSite]) -> Sites {
    sites.iter().map(CachedSite::shared).collect()
}

impl CachedSite {
    /// What a request forked from the snapshot may take from this cell:
    /// everything that holds no object of the VM it was made in.
    pub(crate) fn shared(&self) -> CachedSite {
        match self {
            CachedSite::Empty | CachedSite::GlobalBuiltin | CachedSite::Settled(_) => {
                CachedSite::Empty
            }
            CachedSite::Property(entry) => CachedSite::Property(entry.clone()),
            CachedSite::BuiltinGuard(resolution) => CachedSite::BuiltinGuard(*resolution),
            CachedSite::Parameter(function, index) => CachedSite::Parameter(*function, *index),
            CachedSite::Function(linked) => match linked.shared() {
                Some(linked) => CachedSite::Function(Box::new(linked)),
                None => CachedSite::Empty,
            },
            CachedSite::StaticCall(entry) => CachedSite::StaticCall(*entry),
        }
    }
}
