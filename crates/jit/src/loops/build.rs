//! From the bytecode of a loop and its callees to native code, in one walk
//! that knows the kind of every value. There are two walks: the first one
//! finds out what the loop reads and writes.

mod arrays;

use cranelift_codegen::ir::{
    Block, Function as Clif, InstBuilder, MemFlagsData, UserFuncName, Value as Word,
    condcodes::{FloatCC, IntCC},
    types::{F64, I64},
};
use cranelift_codegen::isa::{CallConv, TargetFrontendConfig};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use phera_bytecode::{
    BinaryOp as Op, BuiltinUnary, CallResult, CastKind, FetchMode, Function, IncDec,
    Instruction as I, NameId, PathBase, PathId, Reg, SiteArgument, Step, Target, TypeMask, UnaryOp,
};
use phera_value::Value;

use super::super::native::LoopCode;
use super::array::ArrayOp;
use super::temporaries::read_later;
use super::text::Ask;
use super::*;

/// Compile-time constant hint for a register, used only to pick the initial
/// specialization kind of array reads inside inlined callees (never relied on
/// for soundness — every array read still guards its runtime result).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ConstVal {
    Int(i64),
    Bool(bool),
    Const(u32, ConstId),
    ArrayCell(u8),
}

/// A value and what is known about it. Kinds without a word have none.
#[derive(Clone, Copy)]
struct Known {
    kind: Kind,
    word: Option<Word>,
}

impl Known {
    fn bare(kind: Kind) -> Self {
        Self { kind, word: None }
    }
}

/// An object that the loop has made.
#[derive(Clone, PartialEq)]
struct Held {
    alive: Alive,
    /// How many registers, prepared calls and running callees hold it. At 0
    /// it goes and its id is free.
    handles: usize,
}

type Objects = Vec<Option<Held>>;

/// The state of the outermost call's caller when that call began.
#[derive(Clone, PartialEq)]
struct Rewind {
    ip: usize,
    calls: u16,
    kinds: Vec<Slot>,
    made: Objects,
    ids: usize,
}

/// A call whose arguments are being sent.
#[derive(Clone, Copy, PartialEq)]
struct Prepared {
    /// As in [`Proof`], `None` for `new` without a constructor.
    function: Option<u8>,
    base: usize,
    sent: usize,
    this: Option<Kind>,
    /// It is the constructor of `$this`, and the object is the result.
    constructs: bool,
}

/// What is known at a point in the code.
#[derive(Clone, PartialEq)]
struct State {
    /// The cells, then the registers of the callees, the outermost first.
    kinds: Vec<Slot>,
    /// Optional compile-time constant hints parallel to `kinds`.
    consts: Vec<Option<ConstVal>>,
    /// By the number in [`Kind::Made`].
    made: Objects,
    /// How many of the next ids are left. A new object takes the last one.
    ids: usize,
    prepared: Vec<Prepared>,
    rewind: Option<Rewind>,
    calls: u16,
}

/// The number that each object has at another point, where the same registers
/// hold it.
type Renames = [Option<u8>; MADE];

/// The words of the made objects and of the ids that come next.
struct Words {
    ids: Vec<Variable>,
    objects: Vec<(Variable, Vec<(Variable, Variable)>)>,
}

/// An object that is alive at the end of a round, as in [`Carried`].
struct Carry {
    class: Rc<dyn ClassHandle>,
    registers: Vec<u8>,
    members: Vec<Kind>,
}

impl PartialEq for Carry {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.class, &other.class)
            && self.registers == other.registers
            && self.members == other.members
    }
}

/// Where a property is.
#[derive(Clone, Copy)]
enum Place {
    Cell(usize),
    /// Of an object that the loop has made.
    Member(u8, usize),
}

/// A point that several jumps lead to.
struct Join {
    block: Block,
    state: State,
}

/// A function whose instructions are being walked.
#[derive(Clone, Copy)]
struct Frame<'h> {
    body: &'h Function,
    /// As in [`Proof`].
    index: u8,
    /// The number that the VM knows it by.
    function: u32,
    this: Option<Kind>,
    depth: usize,
    /// Where its registers begin.
    base: usize,
    /// It is a constructor, which leaves its `$this` to the caller.
    constructs: bool,
    /// The caller does not use the result.
    discarded: bool,
}

/// Where the walk goes after an instruction.
enum Next {
    Following,
    Jump(usize),
    /// To the target if the word is a boolean with this value.
    Branch(Word, bool, Target),
    /// The jumps have been made.
    Nowhere,
    /// With the register of the value.
    Return(Known, Option<Reg>),
}

struct Leave {
    block: Block,
    exit: Exit,
    /// The cells are as they were before the call.
    rewound: bool,
}

struct Walk<'h, 'c> {
    host: &'h dyn Host,
    b: FunctionBuilder<'c>,
    /// For each cell and callee register one for integers and one for floats.
    now: Vec<(Variable, Variable)>,
    /// The cells when the outermost call began.
    before: Vec<(Variable, Variable)>,
    made: Words,
    made_before: Words,
    /// Where the words of the loop are, see [`WORDS`].
    words: Word,
    budget: Variable,
    later: Variable,
    head: Block,
    start: usize,
    state: State,
    /// The instruction of the running function.
    ip: usize,
    found: Loop,
    /// What the first walk found.
    planned: Option<Loop>,
    /// The objects that are alive when a round begins.
    carry: &'c [Carry],
    /// Those at the end of the first way round.
    carried_on: Option<Vec<Carry>>,
    objects: Vec<&'h Shared<Object>>,
    /// The classes that objects are made of.
    classes: Vec<Rc<dyn ClassHandle>>,
    /// The `$this` of the callees being walked.
    receivers: Vec<Kind>,
    functions: Vec<u32>,
    leaves: Vec<Leave>,
    /// The join after the calls being walked, the innermost last.
    returns: Vec<Option<Join>>,
    instructions: usize,
    goes_round: bool,
    /// What is left to the VM.
    refusals: Vec<String>,
    /// Where the first way to arrive goes to the VM, and a later one decides
    /// about the kinds.
    second_ways: Vec<usize>,
    /// Where two ways did not agree.
    differs: Vec<usize>,
    /// Depth-0 array registers copied into another register or sent to a callee
    /// (must remain disjoint from `found.mutated_arrays` to preserve CoW).
    copied_arrays: u64,
}

/// What a walk found out.
struct Walked {
    found: Loop,
    carried_on: Option<Vec<Carry>>,
    refusals: Vec<String>,
    /// As in [`Walk::differs`].
    differs: Vec<usize>,
}

/// How often a loop is walked to find out what is alive between two rounds.
const WALKS: usize = 6;

/// The objects in the registers of `writes` that nothing but registers holds.
/// They go when the loop puts something else there, like those it has made.
/// Without this, a loop that makes a new one only in some rounds would have
/// nothing to tell it what the others keep.
fn held_only_here(host: &dyn Host, registers: usize, writes: u128) -> Vec<Carry> {
    let mut held: Vec<Carry> = Vec::new();
    for register in bits(writes & ((1 << registers) - 1)) {
        let of = |register: usize| host.object(Source::Register(Reg(register as u16)));
        let Some(object) = of(register) else { continue };
        let holders: Vec<_> = (0..registers)
            .filter(|&at| of(at).is_some_and(|other| Shared::ptr_eq(other, object)))
            .map(|at| at as u8)
            .collect();
        if Shared::strong_count(object) != holders.len()
            || !object.is_only_properties()
            || !host.is_plain(&object.class)
            || held.iter().any(|known| known.registers == holders)
        {
            continue;
        }
        let members = object.with_properties(|properties| {
            Some(members_of(properties)?.map(|(kind, _)| kind).collect())
        });
        if let Some(Some(members)) = members {
            held.push(Carry {
                class: object.class.clone(),
                registers: holders,
                members,
            });
        }
    }
    held.sort_by_key(|object| object.registers[0]);
    held.truncate(MADE - 1);
    held
}

/// Where the last jump back to `start` is, if a loop starts there that has no
/// other loop in it.
fn end_of(body: &Function, start: usize) -> Option<usize> {
    let mut end = None;
    for (ip, op) in body.instructions.iter().enumerate().skip(start) {
        if let Some(target) = target_of(op)
            && target <= ip
        {
            match target.cmp(&start) {
                std::cmp::Ordering::Less => break,
                std::cmp::Ordering::Equal => end = Some(ip + 1),
                std::cmp::Ordering::Greater => {
                    // A later loop does not matter, one inside does.
                    let inside = body.instructions[ip..]
                        .iter()
                        .any(|op| target_of(op) == Some(start));
                    if inside {
                        return None;
                    }
                    break;
                }
            }
        }
    }
    end
}

fn target_of(op: &I) -> Option<usize> {
    Some(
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
            | I::IncLocalJump { target, .. } => target,
            I::IterNext { end, .. } | I::IterNextKeyed { end, .. } => end,
            _ => return None,
        }
        .index(),
    )
}

/// Whether the loop from `ip` to `end` only calculates with local variables.
fn calculates(body: &Function, ip: usize, end: usize) -> bool {
    body.instructions[ip..end].iter().all(works_on_numbers)
}

/// Whether the loop that starts at `ip` has a way round with only instructions
/// of the kinds that [`build`] knows. What it does with them depends on the
/// values. The other ways end in the VM.
pub fn may_take(body: &Function, ip: usize) -> bool {
    let Some(end) = end_of(body, ip).filter(|end| end - ip <= INSTRUCTIONS) else {
        return false;
    };
    if usize::from(body.registers) > REGISTERS {
        return false;
    }
    let mut reached = [0u64; INSTRUCTIONS / 64 + 1];
    reached[0] = 1;
    for (at, op) in body.instructions[ip..end].iter().enumerate() {
        if reached[at / 64] >> (at % 64) & 1 == 0 || !is_known(op) {
            continue;
        }
        if let Some(target) = target_of(op) {
            if target == ip {
                return true;
            }
            if target > ip && target < end {
                let target = target - ip;
                reached[target / 64] |= 1 << (target % 64);
            }
        }
        if !matches!(op, I::Jump { .. } | I::IncLocalJump { .. }) {
            reached[(at + 1) / 64] |= 1 << ((at + 1) % 64);
        }
    }
    false
}

/// An instruction of a kind that [`build`] knows.
fn is_known(op: &I) -> bool {
    works_on_numbers(op)
        || matches!(
            op,
            I::Call { .. }
                | I::CallDirect { .. }
                | I::CallMethod { .. }
                | I::InitMethodCall { .. }
                | I::InitStaticCall { .. }
                | I::SendValue { .. }
                | I::SendLocal { .. }
                | I::SendTake { .. }
                | I::SendConst { .. }
                | I::SendPath { .. }
                | I::New { .. }
                | I::FetchThis { .. }
                | I::FetchProp { .. }
                | I::FetchIndex { .. }
                | I::Fetch { .. }
                | I::AssignPath { .. }
                | I::AssignPathFromLocal { .. }
                | I::AppendLocal { .. }
                | I::IncDecPath { .. }
                | I::AssignProp { .. }
                | I::AssignOpPath { .. }
                | I::IncDecProp { .. }
                | I::IssetPath { .. }
                | I::UnsetPath { .. }
                | I::InstanceOfBranch { .. }
                | I::InstanceOfBranchIf { .. }
                | I::GuardBuiltin { .. }
                | I::BuiltinUnary { .. }
                | I::NamespacedBuiltin { .. }
        )
}

/// An instruction that only calculates with local variables, while those hold
/// numbers.
fn works_on_numbers(op: &I) -> bool {
    matches!(
        op,
        I::Nop
            | I::LoadInt { .. }
            | I::LoadNull { .. }
            | I::LoadBool { .. }
            | I::LoadConst { .. }
            | I::AssignConst { .. }
            | I::Move { .. }
            | I::Assign { .. }
            | I::AssignTake { .. }
            | I::Clear { .. }
            | I::ClearSet { .. }
            | I::Unary { .. }
            | I::Cast { .. }
            | I::Binary { .. }
            | I::BinaryInt { .. }
            | I::AssignOp { .. }
            | I::AssignOpTake { .. }
            | I::IncDecLocal { .. }
            | I::IncLocalJump { .. }
            | I::Jump { .. }
            | I::JumpIf { .. }
            | I::JumpIfNot { .. }
            | I::JumpIfNull { .. }
            | I::JumpIfNotNull { .. }
            | I::BinaryBranch { .. }
            | I::BinaryBranchIf { .. }
            | I::BinaryIntBranch { .. }
            | I::BinaryIntBranchIf { .. }
            | I::IssetLocal { .. }
    )
}

/// Compiles the loop that starts at `ip` of the running function, with the
/// functions it calls. `None` when it needs something that this does not know.
/// `whole` asks for one that leaves nothing in the loop to the VM.
/// `trace` prints what the VM has to do.
pub(in super::super) fn build(
    host: &dyn Host,
    ip: usize,
    whole: bool,
    trace: bool,
) -> Option<(Loop, LoopCode)> {
    let (_, body) = host.running();
    if usize::from(body.registers) > REGISTERS || host.has_loop_kernel(ip) {
        return None;
    }
    let end = end_of(body, ip)?;
    // One without calls that stops in every round or two is not worth it.
    // While it only calculates, it stops at a value of another kind at most.
    let calls = body.instructions[ip..end].iter().any(|op| {
        matches!(
            op,
            I::CallMethod { .. } | I::CallDirect { .. } | I::Call { .. } | I::New { .. }
        )
    });
    let whole = whole || !calls && !calculates(body, ip, end);
    // Each walk finds what is alive at the end of a round. The next one starts
    // with that, until nothing changes.
    let mut carry = Vec::new();
    let mut second_ways: Vec<usize> = Vec::new();
    let mut held = false;
    let mut plan = None;
    for _ in 0..WALKS {
        let mut scratch = Clif::with_name_signature(
            UserFuncName::default(),
            LoopCode::signature(CallConv::SystemV),
        );
        let walked = walk(
            host,
            &mut scratch,
            None,
            (ip, end),
            None,
            (&carry, &second_ways),
        )?;
        let done = match &walked.carried_on {
            None => true,
            Some(carried_on) => *carried_on == carry,
        };
        if done && trace {
            for refusal in walked.refusals {
                eprintln!("jit loop @{ip} leaves {refusal}");
            }
        }
        let Some(carried_on) = walked.carried_on else {
            // No way round it, all paths end in the VM. Where two of them did
            // not agree, the other one may go on.
            let mut differs = walked.differs.into_iter();
            second_ways.push(differs.find(|target| !second_ways.contains(target))?);
            continue;
        };
        if !std::mem::replace(&mut held, true) && walked.found.makes {
            carry = held_only_here(host, usize::from(body.registers), walked.found.writes);
            if !carry.is_empty() {
                continue;
            }
        }
        if done {
            plan = Some(walked.found);
            break;
        }
        carry = carried_on;
    }
    let plan = plan?;
    // Element helpers read live slots. An object in an array can also be
    // held in a register whose property writes are deferred until exit.
    if plan.writes >> REGISTERS != 0
        && plan
            .proofs
            .iter()
            .any(|proof| matches!(proof, Proof::ElementProperty { .. }))
    {
        return None;
    }
    if whole && !plan.complete {
        return None;
    }
    // Nothing is compiled for a state that it would not run in.
    if plan.prepare(host, &mut [0; WORDS]).is_none() {
        if trace {
            eprintln!("jit loop @{ip} does not fit what the VM holds now");
        }
        return None;
    }
    let mut found = None;
    let native = LoopCode::compile(|clif, config| {
        let walked = walk(
            host,
            clif,
            Some(config),
            (ip, end),
            Some(plan),
            (&carry, &second_ways),
        )?;
        found = Some(walked.found);
        Some(())
    })?;
    Some((found?, native))
}

fn walk(
    host: &dyn Host,
    clif: &mut Clif,
    config: Option<TargetFrontendConfig>,
    (start, end): (usize, usize),
    planned: Option<Loop>,
    (carry, second_ways): (&[Carry], &[usize]),
) -> Option<Walked> {
    let (function, body) = host.running();
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(clif, &mut context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    b.seal_block(entry);
    let [words, limit] = *b.block_params(entry).first_chunk::<2>()?;
    let (budget, later) = (b.declare_var(I64), b.declare_var(I64));
    b.def_var(budget, limit);
    let zero = b.ins().iconst(I64, 0);
    b.def_var(later, zero);
    let mut variables = |count: usize| -> Vec<_> {
        (0..count)
            .map(|_| (b.declare_var(I64), b.declare_var(F64)))
            .collect()
    };
    let (now, before) = (variables(CELLS), variables(CELLS));
    let mut of_objects = || {
        let ids = variables(MADE).into_iter().map(|(int, _)| int);
        let objects = (0..MADE).map(|_| (variables(1)[0].0, variables(MEMBERS)));
        Words {
            objects: objects.collect(),
            ids: ids.collect(),
        }
    };
    let (made, made_before) = (of_objects(), of_objects());
    let mut state = State {
        kinds: vec![None; CELLS],
        consts: vec![None; CELLS],
        made: vec![None; MADE],
        ids: MADE - carry.len(),
        prepared: Vec::new(),
        rewind: None,
        calls: 0,
    };
    let mut load = |kind: Kind, (int, float): (Variable, Variable), at: usize| {
        let (ty, variable) = match kind {
            Kind::Bool | Kind::Int | Kind::Text | Kind::Array => (I64, int),
            Kind::Float => (F64, float),
            _ => return,
        };
        let word = b.ins().load(ty, MemFlagsData::new(), words, at as i32 * 8);
        b.def_var(variable, word);
    };
    let mut classes: Vec<Rc<dyn ClassHandle>> = Vec::new();
    let mut carried = Vec::new();
    for (at, object) in carry.iter().enumerate() {
        let known = classes.iter().position(|c| Rc::ptr_eq(c, &object.class));
        let class = known.unwrap_or(classes.len());
        if known.is_none() {
            classes.push(object.class.clone());
        }
        let class = (OBJECTS + class) as u8;
        for &register in &object.registers {
            state.kinds[usize::from(register)] = Some(Kind::Made(at as u8));
        }
        state.made[at] = Some(Held {
            alive: Alive {
                class,
                members: object.members.clone(),
            },
            handles: object.registers.len(),
        });
        carried.push(Carried {
            class,
            registers: object.registers.clone(),
            members: object.members.clone(),
        });
        let (id, members) = &made.objects[at];
        load(Kind::Int, (*id, *id), id_word(at));
        for (slot, &kind) in object.members.iter().enumerate() {
            load(kind, members[slot], id_word(at) + 1 + slot);
        }
    }
    if let Some(planned) = &planned {
        for &(cell, kind) in &planned.reads {
            load(kind, now[usize::from(cell)], cell.into());
        }
        if planned.makes {
            for (at, &id) in made.ids[..state.ids].iter().enumerate() {
                load(Kind::Int, (id, id), CELLS + at);
            }
        }
    }
    let head = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let mut walk = Walk {
        host,
        b,
        now,
        before,
        made,
        made_before,
        words,
        budget,
        later,
        head,
        start,
        state,
        ip: start,
        found: Loop {
            objects: Vec::new(),
            kept: 0,
            proofs: Vec::new(),
            carried,
            makes: false,
            fields: Vec::new(),
            reads: Vec::new(),
            writes: 0,
            mutated_arrays: 0,
            later: [None; CELLS],
            exits: Vec::new(),
            depth: 0,
            round: 1,
            complete: true,
        },
        planned,
        carry,
        carried_on: None,
        objects: Vec::new(),
        classes,
        receivers: Vec::new(),
        functions: vec![function],
        leaves: Vec::new(),
        returns: Vec::new(),
        instructions: 0,
        goes_round: false,
        refusals: Vec::new(),
        second_ways: second_ways.to_vec(),
        differs: Vec::new(),
        copied_arrays: 0,
    };
    let this = walk.object(Source::This).map(Kind::Object);
    let frame = Frame {
        body,
        index: 0,
        function,
        this,
        depth: 0,
        base: 0,
        constructs: false,
        discarded: false,
    };
    walk.instructions(&frame, start, end)?;
    walk.finish(words, config)
}

impl<'h> Walk<'h, '_> {
    /// Walks the instructions from `start` up to `end`.
    fn instructions(&mut self, frame: &Frame<'h>, start: usize, end: usize) -> Option<()> {
        let code = &frame.body.instructions;
        let mut joins: Vec<Option<Join>> = (start..end).map(|_| None).collect();
        let mut live = true;
        let mut ips = start..end;
        while let Some(ip) = ips.next() {
            if let Some(mut join) = joins[ip - start].take() {
                if live {
                    self.jump_to(&mut join, ip, frame.depth);
                }
                self.enter(join);
                live = true;
            }
            if !live {
                continue;
            }
            if frame.depth == 0 {
                self.ip = ip;
            }
            self.instructions += 1;
            if self.instructions > INSTRUCTIONS {
                return None;
            }
            let before = self.state.clone();
            let step = if ip + 1 < end
                && joins[ip + 1 - start].is_none()
                && let Some(branch) = self.isset_branch(frame, ip)
            {
                ips.next();
                branch
            } else {
                self.step(frame, ip, code[ip])
            };
            let next = match step {
                Ok(next) => next,
                Err(Refused::Here) => {
                    let (name, op) = (&frame.body.name, code[ip]);
                    self.refusals
                        .push(format!("{name} @{ip} to the VM: {op:?}"));
                    self.found.complete = false;
                    self.state = before;
                    self.leave(ip);
                    live = false;
                    continue;
                }
                Err(Refused::Loop) => return None,
            };
            live = false;
            match next {
                Next::Following => live = true,
                Next::Nowhere => {}
                Next::Jump(target) => self.go(frame, (ip, target), start, &mut joins)?,
                Next::Branch(condition, on_true, target) => {
                    let (taken, following) = (self.b.create_block(), self.b.create_block());
                    let (yes, no) = match on_true {
                        true => (taken, following),
                        false => (following, taken),
                    };
                    self.b.ins().brif(condition, yes, &[], no, &[]);
                    self.b.seal_block(taken);
                    self.b.seal_block(following);
                    self.b.switch_to_block(taken);
                    let state = self.state.clone();
                    self.go(frame, (ip, target.index()), start, &mut joins)?;
                    self.state = state;
                    self.b.switch_to_block(following);
                    live = true;
                }
                Next::Return(value, from) => self.leave_callee(frame, value, from),
            }
        }
        if live {
            // Out of the loop. A callee always ends in a return.
            self.leave(end);
        }
        Some(())
    }

    fn enter(&mut self, join: Join) {
        self.b.switch_to_block(join.block);
        self.b.seal_block(join.block);
        self.state = join.state;
    }

    /// A jump from `ip` to `target`.
    fn go(
        &mut self,
        frame: &Frame<'h>,
        (ip, target): (usize, usize),
        start: usize,
        joins: &mut [Option<Join>],
    ) -> Option<()> {
        if target <= ip {
            if frame.depth == 0 && target == self.start && self.state.prepared.is_empty() {
                self.round();
                return Some(());
            }
            if frame.depth == 0 {
                return None;
            }
            self.found.complete = false;
            self.leave(target);
            return Some(());
        }
        match joins.get_mut(target - start) {
            None => self.leave(target),
            Some(Some(join)) => self.jump_to(join, target, frame.depth),
            Some(join @ None) => {
                let first = self.second_ways.iter().position(|&at| at == target);
                match first.filter(|_| frame.depth == 0) {
                    Some(first) => {
                        self.second_ways.swap_remove(first);
                        self.leave(target);
                    }
                    None => *join = Some(self.join()),
                }
            }
        }
        Some(())
    }

    /// Jumps to a new block, with the state of this moment.
    fn join(&mut self) -> Join {
        let block = self.b.create_block();
        self.b.ins().jump(block, &[]);
        Join {
            block,
            state: self.state.clone(),
        }
    }

    /// Jumps to a point that another jump leads to as well. When the two do
    /// not agree about the kinds, this one leaves the loop instead.
    fn jump_to(&mut self, join: &mut Join, target: usize, depth: usize) {
        if depth == 0 {
            self.drop_temporaries(Some(&mut join.state), target);
        }
        let agreed = match self.renames(&join.state) {
            None => Err("the objects".to_owned()),
            Some(renames) => self.agree(&join.state, depth).map(|state| (renames, state)),
        };
        match agreed {
            Ok((renames, state)) => {
                self.rename(&renames);
                join.state = state;
                self.b.ins().jump(join.block, &[]);
            }
            Err(differs) => {
                self.refusals
                    .push(format!("one of two ways to @{target}: {differs}"));
                if depth == 0 {
                    self.differs.push(target);
                }
                self.leave(target);
            }
        }
    }

    /// Nothing reads what is left in some temporaries from `target` on. Those
    /// become empty: all of them, or the ones that `other` has something else in.
    fn drop_temporaries(&mut self, mut other: Option<&mut State>, target: usize) {
        let (_, body) = self.host.running();
        let plain = |slot: Slot| {
            !matches!(
                slot,
                Some(Kind::Object(_) | Kind::Made(_) | Kind::Array | Kind::Other)
            )
        };
        for cell in body.locals.len()..body.registers.into() {
            let now = self.state.kinds[cell];
            let there = other.as_ref().map(|other| other.kinds[cell]);
            if there == Some(now)
                || !plain(now)
                || !there.is_none_or(plain)
                || read_later(body, Reg(cell as u16), target)
            {
                continue;
            }
            self.state.kinds[cell] = Some(Kind::Empty);
            self.state.consts[cell] = None;
            if let Some(other) = &mut other {
                other.kinds[cell] = Some(Kind::Empty);
                other.consts[cell] = None;
            }
        }
    }

    /// The numbers that the made objects have in `other`, if each has the
    /// same holders, class and kinds of properties there.
    fn renames(&self, other: &State) -> Option<Renames> {
        let mut renames: Renames = [None; MADE];
        let mut same = |from: u8, to: u8| match renames[usize::from(from)] {
            Some(known) => known == to,
            None if renames.contains(&Some(to)) => false,
            None => {
                renames[usize::from(from)] = Some(to);
                true
            }
        };
        // A callee knows its `$this` by its number.
        let prepared = self.state.prepared.iter().filter_map(|call| call.this);
        for kind in prepared.chain(self.receivers.iter().copied()) {
            if let Kind::Made(id) = kind
                && !same(id, id)
            {
                return None;
            }
        }
        for pair in self.state.kinds.iter().zip(&other.kinds) {
            let agrees = match pair {
                (Some(Kind::Made(from)), Some(Kind::Made(to))) => same(*from, *to),
                (Some(Kind::Made(_)), _) | (_, Some(Kind::Made(_))) => false,
                _ => true,
            };
            if !agrees {
                return None;
            }
        }
        for (held, to) in self.state.made.iter().zip(renames) {
            let there = to.and_then(|to| other.made[usize::from(to)].as_ref());
            if held.as_ref() != there {
                return None;
            }
        }
        let alive = |state: &State| state.made.iter().flatten().count();
        (alive(&self.state) == alive(other) && self.state.ids == other.ids).then_some(renames)
    }

    /// Gives the made objects these numbers.
    fn rename(&mut self, renames: &Renames) {
        let mut moved = Vec::new();
        let mut made: Objects = vec![None; MADE];
        for (from, to) in renames.iter().enumerate() {
            let Some(to) = to.map(usize::from) else {
                continue;
            };
            let Some(held) = self.state.made[from].take() else {
                continue;
            };
            if from != to {
                let id = self.b.use_var(self.made.objects[from].0);
                moved.push((self.made.objects[to].0, id));
                for (slot, &kind) in held.alive.members.iter().enumerate() {
                    let old = variable(kind, self.made.objects[from].1[slot]);
                    let new = variable(kind, self.made.objects[to].1[slot]);
                    if let (Some(old), Some(new)) = (old, new) {
                        moved.push((new, self.b.use_var(old)));
                    }
                }
            }
            made[to] = Some(held);
        }
        for (variable, word) in moved {
            self.b.def_var(variable, word);
        }
        self.state.made = made;
        for kind in self.state.kinds.iter_mut().flatten() {
            if let Kind::Made(id) = kind
                && let Some(to) = renames[usize::from(*id)]
            {
                *id = to;
            }
        }
    }

    /// What holds at a point that two jumps lead to, with the numbers that
    /// `other` has for the made objects. [`Self::renames`] has compared those.
    /// Otherwise what differs.
    fn agree(&mut self, other: &State, depth: usize) -> Result<State, String> {
        let mut state = other.clone();
        if state.prepared != self.state.prepared
            || state.rewind != self.state.rewind
            || state.kinds.len() != self.state.kinds.len()
        {
            return Err("the calls".to_owned());
        }
        state.calls = state.calls.max(self.state.calls);
        for cell in 0..state.kinds.len() {
            if state.consts[cell] != self.state.consts[cell] {
                state.consts[cell] = None;
            }
            let (a, b) = (state.kinds[cell], self.state.kinds[cell]);
            if a == b || matches!(a, Some(Kind::Made(_))) {
                continue;
            }
            state.kinds[cell] = match (a, b) {
                (None, Some(kind)) | (Some(kind), None)
                    if cell < CELLS && self.first_kind(cell) == Some(kind) =>
                {
                    Some(kind)
                }
                (Some(Kind::Text), Some(Kind::StagedText(s)))
                | (Some(Kind::StagedText(s)), Some(Kind::Text)) => Some(Kind::StagedText(s)),
                // Registers of a callee are never seen outside. This one is
                // of no use any more, unless something reads it after all.
                _ if cell >= CELLS && depth > 0 => Some(Kind::Other),
                _ => return Err(format!("{a:?} and {b:?} in r{cell}")),
            };
        }
        Ok(state)
    }

    /// The made objects that are alive between two rounds, numbered by the
    /// first register that holds each.
    fn carry(&self) -> (Vec<Carry>, Renames) {
        let mut carry: Vec<Carry> = Vec::new();
        let mut renames: Renames = [None; MADE];
        for (register, kind) in self.state.kinds[..REGISTERS].iter().enumerate() {
            let &Some(Kind::Made(id)) = kind else {
                continue;
            };
            let id = usize::from(id);
            let Some(held) = &self.state.made[id] else {
                continue;
            };
            let number = *renames[id].get_or_insert_with(|| {
                carry.push(Carry {
                    class: self.classes[usize::from(held.alive.class) - OBJECTS].clone(),
                    registers: Vec::new(),
                    members: held.alive.members.clone(),
                });
                carry.len() as u8 - 1
            });
            carry[usize::from(number)].registers.push(register as u8);
        }
        (carry, renames)
    }

    /// The end of a round.
    fn round(&mut self) {
        self.drop_temporaries(None, self.start);
        // A staged slot can be reused on the next round. No exit (including
        // rewinding a call) may still need the old contents at that point.
        if self
            .state
            .kinds
            .iter()
            .any(|kind| matches!(kind, Some(Kind::Staged(_) | Kind::StagedText(_))))
        {
            self.leave(self.start);
            return;
        }
        let (carry, renames) = self.carry();
        let same = carry == self.carry;
        self.carried_on.get_or_insert(carry);
        if !same {
            self.leave(self.start);
            return;
        }
        let writes = self.planned.as_ref().map_or(0, |planned| planned.writes);
        let reads = match &self.planned {
            Some(planned) => planned.reads.clone(),
            None => Vec::new(),
        };
        let holds = reads
            .iter()
            .all(|&(cell, kind)| self.state.kinds[usize::from(cell)].is_none_or(|now| now == kind));
        // A register that began the round with an object of the loop has the
        // same one again. The code knows it by its number.
        let objects = match &self.planned {
            Some(planned) => &planned.objects,
            None => &self.found.objects,
        };
        let stays = objects.iter().all(|&(source, id)| match source {
            Source::This => true,
            Source::Register(register) => {
                self.state.kinds[register.index()].is_none_or(|now| now == Kind::Object(id))
            }
        });
        let first = !self.goes_round;
        let renamed = |kind: Slot| match kind {
            Some(Kind::Made(id)) => renames[usize::from(id)].map(Kind::Made),
            kind => kind,
        };
        let same = first
            || bits(writes).all(|cell| self.found.later[cell] == renamed(self.state.kinds[cell]));
        if !holds || !stays || !same {
            // Other kinds than the code is made for.
            self.refusals.push("one of the ways round".to_owned());
            self.leave(self.start);
            return;
        }
        self.rename(&renames);
        if first {
            self.goes_round = true;
            for cell in 0..CELLS {
                self.found.later[cell] = self.state.kinds[cell];
            }
        }
        let work = 1 + u64::from(self.state.calls);
        self.found.round = self.found.round.max(work);
        let most = self.planned.as_ref().map_or(work, |planned| planned.round);
        let left = self.b.use_var(self.budget);
        let left = self.b.ins().iadd_imm_s(left, -(work as i64));
        self.b.def_var(self.budget, left);
        let one = self.b.ins().iconst(I64, 1);
        self.b.def_var(self.later, one);
        let enough = self
            .b
            .ins()
            .icmp_imm_s(IntCC::SignedGreaterThan, left, most as i64);
        let spent = self.exit(self.start, true);
        self.b.ins().brif(enough, self.head, &[], spent, &[]);
    }

    /// Where native code stops, for the VM to go on at `ip` of the running
    /// function, or before the outermost call when there is one.
    fn exit(&mut self, ip: usize, spent: bool) -> Block {
        let mut exit = Exit {
            ip: ip as u16,
            calls: self.state.calls,
            spent,
            kinds: [None; CELLS],
            made: Vec::new(),
            ids: self.state.ids,
        };
        let (kinds, made) = match &self.state.rewind {
            Some(rewind) => {
                exit.ip = rewind.ip as u16;
                exit.calls = rewind.calls;
                exit.ids = rewind.ids;
                (&rewind.kinds, &rewind.made)
            }
            None => (&self.state.kinds, &self.state.made),
        };
        exit.kinds.copy_from_slice(&kinds[..CELLS]);
        let alive = |held: &Option<Held>| held.as_ref().map(|held| held.alive.clone());
        exit.made.extend(made.iter().map(alive));
        let rewound = self.state.rewind.is_some();
        if let Some(leave) = self.leaves.iter().find(|leave| {
            leave.rewound == rewound
                && (leave.exit.ip, leave.exit.calls, leave.exit.spent)
                    == (exit.ip, exit.calls, exit.spent)
                && leave.exit.kinds == exit.kinds
                && leave.exit.made == exit.made
        }) {
            return leave.block;
        }
        let block = self.b.create_block();
        self.b.set_cold_block(block);
        self.leaves.push(Leave {
            block,
            exit,
            rewound,
        });
        block
    }

    fn leave(&mut self, ip: usize) {
        let block = self.exit(ip, false);
        self.b.ins().jump(block, &[]);
    }

    /// Goes on only if `ok` is not zero. The VM runs the instruction, or the
    /// outermost call around it, otherwise.
    fn guard(&mut self, ok: Word) {
        let exit = self.exit(self.ip, false);
        let next = self.b.create_block();
        self.b.ins().brif(ok, next, &[], exit, &[]);
        self.b.seal_block(next);
        self.b.switch_to_block(next);
    }

    fn guard_not(&mut self, wrong: Word) {
        let ok = self.b.ins().icmp_imm_s(IntCC::Equal, wrong, 0);
        self.guard(ok);
    }

    fn object(&mut self, source: Source) -> Option<u8> {
        if let Some(&(_, id)) = self.found.objects.iter().find(|(s, _)| *s == source) {
            return Some(id);
        }
        let object = self.host.object(source)?;
        let known = self
            .objects
            .iter()
            .position(|other| Shared::ptr_eq(other, object));
        let id = match known {
            Some(id) => id,
            None if self.objects.len() < OBJECTS => {
                self.objects.push(object);
                self.objects.len() - 1
            }
            None => return None,
        } as u8;
        self.found.objects.push((source, id));
        Some(id)
    }

    /// The kind of a cell at the start of a round. The code relies on it from
    /// now on. `None` for something that the loop cannot use.
    fn first_kind(&mut self, cell: usize) -> Option<Kind> {
        if let Some(&(_, kind)) = self
            .found
            .reads
            .iter()
            .find(|(read, _)| usize::from(*read) == cell)
        {
            return Some(kind);
        }
        let kind = match cell.checked_sub(REGISTERS) {
            None => {
                let register = Reg(cell as u16);
                match self.host.register(register) {
                    Some(Value::Object(_)) => {
                        return self.object(Source::Register(register)).map(Kind::Object);
                    }
                    value => Kind::of(value),
                }
            }
            Some(field) => {
                let (object, slot) = self.found.fields[field];
                self.objects[usize::from(object)]
                    .with_properties(|properties| {
                        Kind::of(
                            properties
                                .slot_entry_fast(slot.into())
                                .and_then(Option::as_ref),
                        )
                    })
                    .filter(|kind| *kind != Kind::Empty)?
            }
        };
        if kind == Kind::Other {
            return None;
        }
        self.found.reads.push((cell as u8, kind));
        Some(kind)
    }

    fn get(&mut self, cell: usize) -> Answer<Known> {
        let kind = match self.state.kinds[cell] {
            Some(kind) => kind,
            None => {
                let kind = self.first_kind(cell).ok_or(Refused::Here)?;
                self.state.kinds[cell] = Some(kind);
                kind
            }
        };
        let (int, float) = self.now[cell];
        Ok(Known {
            kind,
            word: match kind {
                Kind::Bool | Kind::Int | Kind::Text | Kind::Array | Kind::StagedText(_) => {
                    Some(self.b.use_var(int))
                }
                Kind::Float => Some(self.b.use_var(float)),
                Kind::Other => return Err(Refused::Here),
                _ => None,
            },
        })
    }

    /// A value that is there. Reading an unset variable gives a warning.
    fn read(&mut self, frame: &Frame<'h>, register: Reg) -> Answer<Known> {
        let known = self.get(frame.base + register.index())?;
        match known.kind {
            Kind::Empty => Err(Refused::Here),
            _ => Ok(known),
        }
    }

    fn hold(&mut self, kind: Kind) {
        if let Kind::Made(id) = kind
            && let Some(held) = &mut self.state.made[usize::from(id)]
        {
            held.handles += 1;
        }
    }

    /// One handle on a value goes. The last one on a made object frees its id.
    fn release(&mut self, kind: Kind) {
        let Kind::Made(id) = kind else { return };
        let slot = &mut self.state.made[usize::from(id)];
        let Some(held) = slot else { return };
        held.handles -= 1;
        if held.handles == 0 {
            *slot = None;
            let id = self.b.use_var(self.made.objects[usize::from(id)].0);
            // Without the mark of an object that the VM made.
            let id = self.b.ins().band_imm_u(id, i64::from(u32::MAX));
            self.b.def_var(self.made.ids[self.state.ids], id);
            self.state.ids += 1;
        }
    }

    fn define(&mut self, (int, float): (Variable, Variable), value: Known) {
        match value.word {
            Some(word) if value.kind == Kind::Float => self.b.def_var(float, word),
            Some(word) => {
                let word = self.wide(word);
                self.b.def_var(int, word);
            }
            None => {}
        }
    }

    fn set(&mut self, cell: usize, value: Known) {
        self.hold(value.kind);
        self.define(self.now[cell], value);
        self.state.consts[cell] = None;
        let old = self.state.kinds[cell].replace(value.kind);
        if let Some(old) = old {
            self.release(old);
        }
        if cell < CELLS {
            self.found.writes |= 1 << cell;
        }
    }

    fn write(&mut self, frame: &Frame<'h>, register: Reg, value: Known) {
        self.set(frame.base + register.index(), value);
    }

    fn clear(&mut self, frame: &Frame<'h>, register: Reg) {
        self.write(frame, register, Known::bare(Kind::Empty));
    }

    fn int(&mut self, n: i64) -> Known {
        Known {
            kind: Kind::Int,
            word: Some(self.b.ins().iconst(I64, n)),
        }
    }

    /// The word is 0 or 1. What a comparison gives is narrow, and stays so
    /// until it is kept: a branch on it needs no more.
    fn bool(&mut self, word: Word) -> Known {
        Known {
            kind: Kind::Bool,
            word: Some(word),
        }
    }

    fn wide(&mut self, word: Word) -> Word {
        match self.b.func.dfg.value_type(word) {
            I64 => word,
            _ => self.b.ins().uextend(I64, word),
        }
    }

    fn constant(&mut self, value: bool) -> Known {
        let word = self.b.ins().iconst(I64, i64::from(value));
        self.bool(word)
    }

    fn literal(&mut self, value: &Value) -> Answer<Known> {
        Ok(match value {
            Value::Null => Known::bare(Kind::Null),
            Value::Boolean(value) => self.constant(value.get()),
            Value::Int(value) => self.int(*value),
            Value::Double(value) => Known {
                kind: Kind::Float,
                word: Some(self.b.ins().f64const(value.get())),
            },
            _ => return Err(Refused::Here),
        })
    }

    fn constant_of(&mut self, frame: &Frame<'h>, constant: ConstId) -> Answer<Known> {
        let value = self.host.constant(frame.function, constant);
        let value = value.ok_or(Refused::Here)?;
        if Kind::of(Some(value)) != Kind::Text {
            return self.literal(value);
        }
        let same = |proof: &Proof| match *proof {
            Proof::Text {
                function,
                constant: other,
            } => Some(other == constant && self.functions[usize::from(function)] == frame.function),
            _ => None,
        };
        let mut texts = self.found.proofs.iter().filter_map(same);
        let number = match texts.clone().position(|same| same) {
            Some(number) => number,
            None => {
                let number = texts.by_ref().count();
                if number == TEXTS {
                    return Err(Refused::Here);
                }
                self.found.proofs.push(Proof::Text {
                    function: frame.index,
                    constant,
                });
                number
            }
        };
        let at = text_word(number) as i32 * 8;
        let word = self.b.ins().load(I64, MemFlagsData::new(), self.words, at);
        Ok(Known {
            kind: Kind::Text,
            word: Some(word),
        })
    }

    fn ask<const N: usize>(&mut self, ask: Ask, texts: [Known; N]) -> Answer<Word> {
        let mut words = [self.words; N];
        for (word, text) in words.iter_mut().zip(texts) {
            *word = text
                .word
                .filter(|_| text.kind.is_text())
                .ok_or(Refused::Here)?;
        }
        Ok(ask.emit(&mut self.b, words))
    }

    fn float(&mut self, value: Known) -> Answer<Word> {
        let word = value.word.ok_or(Refused::Here)?;
        match value.kind {
            Kind::Float => Ok(word),
            Kind::Int => Ok(self.b.ins().fcvt_from_sint(F64, word)),
            _ => Err(Refused::Here),
        }
    }

    /// `(bool) value`, narrow or not. PHP warns when it is NAN.
    fn truth(&mut self, value: Known) -> Answer<Word> {
        let word = match (value.kind, value.word) {
            (Kind::Null, _) => self.b.ins().iconst(I64, 0),
            (Kind::Object(_) | Kind::Made(_), _) => self.b.ins().iconst(I64, 1),
            (Kind::Bool, Some(word)) => word,
            (Kind::Int, Some(word)) => self.b.ins().icmp_imm_s(IntCC::NotEqual, word, 0),
            (Kind::Float, Some(word)) => {
                let number = self.b.ins().fcmp(FloatCC::Ordered, word, word);
                self.guard(number);
                let zero = self.b.ins().f64const(0.0);
                self.b.ins().fcmp(FloatCC::NotEqual, word, zero)
            }
            (Kind::Text | Kind::StagedText(_), _) => self.ask(Ask::Truth, [value])?,
            (Kind::Array, Some(word)) => ArrayOp::Truth.emit(&mut self.b, [word]),
            (Kind::Staged(slot), _) => {
                let ptr = self.staged_ptr(slot);
                let result = ArrayOp::StagedTruth.emit(&mut self.b, [ptr]);
                let ok = self
                    .b
                    .ins()
                    .icmp_imm_s(IntCC::SignedGreaterThanOrEqual, result, 0);
                self.guard(ok);
                result
            }
            _ => return Err(Refused::Here),
        };
        Ok(word)
    }

    /// `value` as something of a declared type takes it: as it is, or an
    /// integer as a float, which PHP does with and without strict types.
    fn fit(&mut self, value: Known, takes: TypeMask) -> Answer<Known> {
        let own = match value.kind {
            Kind::Null => TypeMask::NULL,
            Kind::Bool => TypeMask::BOOL,
            Kind::Int => TypeMask::INT,
            Kind::Float => TypeMask::FLOAT,
            Kind::Text | Kind::StagedText(_) => TypeMask::STRING,
            Kind::Array => TypeMask::ARRAY,
            Kind::Object(_) | Kind::Made(_) => TypeMask::OBJECT,
            Kind::Empty | Kind::Staged(_) | Kind::Other => return Err(Refused::Here),
        };
        if takes.contains(own) {
            return Ok(value);
        }
        if value.kind == Kind::Int && takes.contains(TypeMask::FLOAT) {
            let word = self.float(value)?;
            return Ok(Known {
                kind: Kind::Float,
                word: Some(word),
            });
        }
        Err(Refused::Here)
    }

    /// The same for a parameter of `function`, or for its result. Their types
    /// can name a class.
    fn fit_declared(
        &mut self,
        value: Known,
        takes: TypeMask,
        (function, parameter): (u8, Option<usize>),
        called: Option<Kind>,
    ) -> Answer<Known> {
        let Some(class) = self.class_of(value.kind) else {
            return self.fit(value, takes);
        };
        if takes.contains(TypeMask::OBJECT) {
            return Ok(value);
        }
        let called = called.and_then(|this| self.class_of(this));
        let number = self.functions[usize::from(function)];
        if !self.host.takes(
            number,
            parameter,
            self.class(class),
            called.map(|called| self.class(called)),
        ) {
            return Err(Refused::Here);
        }
        self.found.proofs.push(Proof::Takes {
            function,
            parameter: parameter.map(|parameter| parameter as u8),
            class,
            called,
        });
        Ok(value)
    }

    fn compare(&mut self, op: Op, a: Known, b: Known) -> Answer<Known> {
        if matches!(a.kind, Kind::Staged(_)) || matches!(b.kind, Kind::Staged(_)) {
            return Err(Refused::Here);
        }
        let (ints, floats) = match op {
            Op::Equal | Op::Identical => (IntCC::Equal, FloatCC::Equal),
            Op::NotEqual | Op::NotIdentical => (IntCC::NotEqual, FloatCC::NotEqual),
            Op::Less => (IntCC::SignedLessThan, FloatCC::LessThan),
            Op::LessEqual => (IntCC::SignedLessThanOrEqual, FloatCC::LessThanOrEqual),
            Op::Greater => (IntCC::SignedGreaterThan, FloatCC::GreaterThan),
            Op::GreaterEqual => (IntCC::SignedGreaterThanOrEqual, FloatCC::GreaterThanOrEqual),
            _ => return Err(Refused::Here),
        };
        let word = match (a.kind, b.kind) {
            (Kind::Int, Kind::Int) => self.b.ins().icmp(
                ints,
                a.word.ok_or(Refused::Here)?,
                b.word.ok_or(Refused::Here)?,
            ),
            _ if matches!(op, Op::Identical | Op::NotIdentical) => {
                let same = match (a.kind, b.kind) {
                    (Kind::Array, Kind::Array) => return Err(Refused::Here),
                    (ak, bk) if ak.is_text() && bk.is_text() => {
                        let same = self.ask(Ask::Same, [a, b])?;
                        let one = i64::from(op == Op::Identical);
                        self.b.ins().icmp_imm_s(IntCC::Equal, same, one)
                    }
                    (Kind::Float, Kind::Float) => {
                        let (a, b) = (self.float(a)?, self.float(b)?);
                        self.b.ins().fcmp(floats, a, b)
                    }
                    (Kind::Bool, Kind::Bool) => {
                        let (a, b) = (self.truth(a)?, self.truth(b)?);
                        let (a, b) = (self.wide(a), self.wide(b));
                        self.b.ins().icmp(ints, a, b)
                    }
                    // Objects have the same number when they are the same.
                    (a, b) => return Ok(self.constant((a == b) == (op == Op::Identical))),
                };
                return Ok(self.bool(same));
            }
            (Kind::Array, _) | (_, Kind::Array) => return Err(Refused::Here),
            (Kind::Object(_) | Kind::Made(_), _) if a.kind == b.kind => match op {
                Op::Equal => return Ok(self.constant(true)),
                Op::NotEqual => return Ok(self.constant(false)),
                _ => return Err(Refused::Here),
            },
            // `==` compares two objects by what they hold.
            (
                Kind::Object(_) | Kind::Made(_),
                Kind::Int | Kind::Float | Kind::Object(_) | Kind::Made(_),
            )
            | (Kind::Int | Kind::Float, Kind::Object(_) | Kind::Made(_)) => {
                return Err(Refused::Here);
            }
            (Kind::Int | Kind::Float, Kind::Int | Kind::Float) => {
                let (a, b) = (self.float(a)?, self.float(b)?);
                self.b.ins().fcmp(floats, a, b)
            }
            (ak, bk) if ak.is_text() && bk.is_text() => {
                let order = self.ask(Ask::Order, [a, b])?;
                self.b.ins().icmp_imm_s(ints, order, 0)
            }
            (text, Kind::Bool) | (Kind::Bool, text) if text.is_text() => {
                let (a, b) = (self.truth(a)?, self.truth(b)?);
                let (a, b) = (self.wide(a), self.wide(b));
                self.b.ins().icmp(ints, a, b)
            }
            // A number can be compared as a string, and null is the empty one.
            (ak, bk) if ak.is_text() || bk.is_text() => return Err(Refused::Here),
            // One is a boolean or null: both count as booleans.
            _ => {
                let (a, b) = (self.truth(a)?, self.truth(b)?);
                let (a, b) = (self.wide(a), self.wide(b));
                self.b.ins().icmp(ints, a, b)
            }
        };
        Ok(self.bool(word))
    }

    fn binary(&mut self, op: Op, a: Known, b: Known) -> Answer<Known> {
        if matches!(
            op,
            Op::Equal
                | Op::NotEqual
                | Op::Identical
                | Op::NotIdentical
                | Op::Less
                | Op::LessEqual
                | Op::Greater
                | Op::GreaterEqual
        ) {
            return self.compare(op, a, b);
        }
        if op == Op::LogicalXor {
            let (a, b) = (self.truth(a)?, self.truth(b)?);
            let (a, b) = (self.wide(a), self.wide(b));
            let word = self.b.ins().bxor(a, b);
            return Ok(self.bool(word));
        }
        if (a.kind, b.kind) == (Kind::Int, Kind::Int) {
            let (x, y) = (a.word.ok_or(Refused::Here)?, b.word.ok_or(Refused::Here)?);
            let word = match op {
                Op::BitwiseAnd => self.b.ins().band(x, y),
                Op::BitwiseOr => self.b.ins().bor(x, y),
                Op::BitwiseXor => self.b.ins().bxor(x, y),
                Op::ShiftLeft | Op::ShiftRight => {
                    let short = self.b.ins().icmp_imm_u(IntCC::UnsignedLessThan, y, 64);
                    self.guard(short);
                    match op {
                        Op::ShiftLeft => self.b.ins().ishl(x, y),
                        _ => self.b.ins().sshr(x, y),
                    }
                }
                Op::Modulo => {
                    // By zero PHP throws, and the lowest integer by -1 traps.
                    let high = self.b.ins().iadd_imm_s(y, 1);
                    let ok = self.b.ins().icmp_imm_u(IntCC::UnsignedGreaterThan, high, 1);
                    self.guard(ok);
                    self.b.ins().srem(x, y)
                }
                Op::Add | Op::Subtract | Op::Multiply => {
                    let (word, overflow) = match op {
                        Op::Add => self.b.ins().sadd_overflow(x, y),
                        Op::Subtract => self.b.ins().ssub_overflow(x, y),
                        _ => self.b.ins().smul_overflow(x, y),
                    };
                    self.guard_not(overflow);
                    word
                }
                Op::Spaceship => {
                    let more = self.b.ins().icmp(IntCC::SignedGreaterThan, x, y);
                    let less = self.b.ins().icmp(IntCC::SignedLessThan, x, y);
                    let more = self.b.ins().uextend(I64, more);
                    let less = self.b.ins().uextend(I64, less);
                    self.b.ins().isub(more, less)
                }
                // Whether the quotient is an integer is not known.
                _ => return Err(Refused::Here),
            };
            return Ok(Known {
                kind: Kind::Int,
                word: Some(word),
            });
        }
        let (x, y) = (self.float(a)?, self.float(b)?);
        let word = match op {
            Op::Add => self.b.ins().fadd(x, y),
            Op::Subtract => self.b.ins().fsub(x, y),
            Op::Multiply => self.b.ins().fmul(x, y),
            Op::Divide => {
                let zero = self.b.ins().f64const(0.0);
                let ok = self.b.ins().fcmp(FloatCC::NotEqual, y, zero);
                self.guard(ok);
                self.b.ins().fdiv(x, y)
            }
            _ => return Err(Refused::Here),
        };
        Ok(Known {
            kind: Kind::Float,
            word: Some(word),
        })
    }

    /// The new value and what the expression gives.
    fn step_by_one(&mut self, value: Known, mode: IncDec) -> Answer<(Known, Known)> {
        let up = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
        let one = match value.kind {
            Kind::Int | Kind::Float => self.int(1),
            _ => return Err(Refused::Here),
        };
        let new = self.binary(if up { Op::Add } else { Op::Subtract }, value, one)?;
        Ok(match mode {
            IncDec::PreIncrement | IncDec::PreDecrement => (new, new),
            IncDec::PostIncrement | IncDec::PostDecrement => (new, value),
        })
    }

    /// The number of the class of an object, as in [`Proof`].
    fn class_of(&self, kind: Kind) -> Option<u8> {
        match kind {
            Kind::Object(id) => Some(id),
            Kind::Made(id) => {
                let held = self.state.made[usize::from(id)].as_ref()?;
                Some(held.alive.class)
            }
            _ => None,
        }
    }

    fn class(&self, id: u8) -> ClassOf<'_> {
        match usize::from(id).checked_sub(OBJECTS) {
            None => &self.objects[usize::from(id)].class,
            Some(made) => &self.classes[made],
        }
    }

    /// The property that is the whole of `path`, and what can be stored in
    /// it. `on` names the object in an instruction that has it.
    fn property(
        &mut self,
        frame: &Frame<'h>,
        path: PathId,
        on: Option<(Reg, bool)>,
    ) -> Answer<(Place, Option<TypeMask>)> {
        let whole = &frame.body.paths[path.index()];
        let [Step::Property(_)] = whole.steps.as_slice() else {
            return Err(Refused::Here);
        };
        self.property_first(frame, path, on)
    }

    /// Resolves the leading `Step::Property(_)` of `path` (whether single-step
    /// or followed by array indices).
    fn property_first(
        &mut self,
        frame: &Frame<'h>,
        path: PathId,
        on: Option<(Reg, bool)>,
    ) -> Answer<(Place, Option<TypeMask>)> {
        let whole = &frame.body.paths[path.index()];
        let [Step::Property(_), ..] = whole.steps.as_slice() else {
            return Err(Refused::Here);
        };
        let register = match (on, whole.base) {
            (Some((_, true)), _) | (None, PathBase::This { .. }) => None,
            (Some((register, false)), _) | (None, PathBase::Register(register)) => Some(register),
            _ => return Err(Refused::Here),
        };
        let object = match register {
            None => frame.this.ok_or(Refused::Here)?,
            Some(register) => self.read(frame, register)?.kind,
        };
        let class = self.class_of(object).ok_or(Refused::Here)?;
        let property = self
            .host
            .property(frame.function, path, self.class(class))
            .ok_or(Refused::Here)?;
        let known = self.found.proofs.iter().any(|proof| {
            matches!(*proof, Proof::Property { function, path: other, class: of, property: what }
                if (function, other, of, what) == (frame.index, path, class, property))
        });
        if !known {
            self.found.proofs.push(Proof::Property {
                function: frame.index,
                path,
                class,
                property,
            });
        }
        let id = match object {
            Kind::Object(id) => id,
            Kind::Made(id) => {
                let slot = usize::from(property.slot);
                let held = self.state.made[usize::from(id)].as_ref();
                let member = held.and_then(|held| held.alive.members.get(slot));
                let takes = match member.ok_or(Refused::Here)? {
                    Kind::Empty => property.takes.or(property.first),
                    _ => property.takes,
                };
                return Ok((Place::Member(id, slot), takes));
            }
            _ => return Err(Refused::Here),
        };
        let field = (id, property.slot);
        let at = match self.found.fields.iter().position(|other| *other == field) {
            Some(at) => at,
            None if self.found.fields.len() < PROPERTIES => {
                self.found.fields.push(field);
                self.found.fields.len() - 1
            }
            None => return Err(Refused::Here),
        };
        Ok((Place::Cell(REGISTERS + at), property.takes))
    }

    /// What a property holds. `Empty` for one without a value, which only a
    /// made object can have here.
    fn look(&mut self, place: Place) -> Answer<Known> {
        let (id, slot) = match place {
            Place::Cell(cell) => return self.get(cell),
            Place::Member(id, slot) => (usize::from(id), slot),
        };
        let held = self.state.made[id].as_ref().ok_or(Refused::Here)?;
        let kind = held.alive.members[slot];
        if kind == Kind::Other {
            return Err(Refused::Here);
        }
        let word = variable(kind, self.made.objects[id].1[slot]);
        Ok(Known {
            kind,
            word: word.map(|word| self.b.use_var(word)),
        })
    }

    /// The value of a property that has one.
    fn fetch(&mut self, place: Place) -> Answer<Known> {
        let value = self.look(place)?;
        match value.kind {
            Kind::Empty => Err(Refused::Here),
            _ => Ok(value),
        }
    }

    /// Stores in a property. Gives the value that is there afterwards.
    fn store(&mut self, (place, takes): (Place, Option<TypeMask>), value: Known) -> Answer<Known> {
        let value = self.fit(value, takes.ok_or(Refused::Here)?)?;
        if matches!(
            value.kind,
            Kind::Object(_) | Kind::Made(_) | Kind::Array | Kind::Staged(_) | Kind::StagedText(_)
        ) {
            // It would be alive longer than its register.
            return Err(Refused::Here);
        }
        match place {
            Place::Cell(cell) => self.set(cell, value),
            Place::Member(id, slot) => {
                let id = usize::from(id);
                let held = self.state.made[id].as_mut().ok_or(Refused::Here)?;
                held.alive.members[slot] = value.kind;
                self.define(self.made.objects[id].1[slot], value);
            }
        }
        Ok(value)
    }

    /// Before the outermost call: this is where a check that fails goes back.
    fn remember(&mut self, frame: &Frame<'h>, ip: usize) {
        if frame.depth > 0 || self.state.rewind.is_some() {
            return;
        }
        self.state.rewind = Some(Rewind {
            ip,
            calls: self.state.calls,
            kinds: self.state.kinds[..CELLS].to_vec(),
            made: self.state.made.clone(),
            ids: self.state.ids,
        });
        let Some(planned) = &self.planned else { return };
        let mut copies = Vec::new();
        for cell in bits(planned.writes) {
            if let Some(kind) = self.state.kinds[cell].or(planned.later[cell])
                && let Some(now) = variable(kind, self.now[cell])
                && let Some(before) = variable(kind, self.before[cell])
            {
                copies.push((now, before));
            }
        }
        if planned.makes {
            let ids = self.made.ids.iter().zip(&self.made_before.ids);
            copies.extend(
                ids.take(self.state.ids)
                    .map(|(now, before)| (*now, *before)),
            );
        }
        let objects = self.made.objects.iter().zip(&self.made_before.objects);
        for (held, (now, before)) in self.state.made.iter().zip(objects) {
            let Some(held) = held else { continue };
            copies.push((now.0, before.0));
            for (slot, &kind) in held.alive.members.iter().enumerate() {
                if let Some(now) = variable(kind, now.1[slot])
                    && let Some(before) = variable(kind, before.1[slot])
                {
                    copies.push((now, before));
                }
            }
        }
        for (now, before) in copies {
            let word = self.b.use_var(now);
            self.b.def_var(before, word);
        }
    }

    fn caller(&self, frame: &Frame<'h>) -> (Caller<'_>, Option<u8>) {
        let this = frame.this.and_then(|this| self.class_of(this));
        let caller = Caller {
            function: frame.function,
            running: frame.index == 0,
            this: this.map(|this| self.class(this)),
        };
        (caller, this)
    }

    /// The function that the call at `ip` reaches, with a place for its
    /// arguments.
    fn prepare(&mut self, frame: &Frame<'h>, ip: usize, receiver: Option<Kind>) -> Answer<()> {
        let on = receiver.and_then(|receiver| self.class_of(receiver));
        let (caller, this) = self.caller(frame);
        let reached = self
            .host
            .target(caller, ip, on.map(|on| self.class(on)))
            .ok_or(Refused::Here)?;
        let callee = self.enterable(frame, reached.function)?;
        self.found.proofs.push(Proof::Call {
            caller: frame.index,
            ip: ip as u16,
            receiver: on,
            this,
            keeps_this: reached.keeps_this,
            code: callee.body.instructions.clone(),
        });
        let this = if reached.keeps_this {
            frame.this
        } else {
            receiver
        };
        self.expect(Some((reached.function, callee)), this, false);
        Ok(())
    }

    /// The function with this number, if one more call to it can be taken in.
    fn enterable(&mut self, frame: &Frame<'h>, function: u32) -> Answer<Callee<'h>> {
        let depth = frame.depth + 1;
        if depth > DEPTH || self.functions.len() > CALLS {
            return Err(Refused::Here);
        }
        let callee = self.host.callee(function).ok_or(Refused::Here)?;
        self.found.depth = self.found.depth.max(depth);
        Ok(callee)
    }

    /// Makes a place for the arguments of a call.
    fn expect(&mut self, callee: Option<(u32, Callee<'h>)>, this: Option<Kind>, constructs: bool) {
        let base = self.state.kinds.len();
        let function = callee.map(|(function, callee)| {
            self.functions.push(function);
            // One at least, for the result.
            let end = base + usize::from(callee.body.registers).max(1);
            for _ in self.now.len()..end {
                let pair = (self.b.declare_var(I64), self.b.declare_var(F64));
                self.now.push(pair);
            }
            self.state.kinds.resize(end, Some(Kind::Empty));
            self.state.consts.resize(end, None);
            self.functions.len() as u8 - 1
        });
        if let Some(this) = this {
            self.hold(this);
        }
        self.state.prepared.push(Prepared {
            function,
            base,
            sent: 0,
            this,
            constructs,
        });
    }

    /// `new`: the object, and its constructor with a place for the arguments.
    fn make(&mut self, frame: &Frame<'h>, ip: usize) -> Answer<()> {
        let (caller, this) = self.caller(frame);
        let new = self.host.made_by(caller, ip).ok_or(Refused::Here)?;
        let members: Vec<_> = members_of(new.properties).ok_or(Refused::Here)?.collect();
        let constructor = match new.constructor {
            Some(function) => Some((function, self.enterable(frame, function)?)),
            None => {
                let next = frame.body.instructions.get(ip + 1);
                if !matches!(next, Some(I::Call { .. })) {
                    return Err(Refused::Here);
                }
                None
            }
        };
        let known = self.classes.iter().position(|c| Rc::ptr_eq(c, &new.class));
        let class = known.unwrap_or(self.classes.len());
        let free = self.state.made.iter().position(Option::is_none);
        let number = free.filter(|_| self.state.ids > 0).ok_or(Refused::Here)?;
        if class == CLASSES - OBJECTS {
            return Err(Refused::Here);
        }
        if known.is_none() {
            self.classes.push(new.class);
        }
        let class = (OBJECTS + class) as u8;
        self.found.makes = true;
        self.found.proofs.push(Proof::New {
            caller: frame.index,
            ip: ip as u16,
            this,
            class,
            members: members.clone(),
            constructor: constructor.map(|(_, callee)| callee.body.instructions.clone()),
        });
        self.state.ids -= 1;
        let id = self.b.use_var(self.made.ids[self.state.ids]);
        self.b.def_var(self.made.objects[number].0, id);
        for (slot, &(kind, word)) in members.iter().enumerate() {
            let word = match kind {
                Kind::Bool | Kind::Int => self.b.ins().iconst(I64, word as i64),
                Kind::Float => self.b.ins().f64const(f64::from_bits(word)),
                _ => continue,
            };
            let word = Some(word);
            self.define(self.made.objects[number].1[slot], Known { kind, word });
        }
        self.state.made[number] = Some(Held {
            alive: Alive {
                class,
                members: members
                    .into_iter()
                    .map(|(kind, _)| match kind {
                        Kind::Text | Kind::Array => Kind::Other,
                        kind => kind,
                    })
                    .collect(),
            },
            handles: 0,
        });
        self.expect(constructor, Some(Kind::Made(number as u8)), true);
        Ok(())
    }

    fn send(&mut self, value: Known) -> Answer<()> {
        self.send_with_const(value, None)
    }

    fn send_with_const(&mut self, value: Known, hint: Option<ConstVal>) -> Answer<()> {
        let call = self.state.prepared.last_mut().ok_or(Refused::Here)?;
        let index = call.function.ok_or(Refused::Here)?;
        let function = self.functions[usize::from(index)];
        let takes = self
            .host
            .parameter(function, call.sent)
            .ok_or(Refused::Here)?;
        let (cell, parameter) = (call.base + call.sent, Some(call.sent));
        call.sent += 1;
        let value = self.fit_declared(value, takes, (index, parameter), None)?;
        self.set(cell, value);
        self.state.consts[cell] = hint;
        Ok(())
    }

    /// Makes the call that has been prepared last. `taken` is the register
    /// that its receiver came from, if nothing uses that any more.
    fn call(
        &mut self,
        frame: &Frame<'h>,
        (dst, result): (Reg, CallResult),
        taken: Option<Reg>,
    ) -> Answer<Next> {
        let call = self.state.prepared.pop().ok_or(Refused::Here)?;
        let discarded = result == CallResult::Discarded;
        if let Some(index) = call.function {
            let function = self.functions[usize::from(index)];
            let callee = self.host.callee(function).ok_or(Refused::Here)?;
            if call.sent < callee.required {
                return Err(Refused::Here);
            }
            self.returns.push(None);
            self.receivers.extend(call.this);
            let inner = Frame {
                body: callee.body,
                index,
                function,
                this: call.this,
                depth: frame.depth + 1,
                base: call.base,
                constructs: call.constructs,
                discarded,
            };
            let walked = self.instructions(&inner, 0, callee.body.instructions.len());
            let after = self.returns.pop().flatten();
            if call.this.is_some() {
                self.receivers.pop();
            }
            walked.ok_or(Refused::Loop)?;
            let Some(after) = after else {
                return Ok(Next::Nowhere);
            };
            self.enter(after);
        }
        // What holds the result now, and has to let go of it.
        let (value, holder) = match call.this {
            Some(this) if call.constructs => (Known::bare(this), this),
            _ => {
                let value = self.get(call.base)?;
                (value, value.kind)
            }
        };
        self.state.kinds.truncate(call.base);
        self.state.consts.truncate(call.base);
        self.state.calls += 1;
        if frame.depth == 0 && self.state.prepared.is_empty() {
            self.state.rewind = None;
        }
        if let Some(receiver) = taken {
            self.clear(frame, receiver);
        }
        if !discarded {
            self.write(frame, dst, value);
        }
        self.release(holder);
        Ok(Next::Following)
    }

    /// Leaves a callee with a value that came from the register `from`. All
    /// its returns come together, with the result in its first register.
    fn leave_callee(&mut self, frame: &Frame<'h>, value: Known, from: Option<Reg>) {
        let mut value = value;
        if frame.constructs || frame.discarded {
            // PHP lets go of an unused result before the variables.
            if let Some(from) = from.filter(|from| from.index() >= frame.body.locals.len()) {
                self.clear(frame, from);
            }
            value = Known::bare(Kind::Null);
        }
        self.hold(value.kind);
        for cell in frame.base..self.state.kinds.len() {
            self.set(cell, Known::bare(Kind::Empty));
        }
        if let Some(this) = frame.this.filter(|_| !frame.constructs) {
            self.release(this);
        }
        self.set(frame.base, value);
        self.release(value.kind);
        let mut join = self.returns.pop().flatten();
        match &mut join {
            Some(join) => {
                let results = (self.state.kinds[frame.base], join.state.kinds[frame.base]);
                match results {
                    (Some(Kind::Made(_)), Some(Kind::Made(_))) => {
                        self.jump_to(join, 0, frame.depth);
                    }
                    (one, other) if one == other => self.jump_to(join, 0, frame.depth),
                    _ => self.leave(0),
                }
            }
            None => join = Some(self.join()),
        }
        self.returns.push(join);
    }

    /// The objects that a register holds wherever native code stops, a bit for
    /// each. A register without a kind there has what it had at entry.
    fn kept(&self) -> u32 {
        let holds = |exit: &Exit, id: u8| {
            exit.kinds[..REGISTERS].contains(&Some(Kind::Object(id)))
                || self.found.objects.iter().any(|&(source, of)| {
                    matches!(source, Source::Register(register)
                        if of == id && exit.kinds[register.index()].is_none())
                })
        };
        (0..self.objects.len() as u8)
            .filter(|&id| self.leaves.iter().all(|leave| holds(&leave.exit, id)))
            .fold(0, |kept, id| kept | 1 << id)
    }

    /// Writes what native code changed, and says where it stopped.
    fn finish(mut self, words: Word, config: Option<TargetFrontendConfig>) -> Option<Walked> {
        self.found.kept = self.kept();
        let (Some(planned), Some(config)) = (&self.planned, config) else {
            return Some(Walked {
                found: self.found,
                carried_on: self.carried_on,
                refusals: self.refusals,
                differs: self.differs,
            });
        };
        if planned.objects != self.found.objects
            || planned.fields != self.found.fields
            || !self.goes_round
            || planned.writes != self.found.writes
            || planned.mutated_arrays != self.found.mutated_arrays
            || (self.found.mutated_arrays & self.copied_arrays) != 0
            || (self.found.mutated_arrays & (self.found.writes as u64)) != 0
            || planned.makes != self.found.makes
            || self.found.reads != planned.reads
            || self.found.later != planned.later
        {
            return None;
        }
        self.b.seal_block(self.head);
        for (at, leave) in self.leaves.into_iter().enumerate() {
            self.b.switch_to_block(leave.block);
            self.b.seal_block(leave.block);
            let (cells, made) = match leave.rewound {
                true => (&self.before, &self.made_before),
                false => (&self.now, &self.made),
            };
            let mut stores = Vec::new();
            for cell in bits(planned.writes) {
                let kind = leave.exit.kinds[cell].or(self.found.later[cell]);
                stores.extend(kind.and_then(|kind| Some((variable(kind, cells[cell])?, cell))));
            }
            if planned.makes {
                let ids = made.ids.iter().take(leave.exit.ids).enumerate();
                stores.extend(ids.map(|(at, id)| (*id, CELLS + at)));
                for (number, alive) in leave.exit.made.iter().enumerate() {
                    let Some(alive) = alive else { continue };
                    let (id, members) = &made.objects[number];
                    let first = id_word(number);
                    stores.push((*id, first));
                    for (slot, &kind) in alive.members.iter().enumerate() {
                        stores.extend(
                            variable(kind, members[slot]).map(|word| (word, first + 1 + slot)),
                        );
                    }
                }
            }
            for (variable, at) in stores {
                let word = self.b.use_var(variable);
                self.b
                    .ins()
                    .store(MemFlagsData::new(), word, words, at as i32 * 8);
            }
            let left = self.b.use_var(self.budget);
            let left = self.b.ins().ishl_imm_u(left, 32);
            let later = self.b.use_var(self.later);
            let later = self.b.ins().ishl_imm_u(later, 16);
            let result = self.b.ins().bor(left, later);
            let result = self.b.ins().bor_imm_u(result, at as u64 as i64);
            self.b.ins().return_(&[result]);
            self.found.exits.push(leave.exit);
        }
        self.b.finalize(config);
        Some(Walked {
            found: self.found,
            carried_on: self.carried_on,
            refusals: self.refusals,
            differs: self.differs,
        })
    }
}

/// Which of the two variables of a value has its word, if it needs one.
fn variable(kind: Kind, (int, float): (Variable, Variable)) -> Option<Variable> {
    match kind {
        Kind::Bool | Kind::Int | Kind::Text | Kind::Array | Kind::StagedText(_) => Some(int),
        Kind::Float => Some(float),
        _ => None,
    }
}

/// Why an instruction cannot be part of native code.
enum Refused {
    /// The VM runs this one, or the outermost call around it.
    Here,
    /// The loop is too large.
    Loop,
}

type Answer<T> = Result<T, Refused>;

impl<'h> Walk<'h, '_> {
    fn step(&mut self, frame: &Frame<'h>, ip: usize, op: I) -> Answer<Next> {
        let refused = Err(Refused::Here);
        match op {
            I::Nop => {}
            I::LoadInt { dst, value } => {
                let known = self.int(value.into());
                self.write(frame, dst, known);
                self.state.consts[frame.base + dst.index()] = Some(ConstVal::Int(value.into()));
            }
            I::LoadNull { dst } => self.write(frame, dst, Known::bare(Kind::Null)),
            I::LoadBool { dst, value } => {
                let known = self.constant(value);
                self.write(frame, dst, known);
                self.state.consts[frame.base + dst.index()] = Some(ConstVal::Bool(value));
            }
            I::LoadConst { dst, constant }
            | I::AssignConst {
                local: dst,
                constant,
            } => {
                let value = self.constant_of(frame, constant)?;
                self.write(frame, dst, value);
                self.state.consts[frame.base + dst.index()] =
                    Some(ConstVal::Const(frame.function, constant));
            }
            I::Move { dst, src } | I::Assign { local: dst, src } => {
                let value = self.read(frame, src)?;
                self.note_copied_array(frame, src, value.kind)?;
                let hint = self.const_hint(frame, src, value.kind);
                self.write(frame, dst, value);
                self.state.consts[frame.base + dst.index()] = hint;
            }
            I::AssignTake { local, src } => {
                let value = self.read(frame, src)?;
                self.note_copied_array(frame, src, value.kind)?;
                let hint = self.const_hint(frame, src, value.kind);
                self.write(frame, local, value);
                self.state.consts[frame.base + local.index()] = hint;
                self.clear(frame, src);
            }
            I::Clear { reg } | I::UnsetLocal { local: reg } => self.clear(frame, reg),
            I::UnsetPath { path } => {
                let path = frame.body.paths.get(path.index()).ok_or(Refused::Here)?;
                match (&path.base, path.steps.as_slice()) {
                    (&PathBase::Register(local), []) => self.clear(frame, local),
                    _ => return refused,
                }
            }
            I::ClearSet { registers } => {
                for register in registers.iter() {
                    self.clear(frame, register);
                }
            }
            I::Unary { op, dst, src } => {
                let value = self.read(frame, src)?;
                let result = match (op, value.kind) {
                    (UnaryOp::Not, _) => {
                        let truth = self.truth(value)?;
                        let word = self.b.ins().bxor_imm_u(truth, 1);
                        self.bool(word)
                    }
                    (UnaryOp::Plus, Kind::Int | Kind::Float) => value,
                    (UnaryOp::Negate, Kind::Int | Kind::Float) => {
                        let minus = self.int(-1);
                        self.binary(Op::Multiply, value, minus)?
                    }
                    (UnaryOp::BitwiseNot, Kind::Int) => {
                        let word = value.word.ok_or(Refused::Here)?;
                        Known {
                            kind: Kind::Int,
                            word: Some(self.b.ins().bnot(word)),
                        }
                    }
                    _ => return refused,
                };
                self.write(frame, dst, result);
            }
            I::Cast { to, dst, src } => {
                let value = self.read(frame, src)?;
                let result = match (to, value.kind) {
                    (CastKind::Bool, _) => {
                        let truth = self.truth(value)?;
                        self.bool(truth)
                    }
                    (CastKind::Int, Kind::Int) | (CastKind::Float, Kind::Float) => value,
                    (CastKind::String, kind) if kind.is_text() => value,
                    (CastKind::Int, kind) if kind.is_text() => Known {
                        kind: Kind::Int,
                        word: Some(self.ask(Ask::Integer, [value])?),
                    },
                    (CastKind::Int, Kind::Bool) => {
                        let word = self.truth(value)?;
                        Known {
                            kind: Kind::Int,
                            word: Some(self.wide(word)),
                        }
                    }
                    (CastKind::Float, Kind::Int) => self.fit(value, TypeMask::FLOAT)?,
                    _ => return refused,
                };
                self.write(frame, dst, result);
            }
            I::BuiltinUnary {
                op: BuiltinUnary::TypeCheck(mask),
                dst,
                src,
            }
            | I::NamespacedBuiltin {
                op: BuiltinUnary::TypeCheck(mask),
                dst,
                src,
            } => {
                let own = match self.read(frame, src)?.kind {
                    Kind::Null => TypeMask::NULL,
                    Kind::Bool => TypeMask::BOOL,
                    Kind::Int => TypeMask::INT,
                    Kind::Float => TypeMask::FLOAT,
                    Kind::Text | Kind::StagedText(_) => TypeMask::STRING,
                    Kind::Array => TypeMask::ARRAY,
                    _ => return refused,
                };
                let answer = self.constant(mask.contains(own));
                self.write(frame, dst, answer);
            }
            I::BuiltinUnary {
                op: BuiltinUnary::Count | BuiltinUnary::Sizeof,
                dst,
                src,
            }
            | I::NamespacedBuiltin {
                op: BuiltinUnary::Count | BuiltinUnary::Sizeof,
                dst,
                src,
            } => {
                let array = self.read(frame, src)?;
                if array.kind != Kind::Array {
                    return refused;
                }
                let word = array.word.ok_or(Refused::Here)?;
                let length = Known {
                    kind: Kind::Int,
                    word: Some(ArrayOp::Len.emit(&mut self.b, [word])),
                };
                self.write(frame, dst, length);
            }
            I::BuiltinUnary {
                op: BuiltinUnary::Strlen,
                dst,
                src,
            }
            | I::NamespacedBuiltin {
                op: BuiltinUnary::Strlen,
                dst,
                src,
            } => {
                let text = self.read(frame, src)?;
                let length = Known {
                    kind: Kind::Int,
                    word: Some(self.ask(Ask::Length, [text])?),
                };
                self.write(frame, dst, length);
            }
            I::GuardBuiltin { .. } => {
                if !self.host.means_builtin(frame.function, ip) {
                    return refused;
                }
                self.found.proofs.push(Proof::Builtin {
                    function: frame.index,
                    ip: ip as u16,
                });
            }
            I::Binary { op, dst, lhs, rhs } => {
                let (a, b) = (self.read(frame, lhs)?, self.read(frame, rhs)?);
                let result = self.binary(op, a, b)?;
                self.write(frame, dst, result);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let a = self.read(frame, lhs)?;
                let b = self.int(rhs.into());
                let result = self.binary(op, a, b)?;
                self.write(frame, dst, result);
            }
            I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                let (a, b) = (self.read(frame, local)?, self.read(frame, src)?);
                let result = self.binary(op, a, b)?;
                self.write(frame, local, result);
                if matches!(frame.body.instructions[ip], I::AssignOpTake { .. }) {
                    self.clear(frame, src);
                }
            }
            I::IncDecLocal { mode, dst, local } => {
                let value = self.read(frame, local)?;
                let (new, result) = self.step_by_one(value, mode)?;
                self.write(frame, local, new);
                self.write(frame, dst, result);
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                let value = self.read(frame, local)?;
                let mode = match delta {
                    1 => IncDec::PreIncrement,
                    -1 => IncDec::PreDecrement,
                    _ => return refused,
                };
                let (new, _) = self.step_by_one(value, mode)?;
                self.write(frame, local, new);
                return Ok(Next::Jump(target.index()));
            }
            I::Jump { target } => return Ok(Next::Jump(target.index())),
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                let value = self.read(frame, condition)?;
                let truth = self.truth(value)?;
                let on_true = matches!(op, I::JumpIf { .. });
                return Ok(Next::Branch(truth, on_true, target));
            }
            I::JumpIfNull {
                value,
                target,
                quiet,
            }
            | I::JumpIfNotNull {
                value,
                target,
                quiet,
            } => {
                let kind = self.get(frame.base + value.index())?.kind;
                if kind == Kind::Empty && !quiet {
                    return refused;
                }
                let null = matches!(kind, Kind::Null | Kind::Empty);
                return Ok(match null == matches!(op, I::JumpIfNull { .. }) {
                    true => Next::Jump(target.index()),
                    false => Next::Following,
                });
            }
            I::BinaryBranch {
                op: comparison,
                lhs,
                rhs,
                target,
            }
            | I::BinaryBranchIf {
                op: comparison,
                lhs,
                rhs,
                target,
            } => {
                let (a, b) = (self.read(frame, lhs)?, self.read(frame, rhs)?);
                let result = self.binary(comparison, a, b)?;
                let truth = self.truth(result)?;
                let on_true = matches!(op, I::BinaryBranchIf { .. });
                return Ok(Next::Branch(truth, on_true, target));
            }
            I::BinaryIntBranch {
                op: comparison,
                lhs,
                rhs,
                target,
            }
            | I::BinaryIntBranchIf {
                op: comparison,
                lhs,
                rhs,
                target,
            } => {
                let a = self.read(frame, lhs)?;
                let b = self.int(rhs.into());
                let result = self.binary(comparison, a, b)?;
                let truth = self.truth(result)?;
                let on_true = matches!(op, I::BinaryIntBranchIf { .. });
                return Ok(Next::Branch(truth, on_true, target));
            }
            I::IssetLocal { dst, local } => {
                let kind = self.get(frame.base + local.index())?.kind;
                let answer = self.constant(!matches!(kind, Kind::Null | Kind::Empty));
                self.write(frame, dst, answer);
            }
            I::FetchThis { dst } => {
                let this = frame.this.ok_or(Refused::Here)?;
                self.write(frame, dst, Known::bare(this));
            }
            I::FetchProp {
                dst,
                object,
                path,
                is_this,
                ..
            } => {
                let (place, _) = self.property(frame, path, Some((object, is_this)))?;
                let value = self.fetch(place)?;
                self.write(frame, dst, value);
            }
            I::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => {
                let arr = self.read(frame, base)?;
                if arr.kind != Kind::Array {
                    return refused;
                }
                let origin = self.array_origin_cell(frame, base).ok_or(Refused::Here)?;
                let value =
                    self.read_array_1d(frame, origin, arr.word.ok_or(Refused::Here)?, index, mode)?;
                self.write(frame, dst, value);
            }
            I::Fetch { dst, path, mode } => {
                let value = self.fetch_array_path(frame, path, mode)?;
                self.write(frame, dst, value);
            }
            I::IssetPath { dst, path } => {
                let answer = match self.property(frame, path, None) {
                    Ok((place, _)) => {
                        let kind = self.look(place)?.kind;
                        self.constant(!matches!(kind, Kind::Null | Kind::Empty))
                    }
                    Err(Refused::Here) => self.isset_array_path(frame, path)?,
                    Err(e) => return Err(e),
                };
                self.write(frame, dst, answer);
            }
            I::AppendLocal { local, src } => {
                let value = self.read(frame, src)?;
                self.append_array(frame, ip, local, value, Some(src))?;
            }
            I::AssignPath { path, src } => {
                let whole = &frame.body.paths[path.index()];
                match (whole.base, whole.steps.as_slice()) {
                    (PathBase::Register(local), &[Step::Index(key)]) => {
                        let value = self.read(frame, src)?;
                        self.write_array_1d(frame, ip, local, key, value, Some(src))?;
                    }
                    (PathBase::Register(local), &[Step::Append]) => {
                        let value = self.read(frame, src)?;
                        self.append_array(frame, ip, local, value, Some(src))?;
                    }
                    _ => return refused,
                }
            }
            I::AssignPathFromLocal { path, src, dst } => {
                let whole = &frame.body.paths[path.index()];
                match (whole.base, whole.steps.as_slice()) {
                    (PathBase::Register(local), &[Step::Index(key)]) => {
                        let value = self.read(frame, src)?;
                        self.write_array_1d(frame, ip, local, key, value, None)?;
                        self.write(frame, dst, value);
                    }
                    (PathBase::Register(local), &[Step::Append]) => {
                        let value = self.read(frame, src)?;
                        self.append_array(frame, ip, local, value, None)?;
                        self.write(frame, dst, value);
                    }
                    _ => return refused,
                }
            }
            I::AssignProp {
                object,
                src,
                path,
                is_this,
            } => {
                let place = self.property(frame, path, Some((object, is_this)))?;
                let value = self.read(frame, src)?;
                self.store(place, value)?;
            }
            I::AssignOpPath { op, dst, path, src } => {
                if let Ok(place) = self.property(frame, path, None) {
                    let (a, b) = (self.fetch(place.0)?, self.read(frame, src)?);
                    let result = self.binary(op, a, b)?;
                    let result = self.store(place, result)?;
                    self.write(frame, dst, result);
                } else {
                    let whole = &frame.body.paths[path.index()];
                    let (PathBase::Register(local), &[Step::Index(key)]) =
                        (whole.base, whole.steps.as_slice())
                    else {
                        return refused;
                    };
                    let (origin, arr_word) = self.mutating_array(frame, local)?;
                    let current =
                        self.read_array_1d(frame, origin, arr_word, key, FetchMode::Read)?;
                    let rhs = self.read(frame, src)?;
                    let result = self.binary(op, current, rhs)?;
                    self.write_array_1d(frame, ip, local, key, result, None)?;
                    self.write(frame, dst, result);
                }
            }
            I::IncDecPath { mode, dst, path } => {
                let whole = &frame.body.paths[path.index()];
                let (PathBase::Register(local), &[Step::Index(key)]) =
                    (whole.base, whole.steps.as_slice())
                else {
                    return refused;
                };
                let (origin, arr_word) = self.mutating_array(frame, local)?;
                let current = self.read_array_1d(frame, origin, arr_word, key, FetchMode::Read)?;
                let (new, result) = self.step_by_one(current, mode)?;
                self.write_array_1d(frame, ip, local, key, new, None)?;
                self.write(frame, dst, result);
            }
            I::IncDecProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } => {
                let place = self.property(frame, path, Some((object, is_this)))?;
                let value = self.fetch(place.0)?;
                let (new, result) = self.step_by_one(value, mode)?;
                self.store(place, new)?;
                self.write(frame, dst, result);
            }
            I::New { .. } => {
                self.remember(frame, ip);
                self.make(frame, ip)?;
            }
            I::CallMethod { site, dst, result } => {
                let site = frame.body.method_sites[site.index()];
                let receiver = match site.this {
                    true => frame.this.ok_or(Refused::Here)?,
                    false => self.read(frame, site.receiver)?.kind,
                };
                if self.class_of(receiver).is_none() {
                    return refused;
                }
                self.remember(frame, ip);
                self.prepare(frame, ip, Some(receiver))?;
                for argument in &frame.body.site_arguments[site.argument_range()] {
                    let (SiteArgument::Local(register) | SiteArgument::Value(register)) = *argument;
                    let value = self.read(frame, register)?;
                    self.note_copied_array(frame, register, value.kind)?;
                    let hint = self.const_hint(frame, register, value.kind);
                    self.send_with_const(value, hint)?;
                }
                let taken = (site.receiver_taken && !site.this).then_some(site.receiver);
                return Ok(match self.call(frame, (dst, result), taken)? {
                    Next::Following => Next::Jump(site.after.index()),
                    next => next,
                });
            }
            I::CallDirect {
                args,
                count,
                dst,
                by_copy,
                result,
                ..
            } => {
                self.remember(frame, ip);
                self.prepare(frame, ip, None)?;
                for at in 0..count {
                    let register = Reg(args.0 + at);
                    let value = self.read(frame, register)?;
                    self.note_copied_array(frame, register, value.kind)?;
                    let hint = self.const_hint(frame, register, value.kind);
                    self.send_with_const(value, hint)?;
                    if !by_copy {
                        self.clear(frame, register);
                    }
                }
                return self.call(frame, (dst, result), None);
            }
            I::InitMethodCall { receiver, .. } => {
                let receiver = self.read(frame, receiver)?.kind;
                if self.class_of(receiver).is_none() {
                    return refused;
                }
                self.remember(frame, ip);
                self.prepare(frame, ip, Some(receiver))?;
            }
            I::InitStaticCall { .. } => {
                self.remember(frame, ip);
                self.prepare(frame, ip, None)?;
            }
            I::SendValue { src, .. } | I::SendLocal { local: src } => {
                let value = self.read(frame, src)?;
                self.note_copied_array(frame, src, value.kind)?;
                let hint = self.const_hint(frame, src, value.kind);
                self.send_with_const(value, hint)?;
            }
            I::SendTake { src, .. } => {
                let value = self.read(frame, src)?;
                self.note_copied_array(frame, src, value.kind)?;
                let hint = self.const_hint(frame, src, value.kind);
                self.send_with_const(value, hint)?;
                self.clear(frame, src);
            }
            I::SendConst { constant } => {
                let value = self.constant_of(frame, constant)?;
                self.send_with_const(value, Some(ConstVal::Const(frame.function, constant)))?;
            }
            I::SendPath { path } => {
                let value = match self.property(frame, path, None) {
                    Ok((place, _)) => self.fetch(place)?,
                    Err(Refused::Here) => self.fetch_array_path(frame, path, FetchMode::Read)?,
                    Err(e) => return Err(e),
                };
                self.send(value)?;
            }
            I::Call { dst, result } => return self.call(frame, (dst, result), None),
            I::ReceiveDefault { param, passed } => {
                return Ok(match self.get(frame.base + param.index())?.kind {
                    Kind::Empty => Next::Following,
                    _ => Next::Jump(passed.index()),
                });
            }
            // The default of a parameter, when it is not of the declared type.
            // Nothing else is checked this way.
            I::CheckType { local, .. } => {
                let at = local.index();
                if frame.depth == 0 || at >= frame.body.parameters.len() {
                    return refused;
                }
                let takes = self.host.parameter(frame.function, at);
                let value = self.read(frame, local)?;
                let place = (frame.index, Some(at));
                let value =
                    self.fit_declared(value, takes.ok_or(Refused::Here)?, place, frame.this)?;
                self.write(frame, local, value);
            }
            I::Return { .. } | I::ReturnNull if frame.depth > 0 => {
                let returns = self
                    .host
                    .callee(frame.function)
                    .ok_or(Refused::Here)?
                    .returns;
                let mut from = None;
                let value = match op {
                    I::Return { src } => {
                        from = Some(src);
                        let value = self.read(frame, src)?;
                        match returns {
                            Some(takes) => {
                                self.fit_declared(value, takes, (frame.index, None), frame.this)?
                            }
                            None => value,
                        }
                    }
                    _ => {
                        let empty = TypeMask::NULL.union(TypeMask::VOID);
                        if returns.is_some_and(|takes| !takes.intersects(empty)) {
                            return refused;
                        }
                        Known::bare(Kind::Null)
                    }
                };
                return Ok(Next::Return(value, from));
            }
            _ => return refused,
        }
        Ok(Next::Following)
    }
}
