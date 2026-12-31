//! Loops that call PHP functions.
//!
//! ```php
//! for ($i = 0; $i < $n; $i++) {
//!     $sum += $counter->first() + $counter->second();
//! }
//! ```
//!
//! The bytecode of the loop and that of the functions it calls become one
//! piece of native code. It works on copies of the registers and of the
//! properties it uses, and nothing changes for PHP until it is left: then
//! the VM stores what it wrote. So a check that fails halfway through a call
//! needs no frame for the callee. The loop is left as it was *before* that
//! call, and the VM makes the whole call itself, with its own warnings,
//! exceptions and backtraces.
//!
//! What the code relies on is checked at each entry: the types of what it
//! reads, which registers hold the same object, and which function each call
//! reaches. It holds no number or address that belongs to a request.

mod build;
#[cfg(test)]
mod tests;

pub(super) use build::build;
use phera_bytecode::{Code, ConstId, Function, PathId, Reg, TypeMask};
use phera_value::{Object, Shared, Value};

/// The registers of the running function that a loop may use.
const REGISTERS: usize = 64;
/// The properties that it may use.
const PROPERTIES: usize = 32;
/// One word for each: first the registers, then the properties.
pub(super) const CELLS: usize = REGISTERS + PROPERTIES;
const OBJECTS: usize = 8;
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
    /// One of the objects of the loop.
    Object(u8),
    /// Something that the loop cannot use.
    Other,
}

impl Kind {
    fn of(value: Option<&Value>) -> Self {
        match value {
            None => Self::Empty,
            Some(Value::Null) => Self::Null,
            Some(Value::Boolean(_)) => Self::Bool,
            Some(Value::Int(_)) => Self::Int,
            Some(Value::Double(_)) => Self::Float,
            Some(_) => Self::Other,
        }
    }

    fn word(value: Option<&Value>) -> u64 {
        match value {
            Some(Value::Boolean(value)) => value.get().into(),
            Some(Value::Int(value)) => *value as u64,
            Some(Value::Double(value)) => value.get().to_bits(),
            _ => 0,
        }
    }
}

/// Whether nothing happens in PHP when the value goes. `handles` says how many
/// of the handles on an object go together with it.
fn goes_silently(value: Option<&Value>, handles: impl Fn(&Shared<Object>) -> usize) -> bool {
    match value {
        Some(Value::Object(object)) => Shared::strong_count(object) > handles(object),
        Some(Value::String(_) | Value::InternedStr(_)) => true,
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

/// The function that a call is made from.
#[derive(Clone, Copy)]
pub struct Caller<'a> {
    pub function: u32,
    /// It is the running function, not a callee without a frame.
    pub running: bool,
    pub this: Option<&'a Object>,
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
/// and nothing is stored, so what is right at the start stays right.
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
    fn target(&self, caller: Caller<'_>, ip: usize, receiver: Option<&Object>) -> Option<Reached>;
    /// `None` for a function whose call does more than run its instructions.
    fn callee(&self, function: u32) -> Option<Callee<'_>>;
    /// What a parameter takes, `None` for one that is not simply by value.
    fn parameter(&self, function: u32, index: usize) -> Option<TypeMask>;
    fn property(&self, function: u32, path: PathId, object: &Object) -> Option<Property>;
}

/// A call that native code has taken in.
struct Call {
    /// 0 is the running function, `n` the callee of the `n`th call.
    caller: u8,
    ip: u16,
    receiver: Option<u8>,
    this: Option<u8>,
    keeps_this: bool,
    /// The code of the function it reached, which this keeps alive.
    code: Code,
}

/// A place in the code that uses a property.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Access {
    /// As in [`Call::caller`].
    function: u8,
    path: PathId,
    object: u8,
    property: Property,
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
}

pub(super) struct Loop {
    /// Each object with where it was found; several places can hold the same.
    objects: Vec<(Source, u8)>,
    calls: Vec<Call>,
    accesses: Vec<Access>,
    fields: Vec<(u8, u16)>,
    /// Which cells must have which kind at entry.
    reads: Vec<(u8, Kind)>,
    /// One bit for each cell that the loop changes.
    writes: u128,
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
    /// Checks everything that the code relies on and fills in the words that
    /// it reads.
    fn prepare<'h>(
        &self,
        host: &'h dyn Host,
        cells: &mut [u64; CELLS],
    ) -> Option<[Option<&'h Shared<Object>>; OBJECTS]> {
        if !host.may_call(self.depth) {
            return None;
        }
        let mut objects: [Option<&Shared<Object>>; OBJECTS] = [None; OBJECTS];
        for &(source, id) in &self.objects {
            let object = host.object(source)?;
            // The same number for the same object, and only then.
            let known = objects
                .iter()
                .position(|other| other.is_some_and(|other| Shared::ptr_eq(other, object)));
            match objects[usize::from(id)] {
                None if known.is_none() => objects[usize::from(id)] = Some(object),
                Some(_) if known == Some(id.into()) => {}
                _ => return None,
            }
        }
        let object = |id: u8| objects[usize::from(id)].map(|object| &**object);
        let mut functions = [host.running().0; CALLS + 1];
        for (at, call) in self.calls.iter().enumerate() {
            let caller = Caller {
                function: functions[usize::from(call.caller)],
                running: call.caller == 0,
                this: call.this.and_then(object),
            };
            let receiver = call.receiver.and_then(object);
            let reached = host.target(caller, call.ip.into(), receiver)?;
            if reached.keeps_this != call.keeps_this
                || host.callee(reached.function)?.body.instructions.as_ptr() != call.code.as_ptr()
            {
                return None;
            }
            functions[at + 1] = reached.function;
        }
        for access in &self.accesses {
            let function = functions[usize::from(access.function)];
            if host.property(function, access.path, object(access.object)?)? != access.property {
                return None;
            }
        }
        let with =
            |cell: usize, read: &mut dyn FnMut(Option<&Value>)| match cell.checked_sub(REGISTERS) {
                None => read(host.register(Reg(cell as u16))),
                Some(field) => {
                    let (id, slot) = self.fields[field];
                    if let Some(object) = object(id) {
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
                cells[usize::from(cell)] = Kind::word(value);
            });
            if !fits {
                return None;
            }
        }
        // An object must be held by more than the registers that change.
        let changed = |object: &Shared<Object>| {
            bits(self.writes & ((1 << REGISTERS) - 1))
                .filter(|&cell| {
                    let value = host.register(Reg(cell as u16));
                    matches!(value, Some(Value::Object(other)) if Shared::ptr_eq(other, object))
                })
                .count()
        };
        for cell in bits(self.writes) {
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
        Some(objects)
    }

    /// Runs the loop until it stops. `None`, with nothing changed, if the
    /// code is not made for what the VM holds now.
    pub(super) fn run(
        &self,
        native: &super::native::Native,
        host: &dyn Host,
        ip: usize,
        budget: usize,
    ) -> Option<Left> {
        let mut cells = [0; CELLS];
        let objects = self.prepare(host, &mut cells)?;
        if budget as u64 <= self.round {
            // The next slice begins here, with enough for whole rounds.
            return Some(Left {
                ip,
                work: budget,
                ..Left::default()
            });
        }
        let result = native.invoke_loop(&mut cells, budget as u64);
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
        for cell in bits(self.writes) {
            let kind = match exit.kinds[cell] {
                None if later => self.later[cell],
                kind => kind,
            };
            let Some(kind) = kind else { continue };
            let word = cells[cell];
            let value = match kind {
                Kind::Empty => None,
                Kind::Null => Some(Value::Null),
                Kind::Bool => Some(Value::Bool(word != 0)),
                Kind::Int => Some(Value::Int(word as i64)),
                Kind::Float => Some(Value::Float(f64::from_bits(word))),
                Kind::Object(id) => Some(Value::Object(objects[usize::from(id)]?.clone())),
                Kind::Other => unreachable!("no exit has such a cell"),
            };
            match cell.checked_sub(REGISTERS) {
                None => left.registers.push((Reg(cell as u16), value)),
                Some(field) => {
                    let (id, slot) = self.fields[field];
                    let (source, _) = *self.objects.iter().find(|(_, other)| *other == id)?;
                    left.properties.push((source, slot, value?));
                }
            }
        }
        Some(left)
    }
}
