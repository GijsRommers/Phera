//! Helpers for generated native code that run one of the VM's own steps:
//! properties, paths, objects, classes, `foreach`, `finally` and calls.
//!
//! ```php
//! $this->items[$key] = $value;   // assign_path(ip, path, src)
//! $user = new User($name);       // new_object, send_local, call_prepared
//! ```
//!
//! Each helper calls the handler `Machine::step` would pick for its
//! instruction (see `crate::calls::aot_steps`) and answers where compiled
//! code goes on: `Ok` to the next instruction (or, for the branching ones,
//! `Ok(position)`), `Err` with the exit. All of them are `#[inline(never)]`:
//! the handlers are large, and a generated function only needs the call.

use phera_bytecode::{
    BinaryOp, CallResult, ClassBinding, ConstId, FetchMode, FinallyEntry, FunctionId, IncDec,
    IterId, MethodSiteId, NameId, NativeSiteId, PathId, Reg, StaticId, SymbolId, Target, TypeId,
};

use phera_value::Value;

use super::{CompiledBody, CompiledExit, Entered, NativeAotCtx};
use crate::calls::execution_loop::Step;
use crate::calls::prepared_call::CallKind;

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    // -------------------------------------------------------------------------
    // `$this`, properties and paths
    // -------------------------------------------------------------------------

    /// `FetchThis`: `$this` into `dst` (outside an object context the VM
    /// throws). A method keeps its object in the register below its
    /// window.
    #[inline(never)]
    pub fn fetch_this(&mut self, ip: u32, dst: Reg) -> Result<(), CompiledExit> {
        if self.frame.kind() != CallKind::Function
            && let Some(Some(Value::Object(object))) = self
                .base
                .checked_sub(1)
                .and_then(|below| self.machine.registers.slot_at(below))
        {
            let this = Value::Object(object.clone());
            return self.put(ip, dst, this);
        }
        let step = self.machine.fetch_this(self.position(ip), dst);
        self.finish_plain(ip, step)
    }

    /// `Echo` of a string or an integer, collected with what Tier 2
    /// collects while the output allows it; anything else leaves for the VM.
    #[inline(never)]
    pub fn echo(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_echo(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `ThisOrNull`: `$this`, or null outside an object context (which the
    /// VM's general path writes).
    #[inline(never)]
    pub fn this_or_null(&mut self, ip: u32, dst: Reg) -> Result<(), CompiledExit> {
        self.fetch_this(ip, dst)
    }

    /// `FetchProp`: a property read through the site's cached layout.
    #[inline(never)]
    pub fn fetch_prop_at(
        &mut self,
        ip: u32,
        (dst, object): (Reg, Reg),
        path: PathId,
        mode: FetchMode,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .fetch_prop_fast::<G>(self.position(ip), dst, object, path, mode, is_this);
        self.finish_plain(ip, step)
    }

    /// `AssignProp`: a property write through the site's cached layout.
    #[inline(never)]
    pub fn assign_prop_at(
        &mut self,
        ip: u32,
        (object, src): (Reg, Reg),
        path: PathId,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .assign_prop_fast::<G>(self.position(ip), object, src, path, is_this);
        self.finish_plain(ip, step)
    }

    /// `IncDecProp`: `$this->count++` through the site's cached layout.
    #[inline(never)]
    pub fn inc_dec_prop_at(
        &mut self,
        ip: u32,
        mode: IncDec,
        (dst, object): (Reg, Reg),
        path: PathId,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step = self.machine.inc_dec_prop_fast::<G>(
            self.position(ip),
            mode,
            dst,
            object,
            path,
            is_this,
        );
        self.finish_plain(ip, step)
    }

    /// `Fetch` of a path (`$this->items[$key]`, `$row['id'] ?? null`,
    /// `self::$cache`).
    #[inline(never)]
    pub fn fetch_path(
        &mut self,
        ip: u32,
        dst: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_path::<G>(self.position(ip), (dst, path, mode));
        self.finish_plain(ip, step)
    }

    /// `AssignPath`: `$this->items[$key] = $src`, `$list[] = $src`.
    #[inline(never)]
    pub fn assign_path(&mut self, ip: u32, path: PathId, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_path::<G>(self.position(ip), path, src);
        self.finish_plain(ip, step)
    }

    /// `AssignPathFromLocal`: an assignment through a path whose result is used.
    #[inline(never)]
    pub fn assign_path_from_local(
        &mut self,
        ip: u32,
        path: PathId,
        src: Reg,
        dst: Reg,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_path_from_local::<G>(self.position(ip), (path, src, dst));
        self.finish_plain(ip, step)
    }

    /// `AssignOpPath`: `$this->total += $src`.
    #[inline(never)]
    pub fn assign_op_path(
        &mut self,
        ip: u32,
        op: BinaryOp,
        dst: Reg,
        path: PathId,
        src: Reg,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_op_path::<G>(self.position(ip), (op, dst, path, src));
        self.finish_plain(ip, step)
    }

    /// `IncDecPath`: `$this->count++`, `--$list[$key]`.
    #[inline(never)]
    pub fn inc_dec_path(
        &mut self,
        ip: u32,
        mode: IncDec,
        dst: Reg,
        path: PathId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_inc_dec_path::<G>(self.position(ip), (mode, dst, path));
        self.finish_plain(ip, step)
    }

    /// `UnsetPath`: `unset($this->items[$key])`.
    #[inline(never)]
    pub fn unset_path(&mut self, ip: u32, path: PathId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_unset_path::<G>(self.position(ip), path);
        self.finish_plain(ip, step)
    }

    /// `MakeReference` of a plain local: the local becomes a PHP reference
    /// (if it is not one) and `dst` another handle on it, as a by-reference
    /// argument of a direct native call (`preg_match(..., $matches)`).
    #[inline(never)]
    pub fn make_reference(&mut self, ip: u32, dst: Reg, path: PathId) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_make_reference(self.position(ip), dst, path);
        self.finish_plain(ip, step)
    }

    /// `BindGlobal`: `global $name;` for a global this request bound before.
    #[inline(never)]
    pub fn bind_global(&mut self, ip: u32, local: Reg, name: NameId) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_bind_global::<G>(self.position(ip), local, name);
        self.finish_plain(ip, step)
    }

    // -------------------------------------------------------------------------
    // Objects, classes, constants, type checks
    // -------------------------------------------------------------------------

    /// `New`: allocates the object and prepares its constructor call. The
    /// VM may skip the following `Call` (`ip + 2`) when there is no
    /// constructor, so this answers where to continue.
    #[inline(never)]
    pub fn new_object(&mut self, ip: u32, class: SymbolId) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_new_object::<G>(self.position(ip), class);
        self.finish_at(ip, step)
    }

    /// `Clone` without `with`.
    #[inline(never)]
    pub fn clone_object(&mut self, ip: u32, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_clone_object::<G>(self.position(ip), dst, src);
        self.finish_plain(ip, step)
    }

    /// `CheckType` of a parameter.
    #[inline(never)]
    pub fn check_type(&mut self, ip: u32, local: Reg, ty: TypeId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_check_type(self.position(ip), local, ty);
        self.finish_plain(ip, step)
    }

    /// `FetchClassName`: `Foo::class`, `static::class`.
    #[inline(never)]
    pub fn fetch_class_name(
        &mut self,
        ip: u32,
        dst: Reg,
        class: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_class_name::<G>(self.position(ip), dst, class);
        self.finish_plain(ip, step)
    }

    /// `FetchClassConstant` of a class in a register.
    #[inline(never)]
    pub fn fetch_class_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        class: Reg,
        name: NameId,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .aot_fetch_class_constant::<G>(self.position(ip), dst, (class, name));
        self.finish_plain(ip, step)
    }

    /// `FetchNamedClassConstant`: `Foo::BAR`.
    #[inline(never)]
    pub fn fetch_named_class_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        class: SymbolId,
        name: NameId,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .aot_fetch_named_class_constant::<G>(self.position(ip), dst, (class, name));
        self.finish_plain(ip, step)
    }

    /// `FetchConstant` of a global constant this site read before.
    #[inline(never)]
    pub fn fetch_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        constant: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_constant::<G>(self.position(ip), dst, constant);
        self.finish_plain(ip, step)
    }

    /// `InstanceOf` into a register.
    #[inline(never)]
    pub fn instance_of(
        &mut self,
        ip: u32,
        dst: Reg,
        src: Reg,
        class: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_instance_of::<G>(self.position(ip), (dst, src, class));
        self.finish_plain(ip, step)
    }

    /// `InstanceOfBranch` (`jump_if == false`) or `InstanceOfBranchIf`
    /// (`jump_if == true`): answers `target` or `ip + 1`.
    #[inline(never)]
    pub fn instance_of_branch(
        &mut self,
        ip: u32,
        (src, class): (Reg, SymbolId),
        target: Target,
        jump_if: bool,
    ) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_instance_of_branch::<G>(
            self.position(ip),
            (src, class, target),
            jump_if,
        );
        self.finish_at(ip, step)
    }

    /// `InLiteralArray`: `in_array($x, [...])` against a literal of the file.
    #[inline(never)]
    pub fn in_literal_array(
        &mut self,
        ip: u32,
        dst: Reg,
        needle: Reg,
        haystack: ConstId,
        strict: bool,
    ) -> Result<(), CompiledExit> {
        let step = self.machine.aot_in_literal_array::<G>(
            self.position(ip),
            dst,
            (needle, haystack, strict),
        );
        self.finish_plain(ip, step)
    }

    /// `GuardBuiltin`: answers `ip + 1` (the inlined built-in) or `call`
    /// (the general call sequence).
    #[inline(never)]
    pub fn guard_builtin(&mut self, ip: u32) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_guard_builtin(self.position(ip));
        self.finish_at(ip, step)
    }

    // -------------------------------------------------------------------------
    // `finally`, default parameters, `foreach`
    // -------------------------------------------------------------------------

    /// `FinallyCall`: enters the `finally` body at `target` (the answer),
    /// remembering to continue at `ip + 1`.
    #[inline(never)]
    pub fn finally_call(
        &mut self,
        ip: u32,
        state: Reg,
        target: Target,
        reason: FinallyEntry,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_finally_call(self.position(ip), (state, target, reason));
        self.finish_at(ip, step)
    }

    /// `FinallyReturn`: the position after the `FinallyCall` that entered
    /// this `finally` body. A pending return or exception is left to the
    /// interpreter.
    #[inline(never)]
    pub fn finally_return(&mut self, ip: u32, state: Reg) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_finally_return(self.position(ip), state);
        self.finish_at(ip, step)
    }

    /// `FinallyDiscard`: forgets the continuation of a `finally` body that
    /// a jump leaves.
    #[inline(never)]
    pub fn finally_discard(&mut self, ip: u32, state: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_finally_discard(self.position(ip), state);
        self.finish_plain(ip, step)
    }

    /// `ReceiveDefault`: answers `passed` when the argument was passed,
    /// otherwise `ip + 1` (the default's code).
    #[inline(never)]
    pub fn receive_default(
        &mut self,
        ip: u32,
        param: Reg,
        passed: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_receive_default(self.position(ip), param, passed);
        self.finish_at(ip, step)
    }

    /// `IterStart` over an array.
    #[inline(never)]
    pub fn iter_start(&mut self, ip: u32, iter: IterId, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_iter_start::<G>(self.position(ip), iter, src);
        self.finish_plain(ip, step)
    }

    /// `IterNext`: answers `ip + 1` (the body) or `end`.
    #[inline(never)]
    pub fn iter_next(
        &mut self,
        ip: u32,
        iter: IterId,
        value: Reg,
        end: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_iter_next(self.position(ip), (iter, value, end));
        self.finish_at(ip, step)
    }

    /// `IterNextKeyed`: answers `ip + 1` (the body) or `end`.
    #[inline(never)]
    pub fn iter_next_keyed(
        &mut self,
        ip: u32,
        iter: IterId,
        (key, value): (Reg, Reg),
        end: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_iter_next_keyed::<G>(self.position(ip), (iter, key, value, end));
        self.finish_at(ip, step)
    }

    /// `IterEnd` over an array snapshot.
    #[inline(never)]
    pub fn iter_end(&mut self, ip: u32, iter: IterId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_iter_end::<G>(self.position(ip), iter);
        self.finish_plain(ip, step)
    }

    // -------------------------------------------------------------------------
    // Calls: preparing, sending arguments, entering PHP and native functions
    // -------------------------------------------------------------------------

    /// `InitMethodCall`: answers `ip + 1`, or `ip + 2` when the VM finished
    /// the call (`Call` skipped).
    #[inline(never)]
    pub fn init_method_call(
        &mut self,
        ip: u32,
        receiver: Reg,
        method: NameId,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_init_method_call::<G>(self.position(ip), receiver, method);
        self.finish_at(ip, step)
    }

    /// `InitCall` of a function by name.
    #[inline(never)]
    pub fn init_call(&mut self, ip: u32, function: SymbolId) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_init_call::<G>(self.position(ip), function);
        self.finish_at(ip, step)
    }

    /// `InitStaticCall`: `Foo::bar(...)`, `parent::bar(...)`, `static::make()`.
    #[inline(never)]
    pub fn init_static_call(
        &mut self,
        ip: u32,
        (class, method): (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Result<u32, CompiledExit> {
        let step =
            self.machine
                .aot_init_static_call::<G>(self.position(ip), (class, method), binding);
        self.finish_at(ip, step)
    }

    /// `InitDynamicCall`: `$callback(...)`, a closure call.
    #[inline(never)]
    pub fn init_dynamic_call(&mut self, ip: u32, callee: Reg) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_init_dynamic_call::<G>(self.position(ip), callee);
        self.finish_at(ip, step)
    }

    /// `StaticCall` with class and method in registers.
    #[inline(never)]
    pub fn static_call(
        &mut self,
        ip: u32,
        (class, method): (Reg, Reg),
        binding: ClassBinding,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_static_call::<G>(self.position(ip), (class, method), binding);
        self.finish_at(ip, step)
    }

    /// `DynamicMethodCall` (`$this->$method(...$args)`): answers `ip + 1`,
    /// or `ip + 2` when the VM finished the call.
    #[inline(never)]
    pub fn dynamic_method_call(
        &mut self,
        ip: u32,
        receiver: Reg,
        method: Reg,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_dynamic_method_call::<G>(self.position(ip), receiver, method);
        self.finish_at(ip, step)
    }

    /// `BindStatic` (`static $cache = [...];`): answers `initialized` once
    /// the static variable has a value. Its first run, which computes the
    /// initial value, is the interpreter's.
    #[inline(never)]
    pub fn bind_static(
        &mut self,
        ip: u32,
        local: Reg,
        variable: StaticId,
        initialized: Target,
    ) -> Result<u32, CompiledExit> {
        let step =
            self.machine
                .aot_bind_static::<G>(self.position(ip), local, variable, initialized);
        if matches!(step, Step::Slow) {
            return Err(self.interpret_at(ip));
        }
        self.finish_at(ip, step)
    }

    /// `SendSpread` (`f(...$args)`) of a list array into a positional call.
    #[inline(never)]
    pub fn send_spread(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_spread(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `SendValue` into the prepared call.
    #[inline(never)]
    pub fn send_value(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_value(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `SendTake`: moves a temporary into the prepared call.
    #[inline(never)]
    pub fn send_take(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_take(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `SendLocal`: a local by value, or by reference where the parameter is.
    #[inline(never)]
    pub fn send_local(&mut self, ip: u32, local: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_local(self.position(ip), local);
        self.finish_plain(ip, step)
    }

    /// `SendConst`: a literal of the file.
    #[inline(never)]
    pub fn send_const(&mut self, ip: u32, constant: ConstId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_const(self.position(ip), constant);
        self.finish_plain(ip, step)
    }

    /// `SendPath`: `f($this->items)`.
    #[inline(never)]
    pub fn send_path(&mut self, ip: u32, path: PathId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_path(self.position(ip), path);
        self.finish_plain(ip, step)
    }

    /// `Call` of the prepared call: a PHP callee with a compiled body (a
    /// function, a method, a static method, a closure) runs right here on
    /// the Rust stack, up to [`super::MAX_AOT_DEPTH`] nested bodies.
    #[inline(never)]
    pub fn call_prepared(&mut self, ip: u32, dst: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_call_prepared::<G>(self.position(ip), dst);
        self.finish_plain(ip, step)
    }

    /// `CallNativeDirect`: a built-in function called without a prepared call.
    #[inline(never)]
    pub fn call_native_direct(
        &mut self,
        ip: u32,
        function: SymbolId,
        (args, count): (Reg, u16),
        dst: Reg,
        result: CallResult,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_call_native_direct::<G>(self.position(ip), (function, args, count, dst, result));
        self.finish_plain(ip, step)
    }

    /// `CallNativeSite`: the site's arguments, then its built-in call.
    /// Answers the site's `after`, or `ip + 1` when that is where it goes on;
    /// any exit leaves the whole site to the interpreter, which fills the
    /// arguments again.
    #[inline(never)]
    pub fn call_native_site(
        &mut self,
        ip: u32,
        site: NativeSiteId,
        dst: Reg,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_call_native_site::<G>(self.position(ip), site, dst);
        self.finish_at(ip, step)
    }

    /// `GuardedNativeSite`: the guard of the site, then its call. Answers
    /// the general call (the guard's `call`), the site's `after`, or `ip + 1`.
    #[inline(never)]
    pub fn guarded_native_site(
        &mut self,
        ip: u32,
        site: NativeSiteId,
        dst: Reg,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_guarded_native_site::<G>(self.position(ip), site, dst);
        self.finish_at(ip, step)
    }

    /// Dispatches a same-unit direct PHP function call at bytecode offset `ip`.
    ///
    /// When the callee has a compiled body, it runs right here on the Rust
    /// stack (up to [`super::MAX_AOT_DEPTH`] nested bodies) and returns into
    /// this frame without going back to `Machine::run`.
    ///
    /// `Ok` continues at `ip + 1`; `Err(CompiledExit::Call)` leaves a callee
    /// [`Frame`](crate::calls::frame::Frame) on top of the call stack for
    /// `Machine::run` (with the caller's `ip + 1` already published); any
    /// other exit is the runtime's to handle, for this frame or for the
    /// callee left on top.
    #[inline(never)]
    pub fn call_direct(
        &mut self,
        ip: u32,
        function: FunctionId,
        (args, count): (Reg, u16),
        by_copy: bool,
        dst: Reg,
    ) -> Result<(), CompiledExit> {
        let unit_first = self.machine.code.facts(self.frame.function).unit_first;
        let mut work = self.machine.work;
        let step = self.machine.enter_direct::<G>(
            self.position(ip),
            unit_first,
            function,
            (args, count, by_copy),
            dst,
            &mut work,
        );
        self.machine.work = work;
        self.finish_plain(ip, step)
    }

    /// [`Self::call_direct`] of a function of the same file whose generated
    /// body is `callee`: the body is called directly, a call the optimizer
    /// sees (and may inline), without a look in the code table.
    #[inline(always)]
    pub fn call_direct_compiled(
        &mut self,
        ip: u32,
        function: FunctionId,
        (args, count): (Reg, u16),
        (by_copy, dst): (bool, Reg),
        callee: CompiledBody<G>,
    ) -> Result<(), CompiledExit> {
        match self.enter_direct_in_place(ip, function, (args, count), (by_copy, dst)) {
            Entered::Known(next) => {
                let exit = self.run_known(callee, next);
                self.returned_plain(ip, exit)
            }
            Entered::Finished(result) => result,
        }
    }

    /// The call of [`Self::call_direct_compiled`]: `Known` when the callee
    /// may run here. Its body is the one generated code names, since a
    /// function of the same file is bound with it.
    #[inline(never)]
    fn enter_direct_in_place(
        &mut self,
        ip: u32,
        function: FunctionId,
        (args, count): (Reg, u16),
        (by_copy, dst): (bool, Reg),
    ) -> Entered<()> {
        let unit_first = self.machine.code.facts(self.frame.function).unit_first;
        let mut work = self.machine.work;
        let step = self.machine.enter_direct::<G>(
            self.position(ip),
            unit_first,
            function,
            (args, count, by_copy),
            dst,
            &mut work,
        );
        self.machine.work = work;
        if let Step::Switched(next) = step
            && self.machine.stack.depth() == self.stack_depth + 1
            && self.runs_in_place(next)
        {
            if G && self.machine.ids.has_doomed() {
                return Entered::Finished(Err(self.leave_for(next)));
            }
            return Entered::Known(next);
        }
        Entered::Finished(self.finish_plain(ip, step))
    }

    /// `Call` of a prepared call that native-gen expects to reach the
    /// generated body `callee` (a function, method, static method or
    /// constructor of the same build): when the pushed frame's body is
    /// `callee`, it is called directly. Any other callee runs as
    /// [`Self::call_prepared`] runs it.
    #[inline(always)]
    pub fn call_prepared_known(
        &mut self,
        ip: u32,
        dst: Reg,
        callee: CompiledBody<G>,
    ) -> Result<(), CompiledExit> {
        match self.enter_prepared_expecting(ip, dst, callee as usize) {
            Entered::Known(next) => {
                let exit = self.run_known(callee, next);
                self.returned_plain(ip, exit)
            }
            Entered::Finished(result) => result,
        }
    }

    #[inline(never)]
    fn enter_prepared_expecting(&mut self, ip: u32, dst: Reg, expected: usize) -> Entered<()> {
        let step = self.machine.aot_call_prepared::<G>(self.position(ip), dst);
        match self.expected_callee(&step, expected) {
            Some(next) => Entered::Known(next),
            None => Entered::Finished(self.finish_plain(ip, step)),
        }
    }

    /// `CallMethod` whose method native-gen expects to be the generated body
    /// `callee` (`$this->getKeyName()`, a method only one class defines):
    /// [`Self::call_method_at`], with that body called directly when the
    /// site's method turns out to be it.
    #[inline(always)]
    pub fn call_method_known(
        &mut self,
        ip: u32,
        site: MethodSiteId,
        dst: Reg,
        callee: CompiledBody<G>,
    ) -> Result<u32, CompiledExit> {
        match self.enter_method_expecting(ip, site, dst, callee as usize) {
            Entered::Known(next) => {
                let exit = self.run_known(callee, next);
                self.returned_at(exit)
            }
            Entered::Finished(result) => result,
        }
    }

    #[inline(never)]
    fn enter_method_expecting(
        &mut self,
        ip: u32,
        site: MethodSiteId,
        dst: Reg,
        expected: usize,
    ) -> Entered<u32> {
        let mut work = self.machine.work;
        let step = self
            .machine
            .call_method::<G>(self.position(ip), site, dst, &mut work);
        self.machine.work = work;
        match self.expected_callee(&step, expected) {
            Some(next) => Entered::Known(next),
            None => Entered::Finished(self.finish_at(ip, step)),
        }
    }

    /// `CallMethod` at `ip`, answering `site.after` on an inline hit or
    /// `ip + 1` to run the fallback call sequence.
    #[inline(never)]
    pub fn call_method_at(
        &mut self,
        ip: u32,
        site: MethodSiteId,
        dst: Reg,
    ) -> Result<u32, CompiledExit> {
        let mut work = self.machine.work;
        let step = self
            .machine
            .call_method::<G>(self.position(ip), site, dst, &mut work);
        self.machine.work = work;
        self.finish_at(ip, step)
    }

    /// [`Self::call_method_at`] for a hand-written body whose site continues
    /// at `ip + 1`.
    #[inline(never)]
    pub fn call_method(
        &mut self,
        ip: u32,
        site: MethodSiteId,
        dst: Reg,
    ) -> Result<(), CompiledExit> {
        let next = self.call_method_at(ip, site, dst)?;
        if next == ip + 1 {
            Ok(())
        } else {
            Err(self.resume_at(next))
        }
    }

    /// Executes any VM instruction at `ip` through `Machine::step`, with exact
    /// fallback to `CompiledExit::Interpret { ip }`, for hand-written bodies.
    #[inline(never)]
    pub fn vm_step(
        &mut self,
        ip: u32,
        instruction: phera_bytecode::Instruction,
    ) -> Result<u32, CompiledExit> {
        let mut work = self.machine.work;
        let facts = self.machine.code.facts(self.frame.function);
        let step =
            self.machine
                .step_outlined::<G>(&instruction, self.position(ip), facts, &mut work);
        self.machine.work = work;
        self.finish_at(ip, step)
    }
}
