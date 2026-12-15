//! CLI scripts can use `SIGTERM`. `pcntl_fork()` throws in the Tokio runtime.

use nix::libc;
use nix::sys::signal::{SigSet, SigmaskHow, Signal};
use phera_extension_api::{
    ConstantValue, Context, FunctionEntry, NativeError, NativeResult, Param, ParamType, PhpArray,
    Registry, Value, args, prepare_single_argument_with,
};
use std::sync::LazyLock;

pub fn register_cli(registry: &mut Registry) {
    static BINARY: LazyLock<String> = LazyLock::new(|| {
        std::env::current_exe()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    registry.constant("PHP_BINARY", BINARY.as_str());
    register_signals(registry);
    register_status(registry);
    registry.function(FunctionEntry::sync(
        "pcntl_sigprocmask",
        const {
            &[
                Param::new("mode", ParamType::Int),
                Param::new("signals", ParamType::Array),
                Param::new("old_signals", ParamType::Mixed)
                    .by_ref()
                    .with_default(ConstantValue::Null),
            ]
        },
        sigprocmask,
    ));
    registry.describe_function("pcntl_sigprocmask", "bool", None);

    const STATUS: Param = Param::new("status", ParamType::Mixed).by_ref();
    const FLAGS: Param = Param::new("flags", ParamType::Int).with_default(ConstantValue::Int(0));
    const USAGE: Param = Param::new("resource_usage", ParamType::Mixed)
        .by_ref()
        .with_default(ConstantValue::EmptyArray);
    for entry in [
        FunctionEntry::sync("pcntl_fork", &[], |_, _| unsupported("pcntl_fork")),
        FunctionEntry::sync(
            "pcntl_exec",
            const {
                &[
                    Param::new("path", ParamType::String).without_nul(),
                    Param::new("args", ParamType::Array).with_default(ConstantValue::EmptyArray),
                    Param::new("env_vars", ParamType::Array)
                        .with_default(ConstantValue::EmptyArray),
                ]
            },
            |_, _| unsupported("pcntl_exec"),
        ),
        FunctionEntry::sync("pcntl_wait", const { &[STATUS, FLAGS, USAGE] }, |_, _| {
            unsupported("pcntl_wait")
        }),
        FunctionEntry::sync(
            "pcntl_waitpid",
            const {
                &[
                    Param::new("process_id", ParamType::Int),
                    STATUS,
                    FLAGS,
                    USAGE,
                ]
            },
            |_, _| unsupported("pcntl_waitpid"),
        ),
        FunctionEntry::sync(
            "pcntl_waitid",
            const {
                &[
                    Param::new("idtype", ParamType::Int).optional(),
                    Param::new("id", ParamType::Int).nullable().optional(),
                    Param::new("info", ParamType::Mixed).by_ref().optional(),
                    FLAGS,
                    USAGE,
                ]
            },
            |_, _| unsupported("pcntl_waitid"),
        ),
    ] {
        registry.function(entry);
    }
}

fn register_status(registry: &mut Registry) {
    const STATUS: &[Param] = &[Param::new("status", ParamType::Int)];
    macro_rules! status {
        ($name:literal, $op:ident, $variant:ident, $ty:literal) => {
            registry.function(FunctionEntry::sync($name, STATUS, |_, args| {
                let status = args::int(args, 0).unwrap_or_default() as i32;
                Ok(Value::$variant(libc::$op(status).into()))
            }));
            registry.describe_function($name, $ty, None);
        };
    }
    status!("pcntl_wifexited", WIFEXITED, Bool, "bool");
    status!("pcntl_wifsignaled", WIFSIGNALED, Bool, "bool");
    status!("pcntl_wifstopped", WIFSTOPPED, Bool, "bool");
    status!("pcntl_wifcontinued", WIFCONTINUED, Bool, "bool");
    status!("pcntl_wexitstatus", WEXITSTATUS, Int, "int|false");
    status!("pcntl_wtermsig", WTERMSIG, Int, "int|false");
    status!("pcntl_wstopsig", WSTOPSIG, Int, "int|false");
}

fn sigprocmask(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let modes = [
        SigmaskHow::SIG_BLOCK,
        SigmaskHow::SIG_UNBLOCK,
        SigmaskHow::SIG_SETMASK,
    ];
    let Some(mode) = modes
        .into_iter()
        .find(|mode| Some(*mode as i64) == args::int(arguments, 0))
    else {
        return Err(NativeError::value_error(
            "pcntl_sigprocmask(): Argument #1 ($mode) must be one of SIG_BLOCK, SIG_UNBLOCK, or SIG_SETMASK",
        ));
    };
    let mut set = SigSet::empty();
    for item in args::array(arguments, 1).expect("array parameter").values() {
        let mut value = item.deref().clone();
        // PHP coerces individual signal numbers even under strict_types.
        if value.is_null() {
            value = Value::Int(0);
        }
        prepare_single_argument_with(
            "pcntl_sigprocmask",
            1,
            &Param::new("signals", ParamType::Int),
            &mut value,
            false,
            context,
        )
        .map_err(|_| {
            NativeError::type_error(format!(
                "pcntl_sigprocmask(): Argument #2 ($signals) signals must be of type int, {} given",
                item.deref().type_name()
            ))
        })?;
        let Value::Int(number) = value else {
            unreachable!()
        };
        let signal = i32::try_from(number)
            .ok()
            .and_then(|n| Signal::try_from(n).ok())
            .ok_or_else(|| {
                NativeError::value_error(format!(
                    "pcntl_sigprocmask(): Argument #2 ($signals) signals must be between 1 and {}",
                    Signal::iterator()
                        .map(|s| s as i32)
                        .max()
                        .unwrap_or_default()
                ))
            })?;
        set.add(signal);
    }
    let Ok(previous) = set.thread_swap_mask(mode) else {
        return Ok(Value::Bool(false));
    };
    if let Some(reference) = args::reference(arguments, 2) {
        let mut old = PhpArray::new();
        for signal in previous.iter() {
            old.push(Value::Int(signal as i64))?;
        }
        *reference.borrow_mut() = Value::from(old);
    }
    Ok(Value::Bool(true))
}

fn unsupported(function: &str) -> NativeResult {
    let reason = match function {
        "pcntl_fork" => "forking a multithreaded Tokio runtime is unsafe",
        "pcntl_exec" => "replacing the process would replace the entire Tokio runtime",
        _ => "the runtime waits only for child handles it owns",
    };
    Err(NativeError::throw(
        "Phera\\NotSupportedException",
        format!("{function}() is not supported by Phera: {reason}"),
    ))
}

fn register_signals(registry: &mut Registry) {
    const SIGNALS: &[&str] = &[
        "SIGHUP",
        "SIGINT",
        "SIGQUIT",
        "SIGILL",
        "SIGTRAP",
        "SIGABRT",
        "SIGBUS",
        "SIGFPE",
        "SIGKILL",
        "SIGUSR1",
        "SIGSEGV",
        "SIGUSR2",
        "SIGPIPE",
        "SIGALRM",
        "SIGTERM",
        "SIGSTKFLT",
        "SIGCHLD",
        "SIGCONT",
        "SIGSTOP",
        "SIGTSTP",
        "SIGTTIN",
        "SIGTTOU",
        "SIGURG",
        "SIGXCPU",
        "SIGXFSZ",
        "SIGVTALRM",
        "SIGPROF",
        "SIGWINCH",
        "SIGIO",
        "SIGPWR",
        "SIGINFO",
        "SIGSYS",
    ];
    for name in SIGNALS {
        if let Ok(signal) = name.parse::<Signal>() {
            registry.constant(name, i64::from(signal as i32));
        }
    }
    for (name, signal) in [("SIGIOT", Signal::SIGABRT), ("SIGBABY", Signal::SIGSYS)] {
        registry.constant(name, i64::from(signal as i32));
    }
    #[cfg(target_os = "linux")]
    for (name, signal) in [("SIGCLD", Signal::SIGCHLD), ("SIGPOLL", Signal::SIGIO)] {
        registry.constant(name, i64::from(signal as i32));
    }
    #[cfg(target_os = "linux")]
    {
        use rustix::process::Signal as UnixSignal;
        use rustix_libc_wrappers::process::SignalExt;

        registry.constant("SIGRTMIN", i64::from(UnixSignal::rt_min().as_raw()));
        registry.constant("SIGRTMAX", i64::from(UnixSignal::rt_max().as_raw()));
    }
    for (name, value) in [
        ("SIG_DFL", 0),
        ("SIG_IGN", 1),
        ("SIG_ERR", -1),
        ("SIG_BLOCK", SigmaskHow::SIG_BLOCK as i64),
        ("SIG_UNBLOCK", SigmaskHow::SIG_UNBLOCK as i64),
        ("SIG_SETMASK", SigmaskHow::SIG_SETMASK as i64),
    ] {
        registry.constant(name, value);
    }
}
