//! Loops that call PHP functions.
//!
//! ```php
//! for ($i = 0; $i < $n; $i++) {
//!     $sum += $counter->first() + $counter->second();
//! }
//! ```
//!
//! The bytecode of the loop and that of the functions it calls become one
//! piece of native code. It works on copies of registers and properties.
//! Local arrays that it changes are moved into the loop and returned on
//! every exit. They can only change outside a call, between instructions
//! that can be resumed. So a check that fails halfway through a call
//! needs no frame for the callee. The loop is left as it was *before* that
//! call, and the VM makes the whole call itself, with its own warnings,
//! exceptions and backtraces.
//!
//! What the code relies on is checked at each entry: the types of what it
//! reads, which registers hold the same object, and which function each call
//! reaches. It holds no number or address that belongs to a request.
//!
//! An object that the loop makes with `new` is no more than the values of its
//! properties and its id (`spl_object_id`). The VM makes the ones that are
//! still alive when the loop is left. PHP gives the id of an object that has
//! gone to the next new one, so the code keeps the ids that come next:
//!
//! ```php
//! for ($i = 0; $i < 3; $i++) {
//!     $p = new Point($i, 0);   // the old $p goes after the new one is made
//! }
//! var_dump($p);                // #1, with #2 in between
//! ```

mod array;
mod build;
mod temporaries;
#[cfg(test)]
mod tests;
mod text;

use array::{Arrays, ELEM_PROPS, STAGED};
pub(super) use build::build;
pub use build::may_take;
use phera_bytecode::{Code, ConstId, Function, NameId, PathId, Reg, TypeMask};
use phera_value::{ClassHandle, Object, PhpArray, Properties, Shared, Value};
use std::rc::Rc;
use text::{TEXTS, Texts};

/// The registers of the running function that a loop may use.
const REGISTERS: usize = 64;
/// The properties that it may use.
const PROPERTIES: usize = 32;
/// The registers and properties that exist outside the loop.
const CELLS: usize = REGISTERS + PROPERTIES;
const OBJECTS: usize = 8;
/// How many objects made by the loop are alive at a time, and how many
/// properties each can have.
const MADE: usize = 8;
const MEMBERS: usize = 8;
/// The classes that a loop makes objects of, after those of its `OBJECTS`.
const CLASSES: usize = OBJECTS + 8;
/// What native code reads and writes, one word for each: the cells, the ids
/// that come next (the last one first), each made object with its id and its
/// properties, the constant strings, the staged element slots, the
/// array-element property descriptors, and one scratch word for out-parameters.
pub(super) const WORDS: usize =
    CELLS + MADE + MADE * (1 + MEMBERS) + TEXTS + STAGED + ELEM_PROPS + 1;

fn id_word(object: usize) -> usize {
    CELLS + MADE + object * (1 + MEMBERS)
}

/// Where the constant string with this number is.
fn text_word(number: usize) -> usize {
    CELLS + MADE + MADE * (1 + MEMBERS) + number
}

/// Where the exposed pointer to staged element slot `slot` is stored.
pub(super) fn staged_word(slot: usize) -> usize {
    CELLS + MADE + MADE * (1 + MEMBERS) + TEXTS + slot
}

/// Where the packed `(has_lazy, class_index, slot)` descriptor for element
/// property site `number` is stored.
pub(super) fn elem_prop_word(number: usize) -> usize {
    CELLS + MADE + MADE * (1 + MEMBERS) + TEXTS + STAGED + number
}

/// Dedicated word in `words` used as `&mut u64` out-parameter by array helpers.
pub(super) fn scratch_word() -> usize {
    WORDS - 1
}
const CALLS: usize = 64;
/// How deep calls go, and how many instructions there are in all.
const DEPTH: usize = 4;
const INSTRUCTIONS: usize = 256;
/// How often a loop is compiled again because its values have other kinds.
pub(super) const VERSIONS: u8 = 8;

/// What native code knows about a value when it is compiled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// An unset variable or an empty register.
    Empty,
    Null,
    Bool,
    Int,
    Float,
    /// A string, by its address in [`Texts`].
    Text,
    /// A PHP array, by its address in [`Arrays`].
    Array,
    /// A string read from an array into `Arrays::staged[slot]`, or joined with `Text`.
    StagedText(u8),
    /// A non-null array, object or resource in `Arrays::staged[slot]`.
    Staged(u8),
    /// One of the objects that were there before the loop.
    Object(u8),
    /// One that the loop has made, by its number.
    Made(u8),
    /// Something that the loop cannot use.
    Other,
}

impl Kind {
    fn is_text(self) -> bool {
        matches!(self, Self::Text | Self::StagedText(_))
    }

    fn of(value: Option<&Value>) -> Self {
        match value {
            None => Self::Empty,
            Some(Value::Null) => Self::Null,
            Some(Value::Boolean(_)) => Self::Bool,
            Some(Value::Int(_)) => Self::Int,
            Some(Value::Double(_)) => Self::Float,
            Some(Value::String(_) | Value::InternedStr(_)) => Self::Text,
            Some(Value::Array(_)) => Self::Array,
            Some(_) => Self::Other,
        }
    }

    fn word(value: Option<&Value>) -> u64 {
        match value {
            Some(Value::Boolean(value)) => value.get().into(),
            Some(Value::Int(value)) => *value as u64,
            Some(Value::Double(value)) => value.get().to_bits(),
            // A string gets its address when the code runs.
            _ => 0,
        }
    }
}

/// Whether nothing happens in PHP when the value goes. `handles` says how many
/// of the handles on an object go together with it.
fn goes_silently(value: Option<&Value>, handles: impl Fn(&Shared<Object>) -> usize) -> bool {
    match value {
        Some(Value::Object(object)) => Shared::strong_count(object) > handles(object),
        Some(Value::Array(_)) => false,
        value => Kind::of(value) != Kind::Other,
    }
}

/// A PHP function that a loop calls.
#[derive(Clone, Copy)]
pub struct Callee<'a> {
    pub body: &'a Function,
    /// How many arguments it needs at least.
    pub required: usize,
    /// The declared return type, if it has one.
    pub returns: Option<TypeMask>,
}

/// The class of an object.
pub type ClassOf<'a> = &'a Rc<dyn ClassHandle>;

/// The function that a call is made from.
#[derive(Clone, Copy)]
pub struct Caller<'a> {
    pub function: u32,
    /// It is the running function, not a callee without a frame.
    pub running: bool,
    /// The class of its `$this`.
    pub this: Option<ClassOf<'a>>,
}

/// What `new` makes.
pub struct New<'a> {
    pub class: Rc<dyn ClassHandle>,
    /// The properties as they are before the constructor runs.
    pub properties: &'a Properties,
    pub constructor: Option<u32>,
}

/// The function that a call reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    pub function: u32,
    /// Whether it gets the caller's `$this`, as `parent::method()` does.
    pub keeps_this: bool,
}

/// A declared property without hooks that the function may read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
    pub slot: u16,
    /// What may be stored in it as it is, nothing if the function may not write.
    pub takes: Option<TypeMask>,
    /// The same for a readonly property that has no value yet.
    pub first: Option<TypeMask>,
}

/// Where a loop finds one of its objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    This,
    Register(Reg),
}

/// The VM at the start of a round. A function's number holds for one entry.
///
/// Every answer must stay right until the loop is left. No PHP code runs in it
/// and mutable local arrays are taken only after all guards have passed.
pub trait Host {
    /// The number and the code of the running function.
    fn running(&self) -> (u32, &Function);
    /// Whether the calls of a loop may go without frames, `depth` at a time.
    fn may_call(&self, depth: usize) -> bool;
    fn register(&self, register: Reg) -> Option<&Value>;
    fn constant(&self, function: u32, constant: ConstId) -> Option<&Value>;
    /// An object that is no lazy one.
    fn object(&self, source: Source) -> Option<&Shared<Object>>;
    /// The function that the call at `ip` of `caller` reaches, on `receiver`
    /// if it names an object.
    fn target(
        &self,
        caller: Caller<'_>,
        ip: usize,
        receiver: Option<ClassOf<'_>>,
    ) -> Option<Reached>;
    /// What the `new` at `ip` of `caller` makes. `None` if that does more than
    /// making the object and calling a constructor written in PHP.
    fn made_by(&self, caller: Caller<'_>, ip: usize) -> Option<New<'_>>;
    /// Whether nothing of a class runs when its properties are used or its
    /// objects come and go, also when a property has no value: it has no magic
    /// methods, no hooks and nothing from a class that is not written in PHP.
    fn is_plain(&self, class: ClassOf<'_>) -> bool;
    /// The ids that new objects would get, the last one first. False when
    /// ids are not given out in that order.
    fn next_ids(&self, ids: &mut [u64]) -> bool;
    /// Whether the `GuardBuiltin` at `ip` of `function` has found that the call
    /// means the global function. False when it has not run yet: PHP keeps what
    /// a call means from the first time on, and native code does not tell it.
    fn means_builtin(&self, function: u32, ip: usize) -> bool;
    /// Whether the VM already has a kernel for the whole loop.
    fn has_loop_kernel(&self, ip: usize) -> bool;
    /// `None` for a function whose call does more than run its instructions.
    fn callee(&self, function: u32) -> Option<Callee<'_>>;
    /// What a parameter takes, `None` for one that is not simply by value.
    fn parameter(&self, function: u32, index: usize) -> Option<TypeMask>;
    /// Whether a parameter, or the result without one, takes an object of
    /// `class` because its type names a class. `called` is the class of `$this`.
    fn takes(
        &self,
        function: u32,
        parameter: Option<usize>,
        class: ClassOf<'_>,
        called: Option<ClassOf<'_>>,
    ) -> bool;
    fn property(&self, function: u32, path: PathId, class: ClassOf<'_>) -> Option<Property>;
    /// Whether this host can lend exclusive ownership of local arrays via
    /// [`Self::take_array`] for in-place mutation during native execution.
    fn can_mutate_arrays(&self) -> bool {
        false
    }
    /// Moves the array out of `register` for the duration of native execution.
    /// [`Loop::run`] always returns it in [`Left::registers`].
    fn take_array(&mut self, _register: Reg) -> Option<Shared<PhpArray>> {
        None
    }
    /// Resolves declared property `name` on `class` in `function`'s scope.
    fn property_named(
        &self,
        _function: u32,
        _name: NameId,
        _class: ClassOf<'_>,
    ) -> Option<Property> {
        None
    }
    /// Whether any lazy object may exist in the current request.
    fn has_lazy_objects(&self) -> bool {
        true
    }
}

/// Something that was right when the code was made. Classes are numbered: an
/// object that was there has its own number, a class that the loop makes
/// objects of one from `OBJECTS` up. So are functions: 0 is the running one,
/// the others come in the order of the proofs that name them.
enum Proof {
    /// A call reaches a function with this code, which it keeps alive.
    Call {
        caller: u8,
        ip: u16,
        receiver: Option<u8>,
        this: Option<u8>,
        keeps_this: bool,
        code: Code,
    },
    /// `new` makes such objects, with this constructor.
    New {
        caller: u8,
        ip: u16,
        this: Option<u8>,
        class: u8,
        members: Vec<(Kind, u64)>,
        constructor: Option<Code>,
    },
    /// A place in the code uses a property.
    Property {
        function: u8,
        path: PathId,
        class: u8,
        property: Property,
    },
    /// A declared type takes an object, as in [`Host::takes`].
    Takes {
        function: u8,
        parameter: Option<u8>,
        class: u8,
        called: Option<u8>,
    },
    /// A constant is a string. They are numbered in the order of these proofs.
    Text { function: u8, constant: ConstId },
    /// As in [`Host::means_builtin`].
    Builtin { function: u8, ip: u16 },
    /// An array-element property read (`$items[$i]->prop`). Resolved fresh
    /// from the live array's first object element on every entry so no class
    /// handle or slot index is cached across requests.
    ElementProperty {
        function: u8,
        array_cell: u8,
        name: NameId,
    },
}

/// An object that a round makes and leaves for the next one. When the loop is
/// entered the VM has made it, and nothing but these registers holds it.
struct Carried {
    class: u8,
    registers: Vec<u8>,
    members: Vec<Kind>,
}

/// An object that is alive where native code stops.
#[derive(Clone, PartialEq)]
struct Alive {
    class: u8,
    /// `Empty` for a property without a value, `Other` for one that still has
    /// the value it was made with and that the loop cannot use.
    members: Vec<Kind>,
}

/// The kind of a cell, `None` while it is as it was when the round began.
type Slot = Option<Kind>;

/// A place where native code can stop, and what the VM finds there.
struct Exit {
    ip: u16,
    /// The calls made in this round.
    calls: u16,
    /// The loop could go on, but the work limit is reached.
    spent: bool,
    kinds: [Slot; CELLS],
    made: Vec<Option<Alive>>,
    /// How many of the next ids are left.
    ids: usize,
}

pub(super) struct Loop {
    /// Each object with where it was found; several places can hold the same.
    objects: Vec<(Source, u8)>,
    /// One bit for each object that some register holds wherever the loop
    /// stops, so that it cannot go in between.
    kept: u32,
    proofs: Vec<Proof>,
    carried: Vec<Carried>,
    /// Whether it has a `new`.
    makes: bool,
    fields: Vec<(u8, u16)>,
    /// Which cells must have which kind at entry.
    reads: Vec<(u8, Kind)>,
    /// One bit for each cell that the loop changes.
    writes: u128,
    /// One bit for each register (0..REGISTERS) whose array is mutated in place.
    mutated_arrays: u64,
    /// The kinds after a complete round.
    later: [Slot; CELLS],
    exits: Vec<Exit>,
    depth: usize,
    /// The work of one round at most.
    round: u64,
    /// No instruction in it always stops the loop.
    pub(super) complete: bool,
}

/// How a loop was left. What it wrote is not stored yet.
#[derive(Default)]
pub struct Left {
    pub ip: usize,
    pub work: usize,
    pub registers: Vec<(Reg, Option<Value>)>,
    pub properties: Vec<(Source, u16, Value)>,
    pub made: Option<Made>,
}

/// The objects that a loop has made and not lost again.
pub struct Made {
    pub objects: Vec<Survivor>,
    /// The registers that hold them.
    pub handles: Vec<(Reg, usize)>,
    /// How many ids the loop had from [`Host::next_ids`].
    pub taken: usize,
    /// How many objects of the VM have gone.
    pub gone: usize,
    /// The ids that are free now, the last one first. They are those that the
    /// loop had and those of the objects that have gone.
    pub free: Vec<u32>,
}

pub struct Survivor {
    pub class: Rc<dyn ClassHandle>,
    pub id: u32,
    /// The register with the object, if the VM made it.
    pub kept: Option<Reg>,
    /// The properties with a value of their own.
    pub members: Vec<(u16, Option<Value>)>,
}

/// What an entry has found.
struct Entry {
    objects: [Option<Shared<Object>>; OBJECTS],
    classes: [Option<Rc<dyn ClassHandle>>; CLASSES],
    texts: Texts,
    arrays: Arrays,
}

impl Entry {
    /// The value of a kind with a word, or one that needs none.
    fn value(&self, kind: Kind, word: u64) -> Option<Value> {
        match kind {
            Kind::Empty => None,
            Kind::Null => Some(Value::Null),
            Kind::Bool => Some(Value::Bool(word != 0)),
            Kind::Int => Some(Value::Int(word as i64)),
            Kind::Float => Some(Value::Float(f64::from_bits(word))),
            Kind::Text => Some(self.texts.at(word)),
            Kind::Array => Some(self.arrays.at(word)),
            Kind::StagedText(_) => Some(
                self.arrays
                    .staged_at(word)
                    .unwrap_or_else(|| self.texts.at(word)),
            ),
            Kind::Staged(slot) => Some(self.arrays.staged_slot(usize::from(slot))),
            Kind::Object(_) | Kind::Made(_) | Kind::Other => {
                unreachable!("no exit has such a value")
            }
        }
    }
}

fn bits(mut mask: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (mask != 0).then(|| {
            let bit = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            bit
        })
    })
}

impl Loop {
    /// Whether this loop mutates any local array in place.
    pub(super) fn mutates_arrays(&self) -> bool {
        self.mutated_arrays != 0
    }

    /// Checks everything that the code relies on and fills in the words that
    /// it reads.
    fn prepare(&self, host: &dyn Host, words: &mut [u64; WORDS]) -> Option<Entry> {
        if !host.may_call(self.depth) {
            return None;
        }
        let mut objects: [Option<&Shared<Object>>; OBJECTS] = [None; OBJECTS];
        let mut classes: [Option<Rc<dyn ClassHandle>>; CLASSES] = [const { None }; CLASSES];
        let mut texts = Texts::default();
        let mut arrays = Arrays::default();
        for &(source, id) in &self.objects {
            let object = host.object(source)?;
            // The same number for the same object, and only then.
            let known = objects
                .iter()
                .position(|other| other.is_some_and(|other| Shared::ptr_eq(other, object)));
            match objects[usize::from(id)] {
                None if known.is_none() => {
                    objects[usize::from(id)] = Some(object);
                    classes[usize::from(id)] = Some(object.class.clone());
                }
                Some(_) if known == Some(id.into()) => {}
                _ => return None,
            }
        }
        for (at, carried) in self.carried.iter().enumerate() {
            self.adopt(host, (words, &mut texts), (at, carried), &mut classes)?;
        }
        if self.makes && !host.next_ids(&mut words[CELLS..][..MADE - self.carried.len()]) {
            return None;
        }
        self.prove(host, &objects, &mut classes, &mut texts, words)?;
        let with =
            |cell: usize, read: &mut dyn FnMut(Option<&Value>)| match cell.checked_sub(REGISTERS) {
                None => read(host.register(Reg(cell as u16))),
                Some(field) => {
                    let (id, slot) = self.fields[field];
                    if let Some(object) = objects[usize::from(id)] {
                        object.with_properties(|properties| {
                            read(
                                properties
                                    .slot_entry_fast(slot.into())
                                    .and_then(Option::as_ref),
                            )
                        });
                    }
                }
            };
        for &(cell, kind) in &self.reads {
            let mut fits = false;
            with(cell.into(), &mut |value| {
                fits = Kind::of(value) == kind;
                words[usize::from(cell)] = Kind::word(value);
                if fits {
                    match (kind, value) {
                        (Kind::Text, Some(text)) => texts.hold(cell.into(), text),
                        (Kind::Array, Some(Value::Array(array)))
                            if usize::from(cell) >= REGISTERS
                                || (self.mutated_arrays & (1u64 << cell)) == 0 =>
                        {
                            if Shared::strong_count(array) >= u32::MAX as usize / 2 {
                                fits = false;
                            } else {
                                arrays.hold(cell, array);
                            }
                        }
                        _ => {}
                    }
                }
            });
            if !fits {
                return None;
            }
        }
        // An object must be held by more than the registers that change, or
        // stay in one of them: `$query = $query->where($i)`.
        let stays = |object: &Shared<Object>| {
            bits(self.kept.into())
                .any(|id| objects[id].is_some_and(|other| Shared::ptr_eq(other, object)))
        };
        let changed = |object: &Shared<Object>| {
            if stays(object) {
                return 0;
            }
            bits(self.writes & ((1 << REGISTERS) - 1))
                .filter(|&cell| {
                    let value = host.register(Reg(cell as u16));
                    matches!(value, Some(Value::Object(other)) if Shared::ptr_eq(other, object))
                })
                .count()
        };
        for cell in bits(self.writes) {
            let carried = |carried: &Carried| carried.registers.contains(&(cell as u8));
            if self.carried.iter().any(carried) {
                continue;
            }
            let mut fits = false;
            with(cell, &mut |value| {
                fits = match cell < REGISTERS {
                    true => goes_silently(value, changed),
                    // An object in a property stays in the VM.
                    false => value.is_some() && goes_silently(value, |_| usize::MAX),
                };
            });
            if !fits {
                return None;
            }
        }
        let objects = std::array::from_fn(|i| objects[i].cloned());
        Some(Entry {
            objects,
            classes,
            texts,
            arrays,
        })
    }

    /// Takes over an object that the VM made as one that the loop has made.
    fn adopt(
        &self,
        host: &dyn Host,
        (words, texts): (&mut [u64; WORDS], &mut Texts),
        (at, carried): (usize, &Carried),
        classes: &mut [Option<Rc<dyn ClassHandle>>; CLASSES],
    ) -> Option<()> {
        let object = host.object(Source::Register(Reg((*carried.registers.first()?).into())))?;
        let held = carried.registers.iter().all(|&register| {
            let value = host.register(Reg(register.into()));
            matches!(value, Some(Value::Object(other)) if Shared::ptr_eq(other, object))
        });
        let known = &mut classes[usize::from(carried.class)];
        if !held
            || Shared::strong_count(object) != carried.registers.len()
            || !object.is_only_properties()
            || !host.is_plain(&object.class)
            || !Rc::ptr_eq(
                known.get_or_insert_with(|| object.class.clone()),
                &object.class,
            )
        {
            return None;
        }
        // The number says which one it is, for as long as it lives.
        let first = id_word(at);
        words[first] = (at as u64 + 1) << 32 | u64::from(object.id);
        let words = &mut words[first + 1..][..carried.members.len()];
        object.with_properties(|properties| {
            for (slot, (&kind, word)) in carried.members.iter().zip(words).enumerate() {
                let value = properties.slot_entry_fast(slot)?.as_ref();
                let silent = match value {
                    // Its class or something else has it too.
                    Some(Value::Array(array)) => Shared::strong_count(array) > 1,
                    value => goes_silently(value, |_| usize::MAX),
                };
                let fits = match (kind, Kind::of(value)) {
                    // The loop leaves a string or array from before alone as well.
                    (Kind::Other, Kind::Text | Kind::Array) => true,
                    (kind, now) => kind == now,
                };
                if !fits || !silent {
                    return None;
                }
                *word = Kind::word(value);
                if let (Kind::Text, Some(text)) = (kind, value) {
                    texts.hold(first + 1 + slot, text);
                }
            }
            Some(())
        })?
    }

    fn prove(
        &self,
        host: &dyn Host,
        objects: &[Option<&Shared<Object>>; OBJECTS],
        classes: &mut [Option<Rc<dyn ClassHandle>>; CLASSES],
        texts: &mut Texts,
        words: &mut [u64; WORDS],
    ) -> Option<()> {
        let mut functions = [host.running().0; CALLS + 1];
        let mut element = 0;
        let mut known = 0;
        let mut constants = 0;
        let same_code = |function: u32, code: &Code| {
            Some(host.callee(function)?.body.instructions.as_ptr() == code.as_ptr())
        };
        for proof in &self.proofs {
            let class = |id: Option<u8>| id.and_then(|id| classes[usize::from(id)].as_ref());
            match *proof {
                Proof::Call {
                    caller,
                    ip,
                    receiver,
                    this,
                    keeps_this,
                    ref code,
                } => {
                    let from = Caller {
                        function: functions[usize::from(caller)],
                        running: caller == 0,
                        this: class(this),
                    };
                    let reached = host.target(from, ip.into(), class(receiver))?;
                    if reached.keeps_this != keeps_this || !same_code(reached.function, code)? {
                        return None;
                    }
                    known += 1;
                    functions[known] = reached.function;
                }
                Proof::New {
                    caller,
                    ip,
                    this,
                    class: id,
                    ref members,
                    ref constructor,
                } => {
                    let from = Caller {
                        function: functions[usize::from(caller)],
                        running: caller == 0,
                        this: class(this),
                    };
                    let new = host.made_by(from, ip.into())?;
                    if !members_of(new.properties)?.eq(members.iter().copied()) {
                        return None;
                    }
                    match (new.constructor, constructor) {
                        (Some(function), Some(code)) if same_code(function, code)? => {
                            known += 1;
                            functions[known] = function;
                        }
                        (None, None) => {}
                        _ => return None,
                    }
                    let known = &mut classes[usize::from(id)];
                    if !Rc::ptr_eq(known.get_or_insert_with(|| new.class.clone()), &new.class) {
                        return None;
                    }
                }
                Proof::Property {
                    function,
                    path,
                    class: id,
                    property,
                } => {
                    let function = functions[usize::from(function)];
                    if host.property(function, path, class(Some(id))?)? != property {
                        return None;
                    }
                }
                Proof::Takes {
                    function,
                    parameter,
                    class: id,
                    called,
                } => {
                    let function = functions[usize::from(function)];
                    let parameter = parameter.map(usize::from);
                    if !host.takes(function, parameter, class(Some(id))?, class(called)) {
                        return None;
                    }
                }
                Proof::Text { function, constant } => {
                    let text = host.constant(functions[usize::from(function)], constant);
                    if Kind::of(text) != Kind::Text {
                        return None;
                    }
                    texts.hold(text_word(constants), text?);
                    constants += 1;
                }
                Proof::Builtin { function, ip } => {
                    if !host.means_builtin(functions[usize::from(function)], ip.into()) {
                        return None;
                    }
                }
                Proof::ElementProperty {
                    function,
                    array_cell,
                    name,
                } => {
                    let function = functions[usize::from(function)];
                    let mut resolved = None;
                    let mut resolve_from = |value: Option<&Value>| {
                        let Some(Value::Array(array)) = value else {
                            return;
                        };
                        let Some(Value::Object(object)) = array
                            .values()
                            .take(16)
                            .find(|v| matches!(v, Value::Object(_)))
                        else {
                            return;
                        };
                        let class_index = object.class.class_index();
                        if class_index == u32::MAX {
                            return;
                        }
                        if let Some(prop) = host.property_named(function, name, &object.class) {
                            resolved = Some((class_index, prop.slot));
                        }
                    };
                    match usize::from(array_cell).checked_sub(REGISTERS) {
                        None => resolve_from(host.register(Reg(u16::from(array_cell)))),
                        Some(field) => {
                            let (id, slot) = self.fields[field];
                            if let Some(object) = objects[usize::from(id)] {
                                object.with_properties(|properties| {
                                    resolve_from(
                                        properties
                                            .slot_entry_fast(slot.into())
                                            .and_then(Option::as_ref),
                                    );
                                });
                            }
                        }
                    }
                    let (class_index, slot) = resolved?;
                    words[elem_prop_word(element)] = (u64::from(host.has_lazy_objects()) << 48)
                        | (u64::from(class_index) << 16)
                        | u64::from(slot);
                    element += 1;
                }
            }
        }
        Some(())
    }

    /// Runs the loop until it stops. `None`, with nothing changed, if the
    /// code is not made for what the VM holds now.
    pub(super) fn run(
        &self,
        native: &super::native::LoopCode,
        host: &mut dyn Host,
        ip: usize,
        budget: usize,
    ) -> Option<Left> {
        let mut words = [0; WORDS];
        let mut entry = self.prepare(host, &mut words)?;
        if budget as u64 <= self.round {
            // The next slice begins here, with enough for whole rounds.
            return Some(Left {
                ip,
                work: budget,
                ..Left::default()
            });
        }
        if self.mutated_arrays != 0 && !entry.arrays.take_mutables(self.mutated_arrays, host) {
            let mut left = Left {
                ip,
                ..Left::default()
            };
            entry.arrays.restore(&mut left.registers);
            return Some(left);
        }
        entry.texts.place(&mut words);
        entry.arrays.place(&mut words);
        // From here on failure cannot mean "try again". Array writes may
        // have happened. Every exit names only objects, properties and
        // carried registers proved by prepare, and returns all owners.
        let result = native.invoke(&mut words, budget as u64);
        let exit = &self.exits[result as usize & 0xffff];
        let later = result & (1 << 16) != 0;
        let mut left = Left {
            ip: exit.ip.into(),
            work: match exit.spent {
                true => budget,
                false => budget - (result >> 32) as usize + usize::from(exit.calls),
            },
            ..Left::default()
        };
        if self.mutated_arrays != 0 {
            entry.arrays.restore(&mut left.registers);
        }
        let (mut made, numbers) = match self.makes {
            true => self.survivors(exit, &words, &entry),
            false => (None, [0; MADE]),
        };
        for cell in bits(self.writes) {
            let kind = match exit.kinds[cell] {
                None if later => self.later[cell],
                kind => kind,
            };
            let Some(kind) = kind else { continue };
            let value = match kind {
                Kind::Object(id) => Some(Value::Object(
                    entry.objects[usize::from(id)]
                        .as_ref()
                        .expect("proved object")
                        .clone(),
                )),
                Kind::Made(id) => {
                    let handle = (Reg(cell as u16), numbers[usize::from(id)]);
                    made.as_mut().expect("made object").handles.push(handle);
                    continue;
                }
                kind => entry.value(kind, words[cell]),
            };
            match cell.checked_sub(REGISTERS) {
                None => left.registers.push((Reg(cell as u16), value)),
                Some(field) => {
                    let (id, slot) = self.fields[field];
                    let (source, _) = *self
                        .objects
                        .iter()
                        .find(|(_, other)| *other == id)
                        .expect("proved property receiver");
                    left.properties
                        .push((source, slot, value.expect("initialized property")));
                }
            }
        }
        left.made = made;
        Some(left)
    }

    /// The objects that are alive at `exit`, and where each number is among
    /// them.
    fn survivors(
        &self,
        exit: &Exit,
        words: &[u64; WORDS],
        entry: &Entry,
    ) -> (Option<Made>, [usize; MADE]) {
        let mut numbers = [0; MADE];
        let mut objects = Vec::new();
        let mut gone = self.carried.len();
        for (number, alive) in exit.made.iter().enumerate() {
            let Some(alive) = alive else { continue };
            numbers[number] = objects.len();
            let words = &words[id_word(number)..][..1 + MEMBERS];
            let kept = match (words[0] >> 32) as usize {
                0 => None,
                carried => {
                    gone -= 1;
                    let register = self.carried[carried - 1].registers[0];
                    Some(Reg(register.into()))
                }
            };
            let members = alive.members.iter().zip(&words[1..]).enumerate();
            objects.push(Survivor {
                class: entry.classes[usize::from(alive.class)]
                    .clone()
                    .expect("proved class"),
                id: words[0] as u32,
                kept,
                members: members
                    .filter(|(_, (kind, _))| **kind != Kind::Other)
                    .map(|(slot, (&kind, &word))| (slot as u16, entry.value(kind, word)))
                    .collect(),
            });
        }
        let made = Made {
            objects,
            handles: Vec::new(),
            taken: MADE - self.carried.len(),
            gone,
            free: words[CELLS..][..exit.ids]
                .iter()
                .map(|id| *id as u32)
                .collect(),
        };
        (Some(made), numbers)
    }
}

/// The kinds and words of the properties that a new object has. `None` for
/// one that has too many, or some that its class does not declare.
fn members_of(properties: &Properties) -> Option<impl Iterator<Item = (Kind, u64)>> {
    let count = properties.layout().map_or(0, |layout| layout.len());
    let plain = |slot| properties.slot_entry_fast(slot).is_some();
    if count > MEMBERS || properties.others().is_some() || !(0..count).all(plain) {
        return None;
    }
    Some((0..count).map(|slot| {
        let value = properties.slot_entry_fast(slot).and_then(Option::as_ref);
        // Carried and newly made objects have no array input word. A
        // default array can stay in its slot, but cannot be used as a base.
        let kind = match Kind::of(value) {
            Kind::Array => Kind::Other,
            kind => kind,
        };
        (kind, Kind::word(value))
    }))
}
