//! Request class lookup, leased object ids, and weak cycle-cleanup records.

use phera_value::{Shared, WeakValue};
use std::{
    cell::Cell,
    num::NonZeroU32,
    rc::{Rc, Weak},
    str::Utf8Error,
};

use phera_bytecode::Visibility;
use phera_extension_api::reflection::ReflectorKind;
use phera_value::names::{NameHash, NameTable, same_name};
use phera_value::{Object, ObjectIds, Value};

use super::method_table::MethodTable;
use super::operations::ClassOperations;
use super::{
    Class,
    class::{ClassOrigin, PropertyDefault},
};
use crate::native_tables::NativeClasses;

/// A class's position in the request's class table: a method frame's class
/// scope and called class are kept as these numbers.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ClassIndex(u32);

impl ClassIndex {
    pub(crate) const INVALID: Self = Self(u32::MAX);

    pub(crate) const fn from_number(number: u32) -> Self {
        Self(number)
    }

    pub(crate) fn number(self) -> u32 {
        self.0
    }

    #[inline(always)]
    pub(crate) fn is_valid(self) -> bool {
        self.0 != u32::MAX
    }
}

/// Definitions linked once per worker for built-ins, or per request for PHP classes.
#[derive(Default, Clone)]
pub(crate) struct ClassDefinitions {
    /// Preserve registration/declaration order for get_declared_classes.
    pub(crate) order: Vec<String>,
    /// The number each class name stands for.
    names: NameTable<u32>,
    /// Every class, by number.
    numbered: Vec<Rc<Class>>,
    closure: Option<ClassIndex>,
    /// The built-in reflector classes, by `ReflectorKind`.
    reflectors: [Option<Rc<Class>>; ReflectorKind::ALL.len()],
    pub(crate) has_property_views: bool,
    /// The built-in classes by the process key of their lowercased name, as
    /// class number plus one (0: none).
    by_key: Vec<u32>,
}

impl ClassDefinitions {
    /// Numbers the registered classes by name key (see `by_key`). The
    /// worker's built-ins are registered once, and this runs after them.
    pub(crate) fn number_keys(&mut self) {
        let names: Vec<(&str, u32)> = self.names.iter().collect();
        let keys = phera_bytecode::name_keys::keys(names.iter().map(|(name, _)| *name));
        for ((_, number), key) in names.iter().zip(keys.iter()) {
            let slot = key.0 as usize;
            if self.by_key.len() <= slot {
                self.by_key.resize(slot + 1, 0);
            }
            self.by_key[slot] = number + 1;
        }
        for (slot, kind) in ReflectorKind::ALL.into_iter().enumerate() {
            self.reflectors[slot] = self
                .named(kind.class_name().as_bytes())
                .filter(|class| {
                    // The reflector allocator can publish an ordinary tracked
                    // object without testing for these operations on every call.
                    if class.operations.has(ClassOperations::DIMENSIONS)
                        || class
                            .magic
                            .as_ref()
                            .is_some_and(|magic| magic.destruct.is_some())
                    {
                        return false;
                    }
                    let layout = class.layout.as_ref();
                    let keys = layout.map_or(&[][..], |layout| layout.keys());
                    keys.iter()
                        .map(phera_value::ArrayKey::as_str_bytes)
                        .eq(kind.properties().iter().map(|name| Some(name.as_bytes())))
                })
                .cloned();
        }
    }

    fn by_key(&self, key: phera_bytecode::NameKey) -> Option<&Rc<Class>> {
        let number = self.by_key.get(key.0 as usize)?.checked_sub(1)?;
        self.numbered.get(number as usize)
    }

    /// The class `name` stands for, in any case.
    pub(super) fn named(&self, name: &[u8]) -> Option<&Rc<Class>> {
        self.find(NameHash::of(name), name)
    }

    fn find(&self, hash: NameHash, name: &[u8]) -> Option<&Rc<Class>> {
        self.numbered.get(self.names.get(hash, name)? as usize)
    }

    /// The number the next registered class gets.
    pub(crate) fn next_index(&self) -> ClassIndex {
        ClassIndex(self.numbered.len() as u32)
    }

    /// Register a class made with [`ClassTable::next_index`] under its name.
    pub(crate) fn insert(&mut self, name: &str, class: Rc<Class>) {
        self.has_property_views |= class
            .hooks
            .as_ref()
            .is_some_and(|hooks| hooks.properties.is_some());
        if class.origin == ClassOrigin::Closure {
            self.closure = Some(class.index);
        }
        self.names.insert(name, class.index.0);
        self.numbered.push(class);
    }
}

// `Service::$instance = new Service` does not keep `Service` alive: the
// static's value lives in the request's `ClassStates`, not in the class, so
// no class owns an object that owns the class. That is also why dropping a
// fork's definitions must not touch its classes: the snapshot and the other
// forks share them.

/// One entry of a request's declaration order.
#[derive(Clone, Copy)]
enum Declared {
    /// The class at this position of the request's table.
    Class(u32),
    /// This request's `class_alias` at this index.
    Alias(u32),
}

/// A dead, cleared plain object shell parked during a Tier-2 burst so the next
/// same-class `new` can reuse its `Shared<Object>` allocation with zero allocator
/// traffic while preserving exact PHP 8.5 LIFO `spl_object_id` ordering.
struct RecycledObject {
    class: ClassIndex,
    object: Shared<Object>,
    epoch: u64,
    free_len: u32,
}

/// One request's classes and objects. Built-ins are the worker's; PHP classes
/// are entries of the worker's table of linked classes (see
/// `super::worker_classes`), and the request holds which it has declared.
pub(crate) struct ClassTable {
    native: Rc<NativeClasses>,
    worker: Rc<super::worker_classes::WorkerClasses>,
    /// The entries this request has declared, by worker position: `None`
    /// where it has not. Whether a class exists in this request is this
    /// table's answer, never the worker's.
    local: Vec<Option<Rc<Class>>>,
    /// The worker positions of the declared classes, in declaration order.
    declared: Rc<Vec<u32>>,
    /// In a fork, the positions of the classes its snapshot had declared.
    inherited: Option<Rc<[u64]>>,
    /// The same set for the forks of this table, made for the first one.
    for_forks: std::cell::OnceCell<Rc<[u64]>>,
    /// What was declared, in order, aliases included (`get_declared_classes`):
    /// a position of `local` or an index of `aliases`, so that declaring a
    /// class copies no name.
    order: Rc<Vec<Declared>>,
    /// This request's `class_alias` names, with their process key and the
    /// number of the class they name (which may be a built-in). Checked
    /// after the worker's names and the built-ins, so that a lookup of a
    /// declared class never walks it.
    aliases: Rc<Vec<(Rc<str>, phera_bytecode::NameKey, u32)>>,
    /// The position reserved for the class being linked.
    linking: Option<u32>,
    /// While a class links: every class name it looked up, and what it was.
    recording: std::cell::RefCell<Option<Vec<super::worker_classes::Dependency>>>,
    /// The positions this request (last) and the snapshot it was forked
    /// from took for classes linked for themselves alone.
    leases: Vec<Rc<super::worker_classes::PositionLeases>>,
    pub(crate) has_dimensions: bool,
    pub(crate) has_property_views: bool,
    pub(crate) has_lazy_objects: bool,
    native_count: Cell<Option<NonZeroU32>>,
    pub(crate) objects: Vec<WeakValue<Object>>,
    ids: Rc<ObjectIds>,
    /// Bounded LIFO recycle pool of cleared dead object shells (at most 4
    /// entries, flushed whenever Tier 2 returns/deopts or an allocation does
    /// not match).
    recycled: Vec<RecycledObject>,
    /// What objects of the classes with constant expressions among their
    /// defaults start with, by [`Class::evaluated_slot`]: evaluated for the
    /// first object of this request.
    evaluated: Vec<Option<phera_value::Properties>>,
    /// Allocations left before the cycle collector should run (see
    /// `crate::cycles`).
    allocations_before_collection: crate::cycles::Countdown,
    collection_requested: bool,
}

impl ClassTable {
    pub(crate) fn native_definitions(&self) -> Rc<NativeClasses> {
        self.native.clone()
    }

    pub(crate) fn new(
        native: Rc<NativeClasses>,
        worker: Rc<super::worker_classes::WorkerClasses>,
    ) -> Self {
        let native_count = native
            .initialized()
            .and_then(|classes| NonZeroU32::new(classes.next_index().0));
        Self {
            leases: vec![super::worker_classes::PositionLeases::new(&worker)],
            worker,
            declared: Rc::new(Vec::new()),
            inherited: None,
            for_forks: std::cell::OnceCell::new(),
            order: Rc::new(Vec::new()),
            aliases: Rc::new(Vec::new()),
            linking: None,
            recording: Default::default(),
            has_dimensions: false,
            has_property_views: false,
            has_lazy_objects: false,
            native_count: Cell::new(native_count),
            native,
            local: Vec::new(),
            objects: Vec::new(),
            ids: Rc::default(),
            recycled: Vec::new(),
            evaluated: Vec::new(),
            allocations_before_collection: Default::default(),
            collection_requested: false,
        }
    }

    /// The number of the class being linked (see [`ClassTable::begin_link`]).
    pub(crate) fn next_index(&self) -> ClassIndex {
        let native_count = self.native_count();
        ClassIndex(native_count + self.linking.unwrap_or(u32::MAX - native_count))
    }

    fn native_count(&self) -> u32 {
        if let Some(count) = self.native_count.get() {
            return count.get();
        }
        let count = self.native.definitions().numbered.len() as u32;
        self.native_count.set(NonZeroU32::new(count));
        count
    }

    pub(crate) fn has_property_views(&self) -> bool {
        self.has_property_views
            || self
                .native
                .initialized()
                .is_some_and(|classes| classes.has_property_views)
    }

    /// The worker's table of linked classes.
    pub(crate) fn worker(&self) -> Rc<super::worker_classes::WorkerClasses> {
        self.worker.clone()
    }

    /// Reserves the worker position of a class about to be linked, and
    /// starts recording the class names its linking looks up.
    pub(crate) fn begin_link(&mut self) {
        self.linking = Some(self.worker.reserve());
        *self.recording.borrow_mut() = Some(Vec::new());
    }

    /// Linking against a class that is still being declared is request-local.
    pub(crate) fn discard_link_dependencies(&self) {
        *self.recording.borrow_mut() = None;
    }

    /// Ends a link: the reusable dependencies, and the position it used.
    pub(crate) fn end_link(
        &mut self,
    ) -> (Option<Vec<super::worker_classes::Dependency>>, Option<u32>) {
        let recorded = self.recording.borrow_mut().take();
        (recorded, self.linking.take())
    }

    /// Gives `position` back to the worker when this request (and every fork
    /// of it) is gone: a class linked for this request alone, or a link
    /// that failed.
    pub(crate) fn lease_position(&self, position: u32) {
        if let Some(own) = self.leases.last() {
            own.lease(position);
        }
    }

    /// The number of the class `key` names in this request, without
    /// recording the lookup.
    pub(crate) fn resolve_number(&self, key: phera_bytecode::NameKey) -> Option<u32> {
        self.by_key(key).map(|class| class.index.0)
    }

    /// Names a class linked for this request alone: found through its own
    /// names, not the worker's.
    pub(crate) fn own_name(&mut self, lowercase: &str, position: u32) {
        self.worker.chain_leased(lowercase, position);
    }

    /// The class a name of the running code means in this request, by the
    /// name's process key: `new Post`, `Post::query()`, `instanceof Post`.
    #[inline]
    pub(crate) fn by_key(&self, key: phera_bytecode::NameKey) -> Option<&Rc<Class>> {
        if let Some(found) = self.declared_by_key(key) {
            return Some(found);
        }
        if let Some(found) = self.native.definitions().by_key(key) {
            return Some(found);
        }
        let (_, _, number) = self.aliases.iter().find(|(_, alias, _)| *alias == key)?;
        self.by_number(*number)
    }

    /// The class this request declared among the worker's entries named by
    /// `key`.
    #[inline]
    fn declared_by_key(&self, key: phera_bytecode::NameKey) -> Option<&Rc<Class>> {
        let mut position = self.worker.first(key);
        while let Some(at) = position {
            if let Some(Some(class)) = self.local.get(at as usize) {
                return Some(class);
            }
            position = self.worker.after(at);
        }
        None
    }

    /// The class a name means in this request, from a string a script built
    /// or a declaration names.
    fn find(&self, name: &[u8]) -> Option<&Rc<Class>> {
        let hash = NameHash::of(name);
        if let Some(found) = self
            .worker
            .key_of(hash, name)
            .and_then(|key| self.declared_by_key(key))
        {
            return Some(found);
        }
        if let Some(found) = self.native.definitions().find(hash, name) {
            return Some(found);
        }
        let (_, _, number) = self
            .aliases
            .iter()
            .find(|(alias, _, _)| same_name(alias.as_bytes(), name))?;
        self.by_number(*number)
    }

    /// Whether the class that was declared last has this name, which most
    /// often is the one that an autoloader was asked for.
    pub(crate) fn last_declared_is(&self, name: &[u8]) -> bool {
        let last = self.declared.last();
        last.and_then(|position| self.local.get(*position as usize)?.as_ref())
            .is_some_and(|class| class.name.as_bytes().eq_ignore_ascii_case(name))
    }

    /// The class this request linked at worker `position`.
    pub(crate) fn at_position(&self, position: u32) -> Option<Rc<Class>> {
        self.local.get(position as usize)?.clone()
    }

    /// Declares a class another request of the worker linked.
    pub(crate) fn declare_entry(&mut self, class: Rc<Class>) {
        let position = class.index.0 - self.native_count();
        self.register(position, class);
    }

    fn register(&mut self, position: u32, class: Rc<Class>) {
        self.has_property_views |= class
            .hooks
            .as_ref()
            .is_some_and(|hooks| hooks.properties.is_some());
        let index = position as usize;
        if self.local.len() <= index {
            self.local.resize(index + 1, None);
        }
        Rc::make_mut(&mut self.order).push(Declared::Class(position));
        self.local[index] = Some(class);
        Rc::make_mut(&mut self.declared).push(position);
    }

    /// The class's methods by name key, built once on the class itself and
    /// shared across every request and fork in the worker (native and PHP alike).
    #[inline(always)]
    pub(crate) fn method_table<'c>(&'c self, class: &'c Class) -> &'c MethodTable {
        class
            .method_table
            .get_or_init(|| MethodTable::build(class, |method| self.get(&method.declaring)))
    }

    #[inline(always)]
    pub(crate) fn cached_method_table<'c>(&'c self, class: &'c Class) -> Option<&'c MethodTable> {
        class.method_table.get()
    }

    /// Builds the flat method, property, constant and static-property tables of
    /// every user class of this request that has none yet. Taking a snapshot
    /// calls this so that no fork ever pays to build them. Native classes build
    /// their tables lazily once on the worker-shared `Class` the first time
    /// they are actually touched, avoiding eager memory for unused extensions.
    pub(crate) fn build_method_tables(&self) {
        for class in self.local_classes() {
            class
                .method_table
                .get_or_init(|| MethodTable::build(class, |method| self.get(&method.declaring)));
            let _ = class.property_table();
            let _ = class.constant_table();
            let _ = class.static_prop_table();
        }
    }

    /// Declares the class this request just linked, at its reserved position.
    pub(crate) fn insert(&mut self, class: Rc<Class>) {
        let position = class.index.0 - self.native_count();
        self.register(position, class);
    }

    /// Declares a class that waited for the types of its signatures. It is
    /// request-local, unless it was linked like one that waited in another
    /// request (`EntryFacts::awaits`).
    pub(crate) fn publish_delayed(&mut self, class: Rc<Class>) {
        let position = class.index.0 - self.native_count();
        if !self.worker.has_entry(position) {
            self.own_name(&class.name.to_ascii_lowercase(), position);
        }
        self.insert(class);
    }

    pub(crate) fn alias(&mut self, name: String, class: Rc<Class>) -> bool {
        if self.get_unqualified(name.as_bytes()).is_some() {
            return false;
        }
        let alias_index = self.aliases.len() as u32;
        Rc::make_mut(&mut self.order).push(Declared::Alias(alias_index));
        let key = phera_bytecode::name_keys::key(&name);
        Rc::make_mut(&mut self.aliases).push((name.into(), key, class.index.0));
        true
    }

    /// The request's own classes, in declaration order.
    pub(crate) fn local_classes(&self) -> impl Iterator<Item = &Rc<Class>> {
        self.declared
            .iter()
            .filter_map(|position| self.local.get(*position as usize)?.as_ref())
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.native
            .definitions()
            .order
            .iter()
            .map(String::as_str)
            .chain(self.order.iter().filter_map(|declared| {
                match declared {
                    Declared::Class(position) => self
                        .local
                        .get(*position as usize)?
                        .as_ref()
                        .map(|class| class.name.as_str()),
                    Declared::Alias(index) => {
                        self.aliases.get(*index as usize).map(|alias| &*alias.0)
                    }
                }
            }))
    }

    /// Whether this request has declared the very class `class`, whose number
    /// is `index`. Another request may have given the number to another one.
    pub(crate) fn declares(&self, index: ClassIndex, class: &Weak<Class>) -> bool {
        let declared = index
            .0
            .checked_sub(self.native_count())
            .and_then(|position| self.local.get(position as usize)?.as_ref());
        declared.is_some_and(|declared| std::ptr::eq(Rc::as_ptr(declared), class.as_ptr()))
    }

    /// The class with number `index`.
    #[inline]
    pub(crate) fn class(&self, index: ClassIndex) -> &Rc<Class> {
        let index = index.0 as usize;
        let base = self.native_count() as usize;
        if index < base {
            &self.native.definitions().numbered[index]
        } else {
            self.local[index - base]
                .as_ref()
                .expect("a class number of this request names a declared class")
        }
    }

    pub(crate) fn numbered(&self, index: u32) -> Option<Rc<Class>> {
        let index = index as usize;
        let base = self.native_count() as usize;
        if index < base {
            self.native.definitions().numbered.get(index).cloned()
        } else {
            self.local.get(index - base)?.clone()
        }
    }

    pub(crate) fn by_number(&self, number: u32) -> Option<&Rc<Class>> {
        let number = number as usize;
        let base = self.native_count() as usize;
        match number.checked_sub(base) {
            Some(position) => self.local.get(position)?.as_ref(),
            None => self.native.definitions().numbered.get(number),
        }
    }

    /// The built-in Closure class is fixed for a request.
    pub(crate) fn closure_class(&self) -> Option<Rc<Class>> {
        let native = self.native.definitions();
        let index = native.closure?;
        native.numbered.get(index.0 as usize).cloned()
    }

    /// The class with this name, written without a leading `\`, in any case.
    pub(crate) fn get_unqualified(&self, name: &[u8]) -> Option<&Rc<Class>> {
        let found = self.find(name);
        // Recording runs while a class is linked, not on a reuse.
        if self.linking.is_some() {
            self.record_lookup(name, found);
        }
        found
    }

    #[cold]
    #[inline(never)]
    fn record_lookup(&self, name: &[u8], found: Option<&Rc<Class>>) {
        if let Ok(mut recording) = self.recording.try_borrow_mut()
            && let Some(recorded) = recording.as_mut()
        {
            let name = String::from_utf8_lossy(name).to_ascii_lowercase();
            let key = phera_bytecode::name_keys::key(&name);
            recorded.push((key, found.map(|class| class.index.0)));
        }
    }

    /// Class identifiers ignore case, including names produced by dynamic expressions.
    pub(crate) fn get(&self, name: &str) -> Option<Rc<Class>> {
        self.get_ref(name).cloned()
    }

    /// Whether code of `scope` may use `property`, a protected one. The class
    /// that declared it first decides, not one that declares it again:
    ///
    /// ```php
    /// class Shape { protected $area; }
    /// class Circle extends Shape { protected $area; }
    /// class Square extends Shape { function fits($circle) { return $circle->area; } }
    /// ```
    pub(crate) fn shares_protected(&self, scope: &Class, property: &PropertyDefault) -> bool {
        let related = |name: &str| {
            self.get_ref(name)
                .is_some_and(|class| scope.is_related_to(class))
        };
        let hooks = property.hooks.as_ref();
        if related(hooks.map_or(&property.declaring, |hooks| &hooks.prototype)) {
            return true;
        }
        let mut class = self.get_ref(&property.declaring);
        while let Some(parent) = class.and_then(|class| class.parent.as_ref()) {
            let inherited = parent
                .defaults
                .iter()
                .chain(&parent.static_properties)
                .find(|own| own.name == property.name && own.visibility != Visibility::Private);
            match inherited {
                Some(inherited) if related(&inherited.declaring) => return true,
                Some(_) => class = Some(parent),
                None => return false,
            }
        }
        false
    }

    /// Borrowed lookup matching [`Self::get`], avoiding an `Rc::clone` on fast paths.
    pub(crate) fn get_ref(&self, name: &str) -> Option<&Rc<Class>> {
        self.named(name.as_bytes())
    }

    /// The class the bytes of a PHP string name.
    pub(crate) fn named(&self, name: &[u8]) -> Option<&Rc<Class>> {
        self.get_unqualified(name.strip_prefix(b"\\").unwrap_or(name))
    }

    /// [`Self::named`], or `Err` for a name only the general lookup can
    /// tell: it reads bytes that are not UTF-8 as replacement characters.
    pub(crate) fn named_or_absent(&self, name: &[u8]) -> Result<Option<&Rc<Class>>, Utf8Error> {
        match self.named(name) {
            Some(class) => Ok(Some(class)),
            None => std::str::from_utf8(name).map(|_| None),
        }
    }

    /// A new object of a built-in reflector class, with a value for each of
    /// its properties.
    #[inline(never)]
    pub(crate) fn allocate_reflector(
        &mut self,
        kind: ReflectorKind,
        names: &[Value],
    ) -> Option<Shared<Object>> {
        let native = self.native.definitions();
        let class = native.reflectors.get(kind as usize)?.as_ref()?.clone();
        if names.len() != kind.properties().len() {
            return None;
        }
        let slots = match names {
            [] => return Some(self.allocate(class)),
            [name] => [Some(name.duplicate()), None, None, None],
            [name, owner] => [Some(name.duplicate()), Some(owner.duplicate()), None, None],
            _ => return None,
        };
        let properties = phera_value::Properties::from_inline_slots(
            class.layout.clone(),
            names.len() as u8,
            slots,
        );
        Some(self.allocate_tracked(class, properties, false))
    }

    /// Value-owned leases implement PHP's LIFO reuse without inspecting weak handles.
    pub(crate) fn allocate(&mut self, class: Rc<Class>) -> Shared<Object> {
        let properties = phera_value::Properties::for_class(&*class);
        self.allocate_with_properties(class, properties)
    }

    #[inline]
    pub(crate) fn allocate_with_properties(
        &mut self,
        class: Rc<Class>,
        properties: phera_value::Properties,
    ) -> Shared<Object> {
        self.has_dimensions |= class.operations.has(ClassOperations::DIMENSIONS);
        let has_destructor = class
            .magic
            .as_ref()
            .is_some_and(|magic| magic.destruct.is_some());
        self.allocate_tracked(class, properties, has_destructor)
    }

    #[inline(always)]
    fn allocate_tracked(
        &mut self,
        class: Rc<Class>,
        properties: phera_value::Properties,
        has_destructor: bool,
    ) -> Shared<Object> {
        if !self.recycled.is_empty() {
            self.flush_recycled();
        }
        let object = Shared::new(Object::allocate_with(&self.ids, class, properties));
        if has_destructor {
            object.expect_destructor();
        }
        self.track(&object);
        self.count_allocation();
        object
    }

    /// The ids of the next new objects ([`phera_value::ObjectIds::upcoming`]).
    #[cfg(feature = "runtime-jit")]
    pub(crate) fn next_ids(&self, ids: &mut [u64]) -> bool {
        self.recycled.is_empty() && self.ids.upcoming(ids)
    }

    /// An object that native code has made, with an id that is taken for it.
    /// Its class has no destructor.
    #[cfg(feature = "runtime-jit")]
    pub(crate) fn materialize(
        &mut self,
        class: Rc<dyn phera_value::ClassHandle>,
        id: u32,
        properties: phera_value::Properties,
    ) -> Shared<Object> {
        let object = Shared::new(Object::with_taken_id((&self.ids, id), class, properties));
        self.track(&object);
        self.count_allocation();
        object
    }

    /// A new object of a class without properties or a destructor (`Closure`)
    /// whose native state is `native`.
    pub(crate) fn allocate_with_native(
        &mut self,
        class: Rc<Class>,
        native: Box<dyn std::any::Any>,
    ) -> Shared<Object> {
        if !self.recycled.is_empty() {
            self.flush_recycled();
        }
        let mut object =
            Object::allocate_with(&self.ids, class, phera_value::Properties::default());
        object.native = std::cell::RefCell::new(Some(native));
        let object = Shared::new(object);
        self.track(&object);
        self.count_allocation();
        object
    }

    /// Park a dead `Value::Object` shell (if uniquely owned, no `WeakReference`,
    /// no `WeakMap`, no destructor, no native state) so a subsequent same-class
    /// `new` in Tier 2 can reuse its allocation without `malloc`/`free`.
    #[inline(always)]
    pub(crate) fn recycle_object(&mut self, value: Value) {
        if let Value::Object(object) = value {
            self.recycle_object_inner(object);
        }
    }

    #[inline]
    fn recycle_object_inner(&mut self, object: Shared<Object>) {
        if self.ids.free_epoch() == u64::MAX
            || self.recycled.len() >= 4
            || Shared::strong_count(&object) != 1
            || Shared::weak_count(&object) != 1
        {
            return;
        }
        let ci = object.class.class_index();
        if ci == u32::MAX || !object.try_reset_for_recycle() {
            return;
        }
        let post_epoch = self.ids.free_epoch();
        if post_epoch == u64::MAX {
            return;
        }
        let (final_epoch, free_len) = if let Some(prev) = self.recycled.last() {
            if prev.epoch == post_epoch {
                (post_epoch, prev.free_len)
            } else {
                self.flush_recycled();
                let ep = self.ids.free_epoch();
                if ep == u64::MAX {
                    return;
                }
                (ep, self.ids.free_len())
            }
        } else {
            (post_epoch, self.ids.free_len())
        };
        self.recycled.push(RecycledObject {
            class: ClassIndex::from_number(ci),
            object,
            epoch: final_epoch,
            free_len,
        });
    }

    /// What a new object of `class` starts with, if it is known already.
    #[inline]
    pub(crate) fn template<'a>(&'a self, class: &'a Class) -> Option<&'a phera_value::Properties> {
        class.property_template.as_ref().or_else(|| {
            let slot = class.evaluated_slot?;
            self.evaluated.get(slot.0 as usize)?.as_ref()
        })
    }

    /// Keeps the evaluated defaults of `class` for its next objects.
    pub(crate) fn keep_template(&mut self, class: &Class, template: phera_value::Properties) {
        let Some(slot) = class.evaluated_slot else {
            return;
        };
        let slot = slot.0 as usize;
        if self.evaluated.len() <= slot {
            self.evaluated.resize(slot + 1, None);
        }
        self.evaluated[slot] = Some(template);
    }

    /// Pop the most recently freed object shell if it belongs to `class` and no
    /// newer object was freed into `ObjectIds` in between.
    #[inline(always)]
    pub(crate) fn try_take_recycled(&mut self, class: ClassIndex) -> Option<Shared<Object>> {
        let top = self.recycled.last()?;
        if top.class == class && top.epoch == self.ids.free_epoch() {
            let item = self.recycled.pop().expect("checked non-empty");
            self.count_allocation();
            return Some(item.object);
        }
        self.flush_recycled();
        None
    }

    /// Release all parked object shells back to `ObjectIds` in exact PHP LIFO
    /// order. Called on Tier-2 exit and whenever an allocation mismatches.
    #[inline]
    pub(crate) fn flush_recycled(&mut self) {
        if !self.recycled.is_empty() {
            self.flush_recycled_cold();
        }
    }

    #[cold]
    #[inline(never)]
    fn flush_recycled_cold(&mut self) {
        let current_epoch = self.ids.free_epoch();
        let mut items = std::mem::take(&mut self.recycled);
        let mut inserted = 0usize;
        for item in items.drain(..) {
            let stale = item.epoch != current_epoch && current_epoch != u64::MAX;
            let target_pos = item.free_len as usize + inserted;
            drop(item.object);
            if stale {
                self.ids.move_last_free_to(target_pos);
                inserted += 1;
            }
        }
        // Its room is for the next ones: this runs around every entry of
        // compiled code.
        if self.recycled.is_empty() {
            self.recycled = items;
        }
    }

    /// One more allocation towards the next automatic cycle collection.
    /// When it is due, the interpreter's check for due destructors fires.
    #[inline]
    fn count_allocation(&mut self) {
        if self.allocations_before_collection.tick() {
            self.collection_requested = true;
            self.ids.wake_interpreter();
        }
    }

    /// Whether a collection was asked for; clears the request.
    pub(crate) fn take_collection_request(&mut self) -> bool {
        std::mem::take(&mut self.collection_requested)
    }

    /// The next automatic collection comes after `allocations` more objects.
    pub(crate) fn request_collection_after(&mut self, allocations: usize) {
        self.allocations_before_collection = crate::cycles::Countdown::new(allocations);
    }

    /// Every live object, each handle made as it is taken, for the cycle
    /// collector.
    pub(crate) fn live_objects(&self) -> impl Iterator<Item = Shared<Object>> + '_ {
        self.objects.iter().filter_map(|weak| {
            let obj = weak.upgrade()?;
            if !self.recycled.is_empty() && self.recycled.iter().any(|r| r.object.id == obj.id) {
                return None;
            }
            Some(obj)
        })
    }

    /// Records a live object under its id, for the end of the request: its
    /// destructor phase and the cleanup of cycles. No weak handle's liveness
    /// takes part in allocation or id selection. Always inlined: it is part
    /// of every allocation.
    #[inline(always)]
    pub(crate) fn track(&mut self, object: &Shared<Object>) {
        let index = object.id.saturating_sub(1) as usize;
        if let Some(slot) = self.objects.get_mut(index) {
            *slot = Shared::downgrade(object);
        } else {
            self.objects.resize_with(index, WeakValue::new);
            self.objects.push(Shared::downgrade(object));
        }
    }

    /// A handle on the request's object ids, for the interpreter loop.
    #[inline]
    pub(crate) fn ids_handle(&self) -> Rc<ObjectIds> {
        self.ids.clone()
    }

    /// The request's object ids, which also hold the objects whose
    /// destructor is due.
    #[inline]
    pub(crate) fn ids(&self) -> &ObjectIds {
        &self.ids
    }
}

impl Drop for ClassTable {
    /// Break request-local object cycles without retaining objects during normal execution.
    fn drop(&mut self) {
        self.recycled.clear();
        // A request that ended without its destructor phase (stopped by the
        // server's timeout) frees its objects without destructors. Closing
        // the pool first matters: an object queued for its destructor holds
        // the pool, which holds the queue, so an unclosed queue would leak.
        drop(self.ids.close());
        for object in self.objects.iter().filter_map(WeakValue::upgrade) {
            object.update(|properties| *properties = phera_value::Properties::default());
            drop(object.take_attachments());
            if let Ok(mut native) = object.native.try_borrow_mut() {
                *native = None;
            }
        }
    }
}

impl ClassTable {
    pub(crate) fn declared_len(&self) -> usize {
        self.declared.len()
    }

    pub(crate) fn local_len(&self) -> usize {
        self.local.len()
    }

    pub(crate) fn alias_names(&self) -> impl Iterator<Item = &str> {
        self.aliases.iter().map(|(name, _, _)| &**name)
    }

    pub(crate) fn aliases_len(&self) -> usize {
        self.aliases.len()
    }

    /// Whether this request, a fork, declared the class itself: the next
    /// request may not have it. Always false outside a fork.
    #[inline]
    pub(crate) fn is_own(&self, class: ClassIndex) -> bool {
        self.inherited
            .as_deref()
            .is_some_and(|inherited| self.declared_beyond(inherited, class))
    }

    /// Whether the class's number and address mean it in every request of the
    /// worker, for as long as something holds its file. Not those of an
    /// anonymous class, one of `eval()`'d code, or one whose linking raised a
    /// diagnostic: the request that declared it gives them back.
    pub(crate) fn lasts(&self, class: ClassIndex) -> bool {
        class
            .0
            .checked_sub(self.native_count())
            .is_none_or(|position| self.worker.has_entry(position))
    }

    /// Those of the `dependencies` of `class` that are no entries of the
    /// worker but classes of this fork's snapshot. `None` when one is this
    /// request's alone, which no other request has.
    pub(crate) fn outside_worker(
        &self,
        class: &Rc<Class>,
        dependencies: &[super::worker_classes::Dependency],
    ) -> Option<Box<[Rc<Class>]>> {
        dependencies
            .iter()
            .filter_map(|(_, number)| *number)
            .map(ClassIndex::from_number)
            .filter(|named| *named != class.index && !self.lasts(*named))
            .map(|named| {
                (self.inherited.is_some() && !self.is_own(named)).then(|| self.class(named).clone())
            })
            .collect()
    }

    /// The classes that this request, a fork whose snapshot had declared the
    /// first `inherited`, declared for itself alone: see [`Self::lasts`].
    pub(crate) fn ending_with_request(&self, inherited: usize) -> impl Iterator<Item = &Rc<Class>> {
        self.declared[inherited.min(self.declared.len())..]
            .iter()
            .filter(|position| !self.worker.has_entry(**position))
            .filter_map(|position| self.local.get(*position as usize)?.as_ref())
    }

    fn declared_beyond(&self, inherited: &[u64], class: ClassIndex) -> bool {
        class
            .0
            .checked_sub(self.native_count())
            .is_some_and(|position| {
                inherited
                    .get(position as usize / 64)
                    .is_none_or(|word| word & (1 << (position % 64)) == 0)
            })
    }

    /// The positions of the declared classes as a set, for the forks.
    fn declared_set(&self) -> Rc<[u64]> {
        let mut words = vec![0u64; self.local.len().div_ceil(64)];
        for &position in self.declared.iter() {
            words[position as usize / 64] |= 1 << (position % 64);
        }
        words.into()
    }

    pub(crate) fn rollback_local_for_recycle(
        &mut self,
        snapshot_declared_len: usize,
        snapshot_local_len: usize,
    ) -> Vec<Option<Rc<Class>>> {
        if self.declared.len() > snapshot_declared_len {
            for &pos in &self.declared[snapshot_declared_len..] {
                if let Some(slot) = self.local.get_mut(pos as usize) {
                    *slot = None;
                }
            }
        }
        if self.local.len() > snapshot_local_len {
            self.local.truncate(snapshot_local_len);
        }
        std::mem::take(&mut self.local)
    }

    /// The class table of a fork: the same classes (immutable, shared), the
    /// method tables built so far (they use name numbers the fork shares),
    /// and the fork's own objects and id pool.
    pub(crate) fn forked(
        &self,
        ids: Rc<ObjectIds>,
        objects: Vec<WeakValue<Object>>,
        recycled_local: Option<Vec<Option<Rc<Class>>>>,
    ) -> ClassTable {
        ClassTable {
            native: self.native.clone(),
            worker: self.worker.clone(),
            local: recycled_local.unwrap_or_else(|| self.local.clone()),
            declared: self.declared.clone(),
            inherited: Some(self.for_forks.get_or_init(|| self.declared_set()).clone()),
            for_forks: std::cell::OnceCell::new(),
            order: self.order.clone(),
            aliases: self.aliases.clone(),
            linking: None,
            recording: Default::default(),
            leases: self
                .leases
                .iter()
                .cloned()
                .chain([super::worker_classes::PositionLeases::new(&self.worker)])
                .collect(),
            has_dimensions: self.has_dimensions,
            has_property_views: self.has_property_views,
            has_lazy_objects: self.has_lazy_objects,
            native_count: self.native_count.clone(),
            objects,
            ids,
            recycled: Vec::new(),
            evaluated: Vec::new(),
            allocations_before_collection: self.allocations_before_collection.clone(),
            collection_requested: false,
        }
    }

    /// Read class metadata while the receiver stays alive. Native
    /// receivers can supply their own class implementation.
    #[inline]
    pub(crate) fn borrow_for_object<'a>(&'a self, object: &'a Object) -> Option<&'a Class> {
        object
            .class
            .as_any()
            .downcast_ref::<Class>()
            .or_else(|| self.get_ref(object.class.name()).map(Rc::as_ref))
    }

    /// Mirrors name lookup for external handles, while linked VM classes carry
    /// a weak self identity whose owner is already kept alive by the object.
    pub(crate) fn for_object(&self, object: &Object) -> Option<Rc<Class>> {
        object
            .class
            .as_any()
            .downcast_ref::<Class>()
            .and_then(|class| class.identity.upgrade())
            .or_else(|| self.get(object.class.name()))
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::sync::Arc;

    use phera_extension_api::Registry;
    use phera_value::{ArrayKey, Value};

    use super::{ClassTable, NativeClasses};

    #[tokio::test]
    async fn static_singletons_and_cached_enum_cases_release_their_classes() {
        let source = "<?php
            class Singleton { public static $instance; }
            Singleton::$instance = new Singleton;
            enum Token { case Only; const ALIAS = self::Only; }
            echo Token::ALIAS->name;";
        let unit = Arc::new(phera_compiler::compile(source, "class-cycles.php").unwrap());
        let mut vm = crate::Vm::new(Arc::new(Registry::new()));
        assert_eq!(vm.run(unit).await, 0);
        assert_eq!(vm.output, b"Only");
        let singleton = Rc::downgrade(&vm.classes.get("Singleton").unwrap());
        let token = Rc::downgrade(&vm.classes.get("Token").unwrap());
        drop(vm);
        assert_eq!(singleton.strong_count(), 0);
        assert_eq!(token.strong_count(), 0);
    }

    #[test]
    fn freed_object_ids_reuse_the_most_recently_freed_slot() {
        let mut table = ClassTable::new(
            Rc::new(NativeClasses::new(Arc::new(Registry::new()))),
            Rc::default(),
        );
        let class = table.get("stdClass").unwrap();
        let first = table.allocate(class.clone());
        let second = table.allocate(class.clone());
        assert_eq!((first.id, second.id), (1, 2));
        drop(first);
        let replacement = table.allocate(class);
        assert_eq!(replacement.id, 1);
        assert_eq!(phera_value::Shared::strong_count(&second), 1);
        let third = table.allocate(table.get("stdClass").unwrap());
        assert_eq!(third.id, 3);
        drop(replacement);
        drop(second);
        let class = table.get("stdClass").unwrap();
        let reused_second = table.allocate(class.clone());
        let reused_first = table.allocate(class.clone());
        let next = table.allocate(class);
        assert_eq!((reused_second.id, reused_first.id, next.id), (2, 1, 4));
    }

    #[test]
    fn a_million_linked_objects_drop_without_rust_recursion() {
        let table = ClassTable::new(
            Rc::new(NativeClasses::new(Arc::new(Registry::new()))),
            Rc::default(),
        );
        let class = table.get("stdClass").unwrap();
        let mut head = Value::Null;
        for index in 0..1_000_000 {
            let object =
                phera_value::Shared::new(phera_value::Object::new(index + 1, class.clone()));
            object.set(ArrayKey::str("next"), head);
            head = Value::Object(object);
        }
        drop(head);
    }
}
