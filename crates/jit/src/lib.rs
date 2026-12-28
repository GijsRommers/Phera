//! Worker-local native regions for immutable PHP register bytecode.
//! PHP values never change ownership on entry. Only plain scalar writes
//! are committed, at the exact next IP, before handing control to the VM.
#![cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Instant;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, Code, FetchMode, FunctionId, Instruction as I, Reg,
};
use phera_value::Value;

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

#[derive(Default)]
struct Layout {
    writes: u32,
    reads: u32,
    // Instructions with loop-invariant reads from the current request.
    inputs: Vec<I>,
    calls: Vec<(FunctionId, Leaf)>,
}

struct Plan<'a> {
    start: usize,
    ops: &'a [I],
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
        self.ops.iter().any(|op| {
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
            )
        })
    }

    #[cfg(test)]
    fn new(code: &'a Code, start: usize) -> Option<Self> {
        Self::resolve(code, start, &|_| None)
    }

    fn resolve(
        code: &'a Code,
        start: usize,
        resolve: &impl Fn(FunctionId) -> Option<Leaf>,
    ) -> Option<Self> {
        Self::inspect(code, start, Some(resolve)).ok()
    }

    fn inspect(
        code: &'a Code,
        start: usize,
        resolve: Option<&dyn Fn(FunctionId) -> Option<Leaf>>,
    ) -> Result<Self, (usize, &'static str)> {
        let mut layout = Layout::default();
        let mut invariant = 0;
        let mut end = start;
        let mut backedge = false;
        for &op in code
            .get(start..)
            .ok_or((start, "entry outside bytecode"))?
            .iter()
            .take(MAX_OPS)
        {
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
                if layout.inputs.len() == INPUTS {
                    return Err((end, "invariant input limit"));
                }
                layout.inputs.push(op);
            }
            layout.reads |= reads;
            layout.writes |= writes;
            if let Some(target) = branch {
                if target.index() >= code.len() {
                    return Err((end, "invalid branch target"));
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
        if !backedge && end - start < 4 {
            return Err((end, "short scalar prefix"));
        }
        Ok(Self {
            start,
            ops: &code[start..end],
            layout,
        })
    }
}

impl Layout {
    fn load(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        property: &impl Fn(I) -> Option<Value>,
    ) -> Option<Window> {
        self.load_with(slots, constants, &|_, op| property(op))
    }

    fn load_with(
        &self,
        slots: &[Option<Value>],
        constants: &[Value],
        property: &impl Fn(usize, I) -> Option<Value>,
    ) -> Option<Window> {
        let mut w = Window {
            bits: [0; REGS + INPUTS],
            tags: [0; REGS + INPUTS],
        };
        for r in indices(self.reads | self.writes) {
            w.set(r, slots.get(r)?.as_ref());
            if w.tags[r] == HEAP && self.writes & (1 << r) != 0 {
                return None;
            }
        }
        for (i, &input) in self.inputs.iter().enumerate() {
            let value = match input {
                I::LoadConst { constant, .. } | I::AssignConst { constant, .. } => {
                    constants.get(constant.index())?
                }
                I::BuiltinUnary { op, src, .. } => {
                    let source = slots.get(src.index())?.as_ref()?;
                    let len = match (op, source) {
                        (BuiltinUnary::Strlen, value) => value.as_str_bytes()?.len(),
                        (BuiltinUnary::Sizeof | BuiltinUnary::Count, Value::Array(a)) => a.len(),
                        _ => return None,
                    };
                    &Value::Int(len as i64)
                }
                I::FetchProp { .. } => &property(i, input)?,
                _ => return None,
            };
            w.set(REGS + i, Some(value));
            if w.tags[REGS + i] == HEAP {
                return None;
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
    pub fn commit(self, mut store: impl FnMut(usize, Option<Value>)) {
        for r in indices(self.writes) {
            store(r, self.window.value(r));
        }
    }
}

struct Body {
    code: Code,
    start: usize,
    layout: Layout,
    native: native::Native,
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

    fn run(&mut self, request: Request<'_>, property: impl Fn(I) -> Option<Value>) -> Option<Exit> {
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
            (b, b.layout.load(slots, constants, &property)?)
        } else {
            heat.1 = u8::MAX;
            let Some(plan) = Plan::resolve(code, ip, &resolve).filter(Plan::worth_compiling) else {
                if trace {
                    eprintln!("jit miss {name} @{ip} {:?}", code[ip]);
                }
                return None;
            };
            heat.1 = threshold + 8;
            let window = plan.layout.load(slots, constants, &property)?;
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
    run_guarded(request, |op, _| property(op), |_, _| false)
}

/// The extra guards belong to the VM that owns class and scope information.
/// The plain JIT never assumes a fixed slot or a method identity.
pub fn run_guarded(
    request: Request<'_>,
    property: impl Fn(I, Option<u16>) -> Option<Value>,
    method: impl Fn(phera_bytecode::MethodSiteId, &Code) -> bool,
) -> Option<Exit> {
    #[cfg(not(target_os = "linux"))]
    let _ = method;
    if request.budget > u32::MAX as usize {
        return None;
    }
    #[cfg(target_os = "linux")]
    if let Some(exit) = aot::run(&request, &property, &method) {
        return Some(exit);
    }
    CACHE
        .try_with(|cache| {
            cache
                .try_borrow_mut()
                .ok()?
                .as_mut()?
                .run(request, |op| property(op, None))
        })
        .ok()?
}

/// Leaf arithmetic that is long enough to amortize crossing the VM boundary.
/// Loop and recursion candidates already have their own entry classification.
pub fn straight_line(code: &Code) -> bool {
    #[cfg(target_os = "linux")]
    if aot::has_entry(code) {
        return true;
    }
    // A final explicit return is followed by the compiler's implicit
    // null return. Count only the reachable instructions of this shape.
    let body = code.strip_suffix(&[I::ReturnNull]).unwrap_or(code);
    (9..=MAX_OPS + 1).contains(&body.len())
        && matches!(body.last(), Some(I::Return { .. }))
        && code
            .iter()
            .filter(|op| {
                matches!(
                    op,
                    I::Binary { .. }
                        | I::BinaryInt { .. }
                        | I::AssignOp { .. }
                        | I::AssignOpTake { .. }
                )
            })
            .take(4)
            .count()
            == 4
        && Plan::inspect(code, 0, None).is_ok_and(|p| p.ops.len() + 1 == body.len())
}

#[cfg(test)]
mod tests;
