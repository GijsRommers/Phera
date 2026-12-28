//! The interpreter that compiled code falls back to, for the instructions the
//! fixtures use. It runs whole functions, and continues ones a compiled body
//! gave up halfway ([`Start`]).

use std::collections::BTreeMap;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, FetchMode, Function, IncDec, Instruction as I, IterId,
    PathBase, PathId, Reg, Step, SymbolId, Target, TypeMask,
};
use phera_native_gen::aot2::abi::*;

use crate::runtime::{Callee, Machine, Run, Thrown};

/// What a frame does first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Start {
    /// The instruction at `pc`.
    Run,
    /// The call at `pc` was made; the frame inside it answers.
    Await,
    /// Unwinds from `pc`.
    Raise,
    /// The instruction at `pc` has its result and stores it.
    Store(Aot2Val),
}

#[derive(Debug)]
pub struct Pending {
    pub callee: Callee,
    /// The object a method is called on, or that `new` made. Owned.
    receiver: Aot2Val,
    is_new: bool,
    pub args: Vec<Aot2Val>,
}

/// Where `finally` continues.
#[derive(Debug)]
enum After {
    Jump(usize),
    Throw(Aot2Val),
}

#[derive(Debug)]
pub struct Frame {
    function: u32,
    this: u32,
    pub pc: usize,
    /// The registers, then the `foreach` iterators.
    pub regs: Vec<Aot2Val>,
    /// Calls under construction, the innermost last.
    pub calls: Vec<Pending>,
    /// By the register that stands for it.
    finally: BTreeMap<usize, After>,
    pub start: Start,
}

impl Frame {
    pub fn new(f: &Function, function: u32, this: u32, args: Vec<Aot2Val>) -> Self {
        let mut regs = args;
        regs.resize(
            usize::from(f.registers) + usize::from(f.iterators),
            Aot2Val::UNDEF,
        );
        Self {
            function,
            this,
            pc: 0,
            regs,
            calls: Vec::new(),
            finally: BTreeMap::new(),
            start: Start::Run,
        }
    }
}

enum Next {
    Step,
    Jump(Target),
    To(usize),
    Return(Aot2Val),
}

impl Machine<'_> {
    /// Runs frames to their end, innermost first, each one's answer going to
    /// the one behind it.
    pub fn resume(&mut self, frames: Vec<Frame>) -> Aot2Exit {
        for frame in frames.iter().rev() {
            self.stack.push(ShadowFrame {
                func_id: frame.function,
                this_handle: frame.this,
                resume_pc: frame.pc as u32,
                flags: 0,
            });
        }
        let mut answer = None;
        for mut frame in frames {
            let depth = self.stack.len();
            let result = self.run(&mut frame, answer.take());
            assert_eq!(self.stack.len(), depth);
            // The registers go in order, as PHP releases the variables.
            for value in std::mem::take(&mut frame.regs) {
                self.give_up(value);
            }
            assert!(frame.calls.is_empty());
            self.stack.pop();
            answer = Some(result);
        }
        match answer.expect("at least one frame") {
            Ok(value) => Aot2Exit::Return(value),
            Err(Thrown) => Aot2Exit::Exception,
        }
    }

    fn run(&mut self, frame: &mut Frame, mut answer: Option<Run<Aot2Val>>) -> Run<Aot2Val> {
        let f = self.function(frame.function);
        loop {
            self.stack.last_mut().expect("this frame").resume_pc = frame.pc as u32;
            let op = f.instructions[frame.pc];
            let next = match std::mem::replace(&mut frame.start, Start::Run) {
                Start::Run => self.step(frame, f, op),
                Start::Raise => Err(Thrown),
                Start::Store(value) => self.complete(frame, f, op, Ok(value), true),
                Start::Await => {
                    let answer = answer.take().expect("the answer of the frame inside");
                    self.complete(frame, f, op, answer, false)
                }
            };
            match next {
                Ok(Next::Step) => frame.pc += 1,
                Ok(Next::Jump(target)) => frame.pc = target.index(),
                Ok(Next::To(pc)) => frame.pc = pc,
                Ok(Next::Return(value)) => return Ok(value),
                Err(Thrown) => self.unwind(frame, f)?,
            }
        }
    }

    /// Goes to the handler of the pending exception, if this function has one.
    fn unwind(&mut self, frame: &mut Frame, f: &Function) -> Run<()> {
        for call in std::mem::take(&mut frame.calls).into_iter().rev() {
            self.abandon(call);
        }
        let covers = |start: Target, end: Target| (start.index()..end.index()).contains(&frame.pc);
        let Some(handler) = f.handlers.iter().find(|h| covers(h.start, h.end)) else {
            for (_, after) in std::mem::take(&mut frame.finally) {
                if let After::Throw(exception) = after {
                    self.give_up(exception);
                }
            }
            return Err(Thrown);
        };
        for &register in &handler.cleanup {
            self.set(frame, register, Aot2Val::UNDEF);
        }
        let exception = self.exception.take().expect("a pending exception");
        if let Some(catch) = handler.catch {
            self.set(frame, handler.exception, exception);
            frame.pc = catch.index();
        } else {
            let finally = handler.finally.expect("a handler leads somewhere");
            let state = handler.exception.index();
            frame.finally.insert(state, After::Throw(exception));
            frame.pc = finally.index();
        }
        Ok(())
    }

    fn abandon(&mut self, call: Pending) {
        if call.is_new && call.receiver.is_rc() {
            // Its constructor never finished.
            self.heap.finish(call.receiver);
        }
        for arg in call.args {
            self.give_up(arg);
        }
        self.give_up(call.receiver);
    }

    // Registers.

    fn get(&self, frame: &Frame, register: Reg) -> Aot2Val {
        let value = frame.regs[register.index()];
        assert!(
            !value.is_undef(),
            "{} reads {register:?}, which is empty, at {}",
            self.function(frame.function).name,
            frame.pc
        );
        self.heap.within(value)
    }

    fn copy(&mut self, frame: &Frame, register: Reg) -> Aot2Val {
        let value = self.get(frame, register);
        self.own(value)
    }

    fn take(&mut self, frame: &mut Frame, register: Reg) -> Aot2Val {
        let value = self.get(frame, register);
        assert!(!frame.regs[register.index()].is_ref(), "a temporary");
        frame.regs[register.index()] = Aot2Val::UNDEF;
        value
    }

    /// `value` is moved in: into the reference that the variable is, unless
    /// it is one itself, or nothing.
    fn set(&mut self, frame: &mut Frame, register: Reg, value: Aot2Val) {
        let place = &mut frame.regs[register.index()];
        let old = if place.is_ref() && !value.is_ref() && !value.is_undef() {
            self.heap.replace_within(*place, value)
        } else {
            std::mem::replace(place, value)
        };
        self.give_up(old);
    }

    fn take_reference(&mut self, frame: &mut Frame, register: Reg) -> Aot2Val {
        let value = std::mem::replace(&mut frame.regs[register.index()], Aot2Val::UNDEF);
        assert!(value.is_ref());
        value
    }

    /// The reference a variable is, or becomes. Owned.
    fn refer(&mut self, frame: &mut Frame, register: Reg) -> Aot2Val {
        let value = frame.regs[register.index()];
        if !value.is_ref() {
            let value = match value.is_undef() {
                true => Aot2Val::NULL,
                false => value,
            };
            frame.regs[register.index()] = self.heap.reference(value);
        }
        self.own(frame.regs[register.index()])
    }

    // Operators, with PHP's errors.

    fn operate(&mut self, op: BinaryOp, a: Aot2Val, b: Aot2Val) -> Run<Aot2Val> {
        if let Some(value) = self.heap.binary(op, a, b) {
            return Ok(value);
        }
        match op {
            BinaryOp::Modulo => Err(self.raise("DivisionByZeroError", "Modulo by zero")),
            BinaryOp::Divide => Err(self.raise("DivisionByZeroError", "Division by zero")),
            _ => panic!(
                "{op:?} of {} and {} is not modelled",
                self.heap.describe(a),
                self.heap.describe(b)
            ),
        }
    }

    /// Whether `a op b` holds.
    fn holds(&mut self, op: BinaryOp, a: Aot2Val, b: Aot2Val) -> Run<bool> {
        Ok(self.operate(op, a, b)?.is_true())
    }

    pub fn builtin(&mut self, op: u32, value: Aot2Val) -> Option<Aot2Val> {
        match op {
            0 => self.native("strlen", &[value]),
            1 | 2 => self.native("count", &[value]),
            5 => {
                let class = self.heap.class(value)?;
                let name = self.classes[class as usize].name.clone();
                Some(self.heap.text(name.as_bytes()))
            }
            9.. => {
                let wanted = TypeMask((op - 9) as u16);
                Some(Aot2Val::bool(wanted.intersects(self.heap.type_mask(value))))
            }
            _ => None,
        }
    }

    // Paths.

    /// Where a path starts. Owned.
    fn base(&mut self, frame: &Frame, base: PathBase) -> Run<Aot2Val> {
        Ok(match base {
            PathBase::Register(register) => {
                self.own(self.heap.within(frame.regs[register.index()]))
            }
            PathBase::This { .. } => {
                let this = self.this(frame.this);
                self.own(this)
            }
            _ => {
                let key = self.static_place(frame, base);
                let (_, value) = self.static_value(key.0, &key.1)?;
                self.own(value)
            }
        })
    }

    fn static_place(&mut self, frame: &Frame, base: PathBase) -> (u32, String) {
        match base {
            PathBase::StaticProperty { class, name, .. } => {
                let class = self.class_in(self.get(frame, class));
                let name = self.heap.bytes(self.get(frame, name)).expect("a name");
                (class, String::from_utf8_lossy(&name).into_owned())
            }
            PathBase::NamedStaticProperty { class, name, .. } => {
                let class = self.class_of_symbol(frame, class);
                (class, self.unit.names[name.index()].clone())
            }
            _ => panic!("{base:?} is not modelled"),
        }
    }

    /// The class a register holds: its name, or an object of it.
    fn class_in(&self, value: Aot2Val) -> u32 {
        self.heap.class(value).unwrap_or_else(|| {
            let name = self.heap.bytes(value).expect("a class name");
            let name = std::str::from_utf8(&name).expect("UTF-8");
            self.class_named(name).expect("a declared class")
        })
    }

    fn class_of_symbol(&self, frame: &Frame, symbol: SymbolId) -> u32 {
        let name = &self.unit.symbols[symbol.index()].name;
        let scope = self.scopes[frame.function as usize];
        match name.to_ascii_lowercase().as_str() {
            "self" => scope.expect("in a class"),
            "static" => self.called_class(frame.function, frame.this),
            "parent" => {
                let scope = scope.expect("in a class") as usize;
                self.classes[scope].parent.expect("a parent")
            }
            _ => self.class_named(name).expect("a declared class"),
        }
    }

    /// The value at a path. Owned.
    fn fetch(&mut self, frame: &Frame, path: PathId, mode: FetchMode) -> Run<Aot2Val> {
        let f = self.function(frame.function);
        let path = &f.paths[path.index()];
        let quiet = !matches!(mode, FetchMode::Read | FetchMode::Destructure);
        let mut at = self.base(frame, path.base)?;
        for step in &path.steps {
            let found = match *step {
                Step::Index(key) => {
                    let found = self.element(at, self.get(frame, key), mode as u32);
                    let found = found.expect("the fixtures read no missing element");
                    self.own(found)
                }
                Step::Property(name) => {
                    let name = &self.unit.names[name.index()];
                    match self.property(at, name, quiet) {
                        Some(found) => self.own(found),
                        None => {
                            let class = self.heap.class(at).expect("an object");
                            let getter = self.classes[class as usize].methods.get("__get");
                            let getter = getter.unwrap_or_else(|| panic!("no ${name}"));
                            let function = getter.function;
                            let name = self.heap.text(name.as_bytes());
                            self.call(function, at.handle(), vec![name])?
                        }
                    }
                }
                _ => panic!("{step:?} is not modelled"),
            };
            self.give_up(std::mem::replace(&mut at, found));
        }
        Ok(if at.is_undef() && quiet {
            Aot2Val::NULL
        } else {
            at
        })
    }

    /// `<path> = value`, moving the value in.
    fn assign(&mut self, frame: &mut Frame, path: PathId, value: Aot2Val) -> Run<()> {
        let f = self.function(frame.function);
        let path = &f.paths[path.index()];
        self.write(frame, path.base, &path.steps, Some(value))
    }

    /// Writes or, without a value, unsets a place.
    fn write(
        &mut self,
        frame: &mut Frame,
        base: PathBase,
        steps: &[Step],
        value: Option<Aot2Val>,
    ) -> Run<()> {
        match base {
            PathBase::Register(register) if steps.is_empty() && value.is_none() => {
                self.set(frame, register, Aot2Val::UNDEF);
            }
            PathBase::Register(register) if frame.regs[register.index()].is_ref() => {
                let reference = frame.regs[register.index()];
                let old = self.heap.replace_within(reference, Aot2Val::NULL);
                let new = self.write_steps(frame, old, steps, value);
                self.heap.replace_within(reference, new);
            }
            PathBase::Register(register) => {
                let old = std::mem::replace(&mut frame.regs[register.index()], Aot2Val::UNDEF);
                let new = self.write_steps(frame, old, steps, value);
                frame.regs[register.index()] = new;
            }
            PathBase::This { .. } => {
                let this = self.this(frame.this);
                let this = self.own(this);
                let this = self.write_steps(frame, this, steps, value);
                self.give_up(this);
            }
            _ => {
                let place = self.static_place(frame, base);
                let (key, old) = self.static_value(place.0, &place.1)?;
                let old = self.own(old);
                self.set_static(key.clone(), Aot2Val::NULL);
                let new = self.write_steps(frame, old, steps, value);
                self.set_static(key, new);
            }
        }
        Ok(())
    }

    fn write_steps(
        &mut self,
        frame: &Frame,
        at: Aot2Val,
        steps: &[Step],
        value: Option<Aot2Val>,
    ) -> Aot2Val {
        if let [Step::Property(name), rest @ ..] = steps {
            let class = self.heap.class(at).expect("an object");
            let name = &self.unit.names[name.index()];
            let class = &self.classes[class as usize];
            let slot = class.slot(name).unwrap_or_else(|| panic!("no ${name}"));
            let ty = class.slots[slot].ty;
            let old = self.heap.slots(at)[slot];
            if rest.is_empty() {
                let value = value.map_or(Aot2Val::UNDEF, |value| self.coerce(value, ty, 0, None));
                self.set_slot(at, slot, value);
            } else {
                self.heap.slots_mut(at)[slot] = Aot2Val::NULL;
                let new = self.write_steps(frame, old, rest, value);
                self.heap.slots_mut(at)[slot] = new;
            }
            return at;
        }
        let keys: Vec<Aot2Val> = steps
            .iter()
            .map(|step| match *step {
                Step::Index(register) => self.get(frame, register),
                Step::Append => Aot2Val::UNDEF,
                _ => panic!("a property of an array element is not modelled"),
            })
            .collect();
        match value {
            Some(value) => self.store(at, &keys, value),
            None => self.remove(at, &keys),
        }
    }

    // Calls.

    /// The lookup that `init` does, with its receiver and arguments moved in.
    /// An object that `new` made before is the receiver.
    pub fn prepare(
        &mut self,
        frame: &Frame,
        init: I,
        receiver: Aot2Val,
        args: Vec<Aot2Val>,
    ) -> Pending {
        let callee = match init {
            I::InitCall { function } => self.find_function(function.index() as u32),
            // The call was made already and the receiver moved into it.
            I::InitMethodCall { .. } | I::New { .. } if receiver.is_undef() => {
                Some(Callee::Nothing)
            }
            I::InitMethodCall { method, .. } => {
                self.find_method(receiver, &self.unit.names[method.index()])
            }
            I::InitStaticCall { class, method, .. } => {
                let word = self.unit.symbols[class.index()].name.to_ascii_lowercase();
                let forwards = matches!(word.as_str(), "self" | "parent" | "static");
                let class = self.class_of_symbol(frame, class);
                let called = if forwards && frame.this != NO_THIS {
                    self.called_class(frame.function, frame.this)
                } else {
                    class
                };
                let name = &self.unit.symbols[method.index()].name;
                self.find_static(class, name, called, frame.this)
            }
            I::New { .. } => {
                let found = self.find_method(receiver, "__construct");
                let constructor = found.filter(|found| !matches!(found, Callee::Magic { .. }));
                Some(constructor.unwrap_or(Callee::Nothing))
            }
            _ => panic!("{init:?} starts no call"),
        };
        Pending {
            callee: callee.unwrap_or_else(|| panic!("{init:?} finds nothing")),
            receiver,
            is_new: matches!(init, I::New { .. }),
            args,
        }
    }

    fn make_call(&mut self, frame: &mut Frame, f: &Function, op: I) -> Run<Next> {
        let call = frame.calls.last_mut().expect("a call was started");
        let args = std::mem::take(&mut call.args);
        let (callee, mut receiver) = (call.callee.clone(), call.receiver);
        if matches!(callee, Callee::Throwable(_)) && receiver.is_undef() {
            receiver = self.this(frame.this);
        }
        let answer = match self.invoke(&callee, receiver, args, false) {
            Aot2Exit::Return(value) => Ok(value),
            Aot2Exit::Exception => Err(Thrown),
            Aot2Exit::Deopt { .. } => panic!("the interpreter's calls do not suspend"),
        };
        self.complete(frame, f, op, answer, false)
    }

    /// Finishes the instruction at `pc` with what its call answered. `ready`:
    /// a compiled body already replaced the null of a constructor by the
    /// object, and gave up what it could.
    fn complete(
        &mut self,
        frame: &mut Frame,
        f: &Function,
        op: I,
        answer: Run<Aot2Val>,
        ready: bool,
    ) -> Run<Next> {
        let (dst, result, next) = match op {
            I::Call { dst, result } => {
                let call = frame.calls.pop().expect("a call was started");
                for arg in call.args {
                    self.give_up(arg);
                }
                let answer = match answer {
                    Err(Thrown) => {
                        if call.is_new {
                            self.heap.finish(call.receiver);
                        }
                        self.give_up(call.receiver);
                        return Err(Thrown);
                    }
                    Ok(_) if call.is_new && !ready => call.receiver,
                    Ok(value) => {
                        self.give_up(call.receiver);
                        value
                    }
                };
                return Ok(self.store_result(frame, dst, result, answer, Next::Step));
            }
            I::CallMethod { site, dst, result } => {
                let site = f.method_sites[site.index()];
                if site.receiver_taken {
                    self.set(frame, site.receiver, Aot2Val::UNDEF);
                }
                (dst, result, Next::Jump(site.after))
            }
            I::CallDirect {
                dst,
                result,
                args,
                count,
                by_copy,
                ..
            } => {
                if !by_copy {
                    for register in args.0..args.0 + count {
                        self.set(frame, Reg(register), Aot2Val::UNDEF);
                    }
                }
                (dst, result, Next::Step)
            }
            I::CallNativeDirect { dst, result, .. } => (dst, result, Next::Step),
            I::IterNext { value, .. } => {
                let element = answer?;
                self.set(frame, value, element);
                return Ok(Next::Step);
            }
            I::IterNextKeyed {
                iter, key, value, ..
            } => {
                let element = answer?;
                let at = self.heap.current_key(frame.regs[iterator(f, iter).index()]);
                self.set(frame, value, element);
                self.set(frame, key, at);
                return Ok(Next::Step);
            }
            _ => panic!("{op:?} has no result to wait for"),
        };
        let answer = answer?;
        Ok(self.store_result(frame, dst, result, answer, next))
    }

    fn store_result(
        &mut self,
        frame: &mut Frame,
        dst: Reg,
        result: CallResult,
        value: Aot2Val,
        next: Next,
    ) -> Next {
        if result == CallResult::Used {
            self.set(frame, dst, value);
        } else {
            self.give_up(value);
        }
        next
    }

    /// Whether the callee takes the next argument by reference.
    fn refers(&self, frame: &Frame) -> bool {
        let call = frame.calls.last().expect("a call was started");
        self.references_of(&call.callee) >> call.args.len() & 1 != 0
    }

    fn send(&mut self, frame: &mut Frame, value: Aot2Val) {
        frame
            .calls
            .last_mut()
            .expect("a call was started")
            .args
            .push(value);
    }

    fn jump_if(condition: bool, target: Target) -> Next {
        if condition {
            Next::Jump(target)
        } else {
            Next::Step
        }
    }

    fn step(&mut self, frame: &mut Frame, f: &Function, op: I) -> Run<Next> {
        match op {
            I::Nop | I::DeclareClass { .. } | I::GuardBuiltin { .. } => {}
            // The general sequence behind it makes the call.
            I::CallMethod { .. } => {}
            I::LoadInt { dst, value } => self.set(frame, dst, Aot2Val::small(value)),
            I::LoadNull { dst } => self.set(frame, dst, Aot2Val::NULL),
            I::LoadBool { dst, value } => self.set(frame, dst, Aot2Val::bool(value)),
            I::LoadConst { dst, constant }
            | I::AssignConst {
                local: dst,
                constant,
            } => {
                let value = self.literal(constant.index());
                self.set(frame, dst, value);
            }
            I::Move { dst, src } | I::Assign { local: dst, src } => {
                let value = self.copy(frame, src);
                self.set(frame, dst, value);
            }
            I::AssignTake { local, src } => {
                let value = self.take(frame, src);
                self.set(frame, local, value);
            }
            I::Clear { reg } | I::UnsetLocal { local: reg } => self.set(frame, reg, Aot2Val::UNDEF),
            I::ClearSet { registers } => {
                for register in registers.iter() {
                    self.set(frame, register, Aot2Val::UNDEF);
                }
            }
            I::AppendLocal { local, src } => {
                let value = self.copy(frame, src);
                self.write(
                    frame,
                    PathBase::Register(local),
                    &[Step::Append],
                    Some(value),
                )?;
            }
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                let number = match op {
                    BuiltinUnary::Strlen => 0,
                    BuiltinUnary::Count | BuiltinUnary::Sizeof => 1,
                    BuiltinUnary::GetClass => 5,
                    BuiltinUnary::TypeCheck(mask) => 9 + u32::from(mask.0),
                    _ => panic!("{op:?} is not modelled"),
                };
                let value = self.get(frame, src);
                let value = self.builtin(number, value).expect("the right type");
                self.set(frame, dst, value);
            }
            I::Unary { op, dst, src } => {
                let value = self.get(frame, src);
                let value = self.heap.unary(op, value).expect("a plain operand");
                self.set(frame, dst, value);
            }
            I::Cast { to, dst, src } => {
                let value = self.get(frame, src);
                let value = self.heap.cast(to, value).expect("a plain operand");
                self.set(frame, dst, value);
            }
            I::Binary { op, dst, lhs, rhs } => {
                let value = self.operate(op, self.get(frame, lhs), self.get(frame, rhs))?;
                self.set(frame, dst, value);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let value = self.operate(op, self.get(frame, lhs), Aot2Val::small(rhs))?;
                self.set(frame, dst, value);
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                let holds = self.holds(op, self.get(frame, lhs), self.get(frame, rhs))?;
                return Ok(Self::jump_if(!holds, target));
            }
            I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let holds = self.holds(op, self.get(frame, lhs), self.get(frame, rhs))?;
                return Ok(Self::jump_if(holds, target));
            }
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                let holds = self.holds(op, self.get(frame, lhs), Aot2Val::small(rhs))?;
                return Ok(Self::jump_if(!holds, target));
            }
            I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let holds = self.holds(op, self.get(frame, lhs), Aot2Val::small(rhs))?;
                return Ok(Self::jump_if(holds, target));
            }
            I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                let value = self.operate(op, self.get(frame, local), self.get(frame, src))?;
                self.set(frame, local, value);
                if matches!(f.instructions[frame.pc], I::AssignOpTake { .. }) {
                    self.set(frame, src, Aot2Val::UNDEF);
                }
            }
            I::IncDecLocal { mode, dst, local } => {
                let old = self.copy(frame, local);
                let (new, answer) = self.step_number(mode, old)?;
                self.set(frame, local, new);
                self.set(frame, dst, answer);
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                let delta = Aot2Val::small(delta.into());
                let value = self.operate(BinaryOp::Add, self.get(frame, local), delta)?;
                self.set(frame, local, value);
                return Ok(Next::Jump(target));
            }
            I::Jump { target } => return Ok(Next::Jump(target)),
            I::JumpIf { condition, target } => {
                let truthy = self.heap.truthy(self.get(frame, condition));
                return Ok(Self::jump_if(truthy, target));
            }
            I::JumpIfNot { condition, target } => {
                let truthy = self.heap.truthy(self.get(frame, condition));
                return Ok(Self::jump_if(!truthy, target));
            }
            I::JumpIfNull { value, target, .. } => {
                return Ok(Self::jump_if(
                    self.heap.within(frame.regs[value.index()]).is_unset(),
                    target,
                ));
            }
            I::JumpIfNotNull { value, target, .. } => {
                return Ok(Self::jump_if(
                    !self.heap.within(frame.regs[value.index()]).is_unset(),
                    target,
                ));
            }
            I::Fetch { dst, path, mode }
            | I::FetchProp {
                dst, path, mode, ..
            }
            | I::FetchIndex {
                dst, path, mode, ..
            } => {
                let value = self.fetch(frame, path, mode)?;
                self.set(frame, dst, value);
            }
            I::IssetPath { dst, path } => {
                let value = self.fetch(frame, path, FetchMode::Isset)?;
                let found = Aot2Val::bool(!value.is_null());
                self.give_up(value);
                self.set(frame, dst, found);
            }
            I::IssetLocal { dst, local } => {
                let found = !self.heap.within(frame.regs[local.index()]).is_unset();
                self.set(frame, dst, Aot2Val::bool(found));
            }
            I::AssignPath { path, src } | I::AssignProp { path, src, .. } => {
                let value = self.copy(frame, src);
                self.assign(frame, path, value)?;
            }
            I::AssignPathFromLocal { path, src, dst } => {
                let value = self.copy(frame, src);
                let answer = self.own(value);
                self.assign(frame, path, value)?;
                self.set(frame, dst, answer);
            }
            I::AssignOpPath { op, dst, path, src } => {
                let old = self.fetch(frame, path, FetchMode::Read)?;
                let value = self.operate(op, old, self.get(frame, src));
                self.give_up(old);
                let value = value?;
                let answer = self.own(value);
                self.assign(frame, path, value)?;
                self.set(frame, dst, answer);
            }
            I::IncDecPath { mode, dst, path }
            | I::IncDecProp {
                mode, dst, path, ..
            } => {
                let old = self.fetch(frame, path, FetchMode::Read)?;
                let (new, answer) = self.step_number(mode, old)?;
                self.assign(frame, path, new)?;
                self.set(frame, dst, answer);
            }
            I::UnsetPath { path } => {
                let path = &f.paths[path.index()];
                self.write(frame, path.base, &path.steps, None)?;
            }
            I::FetchThis { dst } => {
                let this = self.this(frame.this);
                let this = self.own(this);
                self.set(frame, dst, this);
            }
            I::NewArray { dst, .. } => self.set(frame, dst, Aot2Val::EMPTY_ARR),
            I::ArrayPush { array, src } => {
                let value = self.copy(frame, src);
                self.write(
                    frame,
                    PathBase::Register(array),
                    &[Step::Append],
                    Some(value),
                )?;
            }
            I::ArraySet { array, key, src } => {
                let value = self.copy(frame, src);
                let step = [Step::Index(key)];
                self.write(frame, PathBase::Register(array), &step, Some(value))?;
            }
            I::ArrayFill {
                array,
                src,
                position,
            } => {
                let value = self.copy(frame, src);
                let literal = self.heap.separate(frame.regs[array.index()]);
                self.heap.table_mut(literal).entries[usize::from(position)].1 = value;
                frame.regs[array.index()] = literal;
            }
            I::IterStart { iter, src, .. } => {
                let array = self.copy(frame, src);
                assert!(array.is_array(), "the fixtures iterate over arrays");
                let state = self.heap.iterator(array);
                self.set(frame, iterator(f, iter), state);
            }
            I::IterNext { iter, end, .. } | I::IterNextKeyed { iter, end, .. } => {
                return match self.heap.advance(frame.regs[iterator(f, iter).index()]) {
                    Some(element) => self.complete(frame, f, op, Ok(element), true),
                    None => Ok(Next::Jump(end)),
                };
            }
            I::IterEnd { iter } => self.set(frame, iterator(f, iter), Aot2Val::UNDEF),
            I::FetchClassName { dst, class } => {
                let class = self.class_of_symbol(frame, class) as usize;
                let name = self.classes[class].name.clone();
                let name = self.heap.text(name.as_bytes());
                self.set(frame, dst, name);
            }
            I::FetchNamedClassConstant { dst, class, name } => {
                let class = self.class_of_symbol(frame, class);
                self.class_constant_into(frame, dst, class, name.index())?;
            }
            I::FetchClassConstant { dst, class, name } => {
                let class = self.class_in(self.get(frame, class));
                self.class_constant_into(frame, dst, class, name.index())?;
            }
            I::InstanceOf { dst, src, class } => {
                let name = &self.unit.symbols[class.index()].name;
                let answer = self.is_a(self.get(frame, src), name);
                self.set(frame, dst, Aot2Val::bool(answer));
            }
            I::InstanceOfBranch { src, class, target }
            | I::InstanceOfBranchIf { src, class, target } => {
                let name = &self.unit.symbols[class.index()].name;
                let answer = self.is_a(self.get(frame, src), name);
                let when = matches!(op, I::InstanceOfBranchIf { .. });
                return Ok(Self::jump_if(answer == when, target));
            }
            I::InitCall { .. } | I::InitStaticCall { .. } => {
                let call = self.prepare(frame, op, Aot2Val::UNDEF, Vec::new());
                frame.calls.push(call);
            }
            I::InitMethodCall { receiver, .. } => {
                let receiver = self.copy(frame, receiver);
                let call = self.prepare(frame, op, receiver, Vec::new());
                frame.calls.push(call);
            }
            I::New { class } => {
                let class = self.class_of_symbol(frame, class);
                let object = self.allocate(class)?;
                let call = self.prepare(frame, op, object, Vec::new());
                frame.calls.push(call);
            }
            I::SendLocal { local } if self.refers(frame) => {
                let value = self.refer(frame, local);
                self.send(frame, value);
            }
            I::SendValue { src, .. } | I::SendLocal { local: src } => {
                let value = self.copy(frame, src);
                self.send(frame, value);
            }
            I::SendTake { src, .. } => {
                let value = self.take(frame, src);
                self.send(frame, value);
            }
            I::SendConst { constant } => {
                let value = self.literal(constant.index());
                self.send(frame, value);
            }
            I::SendPath { path } => {
                let value = self.fetch(frame, path, FetchMode::Read)?;
                self.send(frame, value);
            }
            I::Call { .. } => return self.make_call(frame, f, op),
            I::CallDirect {
                function,
                args,
                count,
                by_copy,
                ..
            } => {
                let mut given = Vec::new();
                for register in (args.0..args.0 + count).map(Reg) {
                    given.push(if by_copy {
                        self.copy(frame, register)
                    } else {
                        self.take(frame, register)
                    });
                }
                let answer = self.call(function.index() as u32 + 1, NO_THIS, given);
                return self.complete(frame, f, op, answer, false);
            }
            I::MakeReference { dst, path } => {
                let path = &f.paths[path.index()];
                let (PathBase::Register(local), []) = (path.base, path.steps.as_slice()) else {
                    panic!("only variables are passed by reference here");
                };
                let reference = self.refer(frame, local);
                self.set(frame, dst, reference);
            }
            I::BindReference { path, src } => {
                let path = &f.paths[path.index()];
                let (PathBase::Register(local), []) = (path.base, path.steps.as_slice()) else {
                    panic!("only variables are bound here");
                };
                let reference = self.take_reference(frame, src);
                self.set(frame, local, reference);
            }
            I::CallNativeDirect {
                function,
                args,
                count,
                ..
            } => {
                let callee = self.find_function(function.index() as u32);
                let Some(Callee::Native(name)) = callee else {
                    panic!("{callee:?} is not built in");
                };
                let answer = if name == "preg_match" {
                    let local = Reg(args.0 + 2);
                    assert!(frame.regs[local.index()].is_ref());
                    let pattern = self.get(frame, args);
                    let subject = self.get(frame, Reg(args.0 + 1));
                    let (answer, matches) = self.preg_match(pattern, subject);
                    self.set(frame, local, matches);
                    answer
                } else {
                    let window: Vec<_> = (args.0..args.0 + count)
                        .map(|r| self.get(frame, Reg(r)))
                        .collect();
                    let answer = self.native(&name, &window);
                    answer.unwrap_or_else(|| panic!("{name} is not modelled for this"))
                };
                for register in args.0..args.0 + count {
                    self.set(frame, Reg(register), Aot2Val::UNDEF);
                }
                return self.complete(frame, f, op, Ok(answer), true);
            }
            I::ReceiveDefault { param, passed } => {
                return Ok(Self::jump_if(!frame.regs[param.index()].is_undef(), passed));
            }
            I::Return { src } => {
                let value = self.copy(frame, src);
                return Ok(Next::Return(self.returned(frame, f, value)));
            }
            I::CheckReturn { source } => {
                let value = self.take(frame, source);
                let value = self.returned(frame, f, value);
                self.set(frame, source, value);
            }
            I::ReturnChecked { source } => return Ok(Next::Return(self.take(frame, source))),
            I::ReturnNull => return Ok(Next::Return(Aot2Val::NULL)),
            I::Throw { source } => {
                let exception = self.copy(frame, source);
                assert!(self.is_a(exception, "Throwable"));
                assert!(self.exception.replace(exception).is_none());
                return Err(Thrown);
            }
            I::FinallyCall { state, target, .. } => {
                frame
                    .finally
                    .insert(state.index(), After::Jump(frame.pc + 1));
                return Ok(Next::Jump(target));
            }
            I::FinallyReturn { state } => {
                return match frame.finally.remove(&state.index()) {
                    Some(After::Jump(pc)) => Ok(Next::To(pc)),
                    Some(After::Throw(exception)) => {
                        self.exception = Some(exception);
                        Err(Thrown)
                    }
                    None => panic!("`finally` was not entered here"),
                };
            }
            I::Echo { src } => {
                let text = self.heap.to_text(self.get(frame, src)).expect("a scalar");
                self.output.extend(text);
            }
            _ => panic!("{op:?} is not modelled"),
        }
        Ok(Next::Step)
    }

    /// The value as the declared return type takes it.
    fn returned(&mut self, frame: &Frame, f: &Function, value: Aot2Val) -> Aot2Val {
        let called = self.scopes[frame.function as usize]
            .filter(|_| frame.this != NO_THIS)
            .map(|_| self.called_class(frame.function, frame.this));
        self.coerce(value, f.return_type, frame.function, called)
    }

    fn class_constant_into(
        &mut self,
        frame: &mut Frame,
        dst: Reg,
        class: u32,
        name: usize,
    ) -> Run<()> {
        let unit = self.unit;
        let value = self.class_constant_value(class, &unit.names[name])?;
        let value = self.own(value);
        self.set(frame, dst, value);
        Ok(())
    }

    /// `++` and `--`: the new value, and the value of the expression.
    fn step_number(&mut self, mode: IncDec, old: Aot2Val) -> Run<(Aot2Val, Aot2Val)> {
        let (delta, before) = match mode {
            IncDec::PreIncrement => (1, false),
            IncDec::PreDecrement => (-1, false),
            IncDec::PostIncrement => (1, true),
            IncDec::PostDecrement => (-1, true),
        };
        let new = self.operate(BinaryOp::Add, old, Aot2Val::small(delta))?;
        if before {
            return Ok((new, old));
        }
        self.give_up(old);
        Ok((new, self.own(new)))
    }
}

/// Where a frame keeps a `foreach` iterator, see `Frame::regs`.
fn iterator(f: &Function, iter: IterId) -> Reg {
    Reg(f.registers + iter.index() as u16)
}
