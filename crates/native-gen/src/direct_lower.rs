//! The direct form of small PHP functions: Rust locals, Rust arguments,
//! a Rust return value (see `phera_vm::native_aot::direct`).
//!
//! ```text
//! pub fn fast_u0_f3<const G: bool>(ctx, f: DirectFn, this: Option<&Value>,
//!                                  called: DirectClass, depth: u32,
//!                                  a0: Option<Value>) -> Option<Value> {
//!     let mut r0: Option<Value> = a0;          // $key, a Rust local
//!     let mut r4: Option<Value> = None;
//!     let mut it0 = Iter::new();               // a `foreach` over an array
//!     'b6: {
//!         // block 0
//!         let v = ctx.direct_elements(f, PathId(0), this?, &[r3.as_ref()?], true)?;
//!         direct::set(&mut r4, v);
//!         if !direct::type_check(TypeMask(32), r4.as_ref()?)? { break 'b6; }
//!         'l9: loop { ... continue 'l9; }
//!         return None;                         // `new Foo` here: a restart
//!     }
//!     // block 6
//!     return Some(r1.take()?);
//! }
//! ```
//!
//! A function gets a direct form when the code it runs on some path from
//! its start to a `return` is code this module lowers to Rust that PHP
//! cannot observe (see the VM module for why that is exact): moves,
//! operators that raise nothing, forward branches, `foreach` over arrays,
//! reads of `$this`, properties, static properties, array elements,
//! constants and class names, `instanceof`, the pure built-ins, calls of
//! other functions with a direct form, returns. Every `?` and `return None`
//! in the generated code is a *restart*: the caller makes the same call the
//! canonical way. Any other instruction the form can reach is one too: the
//! form has changed nothing anybody can see by then, so stopping there is
//! as exact as stopping before a warning (`$cache ??= new Cache()` restarts
//! the one time it creates the cache).
//!
//! Which functions qualify depends on their callees, so it is decided for
//! the whole build at once ([`DirectSet::build`]): a call of a function
//! without a direct form is a restart too, and a function stays in the set
//! while some path from its start reaches a `return` without a restart.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use phera_bytecode::{
    ArgumentLayout, BinaryOp, BuiltinUnary, CastKind, CompiledUnit, Constant, FetchMode, Function,
    IncDec, Instruction, PathBase, Reg, Step as PathStep, UnaryOp,
};

use crate::index::{BodyRef, CallTargets};
use crate::lower::{fmt_builtin_unary, fmt_byte_string};
use crate::switches;

mod framed;

pub use framed::DEFAULT_SCORE as FRAMED_DEFAULT_SCORE;
pub(crate) use framed::framed_score;

/// Most parameters a function with a direct form takes: each is one Rust
/// argument.
pub(crate) const MAX_DIRECT_PARAMS: usize = 6;

/// Most registers of a function with a direct form. Only the registers
/// the form's live code mentions become Rust locals, so a large function
/// whose hot path is short (Carbon's `Date::get`: 131 registers, a handful
/// on the path that returns) keeps a small frame.
pub(crate) const MAX_DIRECT_REGISTERS: u16 = crate::eligibility::MAX_NATIVE_REGISTERS;

/// Most scopes (forward-jump targets and `foreach` loops) of a function
/// with a direct form: each is one nested labeled block or loop.
pub(crate) const MAX_DIRECT_BLOCKS: usize = 64;

/// Most array keys after a property in one path read (`$this->a[$k][$l]`).
const MAX_PATH_KEYS: usize = 4;

/// The Rust name of the direct form of function `ordinal` of unit `unit`.
pub(crate) fn fast_name(unit: usize, ordinal: u32) -> String {
    format!("fast_u{unit}_f{ordinal}")
}

/// The restart tally of a function's direct form (`direct::Restarts`): a
/// form that restarts on most calls, or once recursed deeper than the Rust
/// stack allows, turns itself off and the canonical body runs alone.
fn restarts_name(unit: usize, ordinal: u32) -> String {
    format!("RESTARTS_U{unit}_F{ordinal}")
}

/// The restart tally of `callee`'s direct form, named from unit `from`: a
/// caller checks it before it copies any argument, so a form that turned
/// itself off costs one load.
pub(crate) fn restarts_path(callee: BodyRef, from: usize) -> String {
    item_path(
        callee.unit,
        from,
        &restarts_name(callee.unit, callee.ordinal),
    )
}

/// A path from the module of unit `from` to item `name` of unit `unit`.
fn item_path(unit: usize, from: usize, name: &str) -> String {
    if unit == from {
        name.to_owned()
    } else {
        format!("super::u{unit}::{name}")
    }
}

/// Where the direct form goes after one instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Edges {
    /// The instruction restarts: nothing the form lowers.
    Restart,
    /// The instruction returns.
    Return,
    /// The instruction runs, then control goes to one of these positions
    /// (`ip + 1` when it falls through).
    Next(Vec<u32>),
}

/// A static call (`self::f()`, `Foo::f()`, `static::f()`) or a call of a
/// function by name (`enum_value($x)`): its `InitStaticCall` or `InitCall`,
/// how many arguments it sends, and how the callee is found.
#[derive(Debug, Clone, Copy)]
struct StaticCall {
    init: u32,
    argc: usize,
    /// `static::f()`: late static binding.
    late: bool,
    /// `f()`: the function's symbol.
    named: Option<u32>,
    /// `parent::format()` of a method no PHP class of the build declares
    /// (a native one): the class and method symbols.
    native: Option<(u32, u32)>,
    /// `$object->name(...)` prepared by `InitMethodCall` (its arguments
    /// computed between it and the `Call`): the receiver register and the
    /// method's name.
    method: Option<(Reg, u32)>,
    /// `class_uses($class)`: a call by name of a built-in that only reads,
    /// no PHP function of the build being expected there.
    builtin: bool,
}

/// One scope of the generated Rust: a labeled block that a forward jump
/// leaves (closing before its target), or the loop of a `foreach` (from
/// its `IterNext` to the jump back to it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Scope {
    open: u32,
    close: u32,
    /// `false` for a block, `true` for a loop.
    looping: bool,
    /// The block's target or the loop's head.
    label: u32,
}

/// How a direct form is laid out, once its callees are known.
#[derive(Debug, Default, Clone)]
struct Layout {
    /// Bitset of the instructions the form can run.
    live: Vec<u64>,
    /// Bitset of the instructions from which some path returns without a
    /// restart; any other instruction the form reaches is a restart.
    returning: Vec<u64>,
    /// Calls of functions without a direct form: restarts.
    dead_calls: BTreeSet<u32>,
    scopes: Vec<Scope>,
    /// Positions some jump goes to.
    targets: BTreeSet<u32>,
    /// Instructions computing a boolean that only the branch right after
    /// them reads: the branch tests the Rust `bool`, and no local holds it.
    fused: BTreeSet<u32>,
    /// `Jump`s right before a loop into the loop's test, with the test's
    /// position: the jump sets the flag `skip{test}`, and the block that
    /// closes at the test, opening at the loop's head, skips the body.
    entries: BTreeMap<u32, u32>,
    /// For a framed body (see [`framed`]): its islands and resume
    /// positions.
    framed: Option<framed::FramedPlan>,
}

impl Layout {
    fn is_live(&self, ip: u32) -> bool {
        bit(&self.live, ip as usize)
    }

    /// Whether every path from `ip` restarts.
    fn doomed(&self, ip: u32) -> bool {
        !bit(&self.returning, ip as usize)
    }
}

fn bit(bits: &[u64], index: usize) -> bool {
    bits.get(index / 64)
        .is_some_and(|word| word & (1 << (index % 64)) != 0)
}

fn set_bit(bits: &mut [u64], index: usize) {
    if let Some(word) = bits.get_mut(index / 64) {
        *word |= 1 << (index % 64);
    }
}

/// What a function's direct form calls and how its instructions fit
/// together.
#[derive(Debug, Default, Clone)]
pub(crate) struct DirectShape {
    /// Declared parameters: the Rust arguments of the direct form.
    pub(crate) params: usize,
    /// The position of each call (`CallMethod`, `CallDirect`, or the `Call`
    /// of a static call) and the body it calls.
    calls: BTreeMap<u32, BodyRef>,
    /// For each `Send`: the `InitStaticCall` it sends to, and which argument
    /// it is.
    sends: HashMap<u32, (u32, usize)>,
    /// For each `Call` of a static call: the call.
    statics: HashMap<u32, StaticCall>,
    /// `CallMethod`s without a PHP target that may reach a native method
    /// that only reads (`$map->offsetExists($key)`).
    native_methods: BTreeSet<u32>,
    /// Where control goes after each instruction.
    graph: Vec<Edges>,
    /// The first comparison of each `switch` the form dispatches with one
    /// `match`, with the positions that `match` jumps to.
    switches: BTreeMap<u32, Vec<u32>>,
    /// Every position some instruction of the function jumps to: what the
    /// `switch` finders take for block starts.
    jump_targets: BTreeSet<u32>,
    /// The form's own property writes (`$this->items = $items`): the first
    /// write of each run of writes that are checked together, then made
    /// together, with the positions of the run.
    writes: BTreeMap<u32, Vec<u32>>,
    /// Parameters the form only reads (bitset): Rust arguments of type
    /// `Option<&Value>`, which callers lend instead of copying.
    pub(crate) borrowed: u64,
    /// Parameters no instruction of the form writes or clears (bitset):
    /// they hold their argument everywhere, so returning one after a write
    /// cannot restart.
    kept: u64,
    /// Whether the form may have written a property when it answers (with
    /// a write of its own or of a callee): a caller's restart after such a
    /// call would write again, so a caller only makes it where the rest of
    /// its code cannot restart (see [`tail_safe`]).
    effectful: bool,
    /// Whether some code after a write reads `$this`: the form restarts at
    /// its start when it has none, so that reading it later cannot.
    guard_this: bool,
    layout: Layout,
}

impl DirectShape {
    /// Whether the form calls no PHP function (built-ins aside) and has no
    /// loop: the interpreter runs such a function for less than an entry
    /// into native code costs, so only native callers run the form.
    pub(crate) fn is_leaf(&self) -> bool {
        self.calls.is_empty() && !self.layout.scopes.iter().any(|scope| scope.looping)
    }

    /// Whether the form borrows parameter `index` (`Option<&Value>`).
    pub(crate) fn borrows(&self, index: usize) -> bool {
        index < 64 && self.borrowed & (1 << index) != 0
    }

    /// How many instructions the form can run.
    fn live_count(&self) -> u32 {
        self.layout.live.iter().map(|word| word.count_ones()).sum()
    }
}

/// Whether `inst` is the head of a `foreach` loop, which runs once per
/// element: a jump back to any other instruction counts against the
/// form's loop budget.
fn is_loop_head(inst: Instruction) -> bool {
    matches!(
        inst,
        Instruction::IterNext { .. } | Instruction::IterNextKeyed { .. }
    )
}

/// Whether function `function` (ordinal `ordinal` of `unit`, its calls
/// expected to reach `targets`) could have a direct form, whatever its
/// callees: `None` when it cannot (a generator, references, a loop other
/// than `foreach`...).
pub(crate) fn analyze(
    unit_index: usize,
    unit: &CompiledUnit,
    function: &Function,
    ordinal: u32,
    targets: &CallTargets,
) -> Option<DirectShape> {
    let plain = ordinal != 0
        && !function.is_generator
        && !function.returns_reference
        && !function.dynamic_scope
        && !function.observes_arguments
        && function.captures == 0
        && function.registers <= MAX_DIRECT_REGISTERS
        && !function.name.starts_with('{')
        && function.argument_layout == ArgumentLayout::Fixed
        && function.parameters.len() <= MAX_DIRECT_PARAMS
        && function
            .parameters
            .iter()
            .all(|parameter| !parameter.by_reference && !parameter.variadic);
    if !plain || function.instructions.is_empty() {
        return None;
    }

    use Instruction as I;
    let insts = &function.instructions;
    let len = insts.len();
    let mut shape = DirectShape {
        params: function.parameters.len(),
        ..DirectShape::default()
    };
    let constant = |id: usize| unit.constants.get(id).is_some();

    // Static calls, calls by name and method calls: `InitStaticCall` /
    // `InitCall` / `InitMethodCall`, straight-line code computing and
    // sending the arguments (other calls nested in it), then its `Call`.
    // By prepare: its `Call`, the call, and the sends of its arguments.
    let mut groups: HashMap<u32, (u32, StaticCall, Vec<u32>)> = HashMap::new();
    let jumps = jump_edges(function);
    for (ip, inst) in insts.iter().enumerate() {
        let (late, named, native, method) = match *inst {
            I::InitStaticCall { class, method, .. } => {
                let Some(symbol) = unit.symbols.get(class.index()) else {
                    continue;
                };
                let written = symbol.name.trim_start_matches('\\');
                let late = written.eq_ignore_ascii_case("static");
                let own =
                    written.eq_ignore_ascii_case("parent") || written.eq_ignore_ascii_case("self");
                (late, None, own.then_some((class.0, method.0)), None)
            }
            I::InitCall { function } => (false, Some(function.0), None, None),
            I::InitMethodCall { receiver, method } => {
                (false, None, None, Some((receiver, method.0)))
            }
            _ => continue,
        };
        let Some((call, sends)) = prepared_call(function, ip, &jumps) else {
            continue;
        };
        if let Some((receiver, _)) = method
            && writes_between(function, (ip + 1, call), receiver)
        {
            continue;
        }
        let group = StaticCall {
            init: ip as u32,
            argc: sends.len(),
            late,
            named,
            native,
            method,
            builtin: false,
        };
        groups.insert(ip as u32, (call as u32, group, sends));
    }

    let mut graph = Vec::with_capacity(len);
    for (ip, &inst) in insts.iter().enumerate() {
        let at = ip as u32;
        let next = at + 1;
        let edges = match inst {
            I::Nop
            | I::LoadInt { .. }
            | I::LoadBool { .. }
            | I::LoadNull { .. }
            | I::Move { .. }
            | I::Assign { .. }
            | I::AssignTake { .. }
            | I::Clear { .. }
            | I::ClearSet { .. }
            | I::Binary { .. }
            | I::BinaryInt { .. }
            | I::AssignOp { .. }
            | I::AssignOpTake { .. }
            | I::Unary { .. }
            | I::IncDecLocal { .. }
            | I::FetchThis { .. }
            | I::ThisOrNull { .. }
            | I::CheckType { .. }
            | I::GuardBuiltin { .. }
            | I::ArrayKeyExists { .. }
            | I::InLiteralArray { .. }
            | I::InstanceOf { .. }
            | I::FetchConstant { .. }
            | I::FetchClassName { .. }
            | I::FetchNamedClassConstant { .. }
            | I::FetchClassConstant { .. }
            | I::IterStart { .. }
            | I::IterEnd { .. } => Edges::Next(vec![next]),
            // Only a pure built-in answers in a direct form; any other
            // native would restart on every call.
            I::CallNativeDirect {
                function: native, ..
            } => {
                let pure = unit.symbols.get(native.index()).is_some_and(|symbol| {
                    phera_vm::native_aot::direct::is_pure_native(&symbol.name)
                });
                if pure {
                    Edges::Next(vec![next])
                } else {
                    Edges::Restart
                }
            }
            I::BuiltinUnary { op, .. } | I::NamespacedBuiltin { op, .. }
                if op != BuiltinUnary::Defined =>
            {
                Edges::Next(vec![next])
            }
            I::Return { .. } | I::ReturnNull => Edges::Return,
            // `for ($i = 0; $i < $n; $i++)`: the increment and the jump back
            // to the loop's test.
            I::IncLocalJump { target, .. } => Edges::Next(vec![target.0]),
            // `static $formats = [...];` once the static has its value (the
            // initializer, on the fall-through path, restarts), for a local
            // the function only reads.
            I::BindStatic { initialized, .. } => Edges::Next(vec![initialized.0]),
            I::Cast { to, .. } if to != CastKind::Array && to != CastKind::Object => {
                Edges::Next(vec![next])
            }
            I::LoadConst { constant: id, .. } | I::AssignConst { constant: id, .. }
                if constant(id.index()) =>
            {
                Edges::Next(vec![next])
            }
            I::Jump { target } => Edges::Next(vec![target.0]),
            I::JumpIf { target, .. }
            | I::JumpIfNot { target, .. }
            | I::JumpIfNull { target, .. }
            | I::JumpIfNotNull { target, .. }
            | I::BinaryBranch { target, .. }
            | I::BinaryBranchIf { target, .. }
            | I::BinaryIntBranch { target, .. }
            | I::BinaryIntBranchIf { target, .. }
            | I::InstanceOfBranch { target, .. }
            | I::InstanceOfBranchIf { target, .. } => Edges::Next(vec![next, target.0]),
            I::IterNext { end, .. } | I::IterNextKeyed { end, .. } => {
                Edges::Next(vec![next, end.0])
            }
            I::ReceiveDefault { param, passed } if param.index() < shape.params => {
                Edges::Next(vec![next, passed.0])
            }
            I::FetchProp { mode, .. } | I::FetchIndex { mode, .. }
                if mode != FetchMode::Destructure =>
            {
                Edges::Next(vec![next])
            }
            I::Fetch { path, mode, .. }
                if mode != FetchMode::Destructure && path_read(function, path.index()) =>
            {
                Edges::Next(vec![next])
            }
            I::CallMethod { site, .. } => {
                match (function.method_sites.get(site.index()), targets.at(at)) {
                    (Some(site), Some(callee)) => {
                        shape.calls.insert(at, callee);
                        Edges::Next(vec![site.after.0])
                    }
                    (Some(site), None)
                        if unit.names.get(site.method.index()).is_some_and(|name| {
                            phera_vm::native_aot::direct::is_reading_native_method(name)
                        }) =>
                    {
                        shape.native_methods.insert(at);
                        Edges::Next(vec![site.after.0])
                    }
                    _ => Edges::Restart,
                }
            }
            I::CallDirect {
                function: callee, ..
            } => match callee.0.checked_add(1) {
                Some(ordinal) => {
                    shape.calls.insert(
                        at,
                        BodyRef {
                            unit: unit_index,
                            ordinal,
                        },
                    );
                    Edges::Next(vec![next])
                }
                None => Edges::Restart,
            },
            I::InitStaticCall { .. } | I::InitCall { .. } | I::InitMethodCall { .. } => {
                match groups.get(&at) {
                    Some((call, group, sends)) => {
                        let (call, group) = (*call, *group);
                        let callee = targets.at(call);
                        let native = group.native;
                        // A native method is called only when no PHP method
                        // was found: the direct handler checks the rest.
                        let native = if callee.is_none() { native } else { None };
                        let builtin = callee.is_none()
                            && group.named.is_some_and(|symbol| {
                                unit.symbols.get(symbol as usize).is_some_and(|symbol| {
                                    phera_vm::native_aot::direct::is_read_only_native(&symbol.name)
                                })
                            });
                        if callee.is_none() && native.is_none() && !builtin {
                            Edges::Restart
                        } else {
                            for (index, &send) in sends.iter().enumerate() {
                                shape.sends.insert(send, (at, index));
                            }
                            if let Some(callee) = callee {
                                shape.calls.insert(call, callee);
                            }
                            shape.statics.insert(
                                call,
                                StaticCall {
                                    native,
                                    builtin,
                                    ..group
                                },
                            );
                            Edges::Next(vec![next])
                        }
                    }
                    None => Edges::Restart,
                }
            }
            // Arrays the form builds and writes in its own locals.
            I::NewArray { .. }
            | I::ArraySet { .. }
            | I::ArrayPush { .. }
            | I::AppendLocal { .. } => Edges::Next(vec![next]),
            I::AssignPath { path, .. } if local_index_path(function, path.index()).is_some() => {
                Edges::Next(vec![next])
            }
            // Writes of one declared property: committed effects (see
            // `DirectShape::writes`).
            I::AssignProp { .. } => Edges::Next(vec![next]),
            I::AssignPathFromLocal { path, .. } if single_property(function, path.index()) => {
                Edges::Next(vec![next])
            }
            I::SendLocal { .. } | I::SendValue { .. } | I::SendTake { .. } => {
                Edges::Next(vec![next])
            }
            I::SendConst { constant: id } if constant(id.index()) => Edges::Next(vec![next]),
            I::SendPath { path } if path_read(function, path.index()) => Edges::Next(vec![next]),
            I::Call { .. } => Edges::Next(vec![next]),
            _ => Edges::Restart,
        };
        graph.push(edges);
    }
    // A static whose local the form's own code writes would need the
    // reference the interpreter binds: its `BindStatic` restarts.
    let written = written_by_form(function, &graph);
    for (ip, inst) in insts.iter().enumerate() {
        if let I::BindStatic { local, .. } = *inst
            && bit(&written, local.index())
        {
            graph[ip] = Edges::Restart;
        }
    }
    // Sends and calls that belong to no static call this form makes (their
    // `InitStaticCall` restarts) are never reached; any other is a restart.
    for (ip, inst) in insts.iter().enumerate() {
        let at = ip as u32;
        let orphan = match inst {
            I::SendLocal { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. } => !shape.sends.contains_key(&at),
            I::Call { .. } => !shape.statics.contains_key(&at),
            _ => false,
        };
        if orphan {
            graph[ip] = Edges::Restart;
        }
    }

    // A jump out of the code restarts. A jump back is a loop: a `foreach`
    // runs once per element, any other loop at most `direct::LOOP_BUDGET`
    // rounds before it restarts (a loop that could run for ever costs that
    // much, and the canonical code runs it).
    for (ip, edges) in graph.iter_mut().enumerate() {
        let Edges::Next(next) = edges else {
            continue;
        };
        if next.iter().any(|&target| target as usize >= len) {
            *edges = Edges::Restart;
            continue;
        }
        let jumps = next.iter().filter(|&&target| target as usize != ip + 1);
        shape.jump_targets.extend(jumps);
    }
    for (ip, inst) in insts.iter().enumerate() {
        if let Some(target) = crate::cfg::branch_target(function, *inst) {
            shape.jump_targets.insert(target as u32);
        }
        let at = ip as u32;
        if !matches!(inst, I::BinaryIntBranchIf { .. } | I::BinaryBranchIf { .. }) {
            continue;
        }
        let jumps = if let Some(switch) = switches::int_switch(function, at) {
            let mut jumps: Vec<u32> = switch.cases.iter().map(|&(_, target)| target).collect();
            jumps.extend(switch.default);
            jumps
        } else {
            let all = &shape.jump_targets;
            match switches::string_switch(unit, function, at, |ip| all.contains(&ip)) {
                Some(switch) => {
                    let mut jumps: Vec<u32> = switch.cases.iter().map(|case| case.target).collect();
                    jumps.extend(switch.default);
                    jumps
                }
                None => continue,
            }
        };
        // A `match` only jumps forward; the comparisons run a `switch` that
        // jumps back.
        if jumps
            .iter()
            .all(|&target| target > at && (target as usize) < len)
        {
            shape.switches.insert(at, jumps);
        }
    }
    shape.kept = kept_params(function, shape.params, &written);
    shape.graph = graph;
    shape.writes = write_runs(function, &shape);
    Some(shape)
}

/// Most property writes one run checks before it makes them.
const MAX_WRITE_RUN: usize = 8;

/// The property writes of a form, by run: writes of one property each of
/// the same object (`$this->a = $a; $this->b = $b;`, a promoted
/// constructor), with only clears between them, that no jump enters after
/// the first, form one run. A run lists the writes and the clears between
/// them; the writes are checked, then made, then the clears and the
/// results of the writes follow in order. A clear in a run unbinds no
/// register a later write reads, and no write's result is a register the
/// run reads.
fn write_runs(function: &Function, shape: &DirectShape) -> BTreeMap<u32, Vec<u32>> {
    use Instruction as I;
    let insts = &function.instructions;
    let runs_here = |at: usize| matches!(shape.graph.get(at), Some(Edges::Next(_)));
    let mut runs = BTreeMap::new();
    let mut ip = 0usize;
    while ip < insts.len() {
        let Some(first) = prop_write(function, insts[ip]).filter(|_| runs_here(ip)) else {
            ip += 1;
            continue;
        };
        let mut run = vec![ip as u32];
        let mut names = vec![first.name];
        let mut reads: Vec<Reg> = first.object.into_iter().chain([first.src]).collect();
        let mut set: Vec<Reg> = first.dst.into_iter().collect();
        let mut end = ip + 1;
        while names.len() < MAX_WRITE_RUN {
            let mut cleared = Vec::new();
            let mut at = end;
            let next = loop {
                if shape.jump_targets.contains(&(at as u32)) || !runs_here(at) {
                    break None;
                }
                match insts.get(at) {
                    Some(&I::Clear { reg }) => cleared.push(reg),
                    Some(I::ClearSet { registers }) => cleared.extend(registers.iter()),
                    Some(&inst) => break prop_write(function, inst),
                    None => break None,
                }
                at += 1;
            };
            let Some(write) = next else {
                break;
            };
            let touched = |reg: &Reg| cleared.contains(reg) || set.contains(reg);
            if write.object != first.object
                || names.contains(&write.name)
                || write.object.iter().chain([&write.src]).any(touched)
                || write
                    .dst
                    .is_some_and(|dst| reads.contains(&dst) || dst == write.src)
            {
                break;
            }
            names.push(write.name);
            run.extend(end as u32..=at as u32);
            reads.push(write.src);
            set.extend(cleared);
            set.extend(write.dst);
            end = at + 1;
        }
        if first.dst.is_some_and(|dst| reads.contains(&dst)) {
            // The result of the first write is read by itself: a run of its
            // own keeps the order.
            run.truncate(1);
            end = ip + 1;
        }
        runs.insert(ip as u32, run);
        ip = end;
    }
    runs
}

/// Whether the clears right from `at` unbind `reg` (the result of a write
/// that no one reads).
fn cleared_next(function: &Function, mut at: u32, reg: Reg) -> bool {
    loop {
        match function.instructions.get(at as usize) {
            Some(&Instruction::Clear { reg: other }) if other == reg => return true,
            Some(Instruction::ClearSet { registers })
                if registers.iter().any(|other| other == reg) =>
            {
                return true;
            }
            Some(Instruction::Clear { .. } | Instruction::ClearSet { .. }) => at += 1,
            _ => return false,
        }
    }
}

/// A write of one property of `$this` (`object` `None`) or of an object
/// in a register, from register `src`; an `AssignPathFromLocal` also sets
/// `dst` to the value.
#[derive(Debug, Clone, Copy)]
struct PropWriteInst {
    object: Option<Reg>,
    name: u32,
    src: Reg,
    dst: Option<Reg>,
}

/// The property write `inst` makes, if it is one a direct form makes.
fn prop_write(function: &Function, inst: Instruction) -> Option<PropWriteInst> {
    let (path, object, src, dst) = match inst {
        Instruction::AssignProp {
            object,
            src,
            path,
            is_this,
        } => (path, (!is_this).then_some(object), src, None),
        Instruction::AssignPathFromLocal { path, src, dst } => {
            let object = match function.paths.get(path.index())?.base {
                PathBase::This { .. } => None,
                PathBase::Register(object) => Some(object),
                _ => return None,
            };
            (path, object, src, Some(dst))
        }
        _ => return None,
    };
    let path = function.paths.get(path.index())?;
    match path.steps.as_slice() {
        [PathStep::Property(name)] => Some(PropWriteInst {
            object,
            name: name.0,
            src,
            dst,
        }),
        _ => None,
    }
}

/// Whether `path` is one declared property of `$this` or of an object in a
/// register (`$this->connection`, `$model->exists`).
fn single_property(function: &Function, path: usize) -> bool {
    function.paths.get(path).is_some_and(|path| {
        matches!(path.base, PathBase::This { .. } | PathBase::Register(_))
            && matches!(path.steps.as_slice(), [PathStep::Property(_)])
    })
}

/// The local and key register of `$local[$key]` (one index of a register).
fn local_index_path(function: &Function, path: usize) -> Option<(Reg, Reg)> {
    let path = function.paths.get(path)?;
    match (path.base, path.steps.as_slice()) {
        (PathBase::Register(local), [PathStep::Index(key)]) => Some((local, *key)),
        _ => None,
    }
}

/// Bitset of the registers that the instructions a direct form runs
/// (`graph`'s `Next` ones) write, other than by `BindStatic` or a `Clear`
/// (which only unbinds). A path those instructions walk is only read, so
/// its root counts as read. Every register when an instruction's operands
/// are unknown.
fn written_by_form(function: &Function, graph: &[Edges]) -> Vec<u64> {
    use Instruction as I;
    let words = (function.registers as usize).div_ceil(64) + 1;
    let mut written = vec![0u64; words];
    for (&inst, edges) in function.instructions.iter().zip(graph) {
        if !matches!(edges, Edges::Next(_)) {
            continue;
        }
        match inst {
            I::BindStatic { .. } | I::Clear { .. } | I::ClearSet { .. } | I::SendConst { .. } => {}
            // What `register_operands` leaves out: a call's result, a
            // temporary a send moves away, a literal assigned to a local.
            I::CallMethod { dst, .. } => set_bit(&mut written, dst.index()),
            I::SendTake { src, .. } => set_bit(&mut written, src.index()),
            I::AssignConst { local, .. } => set_bit(&mut written, local.index()),
            I::AssignTake { local, src } => {
                set_bit(&mut written, local.index());
                set_bit(&mut written, src.index());
            }
            // `$local[$key] = $value` writes the local.
            I::AssignPath { path, .. } => {
                if let Some((local, _)) = local_index_path(function, path.index()) {
                    set_bit(&mut written, local.index());
                }
            }
            _ => {
                let root = read_path_root(function, inst);
                let known = phera_compiler::register_operands(
                    function,
                    inst,
                    |_| {},
                    |reg| {
                        if Some(reg) != root {
                            set_bit(&mut written, reg.index());
                        }
                    },
                );
                if !known {
                    return vec![u64::MAX; words];
                }
            }
        }
    }
    written
}

/// The parameters (bitset, the first 64) that neither `written` nor a
/// `Clear` of the function touches.
fn kept_params(function: &Function, params: usize, written: &[u64]) -> u64 {
    use Instruction as I;
    let mut kept = 0u64;
    for index in 0..params.min(64) {
        if !bit(written, index) {
            kept |= 1 << index;
        }
    }
    for &inst in &function.instructions {
        match inst {
            I::Clear { reg } if reg.index() < 64 => kept &= !(1 << reg.index()),
            I::ClearSet { registers } => {
                for reg in registers.iter() {
                    if reg.index() < 64 {
                        kept &= !(1 << reg.index());
                    }
                }
            }
            _ => {}
        }
    }
    kept
}

/// The register a path-reading instruction a direct form runs starts its
/// path at: the instruction only reads it.
fn read_path_root(function: &Function, inst: Instruction) -> Option<Reg> {
    use Instruction as I;
    if let I::AssignPathFromLocal { .. } = inst {
        // A write of one property changes the object, not the register.
        return prop_write(function, inst).and_then(|write| write.object);
    }
    let path = match inst {
        I::Fetch { path, .. }
        | I::FetchIndex { path, .. }
        | I::FetchProp { path, .. }
        | I::SendPath { path } => path,
        _ => return None,
    };
    match function.paths.get(path.index())?.base {
        PathBase::Register(root) | PathBase::Named(root) => Some(root),
        _ => None,
    }
}

/// Every jump of `function`: `(source, target)`.
fn jump_edges(function: &Function) -> Vec<(usize, usize)> {
    function
        .instructions
        .iter()
        .enumerate()
        .filter_map(|(ip, &inst)| Some((ip, crate::cfg::branch_target(function, inst)?)))
        .collect()
}

/// The `Call` of the call that the instruction at `init` prepares, and the
/// sends of its arguments, when the code between them only computes and
/// sends the arguments: no return, no jump into it from elsewhere or out
/// of it, calls nested in it complete (a `CallMethod` with its fallback
/// sequence, a prepared call with its own `Call`).
fn prepared_call(
    function: &Function,
    init: usize,
    jumps: &[(usize, usize)],
) -> Option<(usize, Vec<u32>)> {
    use Instruction as I;
    let insts = &function.instructions;
    let mut depth = 0usize;
    let mut sends = Vec::new();
    let mut call = None;
    for (at, &inst) in insts.iter().enumerate().skip(init + 1) {
        match inst {
            I::InitCall { .. }
            | I::InitStaticCall { .. }
            | I::InitMethodCall { .. }
            | I::InitDynamicCall { .. }
            | I::StaticCall { .. }
            | I::New { .. }
            | I::NewDynamic { .. }
            | I::DynamicMethodCall { .. }
            | I::InitUserCallback { .. } => depth += 1,
            I::Call { .. } if depth == 0 => {
                call = Some(at);
                break;
            }
            I::Call { .. } => depth -= 1,
            I::SendLocal { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. } => {
                if depth == 0 {
                    sends.push(at as u32);
                }
            }
            // Spreads, named arguments, callbacks: the canonical way.
            I::SendSpread { .. } | I::NameArgument { .. } | I::SendUserCallback { .. }
                if depth == 0 =>
            {
                return None;
            }
            I::Return { .. }
            | I::ReturnNull
            | I::ReturnChecked { .. }
            | I::ReturnMissing
            | I::ReturnReference { .. }
            | I::Throw { .. }
            | I::Raise { .. }
            | I::Exit { .. }
            | I::Yield { .. }
            | I::YieldFrom { .. }
            | I::GeneratorReturn { .. }
            | I::IncLocalJump { .. }
            | I::FinallyCall { .. }
            | I::FinallyReturn { .. }
            | I::FinallyDiscard { .. } => return None,
            _ => {}
        }
    }
    let call = call?;
    let inside = |ip: usize| ip > init && ip <= call;
    for &(source, target) in jumps {
        if inside(source) != inside(target) {
            return None;
        }
    }
    Some((call, sends))
}

/// Whether an instruction in `from..to` writes register `reg` (or has
/// operands nobody knows).
fn writes_between(function: &Function, (from, to): (usize, usize), reg: Reg) -> bool {
    use Instruction as I;
    function.instructions[from..to].iter().any(|&inst| {
        let mut written = false;
        let mut mark = |at: Reg| written |= at == reg;
        match inst {
            I::CallMethod { dst, .. } => mark(dst),
            I::SendTake { src, .. } => mark(src),
            I::AssignConst { local, .. } => mark(local),
            I::AssignTake { local, src } => {
                mark(local);
                mark(src);
            }
            I::SendConst { .. } => {}
            _ => {
                if !phera_compiler::register_operands(function, inst, |_| {}, &mut mark) {
                    return true;
                }
            }
        }
        written
    })
}

/// A path the direct form reads: `$this->a` / `$obj->a` followed by up to
/// [`MAX_PATH_KEYS`] keys, `$local[$k]...`, or a named static property
/// (`self::$cache[$k]`).
fn path_read(function: &Function, path: usize) -> bool {
    let Some(path) = function.paths.get(path) else {
        return false;
    };
    let keys = match (path.base, path.steps.as_slice()) {
        (PathBase::This { .. } | PathBase::Register(_), [PathStep::Property(_), keys @ ..]) => keys,
        (PathBase::Register(_) | PathBase::NamedStaticProperty { .. }, keys) => keys,
        (PathBase::This { .. }, []) => &[],
        _ => return false,
    };
    keys.len() <= MAX_PATH_KEYS && keys.iter().all(|step| matches!(step, PathStep::Index(_)))
}

impl DirectShape {
    /// The layout of the form when the calls `dead` restart: `None` when no
    /// path from the start reaches a `return` without a restart, or when
    /// the jumps do not nest into blocks and loops.
    fn plan(&self, function: &Function, dead: BTreeSet<u32>) -> Option<Layout> {
        let len = self.graph.len();
        let words = len.div_ceil(64);
        let returning = self.returning(&dead);
        if !bit(&returning, 0) {
            return None;
        }
        let mut live = vec![0u64; words];
        let mut stack = vec![0u32];
        set_bit(&mut live, 0);
        let mut edges: Vec<(u32, u32)> = Vec::new();
        while let Some(ip) = stack.pop() {
            // Code from which every path restarts is one restart: its
            // first instruction, where control falls into it, and a jump
            // to it restarts at the jump.
            if dead.contains(&ip) || !bit(&returning, ip as usize) {
                continue;
            }
            let next: &[u32] = match &self.graph[ip as usize] {
                Edges::Restart | Edges::Return => continue,
                Edges::Next(next) => next,
            };
            let switch = self.switches.get(&ip).map(Vec::as_slice).unwrap_or(&[]);
            for &target in next.iter().chain(switch) {
                let doomed = !bit(&returning, target as usize);
                if target != ip + 1 {
                    if doomed {
                        continue;
                    }
                    edges.push((ip, target));
                }
                if (target as usize) < len && !bit(&live, target as usize) {
                    set_bit(&mut live, target as usize);
                    stack.push(target);
                }
            }
        }

        // Blocks open before the first jump that leaves them; a loop runs
        // from its head to the last jump back to it.
        let mut blocks: BTreeMap<u32, u32> = BTreeMap::new();
        let mut loops: BTreeMap<u32, u32> = BTreeMap::new();
        let mut targets = BTreeSet::new();
        for &(source, target) in &edges {
            targets.insert(target);
            if target <= source {
                let last = loops.entry(target).or_insert(source);
                *last = (*last).max(source);
            }
        }
        let loops: Vec<(u32, u32)> = loops
            .into_iter()
            .map(|(head, last)| (head, last + 1))
            .collect();
        // `for` and `while` loops test at the bottom: a `Jump` right before
        // the loop enters it at the test. That jump sets a flag, and a
        // block opening at the loop's head skips the body once.
        let mut entries = BTreeMap::new();
        for &(source, target) in &edges {
            if target <= source {
                continue;
            }
            let entry = loops.iter().find(|&&(head, end)| {
                source + 1 == head
                    && head < target
                    && target < end
                    && matches!(
                        function.instructions.get(source as usize),
                        Some(Instruction::Jump { .. })
                    )
            });
            let open = match entry {
                Some(&(head, _)) => {
                    entries.insert(source, target);
                    head
                }
                None => source,
            };
            let first = blocks.entry(target).or_insert(open);
            *first = (*first).min(open);
        }
        // Make the scopes nest: a block that starts inside another scope
        // and ends after it opens before that scope instead.
        loop {
            let mut changed = false;
            let spans: Vec<(u32, u32)> = blocks
                .iter()
                .map(|(&close, &open)| (open, close))
                .chain(loops.iter().copied())
                .collect();
            for (&close, open) in blocks.iter_mut() {
                for &(start, end) in &spans {
                    if start < *open && *open < end && end < close {
                        *open = start;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        // An entry's block must still open at its loop's head, where the
        // skip test goes.
        for (&source, &test) in &entries {
            if blocks.get(&test) != Some(&(source + 1)) {
                return None;
            }
        }
        for (&close, &open) in &blocks {
            for &(start, end) in &loops {
                // A jump into the middle of a loop.
                if open < start && start < close && close < end {
                    return None;
                }
            }
        }
        for (index, &(start, end)) in loops.iter().enumerate() {
            for &(other_start, other_end) in &loops[index + 1..] {
                if (start < other_start && other_start < end && end < other_end)
                    || (other_start < start && start < other_end && other_end < end)
                {
                    return None;
                }
            }
        }
        let mut scopes: Vec<Scope> = blocks
            .iter()
            .map(|(&close, &open)| Scope {
                open,
                close,
                looping: false,
                label: close,
            })
            .chain(loops.iter().map(|&(head, end)| Scope {
                open: head,
                close: end,
                looping: true,
                label: head,
            }))
            .collect();
        if scopes.len() > MAX_DIRECT_BLOCKS {
            return None;
        }
        // Outer scopes first: earlier start, then later end, then a block
        // before a loop with the same span (a `foreach`'s exit block).
        scopes.sort_by_key(|scope| (scope.open, std::cmp::Reverse(scope.close), scope.looping));

        let mut layout = Layout {
            live,
            returning,
            dead_calls: dead,
            scopes,
            targets,
            fused: BTreeSet::new(),
            entries,
            framed: None,
        };
        layout.fused = self.fusable(function, &layout);
        Some(layout)
    }

    /// Bitset of the instructions from which some path reaches a `return`
    /// without a restart (the calls `dead` restart).
    fn returning(&self, dead: &BTreeSet<u32>) -> Vec<u64> {
        let len = self.graph.len();
        let mut returning = vec![0u64; len.div_ceil(64) + 1];
        loop {
            let mut changed = false;
            for ip in (0..len).rev() {
                if bit(&returning, ip) || dead.contains(&(ip as u32)) {
                    continue;
                }
                let reaches = match &self.graph[ip] {
                    Edges::Restart => false,
                    Edges::Return => true,
                    Edges::Next(next) => {
                        let switch = self
                            .switches
                            .get(&(ip as u32))
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        next.iter().chain(switch).any(|&target| {
                            (target as usize) < len && bit(&returning, target as usize)
                        })
                    }
                };
                if reaches {
                    set_bit(&mut returning, ip);
                    changed = true;
                }
            }
            if !changed {
                return returning;
            }
        }
    }

    /// The instructions computing a boolean that only the `JumpIf` /
    /// `JumpIfNot` right after them reads.
    fn fusable(&self, function: &Function, layout: &Layout) -> BTreeSet<u32> {
        use Instruction as I;
        let insts = &function.instructions;
        let mut candidates: BTreeMap<u32, Reg> = BTreeMap::new();
        for (ip, &inst) in insts.iter().enumerate() {
            let at = ip as u32;
            if !layout.is_live(at)
                || !layout.is_live(at + 1)
                || layout.targets.contains(&(at + 1))
                || self.graph[ip] != Edges::Next(vec![at + 1])
            {
                continue;
            }
            let Some(dst) = bool_def(inst) else {
                continue;
            };
            if let Some(&(I::JumpIf { condition, .. } | I::JumpIfNot { condition, .. })) =
                insts.get(ip + 1)
                && condition == dst
            {
                candidates.insert(at, dst);
            }
        }
        if candidates.is_empty() {
            return BTreeSet::new();
        }
        // Registers read anywhere else in the form.
        let mut read = vec![0u64; (function.registers as usize).div_ceil(64) + 1];
        let mut known = true;
        for (ip, &inst) in insts.iter().enumerate() {
            let at = ip as u32;
            if !layout.is_live(at)
                || candidates.contains_key(&at)
                || (at > 0 && candidates.contains_key(&(at - 1)))
            {
                continue;
            }
            let mut mark = |reg: Reg| set_bit(&mut read, reg.index());
            match inst {
                I::CallMethod { site, .. } => {
                    let Some(site) = function.method_sites.get(site.index()) else {
                        known = false;
                        break;
                    };
                    mark(site.receiver);
                    for argument in function
                        .site_arguments
                        .get(site.argument_range())
                        .unwrap_or_default()
                    {
                        mark(argument.register());
                    }
                }
                I::SendTake { src, .. } => mark(src),
                I::SendConst { .. } => {}
                I::NamespacedBuiltin { src, .. } => mark(src),
                _ => {
                    if !phera_compiler::register_operands(function, inst, &mut mark, |_| {}) {
                        known = false;
                        break;
                    }
                }
            }
        }
        if !known {
            return BTreeSet::new();
        }
        candidates
            .into_iter()
            .filter(|&(_, dst)| !bit(&read, dst.index()))
            .map(|(at, _)| at)
            .collect()
    }
}

/// The register an instruction writes a boolean into, for the ones whose
/// boolean a direct form can test without a local.
fn bool_def(inst: Instruction) -> Option<Reg> {
    use Instruction as I;
    match inst {
        I::BuiltinUnary {
            op: BuiltinUnary::TypeCheck(_),
            dst,
            ..
        }
        | I::NamespacedBuiltin {
            op: BuiltinUnary::TypeCheck(_),
            dst,
            ..
        }
        | I::InstanceOf { dst, .. }
        | I::ArrayKeyExists { dst, .. }
        | I::InLiteralArray { dst, .. }
        | I::Unary {
            op: UnaryOp::Not,
            dst,
            ..
        } => Some(dst),
        I::Binary { op, dst, .. } | I::BinaryInt { op, dst, .. } if is_comparison(op) => Some(dst),
        _ => None,
    }
}

fn is_comparison(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Identical
            | BinaryOp::NotIdentical
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
    )
}

/// The functions of a build that get a direct form.
#[derive(Debug, Default)]
pub(crate) struct DirectSet {
    shapes: HashMap<(usize, u32), DirectShape>,
    /// Functions without a direct form that get a framed body instead
    /// (see [`framed`]), with its layout.
    framed: HashMap<(usize, u32), DirectShape>,
}

/// A function that may get a direct form: its shape, the function and its
/// unit.
pub(crate) type Candidate<'a> = (DirectShape, &'a Function, &'a CompiledUnit);

impl DirectSet {
    /// Keeps, of the functions that qualify on their own (`shapes`, each
    /// with its function), those that still reach a `return` without a
    /// restart when calls of functions outside the set restart, and so do
    /// writes (and calls of forms that may write) that some restart could
    /// follow.
    pub(crate) fn build(
        mut shapes: HashMap<(usize, u32), Candidate<'_>>,
        framed: Option<i64>,
    ) -> Self {
        let mut outside: Vec<((usize, u32), Candidate<'_>)> = Vec::new();
        loop {
            let effectful = effectful_forms(&shapes);
            let mut dropped = Vec::new();
            for (&key, (shape, function, unit)) in &shapes {
                let (dead, _) = restarts(shape, (function, unit), &shapes, &effectful);
                if shape.plan(function, dead.clone()).is_none() {
                    if explaining() {
                        eprintln!(
                            "EXPLAIN\t{}\t{}\tRESTARTS {}",
                            unit.file,
                            function.name,
                            restart_reasons(shape, function, &dead)
                        );
                    }
                    dropped.push(key);
                }
            }
            if dropped.is_empty() {
                break;
            }
            for key in dropped {
                if let Some(candidate) = shapes.remove(&key) {
                    outside.push((key, candidate));
                }
            }
        }
        let effectful = effectful_forms(&shapes);
        let layouts: Vec<((usize, u32), Layout, bool)> = shapes
            .iter()
            .filter_map(|(&key, (shape, function, unit))| {
                let (dead, guard_this) = restarts(shape, (function, unit), &shapes, &effectful);
                Some((key, shape.plan(function, dead)?, guard_this))
            })
            .collect();
        let functions: HashMap<(usize, u32), (&Function, &CompiledUnit)> = shapes
            .iter()
            .map(|(&key, (_, function, unit))| (key, (*function, *unit)))
            .collect();
        // Functions left without a direct form get a framed body when
        // enough of their code runs in Rust (calls of forms above all).
        let mut framed_bodies = HashMap::new();
        if let Some(min_score) = framed {
            for (key, (mut shape, function, unit)) in outside {
                let dead = dead_calls(&shape, &shapes);
                let writing: BTreeSet<u32> = shape
                    .calls
                    .iter()
                    .filter(|(_, callee)| effectful.contains(&(callee.unit, callee.ordinal)))
                    .map(|(&at, _)| at)
                    .collect();
                if let Some(layout) = shape.plan_framed(function, &dead, &writing, min_score) {
                    if explaining()
                        && let Some(plan) = &layout.framed
                    {
                        eprintln!(
                            "EXPLAIN\t{}\t{}\tFRAMED native={} direct={} islands={} resumes={}",
                            unit.file,
                            function.name,
                            plan.native,
                            plan.direct_calls,
                            plan.islands.len(),
                            plan.resumes.len()
                        );
                    }
                    shape.layout = layout;
                    shape.borrowed = 0;
                    framed_bodies.insert(key, shape);
                }
            }
        }
        let mut set = Self {
            shapes: shapes
                .into_iter()
                .map(|(key, (shape, _, _))| (key, shape))
                .collect(),
            framed: framed_bodies,
        };
        for (key, layout, guard_this) in layouts {
            if let Some(shape) = set.shapes.get_mut(&key) {
                shape.layout = layout;
                shape.guard_this = guard_this;
                shape.effectful = effectful.contains(&key);
            }
        }
        // Which parameters each form only reads: its code, written as if it
        // borrowed every parameter, notes the ones it changes.
        let mut borrowed = Vec::with_capacity(functions.len());
        for (&key, &(function, unit)) in &functions {
            let body = BodyRef {
                unit: key.0,
                ordinal: key.1,
            };
            let changed =
                probe_changed_params(&mut String::new(), (key.0, unit), (key.1, function), &set);
            let Some(shape) = set.get(body) else {
                continue;
            };
            let mut mask = 0u64;
            for (index, parameter) in function.parameters.iter().enumerate().take(shape.params) {
                // An `int` sent to a `float` parameter becomes a float in
                // place: such a parameter is the form's own.
                let widens = parameter.ty.is_none_or(|ty| {
                    unit.types
                        .get(ty.index())
                        .is_none_or(|ty| ty.mask.intersects(phera_bytecode::TypeMask::FLOAT))
                });
                if changed & (1 << index) == 0 && !(parameter.ty.is_some() && widens) {
                    mask |= 1 << index;
                }
            }
            borrowed.push((key, mask));
        }
        for (key, mask) in borrowed {
            if let Some(shape) = set.shapes.get_mut(&key) {
                shape.borrowed = mask;
            }
        }
        set
    }

    /// The shape of `body`'s direct form, if it has one.
    pub(crate) fn get(&self, body: BodyRef) -> Option<&DirectShape> {
        self.shapes.get(&(body.unit, body.ordinal))
    }

    /// The shape of `body`'s framed body, if it has one (then it has no
    /// direct form).
    pub(crate) fn framed(&self, body: BodyRef) -> Option<&DirectShape> {
        self.framed.get(&(body.unit, body.ordinal))
    }
}

/// The calls of `shape` whose callee has no direct form in `shapes`.
fn dead_calls<T>(shape: &DirectShape, shapes: &HashMap<(usize, u32), T>) -> BTreeSet<u32> {
    shape
        .calls
        .iter()
        .filter(|(_, callee)| !shapes.contains_key(&(callee.unit, callee.ordinal)))
        .map(|(&ip, _)| ip)
        .collect()
}

/// Whether `PHERA_EXPLAIN_DIRECT` asks for each function without a direct
/// form and why, on standard error (`EXPLAIN\tfile\tname\twhy`).
pub(crate) fn explaining() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("PHERA_EXPLAIN_DIRECT").is_some())
}

/// Why a function has no shape of a direct form: the first property of it
/// that rules one out, or the first instruction the form cannot lower.
pub(crate) fn noshape_reason(function: &Function) -> String {
    let reasons = [
        (function.is_generator, "generator"),
        (function.returns_reference, "returns_reference"),
        (function.dynamic_scope, "dynamic_scope"),
        (function.observes_arguments, "observes_args"),
        (function.captures != 0, "captures"),
        (function.registers > MAX_DIRECT_REGISTERS, "registers"),
        (function.name.starts_with('{'), "closure"),
        (
            function.argument_layout != ArgumentLayout::Fixed,
            "argument_layout",
        ),
        (function.parameters.len() > MAX_DIRECT_PARAMS, "params"),
        (
            function
                .parameters
                .iter()
                .any(|parameter| parameter.by_reference || parameter.variadic),
            "by_ref_or_variadic",
        ),
    ];
    match reasons.iter().find(|(hit, _)| *hit) {
        Some((_, why)) => (*why).to_owned(),
        None => "shape".to_owned(),
    }
}

/// The instructions a form restarts at (by opcode), and its calls of
/// functions without a direct form or of forms that write.
fn restart_reasons(shape: &DirectShape, function: &Function, dead: &BTreeSet<u32>) -> String {
    let mut reasons = Vec::new();
    for (ip, edges) in shape.graph.iter().enumerate() {
        if matches!(edges, Edges::Restart) {
            let text = format!("{:?}", function.instructions[ip]);
            let name = text.split([' ', '{', '(']).next().unwrap_or("?").to_owned();
            reasons.push(format!("{name}@{ip}"));
        }
    }
    for &ip in dead {
        let why = if shape.writes.contains_key(&ip) {
            "write-then-restart"
        } else {
            "call-nondirect"
        };
        reasons.push(format!("{why}@{ip}"));
    }
    reasons.join(",")
}

/// The forms of `shapes` that may have written a property when they
/// answer: those with writes of their own, and those calling such a form.
/// (A form whose writes all restart counts too; that only keeps more of its
/// callers' code from restarting after the call.)
fn effectful_forms(shapes: &HashMap<(usize, u32), Candidate<'_>>) -> BTreeSet<(usize, u32)> {
    let mut effectful: BTreeSet<(usize, u32)> = shapes
        .iter()
        .filter(|(_, (shape, _, _))| !shape.writes.is_empty())
        .map(|(&key, _)| key)
        .collect();
    loop {
        let mut changed = false;
        for (&key, (shape, _, _)) in shapes {
            if !effectful.contains(&key)
                && shape
                    .calls
                    .values()
                    .any(|callee| effectful.contains(&(callee.unit, callee.ordinal)))
            {
                effectful.insert(key);
                changed = true;
            }
        }
        if !changed {
            return effectful;
        }
    }
}

/// The positions where `shape`'s form restarts besides its restart
/// instructions: calls of functions without a direct form, and writes or
/// calls of forms in `effectful` that some restart could follow. Also
/// whether the code after some write reads `$this`.
fn restarts(
    shape: &DirectShape,
    (function, unit): (&Function, &CompiledUnit),
    shapes: &HashMap<(usize, u32), Candidate<'_>>,
    effectful: &BTreeSet<(usize, u32)>,
) -> (BTreeSet<u32>, bool) {
    let mut dead = dead_calls(shape, shapes);
    let mut guard_this = false;
    let mut effects: Vec<(u32, u32)> = shape
        .writes
        .iter()
        .map(|(&head, run)| (head, run.last().copied().unwrap_or(head) + 1))
        .collect();
    for (&at, callee) in &shape.calls {
        if dead.contains(&at) || !effectful.contains(&(callee.unit, callee.ordinal)) {
            continue;
        }
        let after = match function.instructions.get(at as usize) {
            Some(Instruction::CallMethod { site, .. }) => function
                .method_sites
                .get(site.index())
                .map_or(at + 1, |site| site.after.0),
            _ => at + 1,
        };
        effects.push((at, after));
    }
    for (at, after) in effects {
        match tail_safe(unit, function, after, shape.kept) {
            Some(this) => guard_this |= this,
            None => {
                dead.insert(at);
            }
        }
    }
    (dead, guard_this)
}

/// What a register holds in the code after a write, as far as returning
/// it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Known {
    Null,
    Bool(bool),
    Int,
    Float,
    Object,
}

/// Whether the code from `start` (right after a write, or a call of a form
/// that may write) returns on every path without a restart: a straight
/// line of loads of literals and of `$this`, clears and forward jumps that
/// returns `$this`, a literal or nothing, which the declared return type
/// takes as it is. `Some(true)` when it reads `$this` (the form then
/// checks at its start that it has one), `None` when the code could
/// restart: then the write must not be made there, and restarts instead.
fn tail_safe(unit: &CompiledUnit, function: &Function, start: u32, kept: u64) -> Option<bool> {
    use Instruction as I;
    let insts = &function.instructions;
    let mut at = start as usize;
    let mut known: Vec<(Reg, Known)> = Vec::new();
    let mut this = false;
    let fits = |value: Known| -> bool {
        let Some(ty) = function.return_type else {
            return true;
        };
        let Some(ty) = unit.types.get(ty.index()) else {
            return false;
        };
        use phera_bytecode::TypeMask as M;
        let mask = ty.mask;
        match value {
            Known::Null => mask.intersects(M::NULL) || mask.intersects(M::VOID),
            Known::Bool(true) => mask.intersects(M::TRUE),
            Known::Bool(false) => mask.intersects(M::FALSE),
            Known::Int => mask.intersects(M::INT) || mask.intersects(M::FLOAT),
            Known::Float => mask.intersects(M::FLOAT),
            Known::Object => mask.intersects(M::OBJECT),
        }
    };
    for _ in 0..64 {
        let inst = *insts.get(at)?;
        let mut set = |reg: Reg, value: Known| {
            known.retain(|&(other, _)| other != reg);
            known.push((reg, value));
        };
        match inst {
            I::Nop => {}
            I::Clear { reg } => known.retain(|&(other, _)| other != reg),
            I::ClearSet { registers } => {
                known.retain(|&(other, _)| !registers.iter().any(|reg| reg == other));
            }
            I::LoadInt { dst, .. } => set(dst, Known::Int),
            I::LoadBool { dst, value } => set(dst, Known::Bool(value)),
            I::LoadNull { dst } => set(dst, Known::Null),
            I::LoadConst { dst, constant } => {
                let value = match unit.constants.get(constant.index())? {
                    Constant::Null => Known::Null,
                    Constant::Bool(value) => Known::Bool(*value),
                    Constant::Int(_) => Known::Int,
                    Constant::Float(_) => Known::Float,
                    _ => return None,
                };
                set(dst, value);
            }
            I::FetchThis { dst } => {
                this = true;
                set(dst, Known::Object);
            }
            I::Jump { target } if target.0 as usize > at => {
                at = target.0 as usize;
                continue;
            }
            I::Return { src } => {
                // A parameter the form keeps returns as it is when no
                // return type converts it.
                if function.return_type.is_none()
                    && src.index() < 64
                    && kept & (1 << src.index()) != 0
                    && !known.iter().any(|&(reg, _)| reg == src)
                {
                    return Some(this);
                }
                let &(_, value) = known.iter().find(|&&(reg, _)| reg == src)?;
                return fits(value).then_some(this);
            }
            I::ReturnNull => return fits(Known::Null).then_some(this),
            _ => return None,
        }
        at += 1;
    }
    None
}

/// The text of the call of `callee`'s direct form from a canonical body of
/// unit `from`: each argument is a pair of expressions, an `Option<Value>`
/// for a parameter the callee owns and an `Option<&Value>` for one it
/// borrows; `this` is an `Option<&Value>` expression, `called` a
/// `DirectClass` one.
pub(crate) fn call_expr(
    callee: BodyRef,
    shape: &DirectShape,
    from: usize,
    (function, this, called): (&str, &str, &str),
    args: &[(String, String)],
) -> String {
    let fast = item_path(callee.unit, from, &fast_name(callee.unit, callee.ordinal));
    let mut text = format!("{fast}::<G>(ctx, {function}, {this}, {called}, depth");
    for index in 0..shape.params {
        match args.get(index) {
            Some((_, borrowed)) if shape.borrows(index) => {
                let _ = write!(text, ", {borrowed}");
            }
            Some((owned, _)) => {
                let _ = write!(text, ", {owned}");
            }
            None => text.push_str(", None"),
        }
    }
    text.push(')');
    text
}

/// The canonical body that `callee`'s direct form is generated next to,
/// named from unit `from`: what a direct call checks the callee runs.
pub(crate) fn expected_body(callee: BodyRef, from: usize) -> String {
    format!("{}::<false>", callee.path_from(from))
}

/// Whether the static call whose `Call` is at `call` binds late
/// (`static::f()`), for a canonical body's direct attempt.
pub(crate) fn binds_late(unit: &CompiledUnit, function: &Function, init: u32) -> bool {
    match function.instructions.get(init as usize) {
        Some(&Instruction::InitStaticCall { class, .. }) => {
            unit.symbols.get(class.index()).is_some_and(|symbol| {
                symbol
                    .name
                    .trim_start_matches('\\')
                    .eq_ignore_ascii_case("static")
            })
        }
        _ => false,
    }
}

/// Direct forms of at most this many instructions are marked `#[inline]`:
/// small getters and setters fold into their callers across units, while
/// larger forms stay one copy each (instruction-cache footprint).
const INLINE_INSTRUCTIONS: u32 = 32;

/// [`INLINE_INSTRUCTIONS`], or `PHERA_DIRECT_INLINE` when set (a knob for
/// measuring the instruction-cache trade-off; `0` inlines nothing).
fn inline_instructions() -> u32 {
    static LIMIT: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::env::var("PHERA_DIRECT_INLINE")
            .ok()
            .and_then(|limit| limit.parse().ok())
            .unwrap_or(INLINE_INSTRUCTIONS)
    })
}

/// Writes the direct form of function `ordinal` of unit `unit_index`.
pub(crate) fn lower_direct(
    out: &mut String,
    unit: (usize, &CompiledUnit),
    function: (u32, &Function),
    set: &DirectSet,
) {
    write_direct(out, unit, function, set, Mode::Form);
}

/// Writes the framed body of function `ordinal` of unit `unit_index` (see
/// [`framed`]): `framed_u{unit}_f{ordinal}`, with its restart tally and its
/// resume positions as statics of the module.
pub(crate) fn lower_framed(
    out: &mut String,
    unit: (usize, &CompiledUnit),
    function: (u32, &Function),
    set: &DirectSet,
) {
    write_direct(out, unit, function, set, Mode::Framed);
}

/// The Rust name of the framed body of function `ordinal` of unit `unit`.
pub(crate) fn framed_name(unit: usize, ordinal: u32) -> String {
    format!("framed_u{unit}_f{ordinal}")
}

/// The name of the resume positions of a framed body (a static bitset).
pub(crate) fn resumes_name(unit: usize, ordinal: u32) -> String {
    format!("RESUMES_U{unit}_F{ordinal}")
}

/// The restart tally of `body`, named from its own module.
pub(crate) fn own_restarts(body: BodyRef) -> String {
    restarts_name(body.unit, body.ordinal)
}

/// What [`write_direct`] writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// A direct form.
    Form,
    /// A direct form borrowing every parameter, for the parameters it
    /// changes.
    Probe,
    /// A framed body.
    Framed,
}

/// The parameters (bitset) that the direct form of function `ordinal` of
/// unit `unit_index` writes, takes or changes, written as if it borrowed
/// them all into `scratch`.
fn probe_changed_params(
    scratch: &mut String,
    unit: (usize, &CompiledUnit),
    function: (u32, &Function),
    set: &DirectSet,
) -> u64 {
    write_direct(scratch, unit, function, set, Mode::Probe)
}

/// Writes a direct form; with `probe`, every parameter is borrowed and the
/// answer is the parameters the code changes.
#[allow(clippy::too_many_lines)]
fn write_direct(
    out: &mut String,
    (unit_index, unit): (usize, &CompiledUnit),
    (ordinal, function): (u32, &Function),
    set: &DirectSet,
    mode: Mode,
) -> u64 {
    let body = BodyRef {
        unit: unit_index,
        ordinal,
    };
    let probe = mode == Mode::Probe;
    let shape = if mode == Mode::Framed {
        set.framed(body)
    } else {
        set.get(body)
    };
    let Some(shape) = shape else {
        return 0;
    };
    let layout = &shape.layout;
    let plan = if mode == Mode::Framed {
        layout.framed.as_ref()
    } else {
        None
    };
    let all_params = if shape.params >= 64 {
        u64::MAX
    } else {
        (1u64 << shape.params) - 1
    };
    let mut emitter = Direct {
        out: String::new(),
        unit_index,
        unit,
        function,
        shape,
        set,
        used: vec![0; (function.registers as usize).div_ceil(64) + 1],
        slots: Vec::new(),
        iterators: BTreeSet::new(),
        fused: None,
        budgeted: false,
        borrowed: if probe { all_params } else { shape.borrowed },
        changed: 0,
        framed: plan.is_some(),
        take_clears: BTreeMap::new(),
    };
    let insts = &function.instructions;
    // Scope events: closings (innermost first) and openings (outermost
    // first) before each position.
    let mut opens: BTreeMap<u32, Vec<Scope>> = BTreeMap::new();
    let mut closes: BTreeMap<u32, Vec<Scope>> = BTreeMap::new();
    for &scope in &layout.scopes {
        opens.entry(scope.open).or_default().push(scope);
        closes.entry(scope.close).or_default().push(scope);
    }
    for list in closes.values_mut() {
        // Scopes were sorted outermost first; close in reverse.
        list.sort_by_key(|scope| {
            (
                std::cmp::Reverse(scope.open),
                scope.close,
                std::cmp::Reverse(scope.looping),
            )
        });
    }
    let mut ip = 0usize;
    let mut skip = BTreeSet::new();
    while ip <= insts.len() {
        let at = ip as u32;
        for scope in closes.get(&at).map(Vec::as_slice).unwrap_or(&[]) {
            if scope.looping {
                let _ = writeln!(emitter.out, "    break 'l{}; }}", scope.label);
            } else {
                let _ = writeln!(emitter.out, "    }}");
            }
        }
        for scope in opens.get(&at).map(Vec::as_slice).unwrap_or(&[]) {
            if scope.looping {
                let _ = writeln!(emitter.out, "    'l{}: loop {{", scope.label);
            } else {
                let _ = writeln!(emitter.out, "    'b{}: {{", scope.label);
                if layout.entries.values().any(|&test| test == scope.label)
                    && layout.scopes.iter().any(|other| {
                        other.looping && other.open == scope.open && other.close > scope.close
                    })
                {
                    let _ = writeln!(
                        emitter.out,
                        "    if skip{0} {{ skip{0} = false; break 'b{0}; }}",
                        scope.label
                    );
                }
            }
        }
        if at == 0
            && let Some(plan) = plan
        {
            // A framed body enters at the start or at a resume position.
            if plan.resumes.is_empty() {
                emitter.line("if entry != 0 { return None; }");
            } else {
                let mut arms = String::new();
                for resume in &plan.resumes {
                    let _ = write!(arms, " {resume} => break 'b{resume},");
                }
                emitter.line(&format!(
                    "match core::mem::replace(&mut entry, 0) {{ 0 => {{}}{arms} _ => return None, }}"
                ));
            }
        }
        if ip == insts.len() {
            break;
        }
        if !layout.is_live(at) || skip.contains(&at) {
            ip += 1;
            continue;
        }
        if let Some(plan) = plan {
            if let Some(&exit) = plan.islands.get(&at) {
                // An island: the interpreter takes the frame here.
                emitter.line(&format!("at = {exit}; return None;"));
                ip += 1;
                continue;
            }
            // The position a hand-over from here goes to. The branch of a
            // fused boolean keeps its instruction's: no register holds the
            // boolean.
            if !(at > 0 && layout.fused.contains(&(at - 1))) {
                let deopt = plan.deopt_at.get(&at).copied().unwrap_or(at);
                emitter.line(&format!("at = {deopt};"));
            }
        } else if matches!(shape.graph[ip], Edges::Restart)
            || layout.dead_calls.contains(&at)
            || layout.doomed(at)
        {
            emitter.line("return None;");
            ip += 1;
            continue;
        }
        // `return <literal>` compiles to a load into a fresh register and
        // a return of it; returning the literal itself keeps the register
        // (and its drop at every other return) out of the Rust function.
        if let Some((dst, value)) = emitter.literal(insts[ip])
            && let Some(&Instruction::Return { src }) = insts.get(ip + 1)
            && src == dst
            && !layout.targets.contains(&(at + 1))
            && !opens.contains_key(&(at + 1))
            && !closes.contains_key(&(at + 1))
        {
            emitter.returning(&value);
            skip.insert(at + 1);
            ip += 1;
            continue;
        }
        if let Some(run) = shape.writes.get(&at) {
            emitter.write_run(run);
            // The other writes of the run are made with the first.
            skip.extend(run.iter().skip(1).copied());
        } else if let Instruction::CallMethod { site, .. } = insts[ip] {
            emitter.call_method(at, site.index());
        } else {
            emitter.instruction(at, insts[ip]);
        }
        ip += 1;
    }
    // Falling off the end of the code is never expected.
    let _ = writeln!(emitter.out, "    return None;");
    if probe {
        return emitter.changed;
    }
    if let Some(plan) = plan {
        write_framed(
            out,
            (unit_index, ordinal),
            function,
            (shape, plan),
            &emitter,
        );
        return 0;
    }

    let fast = fast_name(unit_index, ordinal);
    let restarts = restarts_name(unit_index, ordinal);
    let mut params = String::new();
    let mut args = String::new();
    for index in 0..shape.params {
        let ty = if shape.borrows(index) {
            "Option<&Value>"
        } else {
            "Option<Value>"
        };
        let _ = write!(params, ", a{index}: {ty}");
        let _ = write!(args, ", a{index}");
    }
    let signature = format!(
        "<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32{params}) -> Option<Value>"
    );
    let _ = writeln!(
        out,
        "pub(crate) static {restarts}: Restarts = Restarts::new();\n"
    );
    let _ = writeln!(
        out,
        "// PHP: {} (direct form)",
        function.name.replace(['\n', '\r'], " ")
    );
    if shape.live_count() <= inline_instructions() {
        let _ = writeln!(out, "#[inline]");
    }
    let _ = writeln!(out, "pub fn {fast}{signature} {{");
    let _ = writeln!(out, "    if G || {restarts}.off() {{ return None; }}");
    let _ = writeln!(
        out,
        "    if !ctx.direct_room(depth) {{ {restarts}.give_up(); return None; }}"
    );
    let _ = writeln!(
        out,
        "    let value = {fast}_body::<G>(ctx, f, this, called, depth{args});"
    );
    let _ = writeln!(out, "    {restarts}.tally(value.is_some());");
    let _ = writeln!(out, "    value");
    let _ = writeln!(out, "}}\n");
    let _ = writeln!(
        out,
        "#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]"
    );
    let _ = writeln!(out, "#[inline(always)]");
    let _ = writeln!(out, "fn {fast}_body{signature} {{");
    if shape.guard_this {
        // Code after a write reads `$this`: check it is there before
        // anything is written.
        let _ = writeln!(out, "    if this.is_none() {{ return None; }}");
    }
    for (index, parameter) in function.parameters.iter().enumerate() {
        if shape.borrows(index) {
            let _ = writeln!(out, "    let mut r{index}: Option<&Value> = a{index};");
            if parameter.ty.is_some() {
                let _ = writeln!(
                    out,
                    "    if let Some(value) = r{index} {{ if !ctx.direct_param_ref(f, {index}, value) {{ return None; }} }}"
                );
            }
            continue;
        }
        let _ = writeln!(out, "    let mut r{index}: Option<Value> = a{index};");
        if parameter.ty.is_some() {
            let _ = writeln!(
                out,
                "    if let Some(value) = r{index}.as_mut() {{ if !ctx.direct_param(f, {index}, value) {{ return None; }} }}"
            );
        }
    }
    for register in shape.params..function.registers as usize {
        if bit(&emitter.used, register) {
            let _ = writeln!(out, "    let mut r{register}: Option<Value> = None;");
        }
    }
    for (init, index) in &emitter.slots {
        let _ = writeln!(out, "    let mut s{init}_{index}: Option<Value> = None;");
    }
    for iterator in &emitter.iterators {
        let _ = writeln!(out, "    let mut it{iterator} = Iter::new();");
    }
    if emitter.budgeted {
        let _ = writeln!(out, "    let mut budget: u32 = direct::LOOP_BUDGET;");
    }
    for test in layout.entries.values().collect::<BTreeSet<_>>() {
        let _ = writeln!(out, "    let mut skip{test} = false;");
    }
    out.push_str(&emitter.out);
    let _ = writeln!(out, "}}\n");
    0
}

/// Writes the framed body (see [`framed`]) whose code `emitter` wrote: the
/// registers it uses are taken out of the frame, the code runs in a
/// closure (its `?` and `return None` are hand-overs at `at`), and every
/// local goes back before the frame goes to the interpreter.
fn write_framed(
    out: &mut String,
    (unit_index, ordinal): (usize, u32),
    function: &Function,
    (shape, plan): (&DirectShape, &framed::FramedPlan),
    emitter: &Direct<'_>,
) {
    let name = framed_name(unit_index, ordinal);
    let restarts = restarts_name(unit_index, ordinal);
    let resumes = resumes_name(unit_index, ordinal);
    let len = function.instructions.len();
    let mut words = vec![0u64; len.div_ceil(64).max(1)];
    for &resume in &plan.resumes {
        set_bit(&mut words, resume as usize);
    }
    let words: Vec<String> = words.iter().map(|word| format!("{word:#x}")).collect();
    let _ = writeln!(
        out,
        "pub(crate) static {restarts}: Restarts = Restarts::new();"
    );
    let _ = writeln!(
        out,
        "pub(crate) static {resumes}: [u64; {}] = [{}];\n",
        words.len(),
        words.join(", ")
    );
    let _ = writeln!(
        out,
        "// PHP: {} (framed body)",
        function.name.replace(['\n', '\r'], " ")
    );
    let _ = writeln!(
        out,
        "#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]"
    );
    let _ = writeln!(out, "#[inline(always)]");
    let _ = writeln!(
        out,
        "fn {name}<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {{"
    );
    let _ = writeln!(
        out,
        "    if G {{ return CompiledExit::InterpretFrame {{ ip: resume }}; }}"
    );
    let _ = writeln!(out, "    let depth = ctx.direct_depth();");
    let _ = writeln!(out, "    let f = ctx.direct_here();");
    let _ = writeln!(out, "    let called = ctx.direct_called();");
    let _ = writeln!(out, "    let lent = ctx.direct_lend_this();");
    let _ = writeln!(out, "    let this = lent.get();");
    let _ = writeln!(out, "    let mut refs = false;");
    let registers: Vec<usize> = (0..function.registers as usize)
        .filter(|&register| bit(&emitter.used, register))
        .collect();
    for &register in &registers {
        let _ = writeln!(
            out,
            "    let mut r{register}: Option<Value> = ctx.framed_take(Reg({register}), &mut refs);"
        );
    }
    for (init, index) in &emitter.slots {
        let _ = writeln!(out, "    let mut s{init}_{index}: Option<Value> = None;");
    }
    if emitter.budgeted {
        let _ = writeln!(out, "    let mut budget: u32 = direct::LOOP_BUDGET;");
    }
    for test in shape.layout.entries.values().collect::<BTreeSet<_>>() {
        let _ = writeln!(out, "    let mut skip{test} = false;");
    }
    let _ = writeln!(out, "    let mut at: u32 = resume;");
    let _ = writeln!(
        out,
        "    let done: Option<Value> = if refs {{ {restarts}.tally(false); None }} else {{ (|| -> Option<Value> {{"
    );
    let _ = writeln!(out, "    let mut entry = resume;");
    out.push_str(&emitter.out);
    let _ = writeln!(out, "    }})() }};");
    let _ = writeln!(out, "    if let Some(value) = done {{");
    let _ = writeln!(out, "        {restarts}.tally(true);");
    let _ = writeln!(out, "        ctx.direct_unlend_this(lent);");
    let _ = writeln!(out, "        return ctx.framed_return(at, value);");
    let _ = writeln!(out, "    }}");
    for &register in &registers {
        let _ = writeln!(
            out,
            "    if let Some(value) = r{register} {{ ctx.framed_put(Reg({register}), value); }}"
        );
    }
    let _ = writeln!(out, "    ctx.direct_unlend_this(lent);");
    let _ = writeln!(out, "    ctx.framed_exit(at)");
    let _ = writeln!(out, "}}\n");
}

/// One argument of a call between direct forms.
struct CallArg {
    /// The `Value` passed to a parameter the callee owns.
    owned: String,
    /// The `&Value` lent to a parameter the callee borrows.
    borrowed: String,
    /// What lets go of a lent temporary after the call.
    release: Option<String>,
}

impl CallArg {
    /// A register the caller keeps: copied, or lent.
    fn read(read: String) -> Self {
        Self {
            owned: format!("direct::copy({read})"),
            borrowed: read,
            release: None,
        }
    }
}

/// Writes the code of one direct form.
struct Direct<'a> {
    out: String,
    unit_index: usize,
    unit: &'a CompiledUnit,
    function: &'a Function,
    shape: &'a DirectShape,
    set: &'a DirectSet,
    /// Bitset of the registers the code mentions.
    used: Vec<u64>,
    /// The argument slots of static calls: `(InitStaticCall, argument)`.
    slots: Vec<(u32, usize)>,
    /// The `foreach` iterators the code mentions.
    iterators: BTreeSet<u32>,
    /// The boolean of a fused instruction, for the branch that follows it.
    fused: Option<String>,
    /// Whether a loop other than a `foreach` spends the loop budget.
    budgeted: bool,
    /// The parameters held as `Option<&Value>` (bitset).
    borrowed: u64,
    /// The parameters the code writes, takes or changes (bitset).
    changed: u64,
    /// Whether this is a framed body: a temporary a send or call moves away
    /// is copied and emptied after the call, so that a hand-over before it
    /// finds the registers as the interpreter left them.
    framed: bool,
    /// For a framed body: by the start of each call, the locals its sends
    /// move, emptied once it is made.
    take_clears: BTreeMap<u32, Vec<String>>,
}

impl Direct<'_> {
    fn line(&mut self, text: &str) {
        self.out.push_str("    ");
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// The local of register `reg`.
    fn reg(&mut self, reg: Reg) -> String {
        set_bit(&mut self.used, reg.index());
        format!("r{}", reg.index())
    }

    /// Whether register `reg` is a borrowed parameter (`Option<&Value>`).
    fn is_borrowed(&self, reg: Reg) -> bool {
        reg.index() < self.shape.params
            && reg.index() < 64
            && self.borrowed & (1 << reg.index()) != 0
    }

    /// The local of register `reg`, for code that writes, takes or changes
    /// it (an owned `Option<Value>`).
    fn reg_mut(&mut self, reg: Reg) -> String {
        if reg.index() < self.shape.params && reg.index() < 64 {
            self.changed |= 1 << reg.index();
        }
        self.reg(reg)
    }

    /// Register `reg` as an `Option<&Value>`.
    fn opt(&mut self, reg: Reg) -> String {
        let local = self.reg(reg);
        if self.is_borrowed(reg) {
            local
        } else {
            format!("{local}.as_ref()")
        }
    }

    /// The value register `reg` holds, borrowed (restart when unset: PHP
    /// would warn).
    fn read(&mut self, reg: Reg) -> String {
        format!("{}?", self.opt(reg))
    }

    /// Writes the value of expression `value` into register `reg`.
    fn write(&mut self, reg: Reg, value: &str) {
        let local = self.reg_mut(reg);
        self.line(&format!(
            "{{ let value = {value}; direct::set(&mut {local}, value); }}"
        ));
    }

    /// Empties register `reg`.
    fn clear(&mut self, reg: Reg) {
        if self.is_borrowed(reg) {
            let local = self.reg(reg);
            self.line(&format!("{local} = None;"));
        } else {
            let local = self.reg_mut(reg);
            self.line(&format!("direct::clear(&mut {local});"));
        }
    }

    /// A run of property writes (see [`DirectShape::writes`]): each is
    /// checked, then all are made, then the clears of the run and the
    /// results of the writes follow in order. Nothing after a run can
    /// restart (see [`tail_safe`]), and a check that fails restarts before
    /// any write.
    fn write_run(&mut self, run: &[u32]) {
        let function = self.function;
        let mut object = String::new();
        let mut values = Vec::new();
        for &at in run {
            let inst = function.instructions[at as usize];
            let Some(write) = prop_write(function, inst) else {
                continue;
            };
            if object.is_empty() {
                object = match write.object {
                    Some(reg) => self.read(reg),
                    None => "this?".to_owned(),
                };
            }
            let path = match inst {
                Instruction::AssignProp { path, .. }
                | Instruction::AssignPathFromLocal { path, .. } => path.0,
                _ => unreachable!(),
            };
            values.push((path, self.read(write.src)));
        }
        let mut text = format!("{{ let object = {object};");
        for (index, (_, value)) in values.iter().enumerate() {
            let _ = write!(text, " let v{index} = {value};");
        }
        if let [(path, _)] = values.as_slice() {
            let _ = write!(
                text,
                " ctx.direct_assign_prop(f, PathId({path}), object, v0)?;"
            );
        } else {
            for (index, (path, _)) in values.iter().enumerate() {
                let _ = write!(
                    text,
                    " let w{index} = ctx.direct_prop_write(f, PathId({path}), object, v{index})?;"
                );
            }
            for index in 0..values.len() {
                let _ = write!(text, " direct::commit_prop(object, w{index});");
            }
        }
        self.line(&text);
        let mut index = 0;
        for &at in run {
            let inst = function.instructions[at as usize];
            match prop_write(function, inst) {
                Some(write) => {
                    if let Some(dst) = write.dst
                        && !cleared_next(function, at + 1, dst)
                    {
                        let dst = self.reg_mut(dst);
                        self.line(&format!("direct::set(&mut {dst}, direct::copy(v{index}));"));
                    }
                    index += 1;
                }
                None => self.instruction(at, inst),
            }
        }
        self.line("}");
    }

    /// The iterator local of `foreach` iterator `iter`.
    fn iterator(&mut self, iter: u32) -> String {
        self.iterators.insert(iter);
        format!("it{iter}")
    }

    /// The jump from `from` to `target`: out of a block, or back to the
    /// head of a loop (a round of a loop other than a `foreach` spends one
    /// unit of the budget, and the form restarts once it has none left).
    fn goto(&mut self, from: u32, target: u32) -> String {
        if self.shape.layout.entries.get(&from) == Some(&target)
            && !self.shape.layout.doomed(target)
        {
            // Into the loop below at its test (see `Layout::entries`).
            format!("skip{target} = true;")
        } else if target != from + 1 && self.shape.layout.doomed(target) {
            // Every path from there restarts: restart here.
            "return None;".to_owned()
        } else if target == from + 1 {
            // The planner treats this edge as fallthrough and gives it no label.
            String::new()
        } else if target <= from {
            let head = self.function.instructions[target as usize];
            if is_loop_head(head) {
                format!("continue 'l{target};")
            } else {
                self.budgeted = true;
                format!("budget = budget.checked_sub(1)?; continue 'l{target};")
            }
        } else {
            format!("break 'b{target};")
        }
    }

    /// The register and value of an instruction that loads a literal.
    fn literal(&self, inst: Instruction) -> Option<(Reg, String)> {
        match inst {
            Instruction::LoadInt { dst, value } => Some((dst, format!("Value::Int({value}i64)"))),
            Instruction::LoadBool { dst, value } => Some((dst, format!("Value::Bool({value})"))),
            Instruction::LoadNull { dst } => Some((dst, "Value::Null".to_owned())),
            Instruction::LoadConst { dst, constant } => {
                Some((dst, self.constant(constant.index())))
            }
            _ => None,
        }
    }

    fn constant(&self, id: usize) -> String {
        match self.unit.constants.get(id) {
            Some(Constant::Null) => "Value::Null".to_owned(),
            Some(Constant::Bool(value)) => format!("Value::Bool({value})"),
            Some(Constant::Int(value)) => format!("Value::Int({value}i64)"),
            Some(Constant::Float(value)) => {
                format!("Value::Float(f64::from_bits({:#x}))", value.to_bits())
            }
            _ => format!("ctx.direct_const(f, ConstId({id}))?"),
        }
    }

    fn returning(&mut self, value: &str) {
        self.returning_from(value, None);
    }

    /// [`Self::returning`] of a value moved out of local `from`, which a
    /// framed body puts back when the return hands over.
    fn returning_from(&mut self, value: &str, from: Option<&str>) {
        if self.function.return_type.is_some() {
            let restore = match from {
                Some(local) if self.framed => format!("{local} = Some(value); "),
                _ => String::new(),
            };
            self.line(&format!(
                "{{ let mut value = {value}; if !ctx.direct_return(f, &mut value) {{ {restore}return None; }} return Some(value); }}"
            ));
        } else {
            self.line(&format!("return Some({value});"));
        }
    }

    /// The code that empties, after a call a framed body made, what the
    /// call moved away (see [`Direct::framed`]).
    fn clears(&mut self, regs: &[Reg]) -> String {
        let mut text = String::new();
        if !self.framed {
            return text;
        }
        for &reg in regs {
            let local = self.reg_mut(reg);
            let _ = write!(text, " direct::clear(&mut {local});");
        }
        text
    }

    /// The call of `callee`'s direct form with `this`, `called` and
    /// arguments, and the code to run after it returns: each argument is
    /// lent to a parameter the callee borrows (a temporary lent that way is
    /// let go of after the call, as the callee would have) and moved or
    /// copied into any other.
    fn call(
        &self,
        callee: BodyRef,
        (this, called): (&str, &str),
        args: &[CallArg],
    ) -> (String, String) {
        let Some(shape) = self.set.get(callee) else {
            return ("None::<Value>?".to_owned(), String::new());
        };
        let fast = item_path(
            callee.unit,
            self.unit_index,
            &fast_name(callee.unit, callee.ordinal),
        );
        let mut text = format!("{fast}::<G>(ctx, g, {this}, {called}, depth + 1");
        let mut after = String::new();
        for index in 0..shape.params {
            match args.get(index) {
                Some(arg) if shape.borrows(index) => {
                    let _ = write!(text, ", Some({})", arg.borrowed);
                    if let Some(clear) = &arg.release {
                        let _ = write!(after, " {clear}");
                    }
                }
                Some(arg) => {
                    let _ = write!(text, ", Some({})", arg.owned);
                }
                None => text.push_str(", None"),
            }
        }
        text.push_str(")?");
        (text, after)
    }

    /// A callee whose form turned itself off restarts the caller before
    /// it looks anything up or copies an argument.
    fn skip_off(&mut self, callee: BodyRef) {
        if self.set.get(callee).is_some() {
            let restarts = restarts_path(callee, self.unit_index);
            self.line(&format!("if {restarts}.off() {{ return None; }}"));
        }
    }

    fn call_method(&mut self, ip: u32, site: usize) {
        let function = self.function;
        let site_id = site;
        let site = function.method_sites[site];
        if self.shape.native_methods.contains(&ip) {
            self.native_method(ip, site_id);
            return;
        }
        let Some(&callee) = self.shape.calls.get(&ip) else {
            self.line("return None;");
            return;
        };
        self.skip_off(callee);
        let receiver = self.read(site.receiver);
        let args: Vec<CallArg> = function
            .site_arguments
            .get(site.argument_range())
            .unwrap_or_default()
            .iter()
            .map(|argument| CallArg::read(self.read(argument.register())))
            .collect();
        let argc = args.len();
        let expected = expected_body(callee, self.unit_index);
        let (call, mut after) = self.call(callee, ("Some(receiver)", "DirectClass::NONE"), &args);
        let inst = function.instructions[ip as usize];
        let dst = match inst {
            Instruction::CallMethod { dst, .. } => dst,
            _ => return,
        };
        let taken = framed::taken_by(function, inst);
        after.push_str(&self.clears(&taken));
        let dst = self.reg_mut(dst);
        self.line(&format!(
            "{{ let receiver = {receiver}; let g = ctx.direct_method(f, MethodSiteId({site_id}), receiver, {argc}, {expected})?; let value = {call};{after} direct::set(&mut {dst}, value); }}"
        ));
        if site.after.0 != ip + 1 {
            let goto = self.goto(ip, site.after.0);
            self.line(&goto);
        }
    }

    /// `CallMethod` of a native method that only reads.
    fn native_method(&mut self, ip: u32, site_id: usize) {
        let function = self.function;
        let site = function.method_sites[site_id];
        let receiver = self.read(site.receiver);
        let args: Vec<String> = function
            .site_arguments
            .get(site.argument_range())
            .unwrap_or_default()
            .iter()
            .map(|argument| {
                let read = self.read(argument.register());
                format!("Some(direct::copy({read}))")
            })
            .collect();
        let inst = function.instructions[ip as usize];
        let dst = match inst {
            Instruction::CallMethod { dst, .. } => dst,
            _ => return,
        };
        let taken = framed::taken_by(function, inst);
        let clears = self.clears(&taken);
        let dst = self.reg_mut(dst);
        self.line(&format!(
            "{{ let value = ctx.direct_native_method(f, MethodSiteId({site_id}), {receiver}, &[{}])?;{clears} direct::set(&mut {dst}, value); }}",
            args.join(", ")
        ));
        if site.after.0 != ip + 1 {
            let goto = self.goto(ip, site.after.0);
            self.line(&goto);
        }
    }

    /// Before the first comparison of a `switch` over literal cases, the
    /// `match` the canonical body has too (see [`crate::switches`]). With a
    /// default the `match` takes every integer (or string) subject and any
    /// other restarts, so the comparisons below it are dead code; without
    /// one they stay for the subjects it does not take.
    fn switch(&mut self, ip: u32) {
        if !self.shape.switches.contains_key(&ip) {
            return;
        }
        if let Some(switch) = switches::int_switch(self.function, ip) {
            let subject = self.opt(switch.subject);
            self.line(&format!("match direct::switch_int({subject}) {{"));
            for (value, target) in switch.cases {
                let goto = self.goto(ip, target);
                self.line(&format!("    Some({value}) => {{ {goto} }}"));
            }
            if let Some(default) = switch.default {
                let goto = self.goto(ip, default);
                self.line(&format!("    Some(_) => {{ {goto} }}"));
                // Any other subject restarts: the comparisons below never
                // run and leave the generated code.
                self.line("    None => return None,");
            } else {
                self.line("    _ => {}");
            }
            self.line("}");
            return;
        }
        let all = &self.shape.jump_targets;
        let Some(switch) =
            switches::string_switch(self.unit, self.function, ip, |at| all.contains(&at))
        else {
            return;
        };
        let subject = self.opt(switch.subject);
        let temp = switch.temp;
        self.line(&format!("match direct::switch_str({subject}) {{"));
        // The first case's load already ran; another case leaves its own
        // constant in the case register, as the comparisons would.
        for (arm, case) in switch.cases.iter().enumerate() {
            let goto = self.goto(ip, case.target);
            let bytes = fmt_byte_string(case.bytes);
            if arm == 0 {
                self.line(&format!("    Some({bytes}) => {{ {goto} }}"));
            } else {
                let value = self.constant(case.constant as usize);
                let local = self.reg_mut(temp);
                self.line(&format!(
                    "    Some({bytes}) => {{ direct::set(&mut {local}, {value}); {goto} }}"
                ));
            }
        }
        if let Some(default) = switch.default {
            let value = self.constant(switch.last_load.1 as usize);
            let local = self.reg_mut(temp);
            let goto = self.goto(ip, default);
            self.line(&format!(
                "    Some(_) => {{ direct::set(&mut {local}, {value}); {goto} }}"
            ));
            self.line("    None => return None,");
        } else {
            self.line("    _ => {}");
        }
        self.line("}");
    }

    /// The Rust `bool` of an instruction that computes one (see
    /// [`bool_def`]), restarting where the instruction would.
    fn bool_expr(&mut self, inst: Instruction) -> Option<String> {
        use Instruction as I;
        Some(match inst {
            I::BuiltinUnary {
                op: BuiltinUnary::TypeCheck(mask),
                src,
                ..
            }
            | I::NamespacedBuiltin {
                op: BuiltinUnary::TypeCheck(mask),
                src,
                ..
            } => {
                let src = self.read(src);
                format!("direct::type_check(TypeMask({}), {src})?", mask.0)
            }
            I::InstanceOf { src, class, .. } => {
                let src = self.read(src);
                format!(
                    "ctx.direct_instance_of(f, SymbolId({}), (this, called), {src})?",
                    class.0
                )
            }
            I::ArrayKeyExists { key, array, .. } => {
                let (key, array) = (self.read(key), self.read(array));
                format!("direct::key_exists({key}, {array})?")
            }
            I::InLiteralArray {
                needle,
                haystack,
                strict,
                ..
            } => {
                let needle = self.read(needle);
                format!(
                    "ctx.direct_in_literal(f, ConstId({}), {needle}, {strict})?",
                    haystack.0
                )
            }
            I::Unary {
                op: UnaryOp::Not,
                src,
                ..
            } => {
                let src = self.read(src);
                format!("!direct::truthy({src})")
            }
            I::Binary { op, lhs, rhs, .. } if is_comparison(op) => {
                let (lhs, rhs) = (self.read(lhs), self.read(rhs));
                format!("direct::holds({}, {lhs}, {rhs})?", fmt_binary_op(op))
            }
            I::BinaryInt { op, lhs, rhs, .. } if is_comparison(op) => {
                let lhs = self.read(lhs);
                format!(
                    "direct::holds({}, {lhs}, &Value::Int({rhs}i64))?",
                    fmt_binary_op(op)
                )
            }
            _ => return None,
        })
    }

    fn instruction(&mut self, ip: u32, inst: Instruction) {
        use Instruction as I;
        if self.shape.layout.fused.contains(&ip)
            && let Some(test) = self.bool_expr(inst)
        {
            self.fused = Some(test);
            return;
        }
        if matches!(inst, I::BinaryIntBranchIf { .. } | I::BinaryBranchIf { .. }) {
            self.switch(ip);
        }
        if let Some(dst) = bool_def(inst)
            && let Some(test) = self.bool_expr(inst)
        {
            self.write(dst, &format!("Value::Bool({test})"));
            return;
        }
        match inst {
            I::Nop => {}
            I::LoadInt { dst, value } => self.write(dst, &format!("Value::Int({value}i64)")),
            I::LoadBool { dst, value } => self.write(dst, &format!("Value::Bool({value})")),
            I::LoadNull { dst } => self.write(dst, "Value::Null"),
            I::LoadConst { dst, constant } => {
                let value = self.constant(constant.index());
                self.write(dst, &value);
            }
            I::AssignConst { local, constant } => {
                let value = self.constant(constant.index());
                self.write(local, &value);
            }
            I::Move { dst, src } => {
                let src = self.read(src);
                self.write(dst, &format!("direct::copy({src})"));
            }
            I::Assign { local, src } => {
                let src = self.read(src);
                self.write(local, &format!("direct::copy({src})"));
            }
            I::AssignTake { local, src } => {
                let src = self.reg_mut(src);
                self.write(local, &format!("direct::take(&mut {src})?"));
            }
            I::ClearSet { registers } => {
                for reg in registers.iter() {
                    self.clear(reg);
                }
            }
            I::Clear { reg } => self.clear(reg),
            I::Binary { op, dst, lhs, rhs } => {
                let (lhs, rhs) = (self.read(lhs), self.read(rhs));
                self.write(
                    dst,
                    &format!("direct::binary({}, {lhs}, {rhs})?", fmt_binary_op(op)),
                );
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let lhs = self.read(lhs);
                self.write(
                    dst,
                    &format!(
                        "direct::binary({}, {lhs}, &Value::Int({rhs}i64))?",
                        fmt_binary_op(op)
                    ),
                );
            }
            I::AssignOp { op, local, src } => {
                let (lhs, rhs) = (self.read(local), self.read(src));
                self.write(
                    local,
                    &format!("direct::binary({}, {lhs}, {rhs})?", fmt_binary_op(op)),
                );
            }
            I::AssignOpTake { op, local, src } => {
                let (lhs, rhs) = (self.read(local), self.read(src));
                self.write(
                    local,
                    &format!("direct::binary({}, {lhs}, {rhs})?", fmt_binary_op(op)),
                );
                self.clear(src);
            }
            I::Unary { op, dst, src } => {
                let src = self.read(src);
                self.write(dst, &format!("direct::unary({}, {src})?", fmt_unary_op(op)));
            }
            I::Cast { to, dst, src } => {
                let src = self.read(src);
                self.write(dst, &format!("direct::cast({}, {src})?", fmt_cast_kind(to)));
            }
            I::IncDecLocal { mode, dst, local } => {
                let local = self.reg_mut(local);
                self.write(
                    dst,
                    &format!("direct::inc_dec({}, &mut {local})?", fmt_inc_dec(mode)),
                );
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                let local = self.reg_mut(local);
                self.line(&format!("direct::step(&mut {local}, {delta})?;"));
                let goto = self.goto(ip, target.0);
                if !goto.is_empty() {
                    self.line(&goto);
                }
            }
            I::Jump { target } => {
                let goto = self.goto(ip, target.0);
                if !goto.is_empty() {
                    self.line(&goto);
                }
            }
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                let test = match self.fused.take() {
                    Some(test) => test,
                    None => {
                        let condition = self.read(condition);
                        format!("direct::truthy({condition})")
                    }
                };
                let test = if matches!(inst, I::JumpIfNot { .. }) {
                    format!("!({test})")
                } else {
                    test
                };
                let goto = self.goto(ip, target.0);
                self.line(&format!("if {test} {{ {goto} }}"));
            }
            I::JumpIfNull { value, target } | I::JumpIfNotNull { value, target } => {
                let value_text = self.read(value);
                let not = if matches!(inst, I::JumpIfNotNull { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(ip, target.0);
                self.line(&format!(
                    "if {not}direct::is_null({value_text}) {{ {goto} }}"
                ));
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let (lhs, rhs) = (self.read(lhs), self.read(rhs));
                let not = if matches!(inst, I::BinaryBranch { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(ip, target.0);
                self.line(&format!(
                    "if {not}direct::holds({}, {lhs}, {rhs})? {{ {goto} }}",
                    fmt_binary_op(op)
                ));
            }
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let lhs = self.read(lhs);
                let not = if matches!(inst, I::BinaryIntBranch { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(ip, target.0);
                self.line(&format!(
                    "if {not}direct::holds({}, {lhs}, &Value::Int({rhs}i64))? {{ {goto} }}",
                    fmt_binary_op(op)
                ));
            }
            I::InstanceOfBranch { src, class, target }
            | I::InstanceOfBranchIf { src, class, target } => {
                let src = self.read(src);
                // `InstanceOfBranch` jumps when the answer is false.
                let not = if matches!(inst, I::InstanceOfBranch { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(ip, target.0);
                self.line(&format!(
                    "if {not}ctx.direct_instance_of(f, SymbolId({}), (this, called), {src})? {{ {goto} }}",
                    class.0
                ));
            }
            I::ReceiveDefault { param, passed } => {
                let param = self.reg(param);
                let goto = self.goto(ip, passed.0);
                self.line(&format!("if {param}.is_some() {{ {goto} }}"));
            }
            I::CheckType { local, ty } => {
                let local = self.reg_mut(local);
                self.line(&format!(
                    "if !ctx.direct_check_type(f, TypeId({}), {local}.as_mut()?) {{ return None; }}",
                    ty.0
                ));
            }
            I::Return { src } => {
                // A borrowed parameter is returned as a copy.
                if self.is_borrowed(src) {
                    let read = self.read(src);
                    self.returning(&format!("direct::copy({read})"));
                } else {
                    let src = self.reg_mut(src);
                    self.returning_from(&format!("direct::take(&mut {src})?"), Some(src.as_str()));
                }
            }
            I::BindStatic {
                local,
                variable,
                initialized,
            } => {
                self.write(
                    local,
                    &format!("ctx.direct_static_var(f, StaticId({}))?", variable.0),
                );
                let goto = self.goto(ip, initialized.0);
                if !goto.is_empty() {
                    self.line(&goto);
                }
            }
            I::ReturnNull => self.returning("Value::Null"),
            I::FetchThis { dst } => self.write(dst, "direct::copy(this?)"),
            I::ThisOrNull { dst } => {
                self.write(dst, "this.map_or(Value::Null, direct::copy)");
            }
            I::FetchProp {
                dst,
                object,
                path,
                is_this,
                ..
            } => {
                let object = if is_this {
                    "this?".to_owned()
                } else {
                    self.read(object)
                };
                self.write(
                    dst,
                    &format!("ctx.direct_prop(f, PathId({}), {object})?", path.0),
                );
            }
            I::Fetch { dst, path, mode } => self.fetch(dst, path.index(), mode),
            I::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => {
                let (base, index) = (self.read(base), self.read(index));
                self.write(
                    dst,
                    &format!("direct::index({base}, {index}, {})?", fmt_fetch_mode(mode)),
                );
            }
            I::GuardBuiltin { .. } => {
                self.line(&format!(
                    "if !ctx.direct_builtin(f, {ip}) {{ return None; }}"
                ));
            }
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                let src = self.read(src);
                self.write(
                    dst,
                    &format!("direct::builtin({}, {src})?", fmt_builtin_unary(op)),
                );
            }
            I::FetchConstant { dst, constant } => {
                self.write(
                    dst,
                    &format!("ctx.direct_constant(f, SymbolId({}))?", constant.0),
                );
            }
            I::FetchClassName { dst, class } => {
                self.write(
                    dst,
                    &format!(
                        "ctx.direct_class_name(f, SymbolId({}), (this, called))?",
                        class.0
                    ),
                );
            }
            I::FetchNamedClassConstant { dst, class, name } => {
                self.write(
                    dst,
                    &format!(
                        "ctx.direct_class_constant(f, (SymbolId({}), NameId({})), (this, called))?",
                        class.0, name.0
                    ),
                );
            }
            I::FetchClassConstant { dst, class, name } => {
                let class = self.read(class);
                self.write(
                    dst,
                    &format!(
                        "ctx.direct_class_constant_of(f, {class}, NameId({}), (this, called))?",
                        name.0
                    ),
                );
            }
            I::IterStart { iter, src, .. } => {
                let src = self.read(src);
                let iterator = self.iterator(u32::from(iter.0));
                self.line(&format!("direct::iter_start(&mut {iterator}, {src})?;"));
            }
            I::IterNext { iter, value, end } => {
                let iterator = self.iterator(u32::from(iter.0));
                let value = self.reg_mut(value);
                let goto = self.goto(ip, end.0);
                self.line(&format!(
                    "if !direct::iter_next(&mut {iterator}, &mut {value})? {{ {goto} }}"
                ));
            }
            I::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => {
                let iterator = self.iterator(u32::from(iter.0));
                let (key, value) = (self.reg_mut(key), self.reg_mut(value));
                let goto = self.goto(ip, end.0);
                self.line(&format!(
                    "if !direct::iter_next_keyed(&mut {iterator}, &mut {key}, &mut {value})? {{ {goto} }}"
                ));
            }
            I::IterEnd { iter } => {
                let iterator = self.iterator(u32::from(iter.0));
                self.line(&format!("direct::iter_end(&mut {iterator});"));
            }
            I::CallNativeDirect {
                function,
                args,
                count,
                dst,
                ..
            } => {
                // The call owns its argument temporaries, as in the VM (a
                // framed body copies them and empties them once it answers).
                let framed = self.framed;
                let values: Vec<String> = (0..count)
                    .map(|offset| {
                        let reg = self.reg_mut(Reg(args.0 + offset));
                        if framed {
                            format!("{reg}.clone()")
                        } else {
                            format!("{reg}.take()")
                        }
                    })
                    .collect();
                let regs: Vec<Reg> = (0..count).map(|offset| Reg(args.0 + offset)).collect();
                let clears = self.clears(&regs);
                let dst = self.reg_mut(dst);
                self.line(&format!(
                    "{{ let value = ctx.direct_native(f, SymbolId({}), &[{}])?;{clears} direct::set(&mut {dst}, value); }}",
                    function.0,
                    values.join(", ")
                ));
            }
            I::CallDirect {
                function,
                args,
                count,
                dst,
                by_copy,
                ..
            } => self.call_direct(ip, (function.0, args, count), (by_copy, dst)),
            I::InitStaticCall { .. } | I::InitCall { .. } | I::InitMethodCall { .. } => {}
            I::SendPath { path } => match self.path_value(path.index(), FetchMode::Read) {
                Some(value) => self.send(ip, &value),
                None => self.line("return None;"),
            },
            I::SendLocal { local: src } | I::SendValue { src, .. } => {
                let src = self.read(src);
                self.send(ip, &format!("direct::copy({src})"));
            }
            I::SendTake { src, .. } if self.framed => {
                // Copied; emptied once the call is made.
                let read = self.read(src);
                let local = self.reg_mut(src);
                if let Some(&(init, _)) = self.shape.sends.get(&ip) {
                    self.take_clears.entry(init).or_default().push(local);
                }
                self.send(ip, &format!("direct::copy({read})"));
            }
            I::SendTake { src, .. } => {
                let src = self.reg_mut(src);
                self.send(ip, &format!("direct::take(&mut {src})?"));
            }
            I::SendConst { constant } => {
                let value = self.constant(constant.index());
                self.send(ip, &value);
            }
            I::Call { dst, .. } => self.call_static(ip, dst),
            I::NewArray { dst, capacity } => {
                self.write(dst, &format!("direct::new_array({capacity})"));
            }
            I::ArraySet { array, key, src } => {
                self.array_write(array, "array_set", &[key, src]);
            }
            I::ArrayPush { array, src } => self.array_write(array, "array_push", &[src]),
            I::AppendLocal { local, src } => self.array_write(local, "append", &[src]),
            I::AssignPath { path, src } => match local_index_path(self.function, path.index()) {
                Some((local, key)) => self.array_write(local, "assign_index", &[key, src]),
                None => self.line("return None;"),
            },
            // Never reached: `analyze` makes such instructions restarts.
            _ => self.line("return None;"),
        }
    }

    /// `direct::{helper}(&mut array, operands...)?` of an array local: an
    /// operand that is the array itself (`$a[] = $a`) is copied first.
    fn array_write(&mut self, array: Reg, helper: &str, operands: &[Reg]) {
        let mut binds = String::new();
        let mut values = Vec::with_capacity(operands.len());
        for (index, &operand) in operands.iter().enumerate() {
            let read = self.read(operand);
            if operand == array {
                let _ = write!(binds, " let v{index} = direct::copy({read});");
                values.push(format!("&v{index}"));
            } else {
                values.push(read);
            }
        }
        let array = self.reg_mut(array);
        self.line(&format!(
            "{{{binds} direct::{helper}(&mut {array}, {})?; }}",
            values.join(", ")
        ));
    }

    fn fetch(&mut self, dst: Reg, path: usize, mode: FetchMode) {
        match self.path_value(path, mode) {
            Some(value) => self.write(dst, &value),
            None => self.line("return None;"),
        }
    }

    /// The value that `path` reads in `mode`, as an expression (restarting
    /// where the read would warn or call PHP code); `None` for a path the
    /// form does not read.
    fn path_value(&mut self, path: usize, mode: FetchMode) -> Option<String> {
        let path_body = self.function.paths.get(path)?;
        let quiet = mode != FetchMode::Read;
        match (path_body.base, path_body.steps.as_slice()) {
            (PathBase::This { .. }, []) => return Some("direct::copy(this?)".to_owned()),
            // `$local ?? ...`: an unset variable is null, silently.
            (PathBase::Register(reg), []) => {
                let local = self.opt(reg);
                return Some(if quiet {
                    format!("{local}.map_or(Value::Null, direct::copy)")
                } else {
                    format!("direct::copy({local}?)")
                });
            }
            _ => {}
        }
        let keys: Vec<String> = path_body
            .steps
            .iter()
            .filter_map(|step| match *step {
                PathStep::Index(reg) => Some(reg),
                _ => None,
            })
            .map(|reg| self.read(reg))
            .collect();
        let base = match path_body.base {
            PathBase::This { .. } => "this?".to_owned(),
            PathBase::Register(reg) => self.read(reg),
            PathBase::NamedStaticProperty { .. } => {
                return Some(format!(
                    "ctx.direct_static_prop(f, PathId({path}), (this, called), &[{}], {quiet})?",
                    keys.join(", ")
                ));
            }
            _ => return None,
        };
        Some(match path_body.steps.first() {
            Some(PathStep::Property(_)) if keys.is_empty() => {
                format!("ctx.direct_prop(f, PathId({path}), {base})?")
            }
            Some(PathStep::Property(_)) => format!(
                "ctx.direct_elements(f, PathId({path}), {base}, &[{}], {quiet})?",
                keys.join(", ")
            ),
            _ => {
                let mode = fmt_fetch_mode(mode);
                let mut value = format!("direct::index({base}, {}, {mode})?", keys.first()?);
                for key in &keys[1..] {
                    value = format!("direct::index(&{value}, {key}, {mode})?");
                }
                value
            }
        })
    }

    fn send(&mut self, ip: u32, value: &str) {
        let Some(&(init, index)) = self.shape.sends.get(&ip) else {
            self.line("return None;");
            return;
        };
        if !self.slots.contains(&(init, index)) {
            self.slots.push((init, index));
        }
        self.line(&format!("s{init}_{index} = Some({value});"));
    }

    fn call_static(&mut self, ip: u32, dst: Reg) {
        let Some(&call) = self.shape.statics.get(&ip) else {
            self.line("return None;");
            return;
        };
        let StaticCall {
            init,
            argc,
            late,
            named,
            native,
            method,
            builtin,
        } = call;
        // A framed body's sends copied what they move: emptied now.
        let clears: String = self
            .take_clears
            .remove(&init)
            .unwrap_or_default()
            .iter()
            .map(|local| format!(" direct::clear(&mut {local});"))
            .collect();
        if builtin && let Some(symbol) = named {
            let args: Vec<String> = (0..argc)
                .map(|index| {
                    if !self.slots.contains(&(init, index)) {
                        self.slots.push((init, index));
                    }
                    format!("s{init}_{index}.take()")
                })
                .collect();
            let dst = self.reg_mut(dst);
            self.line(&format!(
                "{{ let value = ctx.direct_named_native(f, (SymbolId({symbol}), {init}), &[{}])?;{clears} direct::set(&mut {dst}, value); }}",
                args.join(", ")
            ));
            return;
        }
        if let Some((class, method)) = native {
            let args: Vec<String> = (0..argc)
                .map(|index| {
                    if !self.slots.contains(&(init, index)) {
                        self.slots.push((init, index));
                    }
                    format!("s{init}_{index}.take()")
                })
                .collect();
            let dst = self.reg_mut(dst);
            self.line(&format!(
                "{{ let value = ctx.direct_parent_native(f, (SymbolId({class}), SymbolId({method})), this, &[{}])?;{clears} direct::set(&mut {dst}, value); }}",
                args.join(", ")
            ));
            return;
        }
        let Some(&callee) = self.shape.calls.get(&ip) else {
            self.line("return None;");
            return;
        };
        self.skip_off(callee);
        let args: Vec<CallArg> = (0..argc)
            .map(|index| {
                if !self.slots.contains(&(init, index)) {
                    self.slots.push((init, index));
                }
                let slot = format!("s{init}_{index}");
                CallArg {
                    owned: format!("{slot}.take()?"),
                    borrowed: format!("{slot}.as_ref()?"),
                    release: Some(format!("direct::clear(&mut {slot});")),
                }
            })
            .collect();
        let expected = expected_body(callee, self.unit_index);
        if let Some((receiver, name)) = method {
            let receiver = self.read(receiver);
            let (call, after) = self.call(callee, ("Some(receiver)", "DirectClass::NONE"), &args);
            let after = format!("{after}{clears}");
            let dst = self.reg_mut(dst);
            self.line(&format!(
                "{{ let receiver = {receiver}; let g = ctx.direct_method_named(f, NameId({name}), receiver, {argc}, {expected})?; let value = {call};{after} direct::set(&mut {dst}, value); }}"
            ));
            return;
        }
        let dst = self.reg_mut(dst);
        if let Some(symbol) = named {
            let (call, after) = self.call(callee, ("None", "DirectClass::NONE"), &args);
            let after = format!("{after}{clears}");
            self.line(&format!(
                "{{ let g = ctx.direct_named(f, (SymbolId({symbol}), {init}), ({argc}, {expected}))?; let value = {call};{after} direct::set(&mut {dst}, value); }}"
            ));
            return;
        }
        let (call, after) = self.call(callee, ("this", "gc"), &args);
        let after = format!("{after}{clears}");
        let find = if late {
            "direct_late_static"
        } else {
            "direct_static"
        };
        self.line(&format!(
            "{{ let (g, how, gc) = ctx.{find}(f, {init}, ({argc}, {expected}), this, called)?; let this = match how {{ DirectThis::None => None, DirectThis::Caller => Some(this?) }}; let value = {call};{after} direct::set(&mut {dst}, value); }}"
        ));
    }

    fn call_direct(
        &mut self,
        ip: u32,
        (function, args, count): (u32, Reg, u16),
        (by_copy, dst): (bool, Reg),
    ) {
        let Some(&callee) = self.shape.calls.get(&ip) else {
            self.line("return None;");
            return;
        };
        self.skip_off(callee);
        // A framed body copies the temporaries the call moves, and empties
        // them once it answers.
        let taken: Vec<Reg> = if self.framed && !by_copy {
            (0..count).map(|offset| Reg(args.0 + offset)).collect()
        } else {
            Vec::new()
        };
        let by_copy = by_copy || self.framed;
        let values: Vec<CallArg> = (0..count)
            .map(|offset| {
                let reg = Reg(args.0 + offset);
                if by_copy {
                    CallArg::read(self.read(reg))
                } else {
                    let read = self.read(reg);
                    let local = self.reg_mut(reg);
                    CallArg {
                        owned: format!("direct::take(&mut {local})?"),
                        borrowed: read,
                        release: Some(format!("direct::clear(&mut {local});")),
                    }
                }
            })
            .collect();
        let expected = expected_body(callee, self.unit_index);
        let (call, mut after) = self.call(callee, ("None", "DirectClass::NONE"), &values);
        after.push_str(&self.clears(&taken));
        let dst = self.reg_mut(dst);
        self.line(&format!(
            "{{ let g = ctx.direct_function(f, FunctionId({function}), {count}, {expected})?; let value = {call};{after} direct::set(&mut {dst}, value); }}"
        ));
    }
}

pub(crate) fn fmt_binary_op(op: BinaryOp) -> String {
    format!("BinaryOp::{op:?}")
}

fn fmt_unary_op(op: UnaryOp) -> String {
    format!("UnaryOp::{op:?}")
}

fn fmt_cast_kind(kind: CastKind) -> String {
    format!("CastKind::{kind:?}")
}

fn fmt_inc_dec(mode: IncDec) -> String {
    format!("IncDec::{mode:?}")
}

fn fmt_fetch_mode(mode: FetchMode) -> String {
    format!("FetchMode::{mode:?}")
}
