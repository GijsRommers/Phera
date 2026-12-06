//! The direct form of small PHP functions: Rust locals, Rust arguments,
//! a Rust return value (see `phera_vm::native_aot::direct`).
//!
//! ```text
//! pub fn fast_u0_f3<const G: bool>(ctx, f: DirectFn, this: Option<&Value>,
//!                                  depth: u32, a0: Option<Value>) -> Option<Value> {
//!     let mut r0: Option<Value> = a0;          // $key, a Rust local
//!     let mut r4: Option<Value> = None;
//!     'b6: { 'b0: { }
//!         // block 0
//!         let v = ctx.direct_elements(f, PathId(0), this?, &[r3.as_ref()?], true)?;
//!         direct::set(&mut r4, v);
//!         if direct::is_null(r4.as_ref()?) { break 'b6; }
//!         ...
//!     }
//!     // block 6
//!     return Some(r1.take()?);
//! }
//! ```
//!
//! A function gets a direct form when every instruction it can run is one
//! this module lowers to Rust that PHP cannot observe (see the VM module for
//! why that is exact): moves, operators that raise nothing, branches
//! forward, reads of `$this`, properties and array elements, calls of other
//! functions with a direct form, returns. Every `?` and `return None` in
//! the generated code is a *restart*: the caller makes the same call the
//! canonical way.
//!
//! Which functions qualify depends on their callees, so it is decided for
//! the whole build at once ([`DirectSet::build`]): a function is in the set
//! when it qualifies on its own and every function it calls is in the set.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use phera_bytecode::{
    ArgumentLayout, BinaryOp, CastKind, CompiledUnit, Constant, FetchMode, Function, IncDec,
    Instruction, PathBase, Step as PathStep, UnaryOp,
};

use crate::index::{BodyRef, CallTargets};
use crate::lower::fmt_byte_string;
use crate::switches;

/// Most parameters a function with a direct form takes: each is one Rust
/// argument.
pub(crate) const MAX_DIRECT_PARAMS: usize = 6;

/// Most registers of a function with a direct form: each is one Rust local.
pub(crate) const MAX_DIRECT_REGISTERS: u16 = 64;

/// Most forward-jump targets of a function with a direct form: each is one
/// nested labeled block.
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

/// A path from the module of unit `from` to item `name` of unit `unit`.
fn item_path(unit: usize, from: usize, name: &str) -> String {
    if unit == from {
        name.to_owned()
    } else {
        format!("super::u{unit}::{name}")
    }
}

/// What a function's direct form calls and how its call instructions fit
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
    /// For each `Call` of a static call: its `InitStaticCall`, and how many
    /// arguments were sent.
    statics: HashMap<u32, (u32, usize)>,
    /// Forward-jump targets: where a labeled block ends.
    blocks: Vec<u32>,
}

/// Whether function `function` (ordinal `ordinal` of `unit`, its calls
/// expected to reach `targets`) could have a direct form, whatever its
/// callees: `None` when one of its instructions has no direct lowering.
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
        && function.handlers.is_empty()
        && function.iterators == 0
        && function.captures == 0
        && function.statics.is_empty()
        && function.registers <= MAX_DIRECT_REGISTERS
        && !function.name.starts_with('{')
        && function.argument_layout == ArgumentLayout::Fixed
        && function.parameters.len() <= MAX_DIRECT_PARAMS
        && function
            .parameters
            .iter()
            .all(|parameter| !parameter.by_reference && !parameter.variadic);
    if !plain {
        return None;
    }

    use Instruction as I;
    let insts = &function.instructions;
    let mut shape = DirectShape {
        params: function.parameters.len(),
        ..DirectShape::default()
    };
    let mut blocks = HashSet::new();
    // Static calls being prepared: their `InitStaticCall` and the arguments
    // sent so far.
    let mut pending: Vec<(u32, usize)> = Vec::new();
    let constant = |id: usize| unit.constants.get(id).is_some();
    let mut forward = |ip: usize, target: u32| -> Option<()> {
        (target as usize > ip && (target as usize) < insts.len()).then_some(())?;
        blocks.insert(target);
        Some(())
    };

    let mut ip = 0;
    while ip < insts.len() {
        let at = ip as u32;
        match insts[ip] {
            I::Nop
            | I::LoadInt { .. }
            | I::LoadBool { .. }
            | I::LoadNull { .. }
            | I::Move { .. }
            | I::Assign { .. }
            | I::AssignTake { .. }
            | I::Clear { .. }
            | I::Binary { .. }
            | I::BinaryInt { .. }
            | I::AssignOp { .. }
            | I::AssignOpTake { .. }
            | I::Unary { .. }
            | I::IncDecLocal { .. }
            | I::FetchThis { .. }
            | I::ThisOrNull { .. }
            | I::CheckType { .. }
            | I::Return { .. }
            | I::ReturnNull => {}
            I::Cast { to, .. } if to != CastKind::Array && to != CastKind::Object => {}
            I::LoadConst { constant: id, .. } | I::AssignConst { constant: id, .. } => {
                constant(id.index()).then_some(())?;
            }
            I::Jump { target }
            | I::JumpIf { target, .. }
            | I::JumpIfNot { target, .. }
            | I::JumpIfNull { target, .. }
            | I::JumpIfNotNull { target, .. }
            | I::BinaryBranch { target, .. }
            | I::BinaryBranchIf { target, .. }
            | I::BinaryIntBranch { target, .. }
            | I::BinaryIntBranchIf { target, .. } => forward(ip, target.0)?,
            I::ReceiveDefault { param, passed } => {
                (param.index() < shape.params).then_some(())?;
                forward(ip, passed.0)?;
            }
            I::FetchProp { mode, .. } | I::FetchIndex { mode, .. }
                if mode != FetchMode::Destructure => {}
            I::Fetch { path, mode, .. } if mode != FetchMode::Destructure => {
                path_read(function, path.index())?;
            }
            I::CallMethod { site, .. } => {
                let site = function.method_sites.get(site.index())?;
                shape.calls.insert(at, targets.at(at)?);
                forward(ip, site.after.0)?;
                // The general sequence after it never runs in the direct form.
                ip = site.after.index();
                continue;
            }
            I::CallDirect {
                function: callee, ..
            } => {
                let callee = BodyRef {
                    unit: unit_index,
                    ordinal: callee.0.checked_add(1)?,
                };
                shape.calls.insert(at, callee);
            }
            I::InitStaticCall { class, .. } => {
                let written = &unit.symbols.get(class.index())?.name;
                if written
                    .trim_start_matches('\\')
                    .eq_ignore_ascii_case("static")
                {
                    return None;
                }
                pending.push((at, 0));
            }
            I::SendLocal { .. } | I::SendValue { .. } | I::SendTake { .. } => {
                let (init, sent) = pending.last_mut()?;
                shape.sends.insert(at, (*init, *sent));
                *sent += 1;
            }
            I::SendConst { constant: id } => {
                constant(id.index()).then_some(())?;
                let (init, sent) = pending.last_mut()?;
                shape.sends.insert(at, (*init, *sent));
                *sent += 1;
            }
            I::Call { .. } => {
                let (init, sent) = pending.pop()?;
                shape.calls.insert(at, targets.at(at)?);
                shape.statics.insert(at, (init, sent));
            }
            _ => return None,
        }
        ip += 1;
    }
    if !pending.is_empty() || blocks.len() > MAX_DIRECT_BLOCKS {
        return None;
    }
    let mut blocks: Vec<u32> = blocks.into_iter().collect();
    blocks.sort_unstable();
    shape.blocks = blocks;
    Some(shape)
}

/// A path the direct form reads: `$this->a` / `$obj->a` followed by up to
/// [`MAX_PATH_KEYS`] keys, or `$local[$k]...`.
fn path_read(function: &Function, path: usize) -> Option<()> {
    let path = function.paths.get(path)?;
    let keys = match (path.base, path.steps.as_slice()) {
        (PathBase::This { .. } | PathBase::Register(_), [PathStep::Property(_), keys @ ..]) => keys,
        (PathBase::Register(_), keys) => keys,
        _ => return None,
    };
    (keys.len() <= MAX_PATH_KEYS && keys.iter().all(|step| matches!(step, PathStep::Index(_))))
        .then_some(())
}

/// The functions of a build that get a direct form.
#[derive(Debug, Default)]
pub(crate) struct DirectSet {
    shapes: HashMap<(usize, u32), DirectShape>,
}

impl DirectSet {
    /// Keeps, of the functions that qualify on their own (`shapes`), those
    /// whose callees are all kept too.
    pub(crate) fn build(mut shapes: HashMap<(usize, u32), DirectShape>) -> Self {
        loop {
            let dropped: Vec<(usize, u32)> = shapes
                .iter()
                .filter(|(_, shape)| {
                    shape
                        .calls
                        .values()
                        .any(|callee| !shapes.contains_key(&(callee.unit, callee.ordinal)))
                })
                .map(|(&key, _)| key)
                .collect();
            if dropped.is_empty() {
                break;
            }
            for key in dropped {
                shapes.remove(&key);
            }
        }
        Self { shapes }
    }

    /// The shape of `body`'s direct form, if it has one.
    pub(crate) fn get(&self, body: BodyRef) -> Option<&DirectShape> {
        self.shapes.get(&(body.unit, body.ordinal))
    }
}

/// The text of the call of `callee`'s direct form from a canonical body of
/// unit `from`: the arguments are the expressions `args` (each evaluating
/// to a `Value`), `this` an `Option<&Value>` expression.
pub(crate) fn call_expr(
    callee: BodyRef,
    shape: &DirectShape,
    from: usize,
    (function, this): (&str, &str),
    args: &[String],
) -> String {
    let fast = item_path(callee.unit, from, &fast_name(callee.unit, callee.ordinal));
    let mut text = format!("{fast}::<G>(ctx, {function}, {this}, depth");
    for index in 0..shape.params {
        match args.get(index) {
            Some(arg) => {
                let _ = write!(text, ", {arg}");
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

/// Writes the direct form of function `ordinal` of unit `unit_index`.
pub(crate) fn lower_direct(
    out: &mut String,
    (unit_index, unit): (usize, &CompiledUnit),
    (ordinal, function): (u32, &Function),
    set: &DirectSet,
) {
    let body = BodyRef {
        unit: unit_index,
        ordinal,
    };
    let Some(shape) = set.get(body) else {
        return;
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
        block_start: 0,
    };
    let insts = &function.instructions;
    let mut starts = shape.blocks.iter().copied().peekable();
    let mut ip = 0usize;
    while ip < insts.len() {
        let at = ip as u32;
        if starts.peek() == Some(&at) {
            starts.next();
            emitter.block_start = at;
            let _ = writeln!(emitter.out, "    }}");
        }
        // A method call's general sequence never runs here: the call goes
        // on at the site's `after`.
        if let Instruction::CallMethod { site, .. } = insts[ip] {
            emitter.call_method(at, site.index());
            ip = function.method_sites[site.index()].after.index();
            // Code between here and `after` never runs: `after` starts a
            // block, which the loop opens next.
            continue;
        }
        // `return <literal>` compiles to a load into a fresh register and
        // a return of it; returning the literal itself keeps the register
        // (and its drop at every other return) out of the Rust function.
        if let Some((dst, value)) = emitter.literal(insts[ip])
            && let Some(&Instruction::Return { src }) = insts.get(ip + 1)
            && src == dst
            && starts.peek() != Some(&(at + 1))
        {
            emitter.returning(&value);
            ip += 2;
            continue;
        }
        emitter.instruction(at, insts[ip]);
        ip += 1;
    }
    // Falling off the end of the code is never expected.
    let _ = writeln!(emitter.out, "    return None;");

    let fast = fast_name(unit_index, ordinal);
    let restarts = restarts_name(unit_index, ordinal);
    let mut params = String::new();
    let mut args = String::new();
    for index in 0..shape.params {
        let _ = write!(params, ", a{index}: Option<Value>");
        let _ = write!(args, ", a{index}");
    }
    let signature = format!(
        "<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, depth: u32{params}) -> Option<Value>"
    );
    let _ = writeln!(out, "static {restarts}: Restarts = Restarts::new();\n");
    let _ = writeln!(
        out,
        "// PHP: {} (direct form)",
        function.name.replace(['\n', '\r'], " ")
    );
    let _ = writeln!(out, "pub fn {fast}{signature} {{");
    let _ = writeln!(out, "    if G || {restarts}.off() {{ return None; }}");
    let _ = writeln!(
        out,
        "    if !ctx.direct_room(depth) {{ {restarts}.give_up(); return None; }}"
    );
    let _ = writeln!(
        out,
        "    let value = {fast}_body::<G>(ctx, f, this, depth{args});"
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
    for (index, parameter) in function.parameters.iter().enumerate() {
        let _ = writeln!(out, "    let mut r{index}: Option<Value> = a{index};");
        if parameter.ty.is_some() {
            let _ = writeln!(
                out,
                "    if let Some(value) = r{index}.as_mut() {{ if !ctx.direct_param(f, {index}, value) {{ return None; }} }}"
            );
        }
    }
    for register in shape.params..function.registers as usize {
        if emitter.used[register / 64] & (1 << (register % 64)) != 0 {
            let _ = writeln!(out, "    let mut r{register}: Option<Value> = None;");
        }
    }
    for (init, index) in &emitter.slots {
        let _ = writeln!(out, "    let mut s{init}_{index}: Option<Value> = None;");
    }
    out.push_str("    ");
    for block in shape.blocks.iter().rev() {
        let _ = write!(out, "'b{block}: {{ ");
    }
    out.push('\n');
    out.push_str(&emitter.out);
    let _ = writeln!(out, "}}\n");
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
    block_start: u32,
}

impl Direct<'_> {
    fn line(&mut self, text: &str) {
        self.out.push_str("    ");
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// The local of register `reg`.
    fn reg(&mut self, reg: phera_bytecode::Reg) -> String {
        let index = reg.index();
        if let Some(word) = self.used.get_mut(index / 64) {
            *word |= 1 << (index % 64);
        }
        format!("r{index}")
    }

    /// The value register `reg` holds, borrowed (restart when unset: PHP
    /// would warn).
    fn read(&mut self, reg: phera_bytecode::Reg) -> String {
        format!("{}.as_ref()?", self.reg(reg))
    }

    /// Writes the value of expression `value` into register `reg`.
    fn write(&mut self, reg: phera_bytecode::Reg, value: &str) {
        let local = self.reg(reg);
        self.line(&format!(
            "{{ let value = {value}; direct::set(&mut {local}, value); }}"
        ));
    }

    fn goto(&self, target: u32) -> String {
        debug_assert!(target > self.block_start);
        format!("break 'b{target};")
    }

    /// The register and value of an instruction that loads a literal.
    fn literal(&self, inst: Instruction) -> Option<(phera_bytecode::Reg, String)> {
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
        if self.function.return_type.is_some() {
            self.line(&format!(
                "{{ let mut value = {value}; if !ctx.direct_return(f, &mut value) {{ return None; }} return Some(value); }}"
            ));
        } else {
            self.line(&format!("return Some({value});"));
        }
    }

    /// The call of `callee`'s direct form with `this` and arguments.
    fn call(&self, callee: BodyRef, this: &str, args: &[String]) -> String {
        let Some(shape) = self.set.get(callee) else {
            return "None::<Value>?".to_owned();
        };
        let fast = item_path(
            callee.unit,
            self.unit_index,
            &fast_name(callee.unit, callee.ordinal),
        );
        let mut text = format!("{fast}::<G>(ctx, g, {this}, depth + 1");
        for index in 0..shape.params {
            match args.get(index) {
                Some(arg) => {
                    let _ = write!(text, ", Some({arg})");
                }
                None => text.push_str(", None"),
            }
        }
        text.push_str(")?");
        text
    }

    fn call_method(&mut self, ip: u32, site: usize) {
        let function = self.function;
        let site_id = site;
        let site = function.method_sites[site];
        let Some(&callee) = self.shape.calls.get(&ip) else {
            self.line("return None;");
            return;
        };
        let receiver = self.read(site.receiver);
        let args: Vec<String> = function
            .site_arguments
            .get(site.argument_range())
            .unwrap_or_default()
            .iter()
            .map(|argument| {
                let read = self.read(argument.register());
                format!("direct::copy({read})")
            })
            .collect();
        let argc = args.len();
        let expected = expected_body(callee, self.unit_index);
        let call = self.call(callee, "Some(receiver)", &args);
        let dst = match function.instructions[ip as usize] {
            Instruction::CallMethod { dst, .. } => dst,
            _ => return,
        };
        let dst = self.reg(dst);
        self.line(&format!(
            "{{ let receiver = {receiver}; let g = ctx.direct_method(f, MethodSiteId({site_id}), receiver, {argc}, {expected})?; let value = {call}; direct::set(&mut {dst}, value); }}"
        ));
        let goto = self.goto(site.after.0);
        self.line(&goto);
    }

    /// Before the first comparison of a `switch` over literal cases, the
    /// `match` the canonical body has too (see [`crate::switches`]). With a
    /// default the `match` takes every integer (or string) subject and any
    /// other restarts, so the comparisons below it are dead code; without
    /// one they stay for the subjects it does not take.
    fn switch(&mut self, ip: u32) {
        if let Some(switch) = switches::int_switch(self.function, ip) {
            let subject = self.reg(switch.subject);
            self.line(&format!("match direct::switch_int(&{subject}) {{"));
            for (value, target) in switch.cases {
                let goto = self.goto(target);
                self.line(&format!("    Some({value}) => {{ {goto} }}"));
            }
            if let Some(default) = switch.default {
                let goto = self.goto(default);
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
        let blocks = &self.shape.blocks;
        let Some(switch) = switches::string_switch(self.unit, self.function, ip, |at| {
            blocks.binary_search(&at).is_ok()
        }) else {
            return;
        };
        let subject = self.reg(switch.subject);
        let temp = switch.temp;
        self.line(&format!("match direct::switch_str(&{subject}) {{"));
        // The first case's load already ran; another case leaves its own
        // constant in the case register, as the comparisons would.
        for (arm, case) in switch.cases.iter().enumerate() {
            let goto = self.goto(case.target);
            let bytes = fmt_byte_string(case.bytes);
            if arm == 0 {
                self.line(&format!("    Some({bytes}) => {{ {goto} }}"));
            } else {
                let value = self.constant(case.constant as usize);
                let local = self.reg(temp);
                self.line(&format!(
                    "    Some({bytes}) => {{ direct::set(&mut {local}, {value}); {goto} }}"
                ));
            }
        }
        if let Some(default) = switch.default {
            let value = self.constant(switch.last_load.1 as usize);
            let local = self.reg(temp);
            let goto = self.goto(default);
            self.line(&format!(
                "    Some(_) => {{ direct::set(&mut {local}, {value}); {goto} }}"
            ));
            self.line("    None => return None,");
        } else {
            self.line("    _ => {}");
        }
        self.line("}");
    }

    fn instruction(&mut self, ip: u32, inst: Instruction) {
        use Instruction as I;
        if matches!(inst, I::BinaryIntBranchIf { .. } | I::BinaryBranchIf { .. }) {
            self.switch(ip);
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
                let src = self.reg(src);
                self.write(local, &format!("direct::take(&mut {src})?"));
            }
            I::Clear { reg } => {
                let reg = self.reg(reg);
                self.line(&format!("direct::clear(&mut {reg});"));
            }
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
                let src = self.reg(src);
                self.line(&format!("direct::clear(&mut {src});"));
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
                let local = self.reg(local);
                self.write(
                    dst,
                    &format!("direct::inc_dec({}, &mut {local})?", fmt_inc_dec(mode)),
                );
            }
            I::Jump { target } => {
                let goto = self.goto(target.0);
                self.line(&goto);
            }
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                let condition_text = self.read(condition);
                let not = if matches!(inst, I::JumpIfNot { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(target.0);
                self.line(&format!(
                    "if {not}direct::truthy({condition_text}) {{ {goto} }}"
                ));
            }
            I::JumpIfNull { value, target } | I::JumpIfNotNull { value, target } => {
                let value_text = self.read(value);
                let not = if matches!(inst, I::JumpIfNotNull { .. }) {
                    "!"
                } else {
                    ""
                };
                let goto = self.goto(target.0);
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
                let goto = self.goto(target.0);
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
                let goto = self.goto(target.0);
                self.line(&format!(
                    "if {not}direct::holds({}, {lhs}, &Value::Int({rhs}i64))? {{ {goto} }}",
                    fmt_binary_op(op)
                ));
            }
            I::ReceiveDefault { param, passed } => {
                let param = self.reg(param);
                let goto = self.goto(passed.0);
                self.line(&format!("if {param}.is_some() {{ {goto} }}"));
            }
            I::CheckType { local, ty } => {
                let local = self.reg(local);
                self.line(&format!(
                    "if !ctx.direct_check_type(f, TypeId({}), {local}.as_mut()?) {{ return None; }}",
                    ty.0
                ));
            }
            I::Return { src } => {
                let src = self.reg(src);
                self.returning(&format!("direct::take(&mut {src})?"));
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
            I::CallDirect {
                function,
                args,
                count,
                dst,
                by_copy,
                ..
            } => self.call_direct(ip, (function.0, args, count), (by_copy, dst)),
            I::InitStaticCall { .. } => {}
            I::SendLocal { local: src } | I::SendValue { src, .. } => {
                let src = self.read(src);
                self.send(ip, &format!("direct::copy({src})"));
            }
            I::SendTake { src, .. } => {
                let src = self.reg(src);
                self.send(ip, &format!("direct::take(&mut {src})?"));
            }
            I::SendConst { constant } => {
                let value = self.constant(constant.index());
                self.send(ip, &value);
            }
            I::Call { dst, .. } => self.call_static(ip, dst),
            // Never reached: `analyze` keeps such functions out of the set.
            _ => self.line("return None;"),
        }
    }

    fn fetch(&mut self, dst: phera_bytecode::Reg, path: usize, mode: FetchMode) {
        let Some(path_body) = self.function.paths.get(path) else {
            self.line("return None;");
            return;
        };
        let quiet = mode != FetchMode::Read;
        // `$local ?? ...`: an unset variable is null, silently.
        if let (PathBase::Register(reg), []) = (path_body.base, path_body.steps.as_slice()) {
            let local = self.reg(reg);
            let value = if quiet {
                format!("{local}.as_ref().map_or(Value::Null, direct::copy)")
            } else {
                format!("direct::copy({local}.as_ref()?)")
            };
            self.write(dst, &value);
            return;
        }
        let base = match path_body.base {
            PathBase::This { .. } => "this?".to_owned(),
            PathBase::Register(reg) => self.read(reg),
            _ => {
                self.line("return None;");
                return;
            }
        };
        let keys: Vec<String> = path_body
            .steps
            .iter()
            .filter_map(|step| match *step {
                PathStep::Index(reg) => Some(reg),
                _ => None,
            })
            .map(|reg| self.read(reg))
            .collect();
        match path_body.steps.first() {
            Some(PathStep::Property(_)) if keys.is_empty() => {
                self.write(dst, &format!("ctx.direct_prop(f, PathId({path}), {base})?"));
            }
            Some(PathStep::Property(_)) => {
                self.write(
                    dst,
                    &format!(
                        "ctx.direct_elements(f, PathId({path}), {base}, &[{}], {quiet})?",
                        keys.join(", ")
                    ),
                );
            }
            _ => {
                let mode = fmt_fetch_mode(mode);
                let mut value = format!("direct::index({base}, {}, {mode})?", keys[0]);
                for key in &keys[1..] {
                    value = format!("direct::index(&{value}, {key}, {mode})?");
                }
                self.write(dst, &value);
            }
        }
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

    fn call_static(&mut self, ip: u32, dst: phera_bytecode::Reg) {
        let (Some(&callee), Some(&(init, argc))) =
            (self.shape.calls.get(&ip), self.shape.statics.get(&ip))
        else {
            self.line("return None;");
            return;
        };
        let args: Vec<String> = (0..argc)
            .map(|index| {
                if !self.slots.contains(&(init, index)) {
                    self.slots.push((init, index));
                }
                format!("s{init}_{index}.take()?")
            })
            .collect();
        let expected = expected_body(callee, self.unit_index);
        let call = self.call(callee, "this", &args);
        let dst = self.reg(dst);
        self.line(&format!(
            "{{ let (g, how) = ctx.direct_static(f, {init}, {argc}, {expected})?; let this = match how {{ DirectThis::None => None, DirectThis::Caller => Some(this?) }}; let value = {call}; direct::set(&mut {dst}, value); }}"
        ));
    }

    fn call_direct(
        &mut self,
        ip: u32,
        (function, args, count): (u32, phera_bytecode::Reg, u16),
        (by_copy, dst): (bool, phera_bytecode::Reg),
    ) {
        let Some(&callee) = self.shape.calls.get(&ip) else {
            self.line("return None;");
            return;
        };
        let values: Vec<String> = (0..count)
            .map(|offset| {
                let reg = phera_bytecode::Reg(args.0 + offset);
                if by_copy {
                    let read = self.read(reg);
                    format!("direct::copy({read})")
                } else {
                    let reg = self.reg(reg);
                    format!("direct::take(&mut {reg})?")
                }
            })
            .collect();
        let expected = expected_body(callee, self.unit_index);
        let call = self.call(callee, "None", &values);
        let dst = self.reg(dst);
        self.line(&format!(
            "{{ let g = ctx.direct_function(f, FunctionId({function}), {count}, {expected})?; let value = {call}; direct::set(&mut {dst}, value); }}"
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
