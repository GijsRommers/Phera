//! Worker-local native regions for immutable PHP register bytecode.
//! The VM commits scalar writes and single-owner return values at the
//! exact next IP. Generated code never handles an owning PHP pointer.
#![cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Instant;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, Code, FetchMode, FunctionId, Instruction as I,
    MethodSiteId, Reg,
};
use phera_value::{Shared, Value};

#[cfg(target_os = "linux")]
pub mod aot;
mod lower;
mod native;
pub use native::live_code;

const REGS: usize = 32;
const INPUTS: usize = 8;
const MAX_OPS: usize = 64;
const MAX_FUNCTION: usize = 1024;
const MAX_BODIES: usize = 64;
const MAX_BYTES: usize = 512 * 1024;

const UNDEF: u64 = 0;
const NULL: u64 = 1;
const BOOL: u64 = 2;
const INT: u64 = 3;
const FLOAT: u64 = 4;
const HEAP: u64 = 5;

#[repr(C)]
struct Window {
    bits: [u64; REGS + INPUTS],
    tags: [u64; REGS + INPUTS],
    // Outside the two addressable IR arrays. Drop releases a staged
    // owner on every decline, including work limits and failed codegen.
    retained: Option<Value>,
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

impl Window {
    fn set(&mut self, i: usize, value: Option<&Value>) {
        (self.tags[i], self.bits[i]) = match value {
            None => (UNDEF, 0),
            Some(Value::Null) => (NULL, 0),
            Some(Value::Boolean(v)) => (BOOL, u64::from(v.get())),
            Some(Value::Int(v)) => (INT, *v as u64),
            Some(Value::Double(v)) => (FLOAT, v.get().to_bits()),
            _ => (HEAP, 0),
        };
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
    Getter,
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
    inputs: Vec<I>,
    calls: Vec<(FunctionId, Leaf)>,
    method: Option<(MethodSiteId, Method)>,
    // Exactly one producer, its destination and the PHP return. A heap
    // result can neither be consumed in native code nor overwrite an owner.
    return_only: bool,
}

struct Plan<'a> {
    start: usize,
    ops: &'a [I],
    skipped: u64,
    #[cfg(target_os = "linux")]
    input_mask: u64,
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
    fn worth_compiling(&self) -> bool {
        self.layout.return_only
            || self.ops.iter().any(|op| {
                matches!(
                    op,
                    I::Binary { .. }
                        | I::BinaryInt { .. }
                        | I::AssignOp { .. }
                        | I::AssignOpTake { .. }
                        | I::FetchIndex { .. }
                        | I::FetchProp { .. }
                        | I::BuiltinUnary { .. }
                        | I::CallDirect { .. }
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
        let mut layout = Layout::default();
        let mut invariant = 0;
        // One bit per instruction. No native edge may land in the site's
        // general send/call sequence. VM exits retain the original IPs.
        let mut skipped = 0u64;
        let mut input_mask = 0u64;
        let mut targets = 0u64;
        let mut end = start;
        let mut backedge = false;
        for &op in code
            .get(start..)
            .ok_or((start, "entry outside bytecode"))?
            .iter()
            .take(MAX_OPS)
        {
            if skipped & (1 << (end - start)) != 0 {
                end += 1;
                continue;
            }
            let bit = |r| bit(r).ok_or((end, "register outside scalar window"));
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
                I::Jump { target } => {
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
                I::BuiltinUnary {
                    dst,
                    src,
                    op: BuiltinUnary::Strlen | BuiltinUnary::Count | BuiltinUnary::Sizeof,
                } => {
                    input = true;
                    invariant |= bit(src)?;
                    (bit(src)?, bit(dst)?)
                }
                I::FetchProp {
                    dst,
                    object,
                    is_this,
                    mode: FetchMode::Read,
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
                    let shape = method(site).ok_or((end, "unresolved method site"))?;
                    if layout.method.is_some()
                        || shape.after <= end + 1
                        || shape.after >= code.len()
                        || shape.after - start > MAX_OPS
                    {
                        return Err((end, "method site outside region or multiple sites"));
                    }
                    if let Some(receiver) = shape.receiver {
                        invariant |= bit(receiver)?;
                    }
                    for ip in end + 1..shape.after {
                        skipped |= 1 << (ip - start);
                    }
                    layout.method = Some((site, shape));
                    let reads = match shape.kind {
                        MethodKind::Getter => {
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
                    layout.inputs.push(op);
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
            if backedge {
                break;
            }
        }
        // Never pay for a short prefix in front of a call or other VM work.
        if invariant & layout.writes != 0 {
            return Err((end, "region mutates an invariant input"));
        }
        if end >= code.len() || !backedge && !matches!(code[end], I::Return { .. } | I::ReturnNull)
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
        // A short complete function is useful at its entry. Never pay for
        // a tiny fragment immediately before returning to the caller.
        if !backedge && (start == end || (start != 0 && end - start < 4)) {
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
        Ok(Self {
            start,
            ops: &code[start..end],
            skipped,
            #[cfg(target_os = "linux")]
            input_mask,
            layout,
        })
    }
}

impl Layout {
    #[cfg(test)]
    fn load(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        property: &impl Fn(I) -> Option<Value>,
    ) -> Option<Window> {
        self.load_with(slots, constants, |_, op| property(op), &|_| None)
    }

    fn load_with(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        mut property: impl FnMut(usize, I) -> Option<Value>,
        method: &impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
    ) -> Option<Window> {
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
                // Encode multiplication in bit zero. Convert to i64 before
                // negating so even subtraction of i32::MIN fits in 34 bits.
                let n = i64::from(rhs);
                Some(Value::Int(match op {
                    BinaryOp::Add => n << 1,
                    BinaryOp::Subtract => -n << 1,
                    BinaryOp::Multiply => (n << 1) | 1,
                    _ => return None,
                }))
            } else if actual.kind == expected.kind {
                value
            } else {
                return None;
            }
        } else {
            None
        };
        let mut w = Window {
            bits: [0; REGS + INPUTS],
            tags: [0; REGS + INPUTS],
            retained: None,
        };
        for r in indices(self.reads | self.writes) {
            w.set(r, slots.get(r)?.as_ref());
            if w.tags[r] == HEAP {
                if self.writes & (1 << r) != 0 {
                    return None;
                }
                if self.return_only && self.inputs.is_empty() {
                    w.retained = Some(duplicate_for_return(slots[r].as_ref()?)?);
                }
            }
        }
        for (i, &input) in self.inputs.iter().enumerate() {
            let value = match input {
                I::LoadConst { constant, .. } | I::AssignConst { constant, .. } => {
                    duplicate_for_return(constants.get(constant.index())?)?
                }
                I::BuiltinUnary { op, src, .. } => {
                    let source = slots.get(src.index())?.as_ref()?;
                    let len = match (op, source) {
                        (BuiltinUnary::Strlen, value) => value.as_str_bytes()?.len(),
                        (BuiltinUnary::Sizeof | BuiltinUnary::Count, Value::Array(a)) => a.len(),
                        _ => return None,
                    };
                    Value::Int(len as i64)
                }
                I::FetchProp { .. } => property(i, input)?,
                I::CallMethod { .. } => method_input.take()?,
                _ => return None,
            };
            w.set(REGS + i, Some(&value));
            if w.tags[REGS + i] == HEAP {
                if !self.return_only || matches!(value, Value::Reference(_)) {
                    return None;
                }
                w.retained = Some(value);
            }
        }
        Some(w)
    }
}

/// A completed prefix, including all scalar writes through the instruction
/// just before ip. The caller publishes this before any VM operation.
pub struct Exit {
    pub ip: usize,
    pub work: usize,
    writes: u32,
    window: Window,
}

impl Exit {
    pub fn commit(mut self, mut store: impl FnMut(usize, Option<Value>)) {
        for r in indices(self.writes) {
            let value = if self.window.tags[r] == HEAP {
                Some(self.window.retained.take().expect("single retained return"))
            } else {
                self.window.value(r)
            };
            store(r, value);
        }
    }
}

struct Body {
    code: Code,
    start: usize,
    layout: Layout,
    native: native::Native,
    slots: [u16; INPUTS],
}

struct Cache {
    bodies: VecDeque<Body>,
    bytes: usize,
    // Counts may collide. Actual dispatch always checks the pinned Code
    // allocation and exact entry offset, even when a request reuses an ID.
    heat: Box<[(usize, u8); 256]>,
    trace: bool,
}

impl Cache {
    fn insert(&mut self, body: Body) -> Option<&Body> {
        if body.native.bytes() > MAX_BYTES {
            return None;
        }
        while self.bodies.len() >= MAX_BODIES || self.bytes + body.native.bytes() > MAX_BYTES {
            self.bytes -= self.bodies.pop_front()?.native.bytes();
        }
        self.bytes += body.native.bytes();
        self.bodies.push_back(body);
        self.bodies.back()
    }

    fn run(
        &mut self,
        request: Request<'_>,
        property: impl Fn(I, Option<u16>) -> Option<(u16, Value)>,
        method: impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
    ) -> Option<Exit> {
        let Request {
            code,
            ip,
            slots,
            constants,
            budget,
            name,
            resolve,
        } = request;
        if budget == 0 || code.len() > MAX_FUNCTION || ip >= code.len() {
            return None;
        }
        let key = (code.as_ptr() as usize).rotate_right(4) ^ ip.wrapping_mul(0x9e3779b1);
        let index = key.wrapping_mul(0x9e3779b97f4a7c15) >> 56;
        let heat = &mut self.heat[index];
        if heat.0 != key {
            *heat = (key, 0)
        }
        let trace = self.trace;
        let threshold = if ip == 0 { 16 } else { 2 };
        // Rejected sites skip both the code search and planning. Retry
        // after a bounded interval: an allocation can be reused by eval,
        // or a new request can have different property sites and values.
        if heat.1 > threshold {
            heat.1 -= 1;
            return None;
        }
        if heat.1 < threshold {
            heat.1 += 1;
            if heat.1 < threshold {
                return None;
            }
        }
        let (body, mut window) = if let Some(b) = self
            .bodies
            .iter()
            .find(|b| b.start == ip && b.code.as_ptr() == code.as_ptr())
        {
            if b.layout
                .calls
                .iter()
                .any(|&(id, leaf)| resolve(id) != Some(leaf))
            {
                return None;
            }
            let window = b.layout.load_with(
                slots,
                constants,
                |i, op| property(op, Some(b.slots[i])).map(|(_, v)| v),
                &method,
            )?;
            (b, window)
        } else {
            heat.1 = u8::MAX;
            let Some(plan) =
                Plan::inspect(code, ip, Some(resolve), &|site| method(site).map(|p| p.0))
                    .ok()
                    .filter(Plan::worth_compiling)
            else {
                if trace {
                    eprintln!("jit miss {name} @{ip} {:?}", code[ip]);
                }
                return None;
            };
            heat.1 = threshold + 8;
            let mut offsets = [u16::MAX; INPUTS];
            let window = plan.layout.load_with(
                slots,
                constants,
                |i, op| {
                    let (offset, value) = property(op, None)?;
                    offsets[i] = offset;
                    Some(value)
                },
                &method,
            )?;
            heat.1 = u8::MAX;
            let timer = trace.then(Instant::now);
            let Some(native) = native::Native::compile(&plan, &window) else {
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
            heat.1 = threshold;
            let b = self.insert(Body {
                code: code.clone(),
                start: ip,
                layout: plan.layout,
                slots: offsets,
                native,
            })?;
            (b, window)
        };
        let result = body.native.invoke(&mut window, budget as u64, slots);
        let next = result as u32 as usize;
        let work = budget - (result >> 32) as usize;
        if trace {
            eprintln!("jit exit {name} @{ip} -> {next} work={work}");
        }
        let writes = body.layout.writes;
        // As in the VM's WORTH_ENTERING check, let Tier 2 run uninterrupted
        // after short slices. Only defer future attempts. This exit still
        // owns all writes up to the exact resume IP, even on a guard miss.
        if ip != 0 && work < 64 && work < budget {
            self.heat[index].1 = u8::MAX;
        }
        Some(Exit {
            ip: next,
            work,
            writes,
            window,
        })
    }
}

pub struct Request<'a> {
    pub code: &'a Code,
    pub ip: usize,
    pub slots: &'a [Option<Value>],
    pub constants: &'a [Value],
    pub budget: usize,
    pub name: &'a str,
    pub resolve: &'a dyn Fn(FunctionId) -> Option<Leaf>,
}

impl Cache {
    fn for_worker() -> Option<Self> {
        if std::env::var_os("PHERA_JIT").as_deref() == Some("0".as_ref()) {
            return None;
        }
        Some(Self {
            trace: std::env::var_os("PHERA_JIT_TRACE").is_some(),
            bodies: VecDeque::new(),
            bytes: 0,
            heat: Box::new([(0, 0); 256]),
        })
    }
}

thread_local! {
    static CACHE: RefCell<Option<Cache>> = RefCell::new(Cache::for_worker());
}

pub fn run(request: Request<'_>, property: impl Fn(I) -> Option<Value>) -> Option<Exit> {
    run_guarded(
        request,
        |op, _| property(op).map(|v| (0, v)),
        |_, _| None,
        |_, _| false,
    )
}

/// The extra guards belong to the VM that owns class and scope information.
/// Slot numbers and method shapes are always checked against the live VM.
pub fn run_guarded(
    request: Request<'_>,
    property: impl Fn(I, Option<u16>) -> Option<(u16, Value)>,
    method: impl Fn(MethodSiteId, Option<&Code>) -> Option<(Method, Option<Value>)>,
    forward: impl Fn(I, &Code) -> bool,
) -> Option<Exit> {
    #[cfg(not(target_os = "linux"))]
    let _ = forward;
    if request.budget > u32::MAX as usize {
        return None;
    }
    #[cfg(target_os = "linux")]
    if let Some(exit) = aot::run(&request, &property, &method, &forward) {
        return Some(exit);
    }
    CACHE
        .try_with(|cache| {
            cache
                .try_borrow_mut()
                .ok()?
                .as_mut()?
                .run(request, property, |site| method(site, None))
        })
        .ok()?
}

/// Classify complete scalar bodies before declarations and site records exist.
/// Loop and recursion candidates already have their own entry classification.
pub fn straight_line(code: &Code) -> bool {
    #[cfg(target_os = "linux")]
    if aot::has_entry(code) {
        return true;
    }
    // A final explicit return is followed by the compiler's implicit
    // null return. Count only the reachable instructions of this shape.
    let body = code.strip_suffix(&[I::ReturnNull]).unwrap_or(code);
    if !(2..=MAX_OPS + 1).contains(&body.len()) || !matches!(body.last(), Some(I::Return { .. })) {
        return false;
    }
    // The VM's method table is not available during the worker scan.
    // Count only a plausible getter or single-local call, then inspect
    // the rest of the body. Compilation always uses a resolved site.
    Plan::inspect(code, 0, None, &|id| {
        let at = body
            .iter()
            .position(|op| matches!(op, I::CallMethod { site, .. } if *site == id))?;
        let mut slow = &body[at + 1..];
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
            after: body.len() - rest.len(),
            kind: MethodKind::Getter,
        })
    })
    .is_ok_and(|p| p.ops.len() + 1 == body.len() && p.worth_compiling())
}

#[cfg(test)]
mod tests;
