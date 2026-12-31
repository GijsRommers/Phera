//! From the bytecode of a loop and its callees to native code, in one walk
//! that knows the kind of every value. There are two walks: the first one
//! finds out what the loop reads and writes.

use cranelift_codegen::ir::{
    Block, Function as Clif, InstBuilder, MemFlagsData, UserFuncName, Value as Word,
    condcodes::{FloatCC, IntCC},
    types::{F64, I64},
};
use cranelift_codegen::isa::{CallConv, TargetFrontendConfig};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use phera_bytecode::{
    BinaryOp as Op, BuiltinUnary, CastKind, Function, IncDec, Instruction as I, PathBase, PathId,
    Reg, SiteArgument, Step, Target, TypeMask, UnaryOp,
};
use phera_value::Value;

use super::super::native::LoopCode;
use super::*;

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

/// The state of the outermost call's caller when that call began.
#[derive(Clone, PartialEq)]
struct Rewind {
    ip: usize,
    calls: u16,
    kinds: Vec<Slot>,
}

/// A call whose arguments are being sent.
#[derive(Clone, Copy, PartialEq)]
struct Prepared {
    /// As in [`Call::caller`].
    function: u8,
    base: usize,
    sent: usize,
    this: Option<u8>,
}

/// What is known at a point in the code.
#[derive(Clone, PartialEq)]
struct State {
    /// The cells, then the registers of the callees, the outermost first.
    kinds: Vec<Slot>,
    prepared: Vec<Prepared>,
    rewind: Option<Rewind>,
    calls: u16,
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
    /// As in [`Call::caller`].
    index: u8,
    /// The number that the VM knows it by.
    function: u32,
    this: Option<u8>,
    depth: usize,
    /// Where its registers begin.
    base: usize,
}

/// Where the walk goes after an instruction.
enum Next {
    Following,
    Jump(usize),
    /// To the target if the word is a boolean with this value.
    Branch(Word, bool, Target),
    /// The jumps have been made.
    Nowhere,
    Return(Known),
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
    objects: Vec<&'h Shared<Object>>,
    functions: Vec<u32>,
    leaves: Vec<Leave>,
    /// The join after the calls being walked, the innermost last.
    returns: Vec<Option<Join>>,
    instructions: usize,
    goes_round: bool,
    trace: bool,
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

/// Compiles the loop that starts at `ip` of the running function, if it calls
/// functions. `None` when it needs something that this does not know.
/// `whole` asks for one that leaves nothing in the loop to the VM.
/// `trace` prints what the VM has to do.
pub(in super::super) fn build(
    host: &dyn Host,
    ip: usize,
    whole: bool,
    trace: bool,
) -> Option<(Loop, LoopCode)> {
    let (_, body) = host.running();
    if usize::from(body.registers) > REGISTERS {
        return None;
    }
    let end = end_of(body, ip)?;
    let calls = body.instructions[ip..end].iter().any(|op| {
        matches!(
            op,
            I::CallMethod { .. } | I::CallDirect { .. } | I::Call { .. }
        )
    });
    if !calls {
        return None;
    }
    let mut scratch = Clif::with_name_signature(
        UserFuncName::default(),
        LoopCode::signature(CallConv::SystemV),
    );
    let plan = walk(host, &mut scratch, None, (ip, end), None, trace)?;
    if whole && !plan.complete {
        return None;
    }
    // Nothing is compiled for a state that it would not run in.
    if plan.prepare(host, &mut [0; CELLS]).is_none() {
        if trace {
            eprintln!("jit loop @{ip} does not fit what the VM holds now");
        }
        return None;
    }
    let mut found = None;
    let native = LoopCode::compile(|clif, config| {
        found = Some(walk(
            host,
            clif,
            Some(config),
            (ip, end),
            Some(plan),
            false,
        )?);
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
    trace: bool,
) -> Option<Loop> {
    let (function, body) = host.running();
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(clif, &mut context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    b.seal_block(entry);
    let [cells, limit] = *b.block_params(entry).first_chunk::<2>()?;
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
    if let Some(planned) = &planned {
        for &(cell, kind) in &planned.reads {
            let (int, float) = now[usize::from(cell)];
            let at = i32::from(cell) * 8;
            match kind {
                Kind::Bool | Kind::Int => {
                    let word = b.ins().load(I64, MemFlagsData::new(), cells, at);
                    b.def_var(int, word);
                }
                Kind::Float => {
                    let word = b.ins().load(F64, MemFlagsData::new(), cells, at);
                    b.def_var(float, word);
                }
                _ => {}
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
        budget,
        later,
        head,
        start,
        state: State {
            kinds: vec![None; CELLS],
            prepared: Vec::new(),
            rewind: None,
            calls: 0,
        },
        ip: start,
        found: Loop {
            objects: Vec::new(),
            calls: Vec::new(),
            accesses: Vec::new(),
            fields: Vec::new(),
            reads: Vec::new(),
            writes: 0,
            later: [None; CELLS],
            exits: Vec::new(),
            depth: 0,
            round: 1,
            complete: true,
        },
        planned,
        objects: Vec::new(),
        functions: vec![function],
        leaves: Vec::new(),
        returns: Vec::new(),
        instructions: 0,
        goes_round: false,
        trace,
    };
    let this = walk.object(Source::This);
    let frame = Frame {
        body,
        index: 0,
        function,
        this,
        depth: 0,
        base: 0,
    };
    walk.instructions(&frame, start, end)?;
    if !walk.goes_round || walk.found.calls.is_empty() {
        return None;
    }
    walk.finish(cells, config)
}

impl<'h> Walk<'h, '_> {
    /// Walks the instructions from `start` up to `end`.
    fn instructions(&mut self, frame: &Frame<'h>, start: usize, end: usize) -> Option<()> {
        let code = &frame.body.instructions;
        let mut joins: Vec<Option<Join>> = (start..end).map(|_| None).collect();
        let mut live = true;
        for ip in start..end {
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
            let next = match self.step(frame, ip, code[ip]) {
                Ok(next) => next,
                Err(Refused::Here) => {
                    if self.trace {
                        let (name, op) = (&frame.body.name, code[ip]);
                        eprintln!(
                            "jit loop @{} leaves {name} @{ip} to the VM: {op:?}",
                            self.start
                        );
                    }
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
                Next::Return(value) => self.leave_callee(frame, value),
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
            Some(join @ None) => *join = Some(self.join()),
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
        match self.agree(&join.state, depth) {
            Some(state) => {
                join.state = state;
                self.b.ins().jump(join.block, &[]);
            }
            None => self.leave(target),
        }
    }

    fn agree(&mut self, other: &State, depth: usize) -> Option<State> {
        let mut state = other.clone();
        if state.prepared != self.state.prepared
            || state.rewind != self.state.rewind
            || state.kinds.len() != self.state.kinds.len()
        {
            return None;
        }
        state.calls = state.calls.max(self.state.calls);
        for cell in 0..state.kinds.len() {
            let (a, b) = (state.kinds[cell], self.state.kinds[cell]);
            if a == b {
                continue;
            }
            state.kinds[cell] = match (a, b) {
                (None, Some(kind)) | (Some(kind), None)
                    if cell < CELLS && self.first_kind(cell) == Some(kind) =>
                {
                    Some(kind)
                }
                // Registers of a callee are never seen outside. This one is
                // of no use any more, unless something reads it after all.
                _ if cell >= CELLS && depth > 0 => Some(Kind::Other),
                _ => return None,
            };
        }
        Some(state)
    }

    /// The end of a round.
    fn round(&mut self) {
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
        let same =
            first || bits(writes).all(|cell| self.found.later[cell] == self.state.kinds[cell]);
        if !holds || !stays || !same {
            // Other kinds than the code is made for.
            self.leave(self.start);
            return;
        }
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
        };
        let kinds = match &self.state.rewind {
            Some(rewind) => {
                exit.ip = rewind.ip as u16;
                exit.calls = rewind.calls;
                &rewind.kinds
            }
            None => &self.state.kinds,
        };
        exit.kinds.copy_from_slice(&kinds[..CELLS]);
        let rewound = self.state.rewind.is_some();
        if let Some(leave) = self.leaves.iter().find(|leave| {
            leave.rewound == rewound
                && (leave.exit.ip, leave.exit.calls, leave.exit.spent)
                    == (exit.ip, exit.calls, exit.spent)
                && leave.exit.kinds == exit.kinds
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
                Kind::Bool | Kind::Int => Some(self.b.use_var(int)),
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

    fn set(&mut self, cell: usize, value: Known) {
        let (int, float) = self.now[cell];
        match value.word {
            Some(word) if value.kind == Kind::Float => self.b.def_var(float, word),
            Some(word) => {
                let word = self.wide(word);
                self.b.def_var(int, word);
            }
            None => {}
        }
        self.state.kinds[cell] = Some(value.kind);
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
            (Kind::Object(_), _) => self.b.ins().iconst(I64, 1),
            (Kind::Bool, Some(word)) => word,
            (Kind::Int, Some(word)) => self.b.ins().icmp_imm_s(IntCC::NotEqual, word, 0),
            (Kind::Float, Some(word)) => {
                let number = self.b.ins().fcmp(FloatCC::Ordered, word, word);
                self.guard(number);
                let zero = self.b.ins().f64const(0.0);
                self.b.ins().fcmp(FloatCC::NotEqual, word, zero)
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
            Kind::Object(_) => TypeMask::OBJECT,
            Kind::Empty | Kind::Other => return Err(Refused::Here),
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

    fn compare(&mut self, op: Op, a: Known, b: Known) -> Answer<Known> {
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
            (Kind::Object(a), Kind::Object(b)) if a == b => match op {
                Op::Equal => return Ok(self.constant(true)),
                Op::NotEqual => return Ok(self.constant(false)),
                _ => return Err(Refused::Here),
            },
            (Kind::Object(_), Kind::Int | Kind::Float | Kind::Object(_))
            | (Kind::Int | Kind::Float, Kind::Object(_)) => return Err(Refused::Here),
            (Kind::Int | Kind::Float, Kind::Int | Kind::Float) => {
                let (a, b) = (self.float(a)?, self.float(b)?);
                self.b.ins().fcmp(floats, a, b)
            }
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

    /// The cell of the property that is the whole of `path`, and what can be
    /// stored in it. `on` names the object in an instruction that has it.
    fn property(
        &mut self,
        frame: &Frame<'h>,
        path: PathId,
        on: Option<(Reg, bool)>,
    ) -> Answer<(usize, Option<TypeMask>)> {
        let whole = &frame.body.paths[path.index()];
        let [Step::Property(_)] = whole.steps.as_slice() else {
            return Err(Refused::Here);
        };
        let register = match (on, whole.base) {
            (Some((_, true)), _) | (None, PathBase::This { .. }) => None,
            (Some((register, false)), _) | (None, PathBase::Register(register)) => Some(register),
            _ => return Err(Refused::Here),
        };
        let object = match register {
            None => frame.this.ok_or(Refused::Here)?,
            Some(register) => match self.read(frame, register)?.kind {
                Kind::Object(id) => id,
                _ => return Err(Refused::Here),
            },
        };
        let holder = self.objects[usize::from(object)];
        let property = self
            .host
            .property(frame.function, path, holder)
            .ok_or(Refused::Here)?;
        let access = Access {
            function: frame.index,
            path,
            object,
            property,
        };
        if !self.found.accesses.contains(&access) {
            self.found.accesses.push(access);
        }
        let field = (object, property.slot);
        let at = match self.found.fields.iter().position(|other| *other == field) {
            Some(at) => at,
            None if self.found.fields.len() < PROPERTIES => {
                self.found.fields.push(field);
                self.found.fields.len() - 1
            }
            None => return Err(Refused::Here),
        };
        Ok((REGISTERS + at, property.takes))
    }

    /// Stores in a property. Gives the value that is there afterwards.
    fn store(&mut self, (cell, takes): (usize, Option<TypeMask>), value: Known) -> Answer<Known> {
        let value = self.fit(value, takes.ok_or(Refused::Here)?)?;
        if matches!(value.kind, Kind::Object(_)) {
            // It would be alive longer than its register.
            return Err(Refused::Here);
        }
        self.set(cell, value);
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
        });
        let Some(planned) = &self.planned else { return };
        for cell in bits(planned.writes) {
            let (now, before) = (self.now[cell], self.before[cell]);
            match self.state.kinds[cell].or(planned.later[cell]) {
                Some(Kind::Bool | Kind::Int) => {
                    let word = self.b.use_var(now.0);
                    self.b.def_var(before.0, word);
                }
                Some(Kind::Float) => {
                    let word = self.b.use_var(now.1);
                    self.b.def_var(before.1, word);
                }
                _ => {}
            }
        }
    }

    /// The function that the call at `ip` reaches, with a place for its
    /// arguments.
    fn prepare(&mut self, frame: &Frame<'h>, ip: usize, receiver: Option<u8>) -> Answer<()> {
        let depth = frame.depth + 1;
        if depth > DEPTH || self.found.calls.len() == CALLS {
            return Err(Refused::Here);
        }
        let holder = |id: u8| &**self.objects[usize::from(id)];
        let caller = Caller {
            function: frame.function,
            running: frame.index == 0,
            this: frame.this.map(holder),
        };
        let reached = self
            .host
            .target(caller, ip, receiver.map(holder))
            .ok_or(Refused::Here)?;
        let callee = self.host.callee(reached.function).ok_or(Refused::Here)?;
        self.found.calls.push(Call {
            caller: frame.index,
            ip: ip as u16,
            receiver,
            this: frame.this,
            keeps_this: reached.keeps_this,
            code: callee.body.instructions.clone(),
        });
        self.functions.push(reached.function);
        self.found.depth = self.found.depth.max(depth);
        let base = self.state.kinds.len();
        // One at least, for the result.
        let end = base + usize::from(callee.body.registers).max(1);
        for _ in self.now.len()..end {
            let pair = (self.b.declare_var(I64), self.b.declare_var(F64));
            self.now.push(pair);
        }
        self.state.kinds.resize(end, Some(Kind::Empty));
        self.state.prepared.push(Prepared {
            function: self.found.calls.len() as u8,
            base,
            sent: 0,
            this: if reached.keeps_this {
                frame.this
            } else {
                receiver
            },
        });
        Ok(())
    }

    fn send(&mut self, value: Known) -> Answer<()> {
        let call = self.state.prepared.last_mut().ok_or(Refused::Here)?;
        let function = self.functions[usize::from(call.function)];
        let takes = self
            .host
            .parameter(function, call.sent)
            .ok_or(Refused::Here)?;
        let cell = call.base + call.sent;
        call.sent += 1;
        let value = self.fit(value, takes)?;
        self.set(cell, value);
        Ok(())
    }

    /// Makes the call that has been prepared last.
    fn call(&mut self, frame: &Frame<'h>, dst: Reg) -> Answer<Next> {
        let call = self.state.prepared.pop().ok_or(Refused::Here)?;
        let function = self.functions[usize::from(call.function)];
        let callee = self.host.callee(function).ok_or(Refused::Here)?;
        if call.sent < callee.required {
            return Err(Refused::Here);
        }
        self.returns.push(None);
        let inner = Frame {
            body: callee.body,
            index: call.function,
            function,
            this: call.this,
            depth: frame.depth + 1,
            base: call.base,
        };
        let walked = self.instructions(&inner, 0, callee.body.instructions.len());
        let after = self.returns.pop().flatten();
        walked.ok_or(Refused::Loop)?;
        let Some(after) = after else {
            return Ok(Next::Nowhere);
        };
        self.enter(after);
        let result = self.get(call.base)?;
        self.state.kinds.truncate(call.base);
        self.state.calls += 1;
        if frame.depth == 0 && self.state.prepared.is_empty() {
            self.state.rewind = None;
        }
        self.write(frame, dst, result);
        Ok(Next::Following)
    }

    /// Leaves a callee. All its returns come together, with the result in its
    /// first register.
    fn leave_callee(&mut self, frame: &Frame<'h>, value: Known) {
        self.state.kinds[frame.base + 1..].fill(Some(Kind::Empty));
        self.set(frame.base, value);
        let mut join = self.returns.pop().flatten();
        match &mut join {
            Some(join) => match self.state.kinds[frame.base] == join.state.kinds[frame.base] {
                true => self.jump_to(join, 0, frame.depth),
                false => self.leave(0),
            },
            None => join = Some(self.join()),
        }
        self.returns.push(join);
    }

    /// Writes what native code changed, and says where it stopped.
    fn finish(mut self, cells: Word, config: Option<TargetFrontendConfig>) -> Option<Loop> {
        let (Some(planned), Some(config)) = (&self.planned, config) else {
            return Some(self.found);
        };
        if planned.objects != self.found.objects
            || planned.fields != self.found.fields
            || !self.goes_round
            || planned.writes != self.found.writes
            || self.found.reads.len() != planned.reads.len()
            || self.found.later != planned.later
        {
            return None;
        }
        self.b.seal_block(self.head);
        for (at, leave) in self.leaves.into_iter().enumerate() {
            self.b.switch_to_block(leave.block);
            self.b.seal_block(leave.block);
            for cell in bits(planned.writes) {
                let kind = leave.exit.kinds[cell].or(self.found.later[cell]);
                let (int, float) = match leave.rewound {
                    true => self.before[cell],
                    false => self.now[cell],
                };
                let variable = match kind {
                    Some(Kind::Bool | Kind::Int) => int,
                    Some(Kind::Float) => float,
                    _ => continue,
                };
                let word = self.b.use_var(variable);
                self.b
                    .ins()
                    .store(MemFlagsData::new(), word, cells, cell as i32 * 8);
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
        Some(self.found)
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
                let value = self.int(value.into());
                self.write(frame, dst, value);
            }
            I::LoadNull { dst } => self.write(frame, dst, Known::bare(Kind::Null)),
            I::LoadBool { dst, value } => {
                let value = self.constant(value);
                self.write(frame, dst, value);
            }
            I::LoadConst { dst, constant }
            | I::AssignConst {
                local: dst,
                constant,
            } => {
                let value = self
                    .host
                    .constant(frame.function, constant)
                    .ok_or(Refused::Here)?;
                let value = self.literal(value)?;
                self.write(frame, dst, value);
            }
            I::Move { dst, src } | I::Assign { local: dst, src } => {
                let value = self.read(frame, src)?;
                self.write(frame, dst, value);
            }
            I::AssignTake { local, src } => {
                let value = self.read(frame, src)?;
                self.write(frame, local, value);
                self.clear(frame, src);
            }
            I::Clear { reg } => self.clear(frame, reg),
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
            } => {
                let own = match self.read(frame, src)?.kind {
                    Kind::Null => TypeMask::NULL,
                    Kind::Bool => TypeMask::BOOL,
                    Kind::Int => TypeMask::INT,
                    Kind::Float => TypeMask::FLOAT,
                    _ => return refused,
                };
                let answer = self.constant(mask.contains(own));
                self.write(frame, dst, answer);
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
                self.write(frame, dst, Known::bare(Kind::Object(this)));
            }
            I::FetchProp {
                dst,
                object,
                path,
                is_this,
                ..
            } => {
                let (cell, _) = self.property(frame, path, Some((object, is_this)))?;
                let value = self.get(cell)?;
                self.write(frame, dst, value);
            }
            I::IssetPath { dst, path } => {
                let (cell, _) = self.property(frame, path, None)?;
                let kind = self.get(cell)?.kind;
                let answer = self.constant(kind != Kind::Null);
                self.write(frame, dst, answer);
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
                let place = self.property(frame, path, None)?;
                let (a, b) = (self.get(place.0)?, self.read(frame, src)?);
                let result = self.binary(op, a, b)?;
                let result = self.store(place, result)?;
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
                let value = self.get(place.0)?;
                let (new, result) = self.step_by_one(value, mode)?;
                self.store(place, new)?;
                self.write(frame, dst, result);
            }
            I::CallMethod { site, dst, .. } => {
                let site = frame.body.method_sites[site.index()];
                let receiver = match site.this {
                    true => frame.this.ok_or(Refused::Here)?,
                    false => match self.read(frame, site.receiver)?.kind {
                        Kind::Object(id) => id,
                        _ => return refused,
                    },
                };
                self.remember(frame, ip);
                self.prepare(frame, ip, Some(receiver))?;
                for argument in &frame.body.site_arguments[site.argument_range()] {
                    let (SiteArgument::Local(register) | SiteArgument::Value(register)) = *argument;
                    let value = self.read(frame, register)?;
                    self.send(value)?;
                }
                return Ok(match self.call(frame, dst)? {
                    Next::Following => {
                        if site.receiver_taken && !site.this {
                            self.clear(frame, site.receiver);
                        }
                        Next::Jump(site.after.index())
                    }
                    next => next,
                });
            }
            I::CallDirect {
                args,
                count,
                dst,
                by_copy,
                ..
            } => {
                self.remember(frame, ip);
                self.prepare(frame, ip, None)?;
                for at in 0..count {
                    let register = Reg(args.0 + at);
                    let value = self.read(frame, register)?;
                    self.send(value)?;
                    if !by_copy {
                        self.clear(frame, register);
                    }
                }
                return self.call(frame, dst);
            }
            I::InitMethodCall { receiver, .. } => {
                let Kind::Object(id) = self.read(frame, receiver)?.kind else {
                    return refused;
                };
                self.remember(frame, ip);
                self.prepare(frame, ip, Some(id))?;
            }
            I::InitStaticCall { .. } => {
                self.remember(frame, ip);
                self.prepare(frame, ip, None)?;
            }
            I::SendValue { src, .. } | I::SendLocal { local: src } => {
                let value = self.read(frame, src)?;
                self.send(value)?;
            }
            I::SendTake { src, .. } => {
                let value = self.read(frame, src)?;
                self.send(value)?;
                self.clear(frame, src);
            }
            I::SendConst { constant } => {
                let value = self
                    .host
                    .constant(frame.function, constant)
                    .ok_or(Refused::Here)?;
                let value = self.literal(value)?;
                self.send(value)?;
            }
            I::SendPath { path } => {
                let (cell, _) = self.property(frame, path, None)?;
                let value = self.get(cell)?;
                self.send(value)?;
            }
            I::Call { dst, .. } => return self.call(frame, dst),
            I::ReceiveDefault { param, passed } => {
                return Ok(match self.get(frame.base + param.index())?.kind {
                    Kind::Empty => Next::Following,
                    _ => Next::Jump(passed.index()),
                });
            }
            I::Return { .. } | I::ReturnNull if frame.depth > 0 => {
                let returns = self
                    .host
                    .callee(frame.function)
                    .ok_or(Refused::Here)?
                    .returns;
                let value = match op {
                    I::Return { src } => {
                        let value = self.read(frame, src)?;
                        match returns {
                            Some(takes) => self.fit(value, takes)?,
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
                return Ok(Next::Return(value));
            }
            _ => return refused,
        }
        Ok(Next::Following)
    }
}
