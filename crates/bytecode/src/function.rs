//! A compiled function and the tables its instructions point into.

use crate::{CallResult, Code, ConstId, NameId, PathId, Reg, SymbolId, Target, TypeId};

/// The code of one PHP function, or of a file's top level.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Function {
    /// The name as written, with its namespace: `App\helper`. `{main}` for a
    /// file's top-level code.
    pub name: String,
    /// Declaration location for parameter errors raised before the body executes.
    pub definition_line: u32,
    pub instructions: Code,
    /// The source line of each instruction, for error messages. Same length
    /// as `instructions`.
    pub lines: Vec<u32>,
    /// How many slots a frame for this function needs.
    pub registers: u16,
    /// The names of the first registers: parameters, then every other named
    /// variable the function mentions. Registers past these are temporaries.
    pub locals: Vec<NameId>,
    /// One entry per parameter; parameter `i` lives in register `i`.
    pub parameters: Vec<Parameter>,
    /// Lexical captures follow parameters and precede ordinary locals.
    pub captures: u16,
    pub return_type: Option<TypeId>,
    /// Return aliases are part of an inherited method contract.
    pub returns_reference: bool,
    /// The declared result type describes the Generator object, not its final return value.
    pub is_generator: bool,
    /// The access paths used by the path instructions.
    pub paths: Vec<Path>,
    /// The names of the function's `static` variables.
    pub statics: Vec<NameId>,
    /// How many `foreach` iterators a frame needs.
    pub iterators: u16,
    /// Whether variables can also be reached by name at run time. Set for
    /// top-level code and for functions that use `$$name`, `extract`,
    /// `compact`, `get_defined_vars`, `include` or `eval`. Such a frame keeps
    /// a name table next to its registers; all others skip that cost.
    pub dynamic_scope: bool,
    /// Preserve the mutable argument view for `func_get_args`, `func_get_arg`
    /// and `func_num_args`, including dynamically selected intrinsics.
    pub observes_arguments: bool,
    /// Fixed signatures retain surplus arguments for traces; variadics store them in a local.
    pub argument_layout: ArgumentLayout,
    /// Whether the file declared `strict_types=1`, which governs the calls
    /// this function makes.
    pub strict_types: bool,
    /// `try` blocks, innermost first. Unwinding searches this table; it is
    /// consulted only when an exception leaves an instruction.
    pub handlers: Vec<Handler>,
    /// The method calls that `CallMethod` makes in one instruction.
    pub method_sites: Vec<MethodSite>,
    /// The arguments of every method site, one site after another; a site
    /// names its run of them.
    pub site_arguments: Vec<SiteArgument>,
    /// The built-in calls that `CallNativeSite` makes in one instruction.
    pub native_sites: Vec<NativeSite>,
    /// The arguments of every native site, one site after another; a site
    /// names its run of them.
    pub native_arguments: Vec<NativeArgument>,
}

/// `$order->total($tax, 2)` for `CallMethod`: the receiver, the method name
/// and the arguments, all locals or literals, so that nothing PHP could
/// observe happens between finding the method and reading them.
///
/// The call written out the general way (`InitMethodCall`, one `Send` per
/// argument, `Call`) follows `CallMethod`, and runs whenever the quick
/// entry declines (a native method, `__call`, a by-reference parameter, an
/// argument its type test refuses). `after` is the instruction after its
/// `Call`, where a call the quick entry made returns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MethodSite {
    pub receiver: Reg,
    pub method: NameId,
    /// The first of the site's entries in [`Function::site_arguments`].
    pub first_argument: u32,
    pub arguments: u16,
    pub after: Target,
    /// The receiver is a temporary read nowhere after the call: a call the
    /// quick entry makes moves it into `$this`, and the general sequence
    /// clears it just before its `Call`, once the prepared call holds it.
    pub receiver_taken: bool,
    /// The receiver is `$this`: the quick entry reads it from the frame,
    /// and the general sequence starts with the `FetchThis` into `receiver`
    /// that came before the call, ahead of its `InitMethodCall`.
    pub this: bool,
}

impl MethodSite {
    /// Where the site's arguments are in [`Function::site_arguments`].
    pub fn argument_range(&self) -> std::ops::Range<usize> {
        let first = self.first_argument as usize;
        first..first + self.arguments as usize
    }
}

/// `$char = mb_substr($format, $i, 1)` for `CallNativeSite`: a built-in
/// called as `CallNativeDirect` calls it, with the arguments put into its
/// argument registers by the instruction itself instead of a `Move` or a
/// literal load each, and the caller going on at `after`.
///
/// ```text
/// GuardBuiltin  App\mb_substr, call: general
/// CallNativeSite native#0 -> $char        // site: mb_substr($format, $i, 1), after: done
/// general:
///     InitCall App\mb_substr; ...; Call r9; AssignTake $char, r9
/// done:
/// ```
///
/// An argument the site reads where it is (a local, a literal, a reference
/// made to a local) was read by an instruction just before the call, with
/// nothing between that a program could see, so reading it at the call is
/// the same. Any other argument is computed into its register first, as for
/// `CallNativeDirect` (`InPlace`). The arguments are put in order, then the
/// call is made: an undefined local warns at the call, as its `Move` did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeSite {
    pub function: SymbolId,
    /// The first of the call's `arguments` argument registers.
    pub args: Reg,
    /// The first of the site's entries in [`Function::native_arguments`].
    pub first_argument: u32,
    pub arguments: u16,
    pub result: CallResult,
    /// Where the caller goes on after the call: past the `Jump` over the
    /// general call of a guarded built-in, and past the assignment of a
    /// result the site writes into its variable itself.
    pub after: Target,
    /// The name `GuardedNativeSite` checks a namespaced function for
    /// (`App\mb_substr`), as `GuardBuiltin` would.
    pub guard: Option<SymbolId>,
    /// The `JumpIf`/`JumpIfNot` at `after` that tests the result, when each
    /// of its ways starts with the `Clear` of the result: a scalar result
    /// may be tested and let go by the call itself.
    pub branch: Option<SiteBranch>,
}

/// `if (str_contains($a, $b))`: where a native site whose result only
/// decides a branch goes on.
///
/// ```text
/// CallNativeSite native#0 -> r5        (branch: when false, taken @9, otherwise @4)
/// 0002 JumpIfNot r5, @8
/// 0003 Clear r5
/// 0004 ...                             <- otherwise
/// 0008 Clear r5
/// 0009 ...                             <- taken
/// ```
///
/// The `JumpIf`/`JumpIfNot` and both `Clear`s stay for every other way to
/// them: the call's general handler and the general call of a guarded
/// built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteBranch {
    /// The truth value that takes the jump: `false` for `JumpIfNot`.
    pub when: bool,
    /// Past the `Clear` at the jump's target.
    pub taken: Target,
    /// Past the `Clear` after the jump.
    pub otherwise: Target,
}

impl NativeSite {
    /// Where the site's arguments are in [`Function::native_arguments`].
    pub fn argument_range(&self) -> std::ops::Range<usize> {
        let first = self.first_argument as usize;
        first..first + self.arguments as usize
    }
}

/// How a native site puts one argument into its register.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NativeArgument {
    /// Computed into the register by earlier instructions.
    InPlace,
    /// A copy of a named local's value, as `Move` makes it.
    Local(Reg),
    Null,
    Bool(bool),
    Int(i32),
    /// `constants[constant]`, as `LoadConst` loads it.
    Constant(ConstId),
    /// For a by-reference parameter: the local made a PHP reference and
    /// shared, as `MakeReference` of `path` (the local itself) does.
    Reference {
        local: Reg,
        path: PathId,
    },
}

/// One argument of a method site: what the general sequence would send.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SiteArgument {
    /// `SendLocal`: a named local, which a by-reference parameter binds to.
    Local(Reg),
    /// `SendValue`: a temporary holding a literal.
    Value(Reg),
}

impl SiteArgument {
    pub fn register(self) -> Reg {
        match self {
            SiteArgument::Local(register) | SiteArgument::Value(register) => register,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    /// Written default spelling retained for method compatibility diagnostics.
    pub default_display: Option<String>,
    pub name: NameId,
    pub ty: Option<TypeId>,
    pub by_reference: bool,
    /// `...$rest`: collects the remaining arguments into an array.
    pub variadic: bool,
    /// The code that computes the default follows the parameter's
    /// `ReceiveDefault` instruction.
    pub has_default: bool,
}

/// A place inside a variable: where it starts and how to walk from there.
/// `$a['x'][]` is base `$a`, then index `'x'`, then append.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub base: PathBase,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathBase {
    /// The active instance receiver is materialized only for path execution.
    This { scratch: Reg },
    /// Static storage is shared by inherited declarations and aliased through a scratch slot.
    StaticProperty { class: Reg, name: Reg, scratch: Reg },
    /// `Post::$count`: a static property of a class the source names, with
    /// its name written in the source; the class is found by its symbol's
    /// name key.
    NamedStaticProperty {
        class: crate::SymbolId,
        name: crate::NameId,
        scratch: Reg,
    },
    /// A register: a local variable, or a temporary holding a value.
    Register(Reg),
    /// `$$name`: the variable whose name is the string in this register.
    /// Only in functions with `dynamic_scope`.
    Named(Reg),
    /// Request-global variable whose name has already been evaluated.
    GlobalNamed { name: Reg, scratch: Reg },
    /// A copy of PHP's global symbol table; only valid for reads.
    Globals,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// A declared property name, interned in the unit name table.
    Property(NameId),
    /// An evaluated property name; numeric names remain strings.
    DynamicProperty(Reg),
    /// `[key]`, with the key already evaluated into a register.
    Index(Reg),
    /// `[]`: the next free integer key. Only valid when writing.
    Append,
}

/// One `try` block: which instructions it covers and where control goes when
/// something is thrown inside them.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// First instruction covered.
    pub start: Target,
    /// First instruction no longer covered.
    pub end: Target,
    /// Where the `catch` clauses begin, if there are any.
    pub catch: Option<Target>,
    /// Where the `finally` block begins, if there is one.
    pub finally: Option<Target>,
    /// Catch operand or finally continuation register, allocated by the compiler.
    pub exception: Reg,
    /// Abandoned expression temporaries; named locals survive the transfer.
    pub cleanup: Vec<Reg>,
}

/// Precomputed call arity policy avoids inspecting the last parameter on every invocation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ArgumentLayout {
    #[default]
    Fixed,
    Variadic,
}
