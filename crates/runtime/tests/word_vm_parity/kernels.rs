//! Proof that all 94 kernels run in real PHP code.
//!
//! The host below hands the word VM the kernels of [`RuntimeHost`], each
//! wrapped in one that counts the calls it did not decline.

use std::cell::RefCell;

use phera_runtime::word_vm_host::{KERNELS, RuntimeHost};
use phera_vm::word_vm::{
    FramelessFn, HostClass, HostFunction, HostSignature, Outcome, Res, WordExit, WordHost, WordVal,
    WordVm,
};

const COUNT: usize = KERNELS.len();

/// `$date->format()` takes the shorter way itself for this one format, which
/// is a kernel of its own in the table.
const FORMAT: usize = position("DateTimeInterface::format");
const CIVIL: usize = position("DateTimeInterface::format('Y-m-d')");

thread_local! {
    static CALLS: RefCell<[u32; COUNT]> = const { RefCell::new([0; COUNT]) };
}

const fn position(name: &str) -> usize {
    let mut at = 0;
    while at < COUNT {
        if same(KERNELS[at].0.as_bytes(), name.as_bytes()) {
            return at;
        }
        at += 1;
    }
    panic!("no such kernel")
}

const fn same(left: &[u8], right: &[u8]) -> bool {
    let mut at = 0;
    while at < left.len() && at < right.len() && left[at] == right[at] {
        at += 1;
    }
    at == left.len() && at == right.len()
}

/// Kernel `AT` of the table, counted.
fn counted<const AT: usize>(vm: &mut WordVm<'_>, a: WordVal, b: WordVal, c: WordVal) -> WordExit {
    let exit = KERNELS[AT].1(vm, a, b, c);
    if exit.is_value() {
        let is_civil = AT == FORMAT && b.is_string() && *vm.heap.strings.bytes(b) == *b"Y-m-d";
        CALLS.with_borrow_mut(|calls| calls[if is_civil { CIVIL } else { AT }] += 1);
    }
    exit
}

/// `[counted::<0>, counted::<1>, ...]`.
macro_rules! counted_kernels {
    ($($at:literal)*) => { [$(counted::<$at>,)*] };
}

const COUNTED: [FramelessFn; COUNT] = counted_kernels! {
    0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19
    20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39
    40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59
    60 61 62 63 64 65 66 67 68 69 70 71 72 73 74 75 76 77 78 79
    80 81 82 83 84 85 86 87 88 89 90 91 92 93
};

/// The counting kernel in place of the one called `name`.
fn counting(name: &str) -> Option<FramelessFn> {
    let at = KERNELS.iter().position(|(known, _)| *known == name);
    Some(COUNTED[at.unwrap_or_else(|| panic!("{name} has a kernel that is not in the table"))])
}

struct CountingHost(RuntimeHost);

impl WordHost for CountingHost {
    fn function(&self, name: &str) -> Option<HostFunction> {
        let mut function = self.0.function(name)?;
        function.kernel = function.kernel.and_then(|_| counting(function.name));
        Some(function)
    }

    fn classes(&self) -> Vec<HostClass> {
        let mut classes = self.0.classes();
        for class in &mut classes {
            for method in class
                .methods
                .iter_mut()
                .filter(|method| method.kernel.is_some())
            {
                method.kernel = match (class.name, method.name) {
                    ("DateTime" | "DateTimeImmutable", name) => {
                        counting(&format!("DateTimeInterface::{name}"))
                    }
                    ("DateTimeZone", "getOffset") => counting("timezone_offset_get"),
                    (class, name) => counting(&format!("{class}::{name}")),
                };
            }
        }
        classes
    }

    fn call(&self, vm: &mut WordVm<'_>, id: u32, args: &[WordVal]) -> Res<WordVal> {
        self.0.call(vm, id, args)
    }

    fn call_method(
        &self,
        vm: &mut WordVm<'_>,
        id: u32,
        this: WordVal,
        class: u32,
        args: &[WordVal],
    ) -> Res<WordVal> {
        self.0.call_method(vm, id, this, class, args)
    }

    fn parameter_name(&self, id: u32, position: usize) -> Option<&str> {
        self.0.parameter_name(id, position)
    }

    fn constant(&self, name: &str) -> Option<phera_value::Value> {
        self.0.constant(name)
    }

    fn signature(&self, class: &str, method: &str) -> Option<HostSignature> {
        self.0.signature(class, method)
    }

    fn lacks_class(&self, name: &str) -> bool {
        self.0.lacks_class(name)
    }

    fn state(&self) -> Box<dyn std::any::Any> {
        self.0.state()
    }
}

#[test]
fn every_kernel_runs() {
    let script = super::programs().join("kernels.php");
    let host = CountingHost(RuntimeHost::default());
    let run = host
        .0
        .run_with(&host, &super::compile(&script))
        .expect("kernels.php is supported");
    assert!(
        matches!(run.outcome, Outcome::Finished(_)),
        "{:?}",
        run.outcome
    );
    let calls = CALLS.with_borrow(|calls| *calls);
    let idle = KERNELS.iter().zip(calls).filter(|(_, calls)| *calls == 0);
    let idle: Vec<_> = idle.map(|((name, _), _)| *name).collect();
    assert!(
        idle.is_empty(),
        "kernels.php never reaches these kernels: {idle:?}"
    );
}
