use phera_bytecode::{BinaryOp, CallResult, FunctionId, Instruction as I, Target};

use super::*;

/// Functions that call each other by number, without objects.
struct Vm {
    functions: Vec<Function>,
    registers: Vec<Option<Value>>,
    /// Which function each number in a call reaches.
    reaches: Vec<u32>,
    frames_left: usize,
}

impl Host for Vm {
    fn running(&self) -> (u32, &Function) {
        (0, &self.functions[0])
    }
    fn may_call(&self, depth: usize) -> bool {
        depth <= self.frames_left
    }
    fn register(&self, register: Reg) -> Option<&Value> {
        self.registers[register.index()].as_ref()
    }
    fn constant(&self, _: u32, _: ConstId) -> Option<&Value> {
        None
    }
    fn object(&self, _: Source) -> Option<&Shared<Object>> {
        None
    }
    fn target(&self, caller: Caller<'_>, ip: usize, _: Option<ClassOf<'_>>) -> Option<Reached> {
        let I::CallDirect { function, .. } =
            self.functions[caller.function as usize].instructions[ip]
        else {
            return None;
        };
        Some(Reached {
            function: self.reaches[function.index()],
            keeps_this: false,
        })
    }
    fn callee(&self, function: u32) -> Option<Callee<'_>> {
        Some(Callee {
            body: &self.functions[function as usize],
            required: 1,
            returns: None,
        })
    }
    fn parameter(&self, _: u32, index: usize) -> Option<TypeMask> {
        (index == 0).then_some(TypeMask::MIXED)
    }
    fn made_by(&self, _: Caller<'_>, _: usize) -> Option<New<'_>> {
        None
    }
    fn is_plain(&self, _: ClassOf<'_>) -> bool {
        false
    }
    fn next_ids(&self, _: &mut [u64]) -> bool {
        false
    }
    fn takes(&self, _: u32, _: Option<usize>, _: ClassOf<'_>, _: Option<ClassOf<'_>>) -> bool {
        false
    }
    fn property(&self, _: u32, _: PathId, _: ClassOf<'_>) -> Option<Property> {
        None
    }
}

fn function(registers: u16, instructions: Vec<I>) -> Function {
    Function {
        registers,
        instructions: instructions.into(),
        ..Function::default()
    }
}

/// `return $v * $by;`
fn times(by: i32) -> Function {
    function(
        2,
        vec![
            I::BinaryInt {
                op: BinaryOp::Multiply,
                dst: Reg(1),
                lhs: Reg(0),
                rhs: by,
            },
            I::Return { src: Reg(1) },
        ],
    )
}

/// `for (; $i < $n; $i++) $sum += f($i) + f($i);` with `$sum`, `$i` and `$n`
/// in the first registers.
fn vm(sum: Value, n: i64) -> Vm {
    let call = |function, args, dst| I::CallDirect {
        function: FunctionId(function),
        args: Reg(args),
        count: 1,
        dst: Reg(dst),
        result: CallResult::Used,
        by_copy: true,
    };
    let add = |src| I::AssignOpTake {
        op: BinaryOp::Add,
        local: Reg(0),
        src: Reg(src),
    };
    let main = function(
        5,
        vec![
            I::Nop,
            call(0, 1, 3),
            add(3),
            call(1, 1, 4),
            add(4),
            I::BinaryInt {
                op: BinaryOp::Add,
                dst: Reg(1),
                lhs: Reg(1),
                rhs: 1,
            },
            I::BinaryBranchIf {
                op: BinaryOp::Less,
                lhs: Reg(1),
                rhs: Reg(2),
                target: Target(1),
            },
            I::Return { src: Reg(0) },
        ],
    );
    Vm {
        functions: vec![main, times(3), times(2)],
        registers: vec![
            Some(sum),
            Some(Value::Int(0)),
            Some(Value::Int(n)),
            None,
            None,
        ],
        reaches: vec![1, 2],
        frames_left: 1,
    }
}

fn store(vm: &mut Vm, left: Left) {
    assert!(left.properties.is_empty() && left.made.is_none());
    for (register, value) in left.registers {
        vm.registers[register.index()] = value;
    }
}

fn int(vm: &Vm, register: usize) -> i64 {
    match vm.registers[register] {
        Some(Value::Int(value)) => value,
        _ => panic!("no integer in r{register}"),
    }
}

/// Each slice stops between two rounds and pays for whole ones, and the slices
/// together give what one run would.
#[test]
fn slices_add_up() {
    let mut vm = vm(Value::Int(0), 100);
    let (found, native) = build(&vm, 1, true, false).unwrap();
    assert_eq!((found.round, found.depth), (3, 1));
    let mut slices = 0;
    loop {
        let left = found.run(&native, &vm, 1, 20).unwrap();
        let (ip, work) = (left.ip, left.work);
        store(&mut vm, left);
        slices += 1;
        if ip == 7 {
            break;
        }
        assert_eq!((ip, work), (1, 20));
        assert!(vm.registers[3].is_none() && vm.registers[4].is_none());
    }
    assert_eq!((int(&vm, 0), int(&vm, 1)), (5 * 99 * 50, 100));
    assert!(slices > 10);
    // A limit below one round is spent without starting it.
    vm.registers[1] = Some(Value::Int(0));
    let left = found.run(&native, &vm, 1, 3).unwrap();
    assert_eq!((left.ip, left.work, left.registers.len()), (1, 3, 0));
}

/// In the fifth round the first call is done and stays done. The second one
/// overflows after it has changed its argument, and is as if it had not begun.
#[test]
fn a_failed_call_is_not_begun() {
    let start = i64::MAX - i64::from(i32::MAX) - 10;
    let mut vm = vm(Value::Int(0), i64::MAX);
    vm.registers[1] = Some(Value::Int(start));
    let step = |op, dst, lhs, rhs| I::BinaryInt {
        op,
        dst: Reg(dst),
        lhs: Reg(lhs),
        rhs,
    };
    let low_bit = step(BinaryOp::BitwiseAnd, 1, 0, 1);
    let end = I::Return { src: Reg(1) };
    vm.functions[1] = function(2, vec![low_bit, end]);
    let grow = |by| step(BinaryOp::Add, 0, 0, by);
    vm.functions[2] = function(2, vec![grow(7), grow(i32::MAX), low_bit, end]);
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let left = found.run(&native, &vm, 1, 1000).unwrap();
    // Three for each complete round, and one for the call that is done.
    assert_eq!((left.ip, left.work), (3, 4 * 3 + 1));
    store(&mut vm, left);
    assert_eq!(int(&vm, 1), start + 4);
    assert!(vm.registers[3].is_none() && vm.registers[4].is_none());
}

/// What was right when the code was made is checked at each entry.
#[test]
fn another_vm_state_is_refused() {
    let mut vm = vm(Value::Int(0), 100);
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let runs = |vm: &Vm| found.run(&native, vm, 1, 1000).is_some();
    assert!(runs(&vm));
    vm.registers[0] = Some(Value::Float(0.5));
    assert!(!runs(&vm));
    vm.registers[0] = Some(Value::Int(0));
    // The same function, and then another one behind the same call.
    vm.reaches[1] = 1;
    assert!(!runs(&vm));
    vm.reaches[1] = 2;
    vm.frames_left = 0;
    assert!(!runs(&vm));
    vm.frames_left = 1;
    // Something that goes when the loop writes the register.
    vm.registers[3] = Some(Value::Array(Default::default()));
    assert!(!runs(&vm));
    vm.registers[3] = None;
    assert!(runs(&vm));
}

/// The code of a callee is not freed while native code is made for it.
#[test]
fn callees_stay_alive() {
    let vm = vm(Value::Float(0.5), 10);
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let left = found.run(&native, &vm, 1, 1000).unwrap();
    assert_eq!(left.ip, 7);
    let address = vm.functions[1].instructions.as_ptr();
    drop(vm);
    let Proof::Call { code, .. } = &found.proofs[0] else {
        panic!("the first thing to prove is the first call");
    };
    assert_eq!(code.as_ptr(), address);
}
