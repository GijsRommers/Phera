use phera_bytecode::{
    BinaryOp, CallResult, FunctionId, Instruction as I, MethodSite, MethodSiteId, NameId, SymbolId,
    Target,
};

use super::*;

/// Functions that call each other by number, without objects.
struct Vm {
    functions: Vec<Function>,
    registers: Vec<Option<Value>>,
    /// Which function each number in a call reaches.
    reaches: Vec<u32>,
    frames_left: usize,
    /// What a function called in a namespace turned out to be.
    built_in: bool,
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
    fn can_mutate_arrays(&self) -> bool {
        true
    }
    fn take_array(&mut self, register: Reg) -> Option<Shared<PhpArray>> {
        let slot = self.registers.get_mut(register.index())?;
        if let Some(Value::Array(array)) = slot {
            return Some(std::mem::replace(array, PhpArray::empty_rc()));
        }
        None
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
    fn has_loop_kernel(&self, _: usize) -> bool {
        false
    }
    fn means_builtin(&self, _: u32, _: usize) -> bool {
        self.built_in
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
        built_in: true,
    }
}

/// `if ($i & 1) $sum += f($i);` and the same call after it: the temporary of
/// the condition is empty after the first call and holds the bit without it.
#[test]
fn ways_that_differ_in_a_dead_temporary_come_together() {
    let mut vm = vm(Value::Int(0), 100);
    let mut code = vm.functions[0].instructions.to_vec();
    let odd = I::BinaryInt {
        op: BinaryOp::BitwiseAnd,
        dst: Reg(3),
        lhs: Reg(1),
        rhs: 1,
    };
    let unless = I::BinaryIntBranch {
        op: BinaryOp::Identical,
        lhs: Reg(3),
        rhs: 1,
        target: Target(5),
    };
    code.splice(1..1, [odd, unless]);
    vm.functions[0].instructions = code.into();
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let left = found.run(&native, &mut vm, 1, 10_000).unwrap();
    assert_eq!(left.ip, 9);
    store(&mut vm, left);
    assert_eq!((int(&vm, 0), int(&vm, 1)), (3 * 50 * 50 + 2 * 99 * 50, 100));
}

#[test]
fn a_temporary_is_read_on_any_way_or_on_none() {
    let take = |src| I::AssignTake {
        local: Reg(0),
        src: Reg(src),
    };
    let jump = |target| I::JumpIf {
        condition: Reg(0),
        target: Target(target),
    };
    let load = |dst| I::LoadInt {
        dst: Reg(dst),
        value: 1,
    };
    let after = |code: Vec<I>| super::temporaries::read_later(&function(4, code), Reg(2), 0);
    let end = I::ReturnNull;
    assert!(!after(vec![take(1), end]));
    assert!(after(vec![take(1), take(2), end]));
    assert!(!after(vec![load(2), take(2), end]));
    // Either way out of the jump, and round and round.
    assert!(after(vec![jump(3), load(2), I::Nop, take(2), end]));
    assert!(after(vec![jump(2), take(2), load(2), end]));
    assert!(!after(vec![jump(3), load(2), take(2), jump(0), end]));
    // Past the end, or too far to look.
    assert!(after(vec![I::Nop]));
    let mut long = vec![I::Nop; 1000];
    long.push(end);
    assert!(after(long));

    // A method call in one instruction, before the same one in several.
    let call = I::CallMethod {
        site: MethodSiteId(0),
        dst: Reg(3),
        result: CallResult::Used,
    };
    let send = I::SendTake {
        src: Reg(2),
        of_call: false,
    };
    for (code, read) in [
        (vec![call, send, end, end], true),
        (vec![call, end, end, take(2), end], true),
        (vec![call, end, take(2), end], false),
    ] {
        let mut body = function(4, code);
        body.method_sites = vec![MethodSite {
            receiver: Reg(0),
            method: NameId(0),
            first_argument: 0,
            arguments: 0,
            after: Target(3),
            receiver_taken: false,
            this: false,
        }];
        assert_eq!(super::temporaries::read_later(&body, Reg(2), 0), read);
    }

    // What a `try` covers can go to its handler before it writes.
    let mut body = function(4, vec![load(2), end, take(2), end]);
    assert!(!super::temporaries::read_later(&body, Reg(2), 0));
    body.handlers = vec![phera_bytecode::Handler {
        start: Target(0),
        end: Target(1),
        catch: Some(Target(2)),
        finally: None,
        exception: Reg(3),
        cleanup: Vec::new(),
    }];
    assert!(super::temporaries::read_later(&body, Reg(2), 0));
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
        let left = found.run(&native, &mut vm, 1, 20).unwrap();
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
    let left = found.run(&native, &mut vm, 1, 3).unwrap();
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
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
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
    let runs = |vm: &mut Vm| found.run(&native, vm, 1, 1000).is_some();
    assert!(runs(&mut vm));
    vm.registers[0] = Some(Value::Float(0.5));
    assert!(!runs(&mut vm));
    vm.registers[0] = Some(Value::Int(0));
    // The same function, and then another one behind the same call.
    vm.reaches[1] = 1;
    assert!(!runs(&mut vm));
    vm.reaches[1] = 2;
    vm.frames_left = 0;
    assert!(!runs(&mut vm));
    vm.frames_left = 1;
    // Something that goes when the loop writes the register.
    vm.registers[3] = Some(Value::Array(Default::default()));
    assert!(!runs(&mut vm));
    vm.registers[3] = None;
    assert!(runs(&mut vm));
}

/// The code of a callee is not freed while native code is made for it.
#[test]
fn callees_stay_alive() {
    let mut vm = vm(Value::Float(0.5), 10);
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
    assert_eq!(left.ip, 7);
    let address = vm.functions[1].instructions.as_ptr();
    drop(vm);
    let Proof::Call { code, .. } = &found.proofs[0] else {
        panic!("the first thing to prove is the first call");
    };
    assert_eq!(code.as_ptr(), address);
}

/// A loop that only calculates goes native without any call. One with a loop in
/// it does not, and the loop inside it does.
#[test]
fn a_loop_without_calls_is_taken_too() {
    let add = |dst, lhs, rhs| I::BinaryInt {
        op: BinaryOp::Add,
        dst: Reg(dst),
        lhs: Reg(lhs),
        rhs,
    };
    let below = |rhs, target| I::BinaryBranchIf {
        op: BinaryOp::Less,
        lhs: Reg(1),
        rhs: Reg(rhs),
        target: Target(target),
    };
    let sum = I::AssignOp {
        op: BinaryOp::Add,
        local: Reg(0),
        src: Reg(1),
    };
    let end = I::Return { src: Reg(0) };
    let mut vm = vm(Value::Int(0), 100);
    vm.functions[0] = function(5, vec![I::Nop, sum, add(1, 1, 1), below(2, 1), end]);
    assert!(may_take(&vm.functions[0], 1));
    let (found, native) = build(&vm, 1, true, false).unwrap();
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
    assert_eq!((left.ip, left.work), (4, 99));
    store(&mut vm, left);
    assert_eq!((int(&vm, 0), int(&vm, 1)), (99 * 50, 100));

    let code = vec![I::Nop, sum, add(1, 1, 1), below(2, 2), below(2, 1), end];
    let nested = function(5, code);
    assert!(!may_take(&nested, 1) && may_take(&nested, 2));
    let calls = self::vm(Value::Int(0), 100);
    assert!(may_take(&calls.functions[0], 1));
}

/// A request can define the function that the one before it did not have.
#[test]
fn a_function_in_a_namespace_has_to_mean_the_same_at_each_entry() {
    let mut vm = vm(Value::Int(0), 100);
    let mut code = vm.functions[0].instructions.to_vec();
    let guard = I::GuardBuiltin {
        function: SymbolId(0),
        call: Target(2),
    };
    code.splice(1..1, [guard]);
    vm.functions[0].instructions = code.into();
    vm.built_in = false;
    assert!(build(&vm, 1, true, false).is_none());
    vm.built_in = true;
    let (found, native) = build(&vm, 1, true, false).unwrap();
    assert!(found.run(&native, &mut vm, 1, 1000).is_some());
    vm.built_in = false;
    assert!(found.run(&native, &mut vm, 1, 1000).is_none());
}

#[test]
fn packed_array_reads_and_writes_keep_cow_intact() {
    use phera_bytecode::{FetchMode, Path, PathBase, Step};
    use phera_value::PhpArray;

    let mut arr_a = PhpArray::new();
    let mut arr_b = PhpArray::new();
    for i in 0..20i64 {
        let _ = arr_a.push(Value::Int(i * 10));
        let _ = arr_b.push(Value::Int(i));
    }
    let shared_a: Shared<PhpArray> = Shared::new(arr_a);
    let snap_a = shared_a.clone();
    assert_eq!(Shared::strong_count(&shared_a), 2);

    // Loop: for (; $i < $n; $i++) { $a[$i] = $b[$i] + 1; }
    // r0 = $a, r1 = $b, r2 = $i, r3 = $n, r4 = tmp_val, r5 = tmp_sum
    let mut main = function(
        6,
        vec![
            I::Nop,
            I::FetchIndex {
                dst: Reg(4),
                base: Reg(1),
                index: Reg(2),
                path: PathId(0),
                mode: FetchMode::Read,
            },
            I::BinaryInt {
                op: BinaryOp::Add,
                dst: Reg(5),
                lhs: Reg(4),
                rhs: 1,
            },
            I::AssignPath {
                path: PathId(1),
                src: Reg(5),
            },
            I::Clear { reg: Reg(4) },
            I::Clear { reg: Reg(5) },
            I::BinaryInt {
                op: BinaryOp::Add,
                dst: Reg(2),
                lhs: Reg(2),
                rhs: 1,
            },
            I::BinaryBranchIf {
                op: BinaryOp::Less,
                lhs: Reg(2),
                rhs: Reg(3),
                target: Target(1),
            },
            I::Return { src: Reg(2) },
        ],
    );
    main.locals = vec![NameId(0), NameId(1), NameId(2), NameId(3)];
    main.paths = vec![
        Path {
            base: PathBase::Register(Reg(1)),
            steps: vec![Step::Index(Reg(2))],
        },
        Path {
            base: PathBase::Register(Reg(0)),
            steps: vec![Step::Index(Reg(2))],
        },
    ];

    let mut vm = Vm {
        functions: vec![main],
        registers: vec![
            Some(Value::Array(shared_a)),
            Some(Value::Array(Shared::new(arr_b))),
            Some(Value::Int(0)),
            Some(Value::Int(20)),
            None,
            None,
        ],
        reaches: vec![],
        frames_left: 1,
        built_in: true,
    };
    let (found, native) = build(&vm, 1, true, false).unwrap();
    assert!(may_take(&vm.functions[0], 1));
    assert!(found.mutates_arrays());
    // Exhaust a slice, then finish without separating the destination again.
    let left = found.run(&native, &mut vm, 1, 6).unwrap();
    assert_eq!((left.ip, left.work), (1, 6));
    store(&mut vm, left);
    let Some(Value::Array(part)) = &vm.registers[0] else {
        panic!()
    };
    assert!(!Shared::ptr_eq(part, &snap_a));
    let address = Shared::as_ptr(part);
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
    assert_eq!(left.ip, 8);
    store(&mut vm, left);
    assert_eq!(int(&vm, 2), 20);
    // The original owner must still see every old value.
    let Some(Value::Array(updated)) = &vm.registers[0] else {
        panic!("expected array in r0");
    };
    assert_eq!(Shared::as_ptr(updated), address);
    for i in 0..20i64 {
        assert_eq!(updated.get_int(i), Some(&Value::Int(i + 1)));
        assert_eq!(snap_a.get_int(i), Some(&Value::Int(i * 10)));
    }

    // Change the next input after compilation. A miss at the first key
    // returns both the same IP and the untouched shared destination.
    vm.registers[0] = Some(Value::Array(snap_a.clone()));
    vm.registers[2] = Some(Value::Int(0));
    let Some(Value::Array(source)) = &mut vm.registers[1] else {
        panic!()
    };
    PhpArray::separate(source).insert_int(0, Value::Null);
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
    assert_eq!((left.ip, left.work), (1, 0));
    store(&mut vm, left);
    let Some(Value::Array(untouched)) = &vm.registers[0] else {
        panic!()
    };
    assert!(Shared::ptr_eq(untouched, &snap_a));

    // Overflow exits at the addition with the fetched value still in r4.
    let Some(Value::Array(source)) = &mut vm.registers[1] else {
        panic!()
    };
    PhpArray::separate(source).insert_int(0, Value::Int(0));
    PhpArray::separate(source).insert_int(7, Value::Int(i64::MAX));
    let left = found.run(&native, &mut vm, 1, 1000).unwrap();
    assert_eq!((left.ip, left.work), (2, 7));
    store(&mut vm, left);
    assert_eq!((int(&vm, 2), int(&vm, 4)), (7, i64::MAX));
    let Some(Value::Array(part)) = &vm.registers[0] else {
        panic!()
    };
    assert_eq!(part.get_int(6), Some(&Value::Int(7)));
    assert_eq!(part.get_int(7), Some(&Value::Int(70)));
}

#[test]
fn declined_second_array_returns_the_first_owner() {
    let mut vm = vm(Value::Array(Shared::new(PhpArray::new())), 1);
    let mut arrays = Arrays::default();
    assert!(!arrays.take_mutables(0b11, &mut vm));
    let mut left = Left::default();
    arrays.restore(&mut left.registers);
    assert_eq!(left.registers.len(), 1);
    store(&mut vm, left);
    assert!(matches!(vm.registers[0], Some(Value::Array(_))));
    assert_eq!(int(&vm, 1), 0);
}
