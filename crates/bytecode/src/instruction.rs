//! The instruction set.

use crate::{
    ConstId, FunctionId, IterId, NameId, NativeSiteId, PathId, Reg, StaticId, SymbolId, Target,
    TypeId,
};

/// The registers a [`Instruction::ClearSet`] empties: `first`, then each
/// register `first + 1 + i` whose bit `i` is set in `others`. They are
/// visited in rising order, which is the order their `Clear`s had.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RegisterSet {
    pub first: Reg,
    pub others: u32,
}

impl RegisterSet {
    /// How far above `first` the last register of a set may be.
    pub const SPAN: u16 = 32;

    /// A set of `first` alone.
    pub fn new(first: Reg) -> Self {
        Self { first, others: 0 }
    }

    /// Adds `register`, which must be above every register in the set and
    /// at most [`Self::SPAN`] above `first`. Answers whether it was added.
    pub fn push(&mut self, register: Reg) -> bool {
        let Some(offset) = register
            .0
            .checked_sub(self.first.0)
            .and_then(|distance| distance.checked_sub(1))
        else {
            return false;
        };
        if offset >= Self::SPAN || self.others >> offset != 0 {
            return false;
        }
        self.others |= 1 << offset;
        true
    }

    /// Whether `register` is one of the set.
    pub fn contains(self, register: Reg) -> bool {
        match register.0.checked_sub(self.first.0) {
            Some(0) => true,
            Some(offset) => offset <= Self::SPAN && self.others >> (offset - 1) & 1 == 1,
            None => false,
        }
    }

    /// The registers, in rising order.
    pub fn iter(self) -> impl Iterator<Item = Reg> {
        let after = self.first.0.wrapping_add(1);
        let mut others = self.others;
        let others = std::iter::from_fn(move || {
            (others != 0).then(|| {
                let offset = others.trailing_zeros() as u16;
                // Drops the lowest set bit.
                others &= others - 1;
                Reg(after.wrapping_add(offset))
            })
        });
        std::iter::once(self.first).chain(others)
    }

    /// The highest register of the set.
    pub fn last(self) -> Reg {
        match self.others {
            0 => self.first,
            others => Reg(self.first.0 + (Self::SPAN - others.leading_zeros() as u16)),
        }
    }
}

impl std::fmt::Debug for RegisterSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// One step of the interpreter.
///
/// Conventions that hold for every instruction:
///
/// - `dst` is written, every other register is read.
/// - Reading a register sees through a PHP reference stored in it. Reading a
///   named local that was never assigned raises PHP's "Undefined variable"
///   warning and yields null. Temporaries are always assigned before use.
/// - Operands were evaluated by earlier instructions in PHP's order (left to
///   right), so an instruction never evaluates an expression itself.
/// - An instruction that can fail (a `TypeError`, a division by zero) throws;
///   it never leaves `dst` half written.
///
/// The order follows the first dispatch path for each instruction, allowing
/// compact jump tables. AOT images use a separate, stable wire opcode table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instruction {
    // Scalar dispatch.
    /// Does nothing. Left behind when the compiler removes an instruction.
    Nop,
    /// Small integers are by far the most common constants, so they travel
    /// inside the instruction.
    LoadInt {
        dst: Reg,
        value: i32,
    },
    LoadNull {
        dst: Reg,
    },
    LoadBool {
        dst: Reg,
        value: bool,
    },
    /// `dst = src`, copying the value (not the reference, if `src` holds one).
    Move {
        dst: Reg,
        src: Reg,
    },
    /// `$local = src`. Writes through a reference when the variable is one.
    Assign {
        local: Reg,
        src: Reg,
    },
    /// `Assign` of a temporary read nowhere else: the value moves into the
    /// local and `src` is left empty, where `Assign` would copy it and a
    /// `Clear` release it afterwards.
    AssignTake {
        local: Reg,
        src: Reg,
    },
    /// Empties a temporary early. A temporary that still holds an array keeps
    /// that array shared, and the next write to it would copy it.
    Clear {
        reg: Reg,
    },
    /// Several `Clear`s in one instruction, in rising register order, as
    /// the end of a statement releases its temporaries: one dispatch instead
    /// of one per register. The compiler makes it from a run of `Clear`s
    /// (see `passes::clear_sets` in the compiler).
    ClearSet {
        registers: RegisterSet,
    },
    UnsetLocal {
        local: Reg,
    },
    /// `<path> = src`.
    /// Append to a local array without looking up a one-step path table entry.
    /// References and scalar roots retain the ordinary PHP path-write behavior.
    AppendLocal {
        local: Reg,
        src: Reg,
    },
    BuiltinUnary {
        op: crate::BuiltinUnary,
        dst: Reg,
        src: Reg,
    },
    /// The built-in an unqualified call in a namespace means, behind its
    /// `GuardBuiltin`: as `BuiltinUnary`, except that a failure (a
    /// `TypeError` for `strlen([])`) is raised as from a call of the
    /// function, with its frame in the trace, as PHP calls it there.
    NamespacedBuiltin {
        op: crate::BuiltinUnary,
        dst: Reg,
        src: Reg,
    },
    Unary {
        op: UnaryOp,
        dst: Reg,
        src: Reg,
    },
    Cast {
        to: CastKind,
        dst: Reg,
        src: Reg,
    },
    Binary {
        op: BinaryOp,
        dst: Reg,
        lhs: Reg,
        rhs: Reg,
    },
    /// A binary operation with a signed small integer. This avoids loading a
    /// literal register on every loop iteration; coercion matches `Binary`.
    BinaryInt {
        op: BinaryOp,
        dst: Reg,
        lhs: Reg,
        rhs: i32,
    },
    /// Compare two registers and branch on the result, jumping to `target`
    /// when the comparison is false: the condition of an `if`, `while`, `for`,
    /// `do-while`, ternary, `&&`, `||` or `!` written as one instruction,
    /// without a temporary boolean. Only comparison operators appear here.
    /// The comparison itself is `Binary`'s, so the two stay in step. The true
    /// case is `BinaryBranchIf`.
    BinaryBranch {
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
        target: Target,
    },
    /// Compare two registers and branch on the result, jumping to `target`
    /// when the comparison is true.
    BinaryBranchIf {
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
        target: Target,
    },
    /// `BinaryBranch` of a register and a literal of the file (a string, a
    /// float, a wide integer): `if ($char === '[')`. `rhs` is the temporary
    /// the literal was loaded into, read nowhere after: the general handler
    /// loads the literal there and compares as `BinaryBranch` does, while a
    /// fast path compares with the literal where it is.
    BinaryConstBranch {
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
        constant: ConstId,
        target: Target,
    },
    /// `BinaryConstBranch` jumping to `target` when the comparison is true.
    BinaryConstBranchIf {
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
        constant: ConstId,
        target: Target,
    },
    /// Compare a register to an integer literal and branch on the result,
    /// jumping to `target` when the comparison is false. The literal and
    /// target fit inline; no temporary boolean register is needed. Only
    /// comparison operators appear here. The true case is `BinaryIntBranchIf`:
    /// `when` cannot be decided by inverting `op`, because PHP's orderings are
    /// not exact negations of each other (NAN compares false to everything,
    /// including itself).
    BinaryIntBranch {
        op: BinaryOp,
        lhs: Reg,
        rhs: i32,
        target: Target,
    },
    /// Compare a register to an integer literal and branch on the result,
    /// jumping to `target` when the comparison is true.
    BinaryIntBranchIf {
        op: BinaryOp,
        lhs: Reg,
        rhs: i32,
        target: Target,
    },
    /// `$local op= src`. Kept apart from `Binary` + `Assign` so that
    /// `$s .= "x"` can append in place instead of copying the string.
    AssignOp {
        op: BinaryOp,
        local: Reg,
        src: Reg,
    },
    /// `AssignOp` whose temporary `src` is read nowhere else and cleared right
    /// after: performs `$local op= src` and empties `src` in one step.
    AssignOpTake {
        op: BinaryOp,
        local: Reg,
        src: Reg,
    },
    /// `++$local`, `$local--` and so on; `dst` receives the expression's value.
    IncDecLocal {
        mode: IncDec,
        dst: Reg,
        local: Reg,
    },
    /// Dead-result `IncDecLocal` immediately followed by `Jump`: updates
    /// `$local` by `delta` (`+1` or `-1`) and jumps to `target` in one step.
    IncLocalJump {
        local: Reg,
        delta: i8,
        target: Target,
    },
    Jump {
        target: Target,
    },
    /// Jumps when the value is truthy by PHP's rules.
    JumpIf {
        condition: Reg,
        target: Target,
    },
    JumpIfNot {
        condition: Reg,
        target: Target,
    },
    /// For `??` and `?->`.
    JumpIfNull {
        value: Reg,
        target: Target,
    },
    JumpIfNotNull {
        value: Reg,
        target: Target,
    },

    // Machine::step dispatch, including its dedicated helpers.
    /// Specialized single-property read (`$obj->p` or `$this->p`) backed by a
    /// flat per-path property site cache, with `path` retained for exact slow
    /// fallback (magic `__get`, hooks, lazy objects, diagnostics).
    FetchProp {
        dst: Reg,
        object: Reg,
        path: PathId,
        mode: FetchMode,
        is_this: bool,
    },
    /// Specialized single-property write (`$obj->p = $src` or `$this->p = $src`)
    /// backed by a flat per-path property site cache, with `path` retained for
    /// exact slow fallback.
    AssignProp {
        object: Reg,
        src: Reg,
        path: PathId,
        is_this: bool,
    },
    /// Specialized single-property increment/decrement (`$obj->p++` / `$this->p++`)
    /// backed by a flat per-path property site cache, with `path` retained for
    /// exact slow fallback.
    IncDecProp {
        dst: Reg,
        object: Reg,
        path: PathId,
        mode: IncDec,
        is_this: bool,
    },
    /// Read one compiled integer-index candidate. Operands are register/table
    /// indices only; path/mode retain the exact slow behavior on a failed guard.
    FetchIndex {
        dst: Reg,
        base: Reg,
        index: Reg,
        path: PathId,
        mode: FetchMode,
    },
    /// `dst = <path>`. A path names a place such as `$a['x'][3]`, `$$name`,
    /// or `$a[]`. Writes walk it once, creating missing arrays and separating
    /// shared arrays at each level.
    Fetch {
        dst: Reg,
        path: PathId,
        mode: FetchMode,
    },
    /// Read the current method receiver, failing outside instance context.
    FetchThis {
        dst: Reg,
    },
    /// Read $this without raising an error, for isset($this) and empty($this).
    ThisOrNull {
        dst: Reg,
    },
    /// `dst = constants[constant]`.
    LoadConst {
        dst: Reg,
        constant: ConstId,
    },
    /// `local = constants[constant]`: a literal assigned where it is read,
    /// in place of a `LoadConst` into a temporary and an `AssignTake` of it.
    AssignConst {
        local: Reg,
        constant: ConstId,
    },
    /// Before an unqualified built-in call in a namespace (`is_null($x)` in
    /// `namespace App;`): falls through to the built-in's own instruction
    /// when the call means the global function, and jumps to `call`, the
    /// general call, when a function of the namespace (`App\is_null`) was
    /// declared when the site first ran. As in PHP, a site keeps what it
    /// found then.
    GuardBuiltin {
        function: SymbolId,
        call: Target,
    },
    /// Allocate an object and prepare its constructor before ordinary argument sends.
    New {
        class: SymbolId,
    },
    /// Resolve an instance method before evaluating its arguments.
    InitMethodCall {
        receiver: Reg,
        method: NameId,
    },
    /// Resolve literal static syntax before arguments. Both operands index immutable
    /// symbol data; method lookup spelling is already lowercase in the symbol table.
    /// This Copy/plain-data instruction owns no PHP values or runtime cache state.
    InitStaticCall {
        class: SymbolId,
        method: SymbolId,
        binding: ClassBinding,
    },
    /// Starts a call to whatever callable the register holds.
    InitDynamicCall {
        callee: Reg,
    },
    /// Resolve a static-style call; forwarding retains the caller's late-bound class.
    StaticCall {
        class: Reg,
        method: Reg,
        binding: ClassBinding,
    },
    /// Calls a function declared unconditionally at the top level of this
    /// file, which therefore exists before any of the file's code runs. When
    /// `by_copy` is `false`, the compiler has put the `count` arguments in the
    /// registers from `args` on and the call moves them into the callee's
    /// registers; when `by_copy` is `true`, `args` is a caller local/register
    /// copied directly into the callee without an intermediate `Move`.
    CallDirect {
        function: FunctionId,
        args: Reg,
        count: u16,
        dst: Reg,
        result: CallResult,
        by_copy: bool,
    },
    /// The method call that [`crate::MethodSite`] `site` of the running
    /// function describes, made at once when it is plain; otherwise the
    /// `InitMethodCall`, `Send`s and `Call` that follow make it. `dst`
    /// receives the return value.
    CallMethod {
        site: crate::MethodSiteId,
        dst: Reg,
        result: CallResult,
    },
    /// Runs the prepared call; `dst` receives the return value.
    Call {
        dst: Reg,
        result: CallResult,
    },
    /// Passes a computed value. A by-reference parameter rejects it, unless
    /// the argument was written as a call or as `new` (`of_call`):
    ///
    /// ```php
    /// end(explode(',', $list));   // Notice: Only variables should be passed by reference
    /// end($a . $b);               // Error: could not be passed by reference
    /// ```
    SendValue {
        src: Reg,
        of_call: bool,
    },
    /// `SendValue` of a temporary read nowhere else: `src` is left empty
    /// after the send, so no `Clear` follows.
    SendTake {
        src: Reg,
        /// As in [`Instruction::SendValue`].
        of_call: bool,
    },
    /// Sends `constants[constant]`: a literal sent where it is read, in
    /// place of a `LoadConst` into a temporary and a `SendTake` of it.
    SendConst {
        constant: ConstId,
    },
    /// Passes a local variable: by reference if the parameter wants one,
    /// otherwise its value.
    SendLocal {
        local: Reg,
    },
    /// At the start of a function, once per parameter that has a default. If
    /// the caller passed the argument, jumps to `passed`. Otherwise falls
    /// through into the code that computes the default and assigns it. This
    /// is how defaults can be any expression without a second evaluator.
    ReceiveDefault {
        param: Reg,
        passed: Target,
    },
    /// Checks and converts a local against a declared type, used where the
    /// call sequence cannot do it (a default that is not a constant).
    CheckType {
        local: Reg,
        ty: TypeId,
    },
    /// Returns the value, after checking it against the declared return type.
    Return {
        src: Reg,
    },
    ReturnNull,
    /// Stores the next element in `value` (bound as a reference in a
    /// by-reference loop) or jumps to `end` when there is none.
    IterNext {
        iter: IterId,
        value: Reg,
        end: Target,
    },
    IterNextKeyed {
        iter: IterId,
        key: Reg,
        value: Reg,
        end: Target,
    },
    /// Copy the property table while preserving handles stored within it.
    Clone {
        dst: Reg,
        src: Reg,
        with: Option<Reg>,
    },

    // Out-of-line further_step and value_step dispatch.
    /// `dst = []`, with room for `capacity` elements.
    /// Begin an array literal. Zero requests the shared empty array.
    /// `UNRESERVED_ARRAY_CAPACITY` starts a writable array without allocating slots.
    NewArray {
        dst: Reg,
        capacity: u16,
    },
    /// `array[key] = src`.
    ArraySet {
        array: Reg,
        key: Reg,
        src: Reg,
    },
    /// `array[] = src`.
    ArrayPush {
        array: Reg,
        src: Reg,
    },
    ArrayKeyExists {
        dst: Reg,
        key: Reg,
        array: Reg,
    },
    InLiteralArray {
        dst: Reg,
        needle: Reg,
        haystack: ConstId,
        strict: bool,
    },
    AssignPath {
        path: PathId,
        src: Reg,
    },
    /// `<path> = $local`; `dst` is the value read after intermediate properties.
    AssignPathFromLocal {
        path: PathId,
        src: Reg,
        dst: Reg,
    },
    /// `<path> op= src`; `dst` receives the new value.
    AssignOpPath {
        op: BinaryOp,
        dst: Reg,
        path: PathId,
        src: Reg,
    },
    IncDecPath {
        mode: IncDec,
        dst: Reg,
        path: PathId,
    },
    UnsetPath {
        path: PathId,
    },
    /// Starts a call to a function known by name. `InitCall` finds the callee
    /// before the sends so it can resolve by-reference parameters. The frame
    /// keeps a stack of pending calls because argument expressions can nest calls.
    InitCall {
        function: SymbolId,
    },
    /// Calls a statically known builtin with positional by-value arguments.
    CallNativeDirect {
        function: SymbolId,
        args: Reg,
        count: u16,
        dst: Reg,
        result: CallResult,
    },
    /// The built-in call that [`crate::NativeSite`] `site` of the running
    /// function describes: its arguments put into their registers, then
    /// called as `CallNativeDirect` calls it, `dst` receiving the result.
    /// The caller goes on at the site's `after`.
    CallNativeSite {
        site: NativeSiteId,
        dst: Reg,
    },
    /// `GuardBuiltin` of the site's `guard` and `CallNativeSite` in one:
    /// when a namespaced function stands in for the built-in, the caller
    /// goes on at `call`, the general call sequence; otherwise the site's
    /// call is made.
    GuardedNativeSite {
        site: NativeSiteId,
        dst: Reg,
        call: Target,
    },
    /// Passes a place such as `$a['x']`, by reference or by value likewise.
    SendPath {
        path: PathId,
    },
    /// `global $name;`: binds the local to the global variable of that name.
    BindGlobal {
        local: Reg,
        name: NameId,
    },
    /// Turns the place into a PHP reference if needed and puts the cell itself
    /// into `dst`, ready for binding, sending or storing by reference.
    MakeReference {
        dst: Reg,
        path: PathId,
    },
    /// `dst = SOME_CONSTANT`.
    FetchConstant {
        dst: Reg,
        constant: SymbolId,
    },
    /// Resolve Foo::class and self/parent/static class-name expressions without autoloading.
    FetchClassName {
        dst: Reg,
        class: SymbolId,
    },
    /// Resolve a lazily initialized class constant with lexical visibility checks.
    FetchClassConstant {
        dst: Reg,
        class: Reg,
        name: NameId,
    },
    /// `FetchClassConstant` of a class the source names (`Post::LIMIT`):
    /// the class is found by its symbol's name key, without a string.
    FetchNamedClassConstant {
        dst: Reg,
        class: SymbolId,
        name: NameId,
    },
    /// Test a resolved class or interface name without invoking autoloaders.
    InstanceOf {
        dst: Reg,
        src: Reg,
        class: SymbolId,
    },
    /// `src instanceof class`, branching on the answer instead of storing it:
    /// jump to `target` when the answer is false. `InstanceOfBranchIf` jumps
    /// when it is true.
    InstanceOfBranch {
        src: Reg,
        class: SymbolId,
        target: Target,
    },
    InstanceOfBranchIf {
        src: Reg,
        class: SymbolId,
        target: Target,
    },
    /// Starts iterating over the value in `src`. Something that cannot be
    /// iterated raises PHP's warning and jumps to `end`.
    IterStart {
        iter: IterId,
        src: Reg,
        end: Target,
    },
    /// Releases the iterator. Emitted on every way out of the loop.
    IterEnd {
        iter: IterId,
    },

    // Rare control flow and VM dispatch.
    /// Detach the frame after binding arguments and evaluating defaults.
    GeneratorStart,
    /// Publish a key and value. Resuming supplies the expression result in dst.
    Yield {
        dst: Reg,
        key: Option<Reg>,
        value: Option<Reg>,
    },
    /// Suspend on a delegate until its iteration has finished.
    YieldFrom {
        dst: Reg,
        src: Reg,
    },
    /// Finish a generator with a return value independent of its declared type.
    GeneratorReturn {
        src: Reg,
    },
    /// Publish deprecation or discard diagnostics for an attributed declaration.
    AttributeDiagnostics,
    /// Validate and coerce a pending return before calling finally; retain reference cells.
    CheckReturn {
        source: Reg,
    },
    /// Finish a previously validated return after finally, preserving a reference if present.
    ReturnChecked {
        source: Reg,
    },
    /// Enter the single compiled finally body, remembering this instruction's successor.
    FinallyCall {
        state: Reg,
        target: Target,
        reason: FinallyEntry,
    },
    /// Resume the saved normal continuation or propagate its saved exception.
    FinallyReturn {
        state: Reg,
    },
    /// A return/break/continue inside finally replaces its pending continuation.
    FinallyDiscard {
        state: Reg,
    },
    /// Raise the Throwable operand without changing its creation location or trace.
    Throw {
        source: Reg,
    },
    /// Link a declaration once execution reaches its source position.
    DeclareClass {
        class: crate::ClassId,
    },
    /// `dst = isset($local)`: assigned and not null.
    IssetLocal {
        dst: Reg,
        local: Reg,
    },
    IssetPath {
        dst: Reg,
        path: PathId,
    },
    /// `<path> = &...`: makes the place share the reference held in `src`.
    BindReference {
        path: PathId,
        src: Reg,
    },
    /// `global ${$name}`: resolves the evaluated name in dynamic scope and
    /// binds that variable to the request's global reference.
    BindDynamicGlobal {
        name: Reg,
    },
    /// `static $x = ...;`. If the static variable already has a value, binds
    /// the local to it and jumps to `initialized`. Otherwise falls through
    /// into the code that computes the initial value, which ends in
    /// `InitStatic`.
    BindStatic {
        local: Reg,
        variable: StaticId,
        initialized: Target,
    },
    /// Stores the initial value of a static variable and binds the local.
    InitStatic {
        local: Reg,
        variable: StaticId,
        src: Reg,
    },
    /// `[...$src]`: appends every element of `src`.
    ArraySpread {
        array: Reg,
        src: Reg,
    },
    /// `[&$x]`: `src` holds a reference from `MakeReference`.
    ArrayPushReference {
        array: Reg,
        src: Reg,
    },
    ArraySetReference {
        array: Reg,
        key: Reg,
        src: Reg,
    },
    /// `foreach ($array as &$value)`: iterates over the place itself so the
    /// loop can modify it.
    IterStartReference {
        /// Compiler-reserved register retaining the subject cell after unset.
        subject: Reg,
        iter: IterId,
        path: PathId,
        end: Target,
    },
    /// `f(...$src)`. A named local register also supplies the writable array
    /// if unpacking needs to bind an element to a reference parameter.
    SendSpread {
        src: Reg,
    },
    /// The next `Send` is for the parameter with this name.
    NameArgument {
        name: NameId,
    },
    /// `f(...)`: instead of calling, puts the prepared callee into `dst` as a
    /// callable value.
    MakeCallable {
        dst: Reg,
    },
    /// A by-reference function returns the reference itself. Ordinary `Return`
    /// copies through references, as every value operand does.
    ReturnReference {
        src: Reg,
    },
    /// A typed magic method fell off the end without returning a value.
    ReturnMissing,
    /// Declares a function when execution reaches this point. Functions
    /// declared at the top level of a file are available before it runs and
    /// do not need this (see `CompiledUnit::hoisted`).
    DeclareFunction {
        function: FunctionId,
    },
    /// `const NAME = src;`
    DeclareConstant {
        name: NameId,
        src: Reg,
    },
    Echo {
        src: Reg,
    },
    /// `include`, `require` and their `_once` forms. `dst` receives what the
    /// file returned.
    Include {
        kind: IncludeKind,
        dst: Reg,
        path: Reg,
    },
    /// `exit($src)`.
    Exit {
        src: Reg,
    },
    /// `@expr`: diagnostics are not shown until the matching `EndSilence`.
    BeginSilence,
    EndSilence,
    /// Throws one of the errors the language itself raises.
    Raise {
        error: RuntimeError,
        detail: Reg,
    },
    /// Allocate an evaluated class target before sending constructor arguments.
    NewDynamic {
        class: Reg,
    },
    /// Resolve a method name evaluated at runtime on an object.
    DynamicMethodCall {
        receiver: Reg,
        method: Reg,
    },
    /// Test an evaluated class target without autoloading.
    DynamicInstanceOf {
        dst: Reg,
        source: Reg,
        class: Reg,
    },
    /// The evaluated-target form of `InstanceOfBranch` / `InstanceOfBranchIf`.
    DynamicInstanceOfBranch {
        src: Reg,
        class: Reg,
        target: Target,
    },
    DynamicInstanceOfBranchIf {
        src: Reg,
        class: Reg,
        target: Target,
    },
    /// Retain one lexical variable before MakeClosure; references share its local cell.
    Capture {
        src: Reg,
        kind: CaptureKind,
    },
    /// Allocate an object with captures in the registers following its parameters.
    MakeClosure {
        dst: Reg,
        function: FunctionId,
        binding: ClosureBinding,
    },
    /// A class constant whose identifier is computed, e.g. `Foo::{$name}`.
    FetchDynamicClassConstant {
        dst: Reg,
        class: Reg,
        name: Reg,
    },
    /// Compile and execute a string in the caller's scope.
    Eval {
        dst: Reg,
        source: Reg,
    },
    BuiltinFrame {
        op: crate::BuiltinFrame,
        dst: Reg,
    },
    InitUserCallback {
        callback: Reg,
        arguments: crate::CallbackArguments,
    },
    SendUserCallback {
        src: Reg,
        arguments: crate::CallbackArguments,
    },
}

// Keep instructions compact in the code slice and register-sized when copied
// across the VM boundary. Move larger operands into a table.
const _: () = assert!(std::mem::size_of::<Instruction>() <= 16);

/// A keyed literal or unpack with no known packed capacity.
pub const UNRESERVED_ARRAY_CAPACITY: u16 = u16::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    Concat,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
    /// Logical `xor`. `&&` and `||` are jumps, because they short-circuit.
    LogicalXor,
    Equal,
    NotEqual,
    Identical,
    NotIdentical,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Spaceship,
    /// `??=` on a place; as a plain binary operator `??` is compiled to jumps.
    Coalesce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Negate,
    Not,
    BitwiseNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastKind {
    Bool,
    Int,
    Float,
    String,
    Array,
    Object,
    /// `(unset)` was removed from PHP; `(void)` evaluates and discards.
    Void,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncDec {
    PreIncrement,
    PreDecrement,
    PostIncrement,
    PostDecrement,
}

/// How a read through a path treats what is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchMode {
    /// An ordinary read: missing variables, keys and offsets warn.
    Read,
    /// For `??`: missing things are null, silently.
    Quiet,
    /// For `isset`: native properties and overloaded dimensions can check presence.
    Isset,
    /// For `empty`: overloaded dimensions check presence and then read the value.
    Empty,
    /// For `[$a, $b] = $value`: missing keys warn; null yields null silently,
    /// while other non-array values warn and yield null in PHP 8.5.
    Destructure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncludeKind {
    Include,
    IncludeOnce,
    Require,
    RequireOnce,
}

/// Errors thrown by the language rather than by a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    /// `match` found no arm; `detail` holds the unmatched value.
    UnhandledMatch,
}

/// PHP keyword targets forward the called class; explicit names establish a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassBinding {
    /// self, parent and static preserve late static binding.
    Forward,
    /// Explicit or evaluated class names select the called class.
    Explicit,
}

/// Why a nonexceptional path enters finally; exception entry is supplied by unwinding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinallyEntry {
    /// Normal completion of try or catch.
    Fallthrough,
    /// A return value waits in a compiler temporary.
    Return,
    /// A loop exit waits at the continuation.
    Break,
    /// A loop continuation waits at the continuation.
    Continue,
    /// A jump to a PHP label waits at the continuation.
    Goto,
}

/// Explicit uses warn for undefined values; arrows capture them silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureKind {
    Value,
    Reference,
    Quiet,
}

/// Static closures retain lexical class scope but never inherit a receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosureBinding {
    Bound,
    Static,
}

/// A caller may discard the result of a call used as a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallResult {
    Used,
    Discarded,
}
