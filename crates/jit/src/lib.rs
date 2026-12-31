//! Worker-local native regions for immutable PHP register bytecode.
//! The VM commits scalar writes and single-owner return values at the
//! exact next IP. Generated code never handles an owning PHP pointer.
#![cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, Code, FetchMode, Function, FunctionId, Instruction as I,
    MethodSiteId, Reg,
};
use phera_value::{Shared, Value};

#[cfg(target_os = "linux")]
pub mod aot;
mod append;
mod cache;
use cache::Cache;
pub use cache::Dispatch;
mod counter;
pub use counter::Counter;
mod expression;
pub use expression::cached_return;
mod lookup;
pub mod loops;
mod lower;
mod methods;
mod projection;
pub use methods::{method_operand, scalar_call, this_call};
pub use projection::{Projected, Projection};
mod multi;
mod snapshot;
pub use multi::{Argument, fold_operations, forwarded_argument};
pub use snapshot::Snapshot;
mod native;
pub use native::live_code;

// This is outside the bounded code range. Only a taken terminal
// instruction may request a side effect, never a guard or a branch exit.
const EFFECT: usize = u32::MAX as usize;
const REGS: usize = 32;
const INPUTS: usize = 8;
const MAX_OPS: usize = 64;
const MAX_FUNCTION: usize = 1024;
const MAX_BODIES: usize = 4096;
const MAX_BYTES: usize = 16 * 1024 * 1024;
// Match the VM's threshold for paying the Tier 2 transition cost.
const WORTH_ENTERING: usize = 64;

const UNDEF: u64 = 0;
const NULL: u64 = 1;
const BOOL: u64 = 2;
const INT: u64 = 3;
const FLOAT: u64 = 4;
// Counted values carry truth in bit 0, an input index in bits 1..4
// and the byte/element length above it. Objects never run casts here.
const STRING: u64 = 5;
const ARRAY: u64 = 6;
const OBJECT: u64 = 7;
const HEAP: u64 = 8;
const LENGTH_SHIFT: u32 = 4;
const _: () = assert!(INPUTS == 1 << (LENGTH_SHIFT - 1));

#[repr(C)]
struct Window {
    bits: [u64; REGS + INPUTS],
    tags: [u64; REGS + INPUTS],
    // Outside the two addressable IR arrays. Each staged owner drops on
    // every decline, including work limits and failed codegen.
    retained: [Option<Value>; INPUTS],
}

/// Use the typed Header API, never a payload-to-header offset. Shared's
/// inline clone retains one strong owner and aborts on overflow. Decline
/// before that boundary. Interned strings have no count. References need
/// the VM's dereference and diagnostic rules.
#[inline(always)]
pub fn duplicate_for_return(value: &Value) -> Option<Value> {
    let count = match value {
        Value::String(s) => s.storage_owners(),
        Value::Array(a) => Shared::strong_count(a),
        Value::Object(o) => Shared::strong_count(o),
        Value::Resource(r) => Shared::strong_count(r),
        Value::Reference(_) => return None,
        _ => 0,
    };
    (count < u32::MAX as usize).then(|| value.duplicate())
}

impl Default for Window {
    fn default() -> Self {
        Self {
            bits: [0; REGS + INPUTS],
            tags: [0; REGS + INPUTS],
            retained: [const { None }; INPUTS],
        }
    }
}

impl Window {
    fn set(&mut self, i: usize, value: Option<&Value>) {
        (self.tags[i], self.bits[i]) = match value {
            None => (UNDEF, 0),
            Some(Value::Null) => (NULL, 0),
            Some(Value::Boolean(v)) => (BOOL, u64::from(v.get())),
            Some(Value::Int(v)) => (INT, *v as u64),
            Some(Value::Double(v)) => (FLOAT, v.get().to_bits()),
            Some(v @ (Value::InternedStr(_) | Value::String(_))) => {
                let n = v.as_str_bytes().unwrap().len() as u64;
                (
                    STRING,
                    (n << LENGTH_SHIFT) | u64::from(phera_value::to_bool(v)),
                )
            }
            Some(Value::Array(a)) => (ARRAY, (a.len() as u64) << LENGTH_SHIFT),
            Some(Value::Object(_)) => (OBJECT, 0),
            _ => (HEAP, 0),
        };
    }

    #[inline]
    fn stage(&mut self, i: usize, value: Value) -> Option<()> {
        self.set(REGS + i, Some(&value));
        if self.tags[REGS + i] >= STRING {
            if matches!(value, Value::Reference(_)) {
                return None;
            }
            self.bits[REGS + i] |= (i as u64) << 1;
            self.retained[i] = Some(value);
        }
        Some(())
    }

    #[inline]
    fn take(&mut self, r: usize) -> Option<Value> {
        if self.tags[r] >= STRING {
            let owner = (self.bits[r] >> 1) as usize & (INPUTS - 1);
            Some(self.retained[owner].take().expect("unique input owner"))
        } else {
            self.value(r)
        }
    }

    fn value(&self, i: usize) -> Option<Value> {
        let v = self.bits[i];
        match self.tags[i] {
            UNDEF => None,
            NULL => Some(Value::Null),
            BOOL => Some(Value::Bool(v != 0)),
            INT => Some(Value::Int(v as i64)),
            FLOAT => Some(Value::Float(f64::from_bits(v))),
            _ => unreachable!("only scalar stores are generated"),
        }
    }
}

/// A direct chain of plain one-argument functions ending in a checked
/// integer operation. The VM revalidates the entire chain on every entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Leaf {
    pub op: BinaryOp,
    pub rhs: i32,
    pub depth: u8,
}

/// A non-consuming method site. Only the shape is cached. The VM rechecks
/// the current receiver, scope, body and frame limit on every invocation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Method {
    pub receiver: Option<Reg>,
    pub after: usize,
    pub kind: MethodKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MethodKind {
    /// A checked unit step of a plain integer property. The VM owns all
    /// object identities, optional mirrors and array writes until commit.
    Counter {
        arg: Option<Reg>,
        delta: i8,
    },
    Getter,
    /// The VM checked a plain array property and one local argument.
    Isset {
        arg: Reg,
    },
    /// An integer expression of literal methods, including all omitted calls.
    Constant {
        calls: u8,
    },
    Arithmetic {
        arg: Reg,
        op: BinaryOp,
        rhs: i32,
    },
    /// AOT lacks a single static target. Supply the verified operation
    /// and immediate as an invariant input from the live method record.
    GuardedArithmetic {
        arg: Reg,
    },
}

#[derive(Default)]
struct Layout {
    writes: u32,
    reads: u32,
    // Instructions with loop-invariant reads from the current request.
    inputs: Vec<(usize, I)>,
    calls: Vec<(FunctionId, Leaf)>,
    fold: Option<multi::Fold>,
    expression: Option<expression::Expression>,
    projection: Option<Projection>,
    lookup: Option<lookup::Lookup>,
    // Either an invariant dimension key or an optional argument default.
    literal_input: Option<I>,
    method: Option<(MethodSiteId, Method)>,
    // A single Move immediately returned by value may transfer a counted
    // input. Other moves must guard their source as scalar.
    return_only: bool,
    iteration: Option<snapshot::Iteration>,
    append: Option<append::Append>,
    empty_end: Option<usize>,
    effect: Option<usize>,
    arguments: u32,
    // The work that the calls in one round of a loop count for.
    round_calls: u32,
}

struct Plan<'a> {
    start: usize,
    ops: &'a [I],
    skipped: u64,
    input_mask: u64,
    /// The region goes round a loop by itself, or leads straight into a
    /// `foreach` that does. Going into native code and out
    /// again costs as much as 40 to 65 instructions in the interpreter, and a
    /// region has at most [`MAX_OPS`] of them: without a loop it cannot
    /// earn that back.
    loops: bool,
    layout: Layout,
}

fn bit(reg: Reg) -> Option<u32> {
    1u32.checked_shl(reg.0.into())
}

fn indices(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let index = mask.trailing_zeros();
        mask &= mask - 1;
        Some(index as usize)
    })
}

impl<'a> Plan<'a> {
    // Tier 2 already fuses counter-only loops, including adjacent increments.
    // Crossing the native boundary also breaks up surrounding nested loops.
    fn worth_compiling(&self, packaged: bool) -> bool {
        // The VM already fuses method preparation with sends and entry.
        // Only a substantial prefix can repay a separate runtime transition.
        if self.layout.effect.is_some() && self.ops.last().is_some_and(methods::init) {
            return packaged || self.ops.len() - self.skipped.count_ones() as usize >= 5;
        }
        packaged && self.layout.effect.is_some()
            || self.layout.expression.is_some()
            || self.layout.projection.is_some()
            || self.layout.fold.is_some()
            || self.layout.return_only
            || self.ops.iter().enumerate().any(|(i, op)| {
                // A loop's terminating comparison alone cannot amortize
                // runtime compilation. A forward branch can skip VM work.
                match op {
                    I::ReceiveDefault { .. } => return packaged,
                    I::InstanceOfBranch { target, .. }
                    | I::InstanceOfBranchIf { target, .. }
                    | I::JumpIf { target, .. }
                    | I::JumpIfNot { target, .. }
                    | I::JumpIfNull { target, .. }
                    | I::JumpIfNotNull { target, .. }
                    | I::BinaryBranch { target, .. }
                    | I::BinaryBranchIf { target, .. }
                    | I::BinaryIntBranch { target, .. }
                    | I::BinaryIntBranchIf { target, .. } => {
                        return packaged || target.index() > self.start + i;
                    }
                    _ => {}
                }
                matches!(
                    op,
                    I::AppendLocal { .. }
                        | I::FetchThis { .. }
                        | I::New { .. }
                        | I::IterStart { .. }
                        | I::IterNext { .. }
                        | I::IterNextKeyed { .. }
                        | I::FetchNamedClassConstant { .. }
                        | I::FetchClassConstant { .. }
                        | I::InstanceOf { .. }
                        | I::IssetLocal { .. }
                        | I::IssetPath { .. }
                        | I::Fetch { .. }
                        | I::AssignProp { .. }
                        | I::Binary { .. }
                        | I::BinaryInt { .. }
                        | I::AssignOp { .. }
                        | I::AssignOpTake { .. }
                        | I::FetchIndex { .. }
                        | I::FetchProp { .. }
                        | I::CallNativeDirect { .. }
                        | I::GuardBuiltin { .. }
                        | I::NamespacedBuiltin { .. }
                        | I::BuiltinUnary { .. }
                        | I::CallDirect { .. }
                        | I::InitMethodCall { .. }
                        | I::InitStaticCall { .. }
                        | I::CallMethod { .. }
                )
            })
    }

    #[cfg(test)]
    fn new(code: &'a Code, start: usize) -> Option<Self> {
        Self::resolve(code, start, &|_| None)
    }

    #[cfg(test)]
    fn resolve(
        code: &'a Code,
        start: usize,
        resolve: &impl Fn(FunctionId) -> Option<Leaf>,
    ) -> Option<Self> {
        Self::inspect(code, start, Some(resolve), &|_| None).ok()
    }

    fn inspect(
        code: &'a Code,
        start: usize,
        resolve: Option<&dyn Fn(FunctionId) -> Option<Leaf>>,
        method: &dyn Fn(MethodSiteId) -> Option<Method>,
    ) -> Result<Self, (usize, &'static str)> {
        Self::inspect_region(code, start, resolve, method, None)
    }

    fn inspect_region(
        code: &'a Code,
        start: usize,
        resolve: Option<&dyn Fn(FunctionId) -> Option<Leaf>>,
        method: &dyn Fn(MethodSiteId) -> Option<Method>,
        package: Option<&Function>,
    ) -> Result<Self, (usize, &'static str)> {
        let packaged = package.is_some();
        if matches!(
            code.get(start),
            Some(I::AppendLocal { .. } | I::BinaryInt { .. })
        ) && let Some(p) = append::plan(code, start)
        {
            return Ok(p);
        }
        if start == 0
            && matches!(
                code.first(),
                Some(I::ReceiveDefault { .. } | I::LoadConst { .. })
            )
            && let Some(p) = lookup::plan(code)
        {
            return Ok(p);
        }
        if start == 0
            && code.len() <= 12
            && let Some(p) = multi::Fold::plan(code, resolve.is_some())
        {
            return Ok(p);
        }
        if start == 0
            && code.len() <= 14
            && matches!(
                code.first(),
                Some(I::CallMethod { .. } | I::InitStaticCall { .. })
            )
            && let Some(p) = Projection::plan(code)
        {
            return Ok(p);
        }
        if start == 0
            && code.len() <= 12
            && let Some(p) = expression::Expression::plan(code, method)
            // Unsupported paths can still have a valid default-argument prefix.
            && package.is_none_or(|f| p.layout.inputs.iter().all(|&(_, op)| !complex_dimension(f, op)))
        {
            return Ok(p);
        }
        let iteration = match code.get(start) {
            Some(I::IterNext { iter, .. } | I::IterNextKeyed { iter, .. }) => {
                if !code[..start]
                    .iter()
                    .rev()
                    .any(|op| matches!(op,I::IterStart{iter:id,..} if id==iter))
                {
                    return Err((start, "non-snapshot iterator"));
                }
                true
            }
            _ => false,
        };
        let mut layout = Layout::default();
        let mut invariant = 0;
        // One bit per instruction. No native edge may land in the site's
        // general send/call sequence. VM exits retain the original IPs.
        let mut skipped = 0u64;
        let mut input_mask = 0u64;
        let mut targets = 0u64;
        let mut guard_call = None;
        let mut end = start;
        let mut backedge = false;
        let mut dimension = false;
        // A class operand may be copied into a fresh temporary first.
        // Read the original for the guard while still materializing the
        // copy for the VM, including its counted owner. A terminal return
        // rules out any backedge bypassing the move.
        let class_copy = match code.as_ref() {
            [
                I::Move { src, dst: tmp },
                I::InstanceOf { src: r, dst, class },
                I::Return { .. },
                ..,
            ] if start == 0 && r == tmp => Some(I::InstanceOf {
                src: *src,
                dst: *dst,
                class: *class,
            }),
            [
                I::Move { src, dst: tmp },
                I::FetchClassConstant { class, dst, name },
                I::Return { .. },
                ..,
            ] if start == 0 && class == tmp => Some(I::FetchClassConstant {
                class: *src,
                dst: *dst,
                name: *name,
            }),
            _ => None,
        };
        'region: for &op in code
            .get(start..)
            .ok_or((start, "entry outside bytecode"))?
            .iter()
            .take(MAX_OPS)
        {
            // Keep two borrowed string operands out of the scratch window.
            // No edge may enter between setup and the verified pure call.
            if start == 0
                && (end == 0 || end == 1 && matches!(code[0], I::GuardBuiltin { .. }))
                && let [
                    I::Move { dst: first, src },
                    second,
                    I::CallNativeDirect {
                        args,
                        count: 2,
                        result: CallResult::Used,
                        ..
                    },
                    ..,
                ] = &code[end..]
                && first == args
                && src < first
                && match second {
                    I::Move { dst, src } => dst.index() == first.index() + 1 && src < first,
                    I::LoadConst { dst, .. } => dst.index() == first.index() + 1,
                    _ => false,
                }
            {
                skipped |= 3 << end;
            }
            if skipped & (1 << (end - start)) != 0 {
                end += 1;
                continue;
            }
            // A snapshot entry may run only once. Never route a backedge
            // to the same staged input, or admit speculative calls in the body.
            if iteration
                && end != start
                && !matches!(
                    op,
                    I::Nop
                        | I::AssignOp { .. }
                        | I::Binary { .. }
                        | I::BinaryInt { .. }
                        | I::BuiltinUnary { .. }
                        | I::LoadInt { .. }
                        | I::LoadBool { .. }
                        | I::LoadNull { .. }
                        | I::IssetLocal { .. }
                )
            {
                break;
            }
            // A prior branch may skip this class lookup altogether. Keep
            // that native prefix, especially when its result supplies the
            // class operand. Only the taken path should demand a binding.
            if targets != 0
                && matches!(
                    op,
                    I::InstanceOf { .. }
                        | I::InstanceOfBranch { .. }
                        | I::InstanceOfBranchIf { .. }
                        | I::FetchNamedClassConstant { .. }
                        | I::FetchClassConstant { .. }
                )
            {
                break;
            }
            let bit = |r| bit(r).ok_or((end, "register outside scalar window"));
            let op = if end == 1 {
                class_copy.unwrap_or(op)
            } else {
                op
            };
            let mut input = false;
            let mut branch = None;
            let (reads, writes) = match op {
                I::Nop => (0, 0),
                I::LoadInt { dst, .. }
                | I::LoadBool { dst, .. }
                | I::LoadNull { dst }
                | I::Clear { reg: dst } => (0, bit(dst)?),
                I::ClearSet { registers } => (
                    0,
                    registers
                        .iter()
                        .try_fold(0, |mask, r| bit(r).map(|b| mask | b))?,
                ),
                I::LoadConst { dst, .. } | I::AssignConst { local: dst, .. } => {
                    input = true;
                    (0, bit(dst)?)
                }
                I::Move { dst, src } if end == 0 && class_copy.is_some() => {
                    input = true;
                    invariant |= bit(src)?;
                    (0, bit(dst)?)
                }
                I::Move { dst, src } if matches!(code.get(end+1), Some(I::IterStart{src:array,..}) if *array==dst) =>
                {
                    input = true;
                    invariant |= bit(src)?;
                    (0, bit(dst)?)
                }
                I::CallNativeDirect { dst, .. }
                    if start == 0 && matches!(end, 2 | 3) && skipped == 3 << (end - 2) =>
                {
                    input = true;
                    (0, bit(dst)?)
                }
                I::Move { dst, src } | I::Assign { local: dst, src } => (bit(src)?, bit(dst)?),
                I::AssignTake { local, src } if local != src => {
                    (bit(src)?, bit(local)? | bit(src)?)
                }
                I::AssignOp { local, src, .. } => (bit(local)? | bit(src)?, bit(local)?),
                I::AssignOpTake { local, src, .. } if local != src => {
                    (bit(local)? | bit(src)?, bit(local)? | bit(src)?)
                }
                I::Binary { dst, lhs, rhs, .. } => (bit(lhs)? | bit(rhs)?, bit(dst)?),
                I::BinaryInt { dst, lhs, .. } => (bit(lhs)?, bit(dst)?),
                I::IncDecLocal { dst, local, .. } => (bit(local)?, bit(dst)? | bit(local)?),
                I::IncLocalJump { local, target, .. } => {
                    branch = Some(target);
                    (bit(local)?, bit(local)?)
                }
                I::IssetLocal { dst, local } => (bit(local)?, bit(dst)?),
                I::IterNext { value, .. } if iteration => (0, bit(value)?),
                I::IterNextKeyed { value, key, .. } if iteration && key != value => {
                    (0, bit(value)? | bit(key)?)
                }
                I::IterStart { src, iter, .. } => {
                    match code.get(end + 1) {
                        Some(
                            I::IterNext {
                                iter: id,
                                end: done,
                                ..
                            }
                            | I::IterNextKeyed {
                                iter: id,
                                end: done,
                                ..
                            },
                        ) if *id == iter && done.index() > end && done.index() < code.len() => {
                            layout.empty_end = Some(done.index())
                        }
                        _ => break,
                    }
                    (bit(src)?, 0)
                }
                I::FetchThis { dst } => {
                    input = true;
                    (0, bit(dst)?)
                }
                I::InitMethodCall { .. } | I::InitStaticCall { .. } => {
                    let receiver = match op {
                        I::InitMethodCall { receiver, .. } => bit(receiver)?,
                        _ => 0,
                    };
                    let from_this = this_call(code, start, end);
                    if let Some(call) = methods::scalar_call(&code[end..])
                        && (start != 0
                            || call.calculation.is_some()
                                && (end == 0 || from_this)
                                && matches!(
                                    &code[end + call.width()..],
                                    [I::Return { .. }, ..]
                                        | [I::Clear { .. }, I::Return { .. }, ..]
                                ))
                        && end + call.width() - start <= MAX_OPS
                        && (from_this || layout.writes & receiver == 0)
                    {
                        // This fast form may run repeatedly without preparing
                        // a PHP frame. Recheck the target once per slice.
                        input = true;
                        if !from_this {
                            invariant |= receiver;
                        }
                        for ip in end + 1..end + call.width() {
                            skipped |= 1 << (ip - start);
                        }
                        (receiver | call.arg.map_or(Ok(0), bit)?, bit(call.dst)?)
                    } else {
                        // Prepare only after committing the prefix. Never
                        // fetch an argument ahead of method resolution.
                        layout.arguments = methods::locals(&code[end + 1..]);
                        (receiver | layout.arguments, 0)
                    }
                }
                // Only enter at the initializer. A prefix ending before a
                // named call must retain its old resume point, including
                // all argument evaluation, even on an undefined local.
                I::InitCall { .. } if packaged && end == 0 => {
                    layout.arguments = methods::locals(&code[1..]);
                    if layout.arguments == 0 {
                        break;
                    }
                    (layout.arguments, 0)
                }
                I::NewArray { dst, .. } if packaged && end == 0 => (bit(dst)?, 0),
                I::New { .. } => {
                    // Only positional local/constant sends. The VM rechecks
                    // the live class and constructor at the allocation edge.
                    let mut reads = 0;
                    let sends = &code[end + 1..];
                    let Some(count) = sends
                        .iter()
                        .take(5)
                        .position(|op| matches!(op, I::Call { .. }))
                    else {
                        // Keep a preceding branch even when only the VM
                        // can evaluate the constructor on its slow arm.
                        if targets != 0 {
                            break;
                        }
                        return Err((end, "constructor call limit"));
                    };
                    // The allocation helper excludes Throwable. At worker
                    // scan time, avoid scheduling a prefix just to transfer
                    // both arms of a conditional throw back to the VM.
                    if resolve.is_none()
                        && matches!(&sends[count..], [I::Call { dst, .. }, I::Throw { source }, ..] if dst == source)
                    {
                        return Err((end, "throw construction"));
                    }
                    for arg in &sends[..count] {
                        match *arg {
                            I::SendLocal { local } => reads |= bit(local)?,
                            I::SendConst { .. } => {}
                            _ if targets != 0 => break 'region,
                            _ => return Err((end, "complex constructor arguments")),
                        }
                    }
                    layout.arguments = reads;
                    (reads, 0)
                }
                I::ReceiveDefault { param, passed } => {
                    branch = Some(passed);
                    (bit(param)?, 0)
                }
                // Only admit ordinary indexed paths. All key expressions
                // have already run. The VM owns copy-on-write, key
                // conversion, object access and any pending destructors.
                I::AssignPath { path, src } if packaged && start == 0 && targets == 0 => {
                    use phera_bytecode::{PathBase, Step};
                    let path = package
                        .and_then(|f| f.paths.get(path.index()))
                        .ok_or((end, "missing store path"))?;
                    let (base, keys) = match (path.base, path.steps.as_slice()) {
                        (PathBase::Register(r), keys) => (bit(r)?, keys),
                        (PathBase::This { .. }, [Step::Property(_), keys @ ..]) => (0, keys),
                        _ => break,
                    };
                    let [key] = keys else { break };
                    let index = match *key {
                        Step::Index(reg) => bit(reg)?,
                        Step::Append => 0,
                        _ => break,
                    };
                    layout.arguments = base | index | bit(src)?;
                    (layout.arguments, 0)
                }
                I::AssignProp {
                    is_this: false,
                    object,
                    src,
                    ..
                } if packaged && start == 0 && targets == 0 => {
                    layout.arguments = bit(src)?;
                    (bit(object)? | layout.arguments, 0)
                }
                // A store is a terminal effect. The VM commits the prefix
                // before trying the write at this exact IP.
                I::AssignProp {
                    is_this: true, src, ..
                } => {
                    // A constructor often starts directly at a property
                    // initializer. Check its incoming value before asking
                    // the VM to validate the receiver and writable site.
                    if package.is_some_and(constructor) {
                        layout.arguments = bit(src)?;
                    }
                    (layout.arguments, 0)
                }
                I::Jump { target } => {
                    branch = Some(target);
                    (0, 0)
                }
                I::FetchNamedClassConstant { dst, .. } => {
                    input = true;
                    (0, bit(dst)?)
                }
                I::FetchClassConstant { dst, class, .. } => {
                    input = true;
                    invariant |= bit(class)?;
                    (0, bit(dst)?)
                }
                I::InstanceOf { src, dst, .. } => {
                    input = true;
                    invariant |= bit(src)?;
                    (0, bit(dst)?)
                }
                I::InstanceOfBranch { src, target, .. }
                | I::InstanceOfBranchIf { src, target, .. } => {
                    input = true;
                    invariant |= bit(src)?;
                    branch = Some(target);
                    (0, 0)
                }
                I::JumpIf { condition, target }
                | I::JumpIfNot { condition, target }
                | I::JumpIfNull {
                    value: condition,
                    target,
                    ..
                }
                | I::JumpIfNotNull {
                    value: condition,
                    target,
                    ..
                } => {
                    branch = Some(target);
                    (bit(condition)?, 0)
                }
                I::BinaryBranch {
                    lhs, rhs, target, ..
                }
                | I::BinaryBranchIf {
                    lhs, rhs, target, ..
                } => {
                    branch = Some(target);
                    (bit(lhs)? | bit(rhs)?, 0)
                }
                I::BinaryIntBranch { lhs, target, .. }
                | I::BinaryIntBranchIf { lhs, target, .. } => {
                    branch = Some(target);
                    (bit(lhs)?, 0)
                }
                I::GuardBuiltin { call, .. } if call.index() > end && call.index() < code.len() => {
                    input = true;
                    // The slow arm always resumes in the VM at its InitCall.
                    guard_call = Some(call.index());
                    branch = Some(call);
                    (0, 0)
                }
                I::BuiltinUnary { dst, src, op } | I::NamespacedBuiltin { dst, src, op }
                    if matches!(
                        op,
                        BuiltinUnary::Strlen
                            | BuiltinUnary::Count
                            | BuiltinUnary::Sizeof
                            | BuiltinUnary::TypeCheck(_)
                    ) =>
                {
                    (bit(src)?, bit(dst)?)
                }
                I::FetchProp {
                    dst,
                    object,
                    is_this,
                    mode: FetchMode::Read | FetchMode::Quiet,
                    ..
                } => {
                    input = true;
                    if !is_this {
                        invariant |= bit(object)?;
                    }
                    (0, bit(dst)?)
                }
                I::CallMethod {
                    site,
                    dst,
                    result: CallResult::Used,
                } => {
                    let Some(shape) = method(site) else {
                        if packaged && end > start {
                            break;
                        }
                        return Err((end, "unresolved method site"));
                    };
                    if layout.method.is_some()
                        || shape.after <= end + 1
                        || shape.after >= code.len()
                        || shape.after - start > MAX_OPS
                    {
                        if packaged && end > start {
                            break;
                        }
                        return Err((end, "method site outside region or multiple sites"));
                    }
                    if let Some(receiver) = shape.receiver {
                        if packaged && layout.writes & bit(receiver)? != 0 {
                            break;
                        }
                        invariant |= bit(receiver)?;
                    }
                    for ip in end + 1..shape.after {
                        skipped |= 1 << (ip - start);
                    }
                    layout.method = Some((site, shape));
                    let reads = match shape.kind {
                        MethodKind::Getter | MethodKind::Constant { .. } => {
                            input = true;
                            0
                        }
                        MethodKind::Isset { arg } => {
                            if end != 0 {
                                return Err((end, "element predicate outside entry"));
                            }
                            invariant |= bit(arg)?;
                            input = true;
                            0
                        }
                        MethodKind::Counter { arg, delta } => {
                            if packaged || start == 0 || end != start || !matches!(delta, -1 | 1) {
                                return Err((end, "counter outside runtime loop header"));
                            }
                            if let Some(reg) = arg {
                                invariant |= bit(reg)?;
                            }
                            input = true;
                            0
                        }
                        MethodKind::Arithmetic { arg, .. } => bit(arg)?,
                        MethodKind::GuardedArithmetic { arg } => {
                            input = true;
                            bit(arg)?
                        }
                    };
                    (reads, bit(dst)?)
                }
                I::CallDirect {
                    function,
                    args,
                    count: 1,
                    dst,
                    result: CallResult::Used,
                    by_copy,
                } => {
                    // Classification runs before declarations are installed.
                    // Both code generators require actual resolution before lowering.
                    if let Some(resolve) = resolve {
                        let leaf =
                            resolve(function).ok_or((end, "callee has no proven scalar body"))?;
                        if layout.calls.len() >= 4 || !(1..=4).contains(&leaf.depth) {
                            return Err((end, "direct call limit"));
                        }
                        layout.calls.push((function, leaf));
                    }
                    let taken = if by_copy { 0 } else { bit(args)? };
                    (bit(args)?, bit(dst)? | taken)
                }
                // A single dimension with an invariant array and key.
                // A preceding literal key can be read from the constant
                // pool even before its temporary has been initialized.
                I::FetchIndex {
                    dst,
                    base,
                    index,
                    mode: FetchMode::Read | FetchMode::Quiet | FetchMode::Isset,
                    ..
                } if start == 0
                    && matches!(
                        code.get(end + 1),
                        Some(I::Return { .. } | I::JumpIfNull { .. } | I::JumpIfNotNull { .. })
                    ) =>
                {
                    if dimension {
                        return Err((end, "multiple array inputs"));
                    }
                    dimension = true;
                    invariant |= bit(base)?;
                    if layout.writes & bit(index)? != 0 {
                        match code[..end] {
                            [load @ (I::LoadConst { dst, .. } | I::LoadInt { dst, .. })]
                                if dst == index =>
                            {
                                layout.literal_input = Some(load)
                            }
                            _ => return Err((end, "computed array key")),
                        }
                    } else {
                        invariant |= bit(index)?;
                    }
                    input = true;
                    (0, bit(dst)?)
                }
                I::Fetch {
                    dst,
                    mode: FetchMode::Read | FetchMode::Quiet,
                    ..
                }
                | I::IssetPath { dst, .. }
                    if end == 0
                        && matches!(
                            code.get(1),
                            Some(I::Return { .. } | I::JumpIfNull { .. } | I::JumpIfNotNull { .. })
                        ) =>
                {
                    dimension = true;
                    input = true;
                    (0, bit(dst)?)
                }
                I::FetchIndex {
                    dst,
                    base,
                    index,
                    mode: FetchMode::Read,
                    ..
                } => {
                    invariant |= bit(base)?;
                    (bit(index)? | bit(base)?, bit(dst)?)
                }
                _ => break,
            };
            if input {
                if input_mask.count_ones() as usize == INPUTS {
                    return Err((end, "invariant input limit"));
                }
                input_mask |= 1 << (end - start);
                // The worker classification scan needs only the mask.
                if resolve.is_some() {
                    layout.inputs.push((end, op));
                }
            }
            layout.reads |= reads;
            layout.writes |= writes;
            if let Some(target) = branch {
                if target.index() >= code.len() {
                    return Err((end, "invalid branch target"));
                }
                if let Some(i) = target.index().checked_sub(start).filter(|&i| i < MAX_OPS) {
                    targets |= 1 << i;
                }
                backedge |= target.index() <= end && target.index() >= start;
            }
            end += 1;
            if backedge
                || methods::init(&op) && !input
                || guard_call == Some(end)
                || matches!(
                    op,
                    I::AssignProp { .. }
                        | I::AssignPath { .. }
                        | I::New { .. }
                        | I::IterStart { .. }
                        | I::InitCall { .. }
                        | I::NewArray { .. }
                )
            {
                break;
            }
        }
        let mut loops = backedge;
        if iteration {
            let round = snapshot::Iteration::new(code, start, end);
            loops = round.backedge.is_some();
            layout.iteration = Some(round);
        } else if end > start && matches!(code[end - 1], I::IterStart { .. }) {
            // The VM goes straight on into the loop over the array.
            loops = Self::inspect_region(code, end, resolve, method, package)
                .is_ok_and(|walk| walk.loops);
        }
        // An update can be delayed only through scalar work. Nothing may
        // read or change an object, call PHP, release a value or enter the
        // middle of the omitted call before the next VM boundary.
        if let Some((
            _,
            Method {
                kind: MethodKind::Counter { .. },
                after,
                ..
            },
        )) = layout.method
            && (!backedge
                || input_mask != 1
                || targets & 1 == 0
                || !code[after..end].iter().all(|op| {
                    matches!(
                        op,
                        I::Nop
                            | I::LoadInt { .. }
                            | I::Binary { .. }
                            | I::BinaryInt { .. }
                            | I::Assign { .. }
                            | I::AssignTake { .. }
                            | I::AssignOp { .. }
                            | I::AssignOpTake { .. }
                            | I::IncDecLocal { .. }
                            | I::Clear { .. }
                            | I::ClearSet { .. }
                            | I::BinaryBranch { .. }
                            | I::BinaryBranchIf { .. }
                            | I::BinaryIntBranch { .. }
                            | I::BinaryIntBranchIf { .. }
                            | I::Jump { .. }
                    )
                }))
        {
            return Err((start, "non-scalar counter loop"));
        }
        if backedge && dimension {
            return Err((start, "loop-variant array input"));
        }
        if backedge
            && layout
                .inputs
                .iter()
                .any(|(_, op)| matches!(op, I::CallNativeDirect { .. }))
        {
            return Err((start, "loop-variant string predicate"));
        }
        if invariant & layout.writes != 0 {
            return Err((end, "region mutates an invariant input"));
        }
        let terminal_effect = end > start
            && (methods::init(&code[end - 1]) && input_mask & (1 << (end - 1 - start)) == 0
                || matches!(
                    code[end - 1],
                    I::AssignProp { .. }
                        | I::AssignPath { .. }
                        | I::New { .. }
                        | I::IterStart { .. }
                        | I::InitCall { .. }
                        | I::NewArray { .. }
                ));
        if terminal_effect {
            layout.effect = Some(end - 1);
        }
        // A taken branch may return or enter an interpreter-only arm.
        // Fallthrough always resumes at the first unexecuted instruction.
        // Preserve the full call at this boundary. In particular do not
        // consume a receiver or send a literal twice on a VM slow path.
        let call_prefix = packaged
            && end > start
            && layout.writes != 0
            && matches!(
                code.get(end),
                Some(I::CallMethod { .. } | I::InitCall { .. })
            );
        if end >= code.len()
            || !backedge
                && !terminal_effect
                && !call_prefix
                && !iteration
                && targets == 0
                && !matches!(
                    code[end],
                    I::Return { .. } | I::ReturnChecked { .. } | I::ReturnNull
                )
        {
            return Err((
                end,
                if end - start == MAX_OPS {
                    "region length limit"
                } else {
                    "unsupported instruction"
                },
            ));
        }
        if skipped & targets != 0 {
            return Err((end, "branch into method slow path"));
        }
        // A branch or a short complete body is useful at entry. Avoid paying for
        // a tiny fragment immediately before returning to the caller.
        if !backedge && (start == end || (!iteration && start != 0 && end - start < 4)) {
            return Err((end, "short scalar prefix"));
        }
        if start == 0
            && !backedge
            && end - skipped.count_ones() as usize == 1
            && let I::Return { src } = code[end]
        {
            layout.return_only = matches!(code[0],
                I::FetchProp { dst, .. } | I::CallMethod { dst, .. } |
                I::LoadConst {dst, ..} | I::Move {dst, ..} if dst == src);
        }
        if backedge {
            let method = layout.method.map_or(0, |(_, method)| match method.kind {
                MethodKind::Constant { calls } => u32::from(calls),
                _ => 1,
            });
            let direct: u32 = layout.calls.iter().map(|(_, l)| u32::from(l.depth)).sum();
            let prepared = code[start..end]
                .iter()
                .enumerate()
                .filter(|&(i, op)| methods::init(op) && input_mask & (1 << i) != 0)
                .count();
            layout.round_calls = method + direct + prepared as u32;
        }
        Ok(Self {
            start,
            ops: &code[start..end],
            skipped,
            input_mask,
            loops,
            layout,
        })
    }
}

impl Layout {
    fn lookup_exit(&self) -> Option<LookupExit> {
        if self.lookup.is_some() {
            Some(LookupExit::Read)
        } else if self
            .method
            .is_some_and(|(_, m)| matches!(m.kind, MethodKind::Isset { .. }))
        {
            Some(LookupExit::Predicate)
        } else {
            None
        }
    }

    #[cfg(test)]
    fn load(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        property: &impl Fn(I) -> Option<Value>,
    ) -> Option<Window> {
        self.load_with(slots, constants, |_, op| property(op), &|_| None)
    }

    #[cfg(test)]
    fn load_with(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        property: impl FnMut(usize, I) -> Option<Value>,
        method: &impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
    ) -> Option<Window> {
        self.load_guarded(None, slots, constants, property, method, &|_| None)
    }

    #[inline]
    fn literal_or_move(
        &self,
        input: I,
        slots: &[Option<Value>],
        constants: &[Value],
    ) -> Option<Value> {
        Some(match input {
            I::LoadConst { constant, .. } | I::AssignConst { constant, .. } => {
                duplicate_for_return(constants.get(constant.index())?)?
            }
            I::Move { src, .. } => match slots.get(src.index())? {
                Some(value) => duplicate_for_return(value)?,
                None if self.expression.is_some() => {
                    expression::Expression::missing(self.literal_input?, src, constants)?
                }
                None => return None,
            },
            I::LoadInt { value, .. } => Value::Int(value.into()),
            I::LoadBool { value, .. } => Value::Bool(value),
            I::LoadNull { .. } => Value::Null,
            _ => return None,
        })
    }

    #[cfg(test)]
    fn load_guarded(
        &self,
        function: Option<&Function>,
        slots: &[Option<Value>],
        constants: &[Value],
        property: impl FnMut(usize, I) -> Option<Value>,
        method: &impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
        project: &impl Fn(Projection) -> Option<Projected>,
    ) -> Option<Window> {
        let mut window = Window::default();
        self.load_into(
            &mut window,
            function,
            (slots, constants),
            property,
            method,
            project,
        )?;
        Some(window)
    }

    // Fill the caller's single window in place. Passing it by value across
    // guard, cache and VM boundaries copies two full arrays per short call.
    fn load_into(
        &self,
        w: &mut Window,
        function: Option<&Function>,
        (slots, constants): (&[Option<Value>], &[Value]),
        mut property: impl FnMut(usize, I) -> Option<Value>,
        method: &impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
        project: &impl Fn(Projection) -> Option<Projected>,
    ) -> Option<()> {
        if let Some(lookup) = self.lookup {
            return lookup.prepare(w, function?, &self.inputs, slots, constants, property);
        }
        let mut method_input = if let Some((site, expected)) = self.method {
            let (actual, value) = method(site)?;
            if actual.receiver != expected.receiver || actual.after != expected.after {
                return None;
            }
            if let MethodKind::GuardedArithmetic { arg } = expected.kind {
                let MethodKind::Arithmetic {
                    arg: local,
                    op,
                    rhs,
                } = actual.kind
                else {
                    return None;
                };
                if local != arg {
                    return None;
                }
                Some(Value::Int(method_operand(op, rhs)?))
            } else if actual.kind == expected.kind {
                if matches!(actual.kind, MethodKind::Counter { .. })
                    && !matches!(value, Some(Value::Int(_)))
                {
                    return None;
                }
                value
            } else {
                return None;
            }
        } else {
            None
        };
        for r in indices(self.reads | self.writes) {
            let original = slots.get(r)?.as_ref();
            if matches!(original, Some(Value::Reference(_))) {
                return None;
            }
            w.set(r, original);
            if w.tags[r] >= STRING {
                if self.writes & (1 << r) != 0 {
                    return None;
                }
                if self.return_only && self.inputs.is_empty() {
                    w.retained[0] = Some(duplicate_for_return(slots[r].as_ref()?)?);
                }
            }
        }
        for (i, &(_, input)) in self.inputs.iter().enumerate() {
            let value = match input {
                _ if self.fold.is_some() => property(i, input)?,
                I::InitStaticCall { .. } | I::InitMethodCall { .. } => {
                    let v = property(i, input)?;
                    if !matches!(v, Value::Int(_)) {
                        return None;
                    }
                    v
                }
                I::CallNativeDirect { .. } | I::GuardBuiltin { .. } | I::FetchThis { .. } => {
                    property(i, input)?
                }
                I::FetchIndex { base, index, .. } => {
                    let Value::Array(array) = slots.get(base.index())?.as_ref()? else {
                        return None;
                    };
                    let key = match self.literal_input {
                        Some(I::LoadInt { value, .. }) => phera_value::KeyRef::Int(value.into()),
                        Some(I::LoadConst { constant, .. }) => {
                            phera_value::KeyRef::of(constants.get(constant.index())?)?
                        }
                        None => phera_value::KeyRef::of(slots.get(index.index())?.as_ref()?)?,
                        _ => return None,
                    };
                    duplicate_for_return(key.get(array)?)?
                }
                I::FetchNamedClassConstant { .. }
                | I::FetchClassConstant { .. }
                | I::InstanceOf { .. }
                | I::InstanceOfBranch { .. }
                | I::InstanceOfBranchIf { .. }
                | I::FetchProp { .. }
                | I::Fetch { .. }
                | I::IssetPath { .. } => property(i, input)?,
                I::CallMethod { .. } => method_input.take()?,
                _ => self.literal_or_move(input, slots, constants)?,
            };
            w.stage(i, value)?;
            if self
                .expression
                .is_some_and(|expr| expr.decided(w.tags[REGS + i]))
            {
                break;
            }
        }
        if let Some(call) = self.projection {
            w.bind(project(call)?)?;
        }
        Some(())
    }
}

/// Only pure lookups can hand a completed return straight to the VM.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LookupExit {
    Read,
    Predicate,
}

/// A completed prefix, including register writes through the instruction
/// just before ip. The caller publishes this before any VM operation.
#[derive(Default)]
pub struct Exit {
    /// Last completed counter call, before any guard or budget exit.
    pub counter: Option<i64>,
    append: Option<append::Append>,
    pub lookup: Option<LookupExit>,
    pub cursor: Option<usize>,
    pub effect: bool,
    pub trace: bool,
    pub ip: usize,
    pub work: usize,
    /// What a loop with calls wrote, for the VM to store.
    pub left: Option<loops::Left>,
    writes: u32,
    window: Window,
}

impl Exit {
    pub fn commit(mut self, store: impl FnMut(usize, Option<Value>)) {
        self.commit_in_place(store);
    }

    /// The VM keeps the native window in its own stack slot. Take the
    /// write mask first so no staged owner can be moved twice.
    #[inline]
    pub fn commit_in_place(&mut self, mut store: impl FnMut(usize, Option<Value>)) {
        debug_assert!(self.append.is_none(), "pending array batch");
        for r in indices(std::mem::take(&mut self.writes)) {
            let value = self.window.take(r);
            store(r, value);
        }
    }
}

/// Each kind of native code with what it takes to run it.
enum Made {
    Region(native::Native),
    /// Has no layout. Its code was made anew `versions` times for other kinds
    /// of values.
    Loop {
        calls: loops::Loop,
        native: Box<native::LoopCode>,
        versions: u8,
    },
}

impl Made {
    fn bytes(&self) -> usize {
        match self {
            Self::Region(native) => native.bytes(),
            Self::Loop { native, .. } => native.bytes(),
        }
    }
}

struct Body {
    site: usize,
    code: Code,
    start: usize,
    layout: Layout,
    made: Made,
    slots: [u16; INPUTS],
}

impl Cache {
    #[cfg(test)]
    fn run(
        &mut self,
        dispatch: Dispatch,
        request: Request<'_>,
        property: impl Fn(usize, I, Option<u16>) -> Option<(u16, Value)>,
        method: impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
        project: impl Fn(Projection) -> Option<Projected>,
    ) -> Option<Exit> {
        let mut exit = Exit::default();
        self.run_into(&mut exit, dispatch, request, property, method, project)?;
        Some(exit)
    }

    fn run_into(
        &mut self,
        exit: &mut Exit,
        dispatch: Dispatch,
        request: Request<'_>,
        property: impl Fn(usize, I, Option<u16>) -> Option<(u16, Value)>,
        method: impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
        project: impl Fn(Projection) -> Option<Projected>,
    ) -> Option<()> {
        let Request {
            function,
            code,
            ip,
            slots,
            constants,
            budget,
            name,
            resolve,
            snapshot,
            loops,
        } = request;
        if budget == 0 || code.len() > MAX_FUNCTION || ip >= code.len() {
            return None;
        }
        let index = self.index(dispatch, code, ip)?;
        let trace = self.trace;
        let cached = self.resident(index);
        if cached && matches!(self.get(index, code, ip)?.made, Made::Loop { .. }) {
            return self.run_loop(exit, index, (code, ip), loops?, budget, name);
        }
        let window = &mut exit.window;
        let body = if cached {
            let b = self.get(index, code, ip)?;
            if b.layout
                .calls
                .iter()
                .any(|&(id, leaf)| resolve(id) != Some(leaf))
            {
                self.miss(index);
                return None;
            }
            let Some(()) = b.layout.load_into(
                window,
                function,
                (slots, constants),
                |i, op| property(b.layout.inputs[i].0, op, Some(b.slots[i])).map(|(_, v)| v),
                &method,
                &project,
            ) else {
                self.miss(index);
                return None;
            };
            b
        } else {
            self.defer(index, false);
            let plan = Plan::inspect(code, ip, Some(resolve), &|site| method(site).map(|p| p.0))
                .ok()
                .filter(|p| p.loops && p.worth_compiling(false));
            if let Some(host) = loops.filter(|_| snapshot.is_none())
                && self.compile_loop(index, (code, ip), host, (plan.is_some(), 0), name)
            {
                return self.run_loop(exit, index, (code, ip), host, budget, name);
            }
            let Some(plan) = plan else {
                if trace {
                    eprintln!("jit miss {name} @{ip} {:?}", code[ip]);
                }
                return None;
            };
            self.defer(index, true);
            let mut offsets = [u16::MAX; INPUTS];
            plan.layout.load_into(
                window,
                function,
                (slots, constants),
                |i, op| {
                    let (offset, value) = property(plan.layout.inputs[i].0, op, None)?;
                    offsets[i] = offset;
                    Some(value)
                },
                &method,
                &project,
            )?;
            self.defer(index, false);
            let timer = trace.then(Instant::now);
            let Some(native) = native::Native::compile(&plan, window) else {
                if trace {
                    eprintln!("jit decline {name} @{ip}");
                }
                return None;
            };
            if let Some(t) = timer {
                eprintln!(
                    "jit compile {name} @{ip} {} bytes {} us",
                    native.bytes(),
                    t.elapsed().as_micros()
                )
            }
            self.insert(Body {
                site: index,
                code: code.clone(),
                start: ip,
                layout: plan.layout,
                slots: offsets,
                made: Made::Region(native),
            })?
        };
        let Made::Region(native) = &body.made else {
            return None;
        };
        let (result, cursor) =
            body.layout
                .invoke(window, snapshot, budget as u64, |window, budget| {
                    native.invoke(window, budget, slots)
                })?;
        let next = result as u32 as usize;
        let effect = next == EFFECT;
        let next = if effect { body.layout.effect? } else { next };
        let work = budget - (result >> 32) as usize;
        if trace {
            eprintln!("jit exit {name} @{ip} -> {next} work={work}");
        }
        let lookup = body.layout.lookup_exit();
        let writes = body.layout.writes;
        let append = body.layout.append;
        let counter = body.layout.method.and_then(|(_, method)| {
            matches!(method.kind, MethodKind::Counter { .. }).then_some(window.bits[REGS] as i64)
        });
        // The VM leaves out a function whose loops are short. This exit owns
        // all writes up to the exact resume IP, even on a guard miss.
        if next == ip && work == 0 && !effect {
            self.miss(index);
        } else if cached {
            self.hit(index);
        }
        exit.lookup = lookup;
        exit.counter = counter;
        exit.append = append;
        exit.ip = next;
        exit.cursor = cursor;
        exit.trace = trace;
        exit.effect = effect;
        exit.work = work;
        exit.writes = writes;
        Some(())
    }

    /// Compiles the loop with calls at `ip`, if there is one. `whole` refuses
    /// a loop that would leave some of its instructions to the VM.
    fn compile_loop(
        &mut self,
        site: usize,
        (code, ip): (&Code, usize),
        host: &dyn loops::Host,
        (whole, versions): (bool, u8),
        name: &str,
    ) -> bool {
        let timer = self.trace.then(Instant::now);
        let Some((calls, native)) = loops::build(host, ip, whole, self.trace) else {
            return false;
        };
        if let Some(timer) = timer {
            eprintln!(
                "jit compile loop {name} @{ip} {} bytes {} us",
                native.bytes(),
                timer.elapsed().as_micros()
            );
        }
        self.insert(Body {
            site,
            code: code.clone(),
            start: ip,
            layout: Layout::default(),
            made: Made::Loop {
                calls,
                native: Box::new(native),
                versions,
            },
            slots: [u16::MAX; INPUTS],
        })
        .is_some()
    }

    fn run_loop(
        &mut self,
        exit: &mut Exit,
        index: usize,
        (code, ip): (&Code, usize),
        host: &dyn loops::Host,
        budget: usize,
        name: &str,
    ) -> Option<()> {
        let Made::Loop {
            calls,
            native,
            versions,
        } = &self.get(index, code, ip)?.made
        else {
            return None;
        };
        let versions = *versions;
        let mut left = calls.run(native, host, ip, budget);
        if left.is_none() {
            // The kinds of the values have changed, or what is called.
            let complete = calls.complete;
            if versions >= loops::VERSIONS {
                self.miss(index);
                return None;
            }
            self.remove(index);
            if self.compile_loop(index, (code, ip), host, (complete, versions + 1), name) {
                let Made::Loop { calls, native, .. } = &self.get(index, code, ip)?.made else {
                    return None;
                };
                left = calls.run(native, host, ip, budget);
            }
        }
        let left = left?;
        self.hit(index);
        if self.trace {
            eprintln!(
                "jit exit loop {name} @{ip} -> {} work={}",
                left.ip, left.work
            );
        }
        exit.ip = left.ip;
        exit.work = left.work;
        exit.trace = self.trace;
        exit.left = Some(left);
        Some(())
    }
}

pub struct Request<'a> {
    /// Metadata for guarded property and parameter paths. Standalone
    /// register-only requests may omit it.
    pub function: Option<&'a Function>,
    pub snapshot: Option<Snapshot<'a>>,
    pub code: &'a Code,
    pub ip: usize,
    pub slots: &'a [Option<Value>],
    pub constants: &'a [Value],
    pub budget: usize,
    pub name: &'a str,
    pub resolve: &'a dyn Fn(FunctionId) -> Option<Leaf>,
    /// For loops that call functions. Without it they are left to the VM.
    pub loops: Option<&'a dyn loops::Host>,
}

/// What `PHERA_JIT` stands for when it is not set.
static ON_BY_DEFAULT: AtomicBool = AtomicBool::new(true);

/// Compile at run time only when `PHERA_JIT` asks for it. Called before the
/// workers start: a thread reads the setting once.
pub fn disable_by_default() {
    ON_BY_DEFAULT.store(false, Ordering::Relaxed);
}

/// What `PHERA_JIT` says, if it is set: `0` turns off all native code, also
/// that of a package.
fn asked_for() -> Option<bool> {
    std::env::var_os("PHERA_JIT").map(|value| value != "0")
}

thread_local! {
    // Candidate scans must not allocate the code cache on a cold worker.
    static ENABLED: bool = asked_for().unwrap_or_else(|| ON_BY_DEFAULT.load(Ordering::Relaxed));
    static CACHE: RefCell<Option<Cache>> = RefCell::new(Cache::for_worker());
}

pub fn run(request: Request<'_>, property: impl Fn(I) -> Option<Value>) -> Option<Exit> {
    let mut result = None;
    run_guarded(
        (Dispatch::default(), &mut result),
        request,
        false,
        |_, op, _| property(op).map(|v| (0, v)),
        |_, _| None,
        |_, _, _| false,
        |_, _| None,
    )?;
    result.filter(|exit| exit.append.is_none())
}

/// Native code crosses into Rust for each element of a `foreach`, and Tier 2
/// keeps the cursor and the body together. For a long array Tier 2 is faster,
/// unless the body has enough instructions: measured, 4, and 6 with a key.
fn tier_two_walks(request: &Request<'_>) -> bool {
    let Some(snapshot) = request.snapshot.as_ref().filter(|s| s.tier_two) else {
        return false;
    };
    let body = &request.code[request.ip + 1..];
    let length = body
        .iter()
        .take(6)
        .position(|op| matches!(op, I::Jump { target } if target.index() == request.ip));
    let keyed = matches!(request.code[request.ip], I::IterNextKeyed { .. });
    match length {
        Some(1) => snapshot.array.len() >= WORTH_ENTERING,
        Some(length) => (keyed || length < 4) && snapshot.array.len() >= 4 * WORTH_ENTERING,
        None => false,
    }
}

/// The extra guards belong to the VM that owns class and scope information.
/// Slot numbers and method shapes are always checked against the live VM.
/// Build the result directly in caller-owned storage. On a refusal
/// disregard the scratch slot, which may contain a partially staged input.
#[inline(always)]
pub fn run_guarded<'a>(
    (dispatch, result): (Dispatch, &'a mut Option<Exit>),
    request: Request<'_>,
    packaged_only: bool,
    property: impl Fn(usize, I, Option<u16>) -> Option<(u16, Value)>,
    method: impl Fn(MethodSiteId, Option<&Code>) -> Option<(Method, Option<Value>)>,
    forward: impl Fn(I, &Code, bool) -> bool,
    project: impl Fn(Projection, Option<&Code>) -> Option<Projected>,
) -> Option<&'a mut Exit> {
    #[cfg(not(target_os = "linux"))]
    let _ = forward;
    if request.budget > u32::MAX as usize || tier_two_walks(&request) {
        return None;
    }
    let exit = result.insert(Exit::default());
    #[cfg(target_os = "linux")]
    if aot::installed() {
        if aot::run(exit, &request, &property, &method, &forward, &project).is_some() {
            return Some(exit);
        }
        if packaged_only || !runtime_enabled() {
            return None;
        }
        // A declined package may have staged a prefix of its inputs.
        // Release all owners before attempting a different runtime plan.
        *exit = Exit::default();
    }
    if packaged_only {
        return None;
    }
    CACHE
        .try_with(|cache| {
            cache.try_borrow_mut().ok()?.as_mut()?.run_into(
                exit,
                dispatch,
                request,
                property,
                |site| method(site, None),
                |call| project(call, None),
            )
        })
        .ok()??;
    Some(exit)
}

/// Whether this worker compiles while it runs.
#[inline]
pub fn runtime_enabled() -> bool {
    ENABLED.try_with(|enabled| *enabled).unwrap_or(false)
}

/// Tier 2 has its own candidates even with native dispatch disabled. Check
/// before constructing a request or borrowing the VM register window.
#[inline]
pub fn native_enabled() -> bool {
    #[cfg(target_os = "linux")]
    if aot::installed() {
        return true;
    }
    runtime_enabled()
}

fn constructor(f: &Function) -> bool {
    f.name
        .rsplit_once("::")
        .is_some_and(|(_, name)| name.eq_ignore_ascii_case("__construct"))
}

fn complex_dimension(f: &Function, op: I) -> bool {
    let (I::Fetch { path, .. } | I::IssetPath { path, .. }) = op else {
        return false;
    };
    use phera_bytecode::{PathBase, Step};
    !f.paths.get(path.index()).is_some_and(|p| {
        let keys = match (p.base, p.steps.as_slice()) {
            (PathBase::NamedStaticProperty { .. }, []) => return true,
            (PathBase::This { .. }, [Step::Property(_), keys @ ..]) => keys,
            (PathBase::Register(_), [Step::Index(_)]) => return true,
            (PathBase::Register(_), keys) => keys,
            _ => return false,
        };
        (1..=3).contains(&keys.len())
            && keys
                .iter()
                .all(|k| matches!(k, Step::Index(r) if r.index() < f.parameters.len()))
    })
}

/// Whether native code can start with the function: with a loop, and what
/// comes before it. Looked up once, when the function is loaded, so that
/// the others pay nothing for it when they are called.
pub fn entry_candidate(f: &Function) -> bool {
    #[cfg(target_os = "linux")]
    if aot::has_entry(&f.instructions) {
        return true;
    }
    runtime_enabled() && runtime_candidate(f)
}

/// Whether native code can take over a loop somewhere in the function, once
/// that has run for a while.
pub fn loop_candidate(f: &Function) -> bool {
    let code = &f.instructions;
    #[cfg(target_os = "linux")]
    if aot::has_loop(code) {
        return true;
    }
    runtime_enabled() && code.len() <= MAX_FUNCTION && loop_starts(code).next().is_some()
}

/// Whether a loop starts at `ip`, where a region can go round it.
pub fn starts_loop(code: &Code, ip: usize) -> bool {
    loop_starts(code).any(|start| start == ip)
}

/// Where the jumps back go, of the kinds that a region can contain.
fn loop_starts(code: &Code) -> impl Iterator<Item = usize> {
    code.iter().enumerate().filter_map(|(ip, op)| {
        match *op {
            I::Jump { target }
            | I::JumpIf { target, .. }
            | I::JumpIfNot { target, .. }
            | I::JumpIfNull { target, .. }
            | I::JumpIfNotNull { target, .. }
            | I::BinaryBranch { target, .. }
            | I::BinaryBranchIf { target, .. }
            | I::BinaryIntBranch { target, .. }
            | I::BinaryIntBranchIf { target, .. }
            | I::InstanceOfBranch { target, .. }
            | I::InstanceOfBranchIf { target, .. }
            | I::IncLocalJump { target, .. } => Some(target.index()),
            _ => None,
        }
        .filter(|&start| start <= ip)
    })
}

fn runtime_candidate(f: &Function) -> bool {
    let code = &f.instructions;
    if code.len() < 2
        || code.len() > MAX_FUNCTION
        || constructor(f)
        || loop_starts(code).next().is_none()
    {
        return false;
    }
    // The VM's method table is not available during the worker scan.
    // Count only a plausible getter or single-local call, then inspect
    // the rest of the body. Compilation always uses a resolved site.
    let Ok(plan) = Plan::inspect(code, 0, None, &|id| {
        let at = code
            .iter()
            .position(|op| matches!(op, I::CallMethod { site, .. } if *site == id))?;
        let mut slow = &code[at + 1..];
        if let [I::FetchThis { .. }, tail @ ..] = slow {
            slow = tail;
        }
        let [I::InitMethodCall { .. }, sends @ ..] = slow else {
            return None;
        };
        let mut sends = sends;
        if let [I::SendLocal { .. }, tail @ ..] = sends {
            sends = tail;
        }
        if let [I::Clear { .. }, tail @ ..] = sends {
            sends = tail;
        }
        let [I::Call { .. }, rest @ ..] = sends else {
            return None;
        };
        Some(Method {
            receiver: None,
            after: code.len() - rest.len(),
            kind: MethodKind::Getter,
        })
    }) else {
        return false;
    };
    // A branch directly back to the VM saves no register writes. Default
    // loads alone also cost less than preparing a native window.
    if !plan.loops
        || !plan.worth_compiling(false)
        || (plan.layout.writes == 0 && plan.layout.effect.is_none())
    {
        return false;
    }
    // A standalone property fetch or an early branch over a VM call is
    // cheaper in Tier 1. Packaged entries still support these operations.
    if plan.layout.expression.is_none()
        && let I::Fetch { path, .. } = code[0]
        && f.paths
            .get(path.index())
            .is_some_and(|p| !matches!(p.base, phera_bytecode::PathBase::Register(_)))
    {
        return false;
    }
    if let Some(expr) = plan.layout.expression {
        // Tier 1 already combines the null test with an element fetch
        // and appends short strings in place. Pay for a runtime transition
        // only for a longer chain. Register dimensions retain their
        // existing entry policy and packaged bodies need no compilation.
        if plan
            .layout
            .inputs
            .iter()
            .any(|&(_, op)| complex_dimension(f, op))
        {
            return false;
        }
        let n = plan.layout.inputs.len();
        return match expr.kind {
            expression::Kind::Concat => n >= 4,
            _ => {
                n >= 3
                    || plan.layout.inputs.iter().any(|&(_, op)| {
                        let I::Fetch { path, .. } = op else {
                            return false;
                        };
                        let p = &f.paths[path.index()];
                        matches!(p.base, phera_bytecode::PathBase::Register(_))
                            || p.steps.len() >= 4
                    })
            }
        };
    }
    // Avoid repeatedly probing an input the host can never supply or
    // retrying code generation for an unsupported scalar operation.
    for (i, &op) in plan.ops.iter().enumerate() {
        if plan.skipped & (1 << i) != 0 {
            continue;
        }
        if plan.layout.fold.is_none() && complex_dimension(f, op) {
            return false;
        }
        if let I::Binary { op, .. }
        | I::BinaryInt { op, .. }
        | I::AssignOp { op, .. }
        | I::AssignOpTake { op, .. } = op
            && matches!(
                op,
                BinaryOp::Concat
                    | BinaryOp::Power
                    | BinaryOp::ShiftLeft
                    | BinaryOp::ShiftRight
                    | BinaryOp::LogicalXor
                    | BinaryOp::Spaceship
                    | BinaryOp::Coalesce
            )
        {
            return false;
        }
    }
    // A snapshot that hands straight back to PHP for each element
    // should keep its original delayed Tier 2 schedule.
    if matches!(plan.ops.last(), Some(I::IterStart { .. })) {
        return Plan::inspect(code, plan.ops.len(), None, &|_| None)
            .is_ok_and(|p| p.layout.iteration.is_some_and(|i| i.backedge.is_some()));
    }
    true
}

#[cfg(test)]
mod tests;
