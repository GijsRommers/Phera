//! Exceptions, diagnostics and unwinding.

use phera_bytecode::{SymbolId, WordOpcode};
use phera_value::{CollectDiagnostics, DiagnosticKind};

use super::array::WordArray;
use super::calls::Callee;
use super::classes::{exception_slot as slot, is};
use super::frame::{FRAME_CONSTRUCTS, FRAME_EXTRA_ARGUMENTS, FRAME_OWNS_THIS, FRAME_STOP, NONE};
use super::heap::OBJECT_DESTRUCTED;
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

/// PHP's `E_*` numbers for what this engine raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Notice,
    Deprecated,
    /// What `trigger_error` raises.
    UserWarning,
    UserNotice,
    UserDeprecated,
}

impl Severity {
    const fn number(self) -> i32 {
        match self {
            Self::Warning => 2,
            Self::Notice => 8,
            Self::Deprecated => 8192,
            Self::UserWarning => 512,
            Self::UserNotice => 1024,
            Self::UserDeprecated => 16384,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Warning | Self::UserWarning => "Warning",
            Self::Notice | Self::UserNotice => "Notice",
            Self::Deprecated | Self::UserDeprecated => "Deprecated",
        }
    }
}

impl From<DiagnosticKind> for Severity {
    fn from(kind: DiagnosticKind) -> Self {
        match kind {
            DiagnosticKind::Warning => Self::Warning,
            DiagnosticKind::Notice => Self::Notice,
            DiagnosticKind::Deprecated => Self::Deprecated,
        }
    }
}

impl WordVm<'_> {
    /// The source line a frame is at.
    pub(super) fn line_of(&self, frame: usize) -> u32 {
        let frame = &self.frames[frame];
        let word = &self.program.functions[frame.func_id as usize].word;
        let at = (frame.ip as usize).saturating_sub(1);
        let range = word.source_range(at);
        // The hot loop makes a fused call without counting its parts; the
        // call is the last of them.
        let op = word.ops[at].op;
        let calls = op == WordOpcode::SendCall as u8
            || (WordOpcode::CallThisMethod0 as u8..=WordOpcode::CallMethod3 as u8).contains(&op);
        let source = if calls && frame.step == 0 {
            range.end - 1
        } else {
            range.start + usize::from(frame.step)
        };
        word.lines.get(source).copied().unwrap_or_default()
    }

    /// No code is running: only destructors are still to come.
    fn is_between_calls(&self) -> bool {
        self.ending && self.frames.len() == 1
    }

    fn current_line(&self) -> u32 {
        match self.frames.len() {
            0 => 0,
            _ if self.is_between_calls() => 0,
            depth => self.line_of(depth - 1),
        }
    }

    fn current_file(&self) -> &str {
        if self.is_between_calls() {
            "Unknown"
        } else {
            &self.program.unit.file
        }
    }

    #[cold]
    #[inline(never)]
    pub fn warn(&mut self, message: &str) -> Res {
        self.diagnose(Severity::Warning, message)
    }

    #[cold]
    #[inline(never)]
    pub fn deprecated(&mut self, message: &str) -> Res {
        self.diagnose(Severity::Deprecated, message)
    }

    /// Gives a diagnostic to the program's error handler, or prints it.
    pub fn diagnose(&mut self, severity: Severity, message: &str) -> Res {
        self.diagnose_at(severity, message, self.current_line())
    }

    /// The same for a place that is not the one being executed.
    pub(super) fn diagnose_at(&mut self, severity: Severity, message: &str, line: u32) -> Res {
        if let Some(&handler) = self.error_handlers.last()
            && !handler.is_null()
            && !self.in_error_handler
        {
            let message = self.heap.strings.create(message.as_bytes());
            let file = self.current_file().to_owned();
            let file = self.heap.strings.intern(file.as_bytes());
            let arguments = [
                WordVal::small(severity.number()),
                message,
                file,
                WordVal::small(line as i32),
            ];
            self.in_error_handler = true;
            let result = self.call_value(handler, &arguments);
            self.in_error_handler = false;
            let text = self.text(message);
            self.drop_quietly(message);
            let result = result?;
            let declined = result == WordVal::FALSE;
            self.release(result)?;
            if declined {
                self.print_diagnostic(severity.label(), &text, line);
            }
            return Ok(());
        }
        self.print_diagnostic(severity.label(), message, line);
        Ok(())
    }

    /// What the compiler had to say about the file.
    pub(super) fn publish_compile_diagnostics(&mut self) {
        let unit = self.program.unit;
        for diagnostic in &unit.scanner_diagnostics {
            let text = diagnostic.render(&unit.file, diagnostic.line);
            self.output.extend_from_slice(text.as_bytes());
        }
        for warning in &unit.declaration_warnings {
            self.print_diagnostic("Warning", &warning.message, warning.line);
        }
    }

    fn print_diagnostic(&mut self, label: &str, message: &str, line: u32) {
        if self.silence == 0 {
            let file = self.current_file();
            let text = format!("\n{label}: {message} in {file} on line {line}\n");
            self.output.extend_from_slice(text.as_bytes());
        }
    }

    /// Raises what an operation of `phera_value` reported.
    pub fn report(&mut self, diagnostics: CollectDiagnostics) -> Res {
        for (kind, message) in diagnostics.entries {
            self.diagnose(kind.into(), &message)?;
        }
        Ok(())
    }

    /// Ends the program with a fatal error that cannot be caught.
    pub(super) fn fatal<T>(&mut self, message: String, line: u32) -> Res<T> {
        self.print_diagnostic("Fatal error", &message, line);
        let trace = self.backtrace(false, true, 0);
        let text = format!("Stack trace:\n{}\n", self.render_trace(trace));
        self.drop_quietly(trace);
        self.output.extend_from_slice(text.as_bytes());
        self.exit_status = 255;
        self.run_destructors = false;
        Err(Unwind::Exit)
    }

    /// Throws a new exception of a built-in class.
    #[cold]
    #[inline(never)]
    pub fn throw_error<T>(&mut self, class: &str, message: String) -> Res<T> {
        let class = self.known_class(class);
        let exception = self.instantiate(class)?;
        let message = self.heap.strings.create(message.as_bytes());
        self.heap.object_mut(exception).slots[slot::MESSAGE] = message;
        self.throw(exception)
    }

    /// Throws an exception object, which the VM then owns.
    pub fn throw<T>(&mut self, exception: WordVal) -> Res<T> {
        debug_assert!(self.thrown.is_undef(), "one exception at a time");
        self.thrown = exception;
        Err(Unwind::Throw)
    }

    /// Fills in where an exception was created. PHP does this when the
    /// object is made, not when it is thrown.
    pub(super) fn record_origin(&mut self, exception: WordVal) {
        let file = self.heap.strings.intern(self.program.unit.file.as_bytes());
        let line = WordVal::small(self.current_line() as i32);
        let trace = self.backtrace(false, true, 0);
        let slots = &mut self.heap.object_mut(exception).slots;
        slots[slot::FILE] = file;
        slots[slot::LINE] = line;
        slots[slot::TRACE] = trace;
    }

    /// The calls being made, innermost first, as `debug_backtrace()` gives
    /// them.
    pub(super) fn backtrace(&mut self, objects: bool, arguments: bool, limit: usize) -> WordVal {
        let mut trace = WordArray::default();
        let mut natives = self.native_calls.len();
        let limit = if limit == 0 { usize::MAX } else { limit };
        // `depth` frames are below the call being described.
        for depth in (1..=self.frames.len()).rev() {
            while natives > 0 && self.native_calls[natives - 1].depth as usize == depth {
                natives -= 1;
                let call = self.native_calls[natives];
                let inner = natives > 0 && self.native_calls[natives - 1].depth as usize == depth;
                let mut entry = WordArray::default();
                if !inner {
                    self.add_location(&mut entry, depth - 1);
                }
                let name = call.name;
                self.add_field(&mut entry, "function", name);
                if call.class != NONE {
                    let class = self.classes[call.class as usize].name;
                    self.add_field(&mut entry, "class", class);
                    let kind = if call.is_static { "::" } else { "->" };
                    self.add_text(&mut entry, "type", kind);
                }
                if arguments {
                    let range = call.base as usize..(call.base + call.argc) as usize;
                    let args = range.map(|at| self.stack[at]).collect::<Vec<_>>();
                    self.add_arguments(&mut entry, args);
                }
                trace.append(self.heap.array(entry));
            }
            if depth == 1 || trace.len() >= limit {
                break;
            }
            let entry = self.describe_frame(depth - 1, natives, objects, arguments);
            trace.append(entry);
        }
        while trace.len() > limit {
            let (_, dropped) = trace.remove_at(trace.end() - 1);
            self.drop_quietly(dropped);
        }
        self.heap.array(trace)
    }

    /// One PHP frame of a trace. `natives` built-ins were entered before it.
    fn describe_frame(
        &mut self,
        index: usize,
        natives: usize,
        objects: bool,
        arguments: bool,
    ) -> WordVal {
        let frame = self.frames[index];
        let function = &self.program.functions[frame.func_id as usize];
        let mut entry = WordArray::default();
        // PHP itself calls the destructors that are left at the end.
        let called_by_native = self.ending && index == 1
            || natives > 0 && self.native_calls[natives - 1].depth as usize == index;
        if !called_by_native {
            self.add_location(&mut entry, index - 1);
        }
        let full_name = &function.source.name;
        let scope = self.function_scopes[frame.func_id as usize];
        let closure = frame.flags & super::frame::FRAME_CLOSURE != 0;
        let name = match full_name.rsplit_once("::") {
            Some((_, method)) if !closure || !full_name.starts_with("{closure") => method,
            _ => full_name,
        };
        if closure {
            let name = self.closure_name(frame.func_id);
            self.add_text(&mut entry, "function", &name);
        } else {
            self.add_text(&mut entry, "function", name);
        }
        if scope != NONE {
            let class = self.classes[scope as usize].name;
            self.add_field(&mut entry, "class", class);
            let has_this = frame.this_handle != NONE;
            if has_this && objects {
                let this = self.object_word(frame.this_handle);
                self.add_field(&mut entry, "object", this);
            }
            self.add_text(&mut entry, "type", if has_this { "->" } else { "::" });
        }
        if arguments {
            let args = self.frame_arguments(index);
            self.add_arguments(&mut entry, args);
        }
        self.heap.array(entry)
    }

    /// `{closure:main.php:12}`, or with the function it was written in.
    pub(super) fn closure_name(&self, function: u32) -> String {
        self.program.functions[function as usize]
            .source
            .name
            .clone()
    }

    fn add_location(&mut self, entry: &mut WordArray, frame: usize) {
        let file = self.heap.strings.intern(self.program.unit.file.as_bytes());
        self.add_field(entry, "file", file);
        let line = self.line_of(frame);
        self.add_field(entry, "line", WordVal::small(line as i32));
    }

    fn add_text(&mut self, entry: &mut WordArray, name: &str, text: &str) {
        let text = self.heap.strings.intern(text.as_bytes());
        self.add_field(entry, name, text);
    }

    /// `$entry[$name] = $value` for a name that is no integer.
    pub(super) fn add_field(&mut self, entry: &mut WordArray, name: &str, value: WordVal) {
        let name = self.heap.strings.intern(name.as_bytes());
        let key = self.heap.strings.key(name);
        entry.insert_new(key, self.heap.own(value));
    }

    fn add_arguments(&mut self, entry: &mut WordArray, arguments: Vec<WordVal>) {
        let values = arguments
            .into_iter()
            .map(|argument| {
                let argument = self.heap.deref(argument).or_null();
                self.heap.own(argument)
            })
            .collect();
        let array = self.heap.array(WordArray::list(values));
        self.add_field(entry, "args", array);
        self.drop_quietly(array);
    }

    /// The arguments a frame was called with, as its parameters are now.
    pub(super) fn frame_arguments(&self, index: usize) -> Vec<WordVal> {
        let frame = self.frames[index];
        let function = &self.program.functions[frame.func_id as usize];
        let base = frame.base as usize;
        let parameters = function.parameters as usize;
        let variadic = function
            .source
            .parameters
            .last()
            .is_some_and(|p| p.variadic);
        let fixed = if variadic { parameters - 1 } else { parameters };
        let passed = usize::from(frame.argc);
        let mut arguments: Vec<WordVal> = (0..fixed.min(passed))
            .map(|at| self.heap.deref(self.stack[base + at]))
            .collect();
        if variadic && let Some(rest) = self.heap.array_ref(self.stack[base + fixed]) {
            arguments.extend(rest.iter().map(|(_, value)| value));
        }
        if frame.flags & FRAME_EXTRA_ARGUMENTS != 0 {
            let extra = self
                .extra_arguments
                .iter()
                .find(|(depth, _)| *depth as usize == index);
            arguments.extend(extra.iter().flat_map(|(_, values)| values));
        }
        arguments
    }

    /// Makes `previous` the last exception in the chain of `exception`,
    /// unless the two chains already share one.
    pub(super) fn chain_previous(&mut self, exception: WordVal, previous: WordVal) {
        let older = self.exceptions_from(previous);
        let mut last = exception;
        for one in self.exceptions_from(exception) {
            if older.contains(&one) {
                self.drop_quietly(previous);
                return;
            }
            last = one;
        }
        self.heap.object_mut(last).slots[slot::PREVIOUS] = previous;
    }

    /// An exception and those before it, newest first.
    fn exceptions_from(&self, exception: WordVal) -> Vec<WordVal> {
        let mut chain = Vec::new();
        let mut current = exception;
        while current.is_object() && !chain.contains(&current) {
            chain.push(current);
            current = self.heap.object(current).slots[slot::PREVIOUS];
        }
        chain
    }

    /// Finds who handles the pending exception, leaving frames up to one
    /// that was entered from Rust. `Ok` when the interpreter loop goes on in
    /// the frame now on top.
    #[cold]
    #[inline(never)]
    pub(super) fn unwind(&mut self, unwind: Unwind) -> Res {
        let mut unwind = unwind;
        loop {
            if unwind == Unwind::Throw && self.enter_handler() {
                match self.check_deferred() {
                    Ok(()) => return Ok(()),
                    // Emptying a temporary ran a destructor that threw.
                    Err(next) => {
                        unwind = next;
                        continue;
                    }
                }
            }
            let frame = *self.frame();
            self.abandon_calls();
            if frame.flags & FRAME_CONSTRUCTS != 0 {
                // An object whose constructor failed is not destructed.
                let object = self.object_word(frame.this_handle);
                self.heap.object_mut(object).flags |= OBJECT_DESTRUCTED;
            }
            if self.frames.len() == 1 {
                // The file's own frame holds the globals; `finish` ends it.
                return Err(unwind);
            }
            self.silence = frame.silence;
            self.chain_pending_finally(frame.ip.saturating_sub(1), None);
            self.leave_frame();
            if let Some(Unwind::Exit | Unwind::Unsupported) = self.deferred {
                unwind = self.deferred.take().unwrap_or(unwind);
            }
            self.deferred = None;
            if frame.flags & FRAME_STOP != 0 {
                return Err(unwind);
            }
            debug_assert!(
                frame.flags & FRAME_CONSTRUCTS == 0 || frame.flags & FRAME_OWNS_THIS != 0
            );
        }
    }

    /// Moves control to the innermost `try` around the current word, if
    /// there is one.
    fn enter_handler(&mut self) -> bool {
        // Nothing of the function has run yet: its arguments were refused.
        let Some(at) = self.frame().ip.checked_sub(1) else {
            return false;
        };
        let function = self.function();
        let handler = function.handlers.iter().find(|handler| {
            handler.start <= at
                && at < handler.end
                && (handler.catch.is_some() || handler.finally.is_some())
        });
        let Some(handler) = handler else {
            return false;
        };
        self.abandon_calls();
        self.chain_pending_finally(at, Some(handler.start));
        for &register in &handler.cleanup {
            let old = self.take(register);
            self.drop_quietly(old);
        }
        self.abandon_loops(handler.catch.or(handler.finally).unwrap_or(at));
        self.silence = self.frame().silence;
        let thrown = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
        let old = self.swap(handler.exception, thrown);
        self.drop_quietly(old);
        self.frame_mut().ip = handler.catch.or(handler.finally).unwrap_or(at);
        true
    }

    /// An exception that leaves a `finally` block takes the one the block
    /// was entered with as its previous one. `at` is where it was thrown and
    /// `to` the start of the `try` that handles it, if one does.
    fn chain_pending_finally(&mut self, at: u32, to: Option<u32>) {
        if self.thrown.is_undef() {
            return;
        }
        let function = self.function();
        for handler in &function.handlers {
            let Some(finally) = handler.finally else {
                continue;
            };
            let body = finally..=handler.finally_end;
            if !body.contains(&at) || to.is_some_and(|to| body.contains(&to)) {
                continue;
            }
            let waiting = self.raw(handler.exception);
            if waiting.is_object() && waiting != self.thrown {
                let waiting = self.take(handler.exception);
                self.chain_previous(self.thrown, waiting);
            }
        }
    }

    /// Ends the loops that control left.
    fn abandon_loops(&mut self, target: u32) {
        use phera_bytecode::Instruction as I;
        let function = self.function();
        if function.source.iterators == 0 {
            return;
        }
        for (start, op) in (0..).zip(&function.word.ops) {
            let (iterator, end) = match op.decode(&function.word.aux) {
                Some(I::IterNext { iter, end, .. } | I::IterNextKeyed { iter, end, .. }) => {
                    (iter, end.0)
                }
                _ => continue,
            };
            if !(start <= target && target < end) {
                let old = self.take(iterator.0);
                self.drop_quietly(old);
            }
        }
    }

    /// Releases the calls the running frame was preparing.
    fn abandon_calls(&mut self) {
        let depth = self.frames.len() as u32;
        while let Some(pending) = self.pending.pop_if(|pending| pending.depth >= depth) {
            self.drop_pending(pending);
        }
        let frame = *self.frame();
        let registers = self.program.functions[frame.func_id as usize].registers;
        self.top = (frame.base + registers) as usize;
    }

    /// `catch (A | B $e)` tests the class of the exception.
    pub(super) fn is_instance(&self, value: WordVal, class: SymbolId) -> Option<bool> {
        if !value.is_object() {
            return Some(false);
        }
        let of = self.class_of_symbol(class)?;
        Some(self.is_subclass(self.heap.object(value).class, of))
    }

    /// Prints an exception nobody caught, and ends the program.
    pub(super) fn report_uncaught(&mut self) -> Res {
        let exception = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
        self.silence = 0;
        self.exit_status = 255;
        // Rendering can call `__toString`; with no frame left there is no
        // line to report, so the exception's own are used.
        let slots = &self.heap.object(exception).slots;
        let (file, line) = (slots[slot::FILE], slots[slot::LINE]);
        let message = self.text(self.heap.deref(slots[slot::MESSAGE]));
        let file = match self.text(file) {
            file if file.is_empty() => "Unknown".to_owned(),
            file => file,
        };
        let line = self.heap.as_int(line).unwrap_or_default();
        let class = self.heap.object(exception).class;
        for (syntax, label) in [
            ("ParseError", "Parse error"),
            ("CompileError", "Fatal error"),
        ] {
            if class == self.known_class(syntax) {
                let text = format!("\n{label}: {message} in {file} on line {line}\n");
                self.output.extend_from_slice(text.as_bytes());
                self.drop_quietly(exception);
                return Err(Unwind::Exit);
            }
        }
        let text = match self.classes[class as usize].magic.to_string {
            Some(method) if matches!(method.callee, Callee::User(_)) => {
                // The program's own `__toString` describes it.
                match self.call_magic(method, exception, &[]) {
                    Ok(text) => {
                        let described = self.text(self.heap.deref(text));
                        self.drop_quietly(text);
                        described
                    }
                    Err(Unwind::Throw) => {
                        self.drop_quietly(exception);
                        return self.unsupported("an uncaught exception whose __toString throws");
                    }
                    Err(error) => {
                        self.drop_quietly(exception);
                        return Err(error);
                    }
                }
            }
            _ => self.describe_chain(exception),
        };
        let message =
            format!("PHP Fatal error:  Uncaught {text}\n  thrown in {file} on line {line}\n");
        let shown = message.replacen("PHP Fatal error:  ", "\nFatal error: ", 1);
        self.output.extend_from_slice(shown.as_bytes());
        self.drop_quietly(exception);
        Err(Unwind::Exit)
    }

    /// An exception with those before it, oldest first, as PHP prints it.
    pub(super) fn describe_chain(&mut self, exception: WordVal) -> String {
        let texts: Vec<String> = self
            .exceptions_from(exception)
            .into_iter()
            .rev()
            .map(|exception| self.describe_exception(exception))
            .collect();
        texts.join("\n\nNext ")
    }

    fn describe_exception(&mut self, exception: WordVal) -> String {
        let object = self.heap.object(exception);
        let class = self.classes[object.class as usize].display.clone();
        let [message, _, _, file, line, trace, ..] = object.slots[..] else {
            return class;
        };
        let field = |vm: &Self, value: WordVal| match vm.heap.as_int(value) {
            Some(number) => number.to_string(),
            None if value.is_string() => vm.text(value),
            None => String::new(),
        };
        let message = field(self, self.heap.deref(message));
        let connective = if message.contains(", called in ") {
            "and defined in"
        } else {
            "in"
        };
        let separator = if message.is_empty() { "" } else { ": " };
        format!(
            "{class}{separator}{message} {connective} {}:{}\nStack trace:\n{}",
            field(self, file),
            field(self, line),
            self.render_trace(trace),
        )
    }

    /// `getTraceAsString()`.
    pub(super) fn render_trace(&self, trace: WordVal) -> String {
        let mut lines = Vec::new();
        let entries = self
            .heap
            .array_ref(trace)
            .into_iter()
            .flat_map(WordArray::iter);
        for (index, (_, entry)) in entries.enumerate() {
            let field = |name: &str| {
                let name = self.heap.strings.find_interned(name.as_bytes())?;
                let key = self.heap.strings.key(name);
                self.heap.array_ref(entry)?.get(key, &self.heap.strings)
            };
            let text = |name: &str| match field(name) {
                Some(value) if value.is_string() => self.text(value),
                Some(value) => self
                    .heap
                    .as_int(value)
                    .map_or(String::new(), |n| n.to_string()),
                None => String::new(),
            };
            let location = if field("file").is_some() {
                format!("{}({}): ", text("file"), text("line"))
            } else {
                "[internal function]: ".to_owned()
            };
            let arguments: Vec<String> = field("args")
                .and_then(|args| self.heap.array_ref(args))
                .into_iter()
                .flat_map(WordArray::iter)
                .map(|(_, value)| self.trace_argument(value))
                .collect();
            // PHP prints class and function names as C strings: an anonymous
            // class's declaration site after its NUL byte is not shown.
            let c_text = |name: &str| {
                let mut value = text(name);
                if let Some(end) = value.find('\0') {
                    value.truncate(end);
                }
                value
            };
            lines.push(format!(
                "#{index} {location}{}{}{}({})",
                c_text("class"),
                text("type"),
                c_text("function"),
                arguments.join(", ")
            ));
        }
        lines.push(format!("#{} {{main}}", lines.len()));
        lines.join("\n")
    }

    /// An argument as a trace shows it: strings are cut at 15 bytes.
    fn trace_argument(&self, value: WordVal) -> String {
        let value = self.heap.deref(value);
        if value.is_object() {
            let class = self.heap.object(value).class;
            return format!("Object({})", self.classes[class as usize].display);
        }
        if value.is_array() {
            return "Array".to_owned();
        }
        if value.is_string() {
            let bytes = self.heap.strings.bytes(value);
            let cut = &bytes[..bytes.len().min(15)];
            let dots = if bytes.len() > 15 { "..." } else { "" };
            return format!("'{}{dots}'", escaped(cut));
        }
        match value {
            WordVal::NULL | WordVal::UNDEF => "NULL".to_owned(),
            WordVal::FALSE => "false".to_owned(),
            WordVal::TRUE => "true".to_owned(),
            value if value.is_float() => {
                let text = phera_value::float_repr(value.as_float());
                let whole = value.as_float().is_finite() && !text.contains(['.', 'E']);
                if whole { text + ".0" } else { text }
            }
            value => match self.heap.as_int(value) {
                Some(integer) => integer.to_string(),
                None => "Resource id #1".to_owned(),
            },
        }
    }

    /// Whether a value is an exception.
    pub(super) fn is_throwable(&self, value: WordVal) -> bool {
        value.is_object() && self.classes[self.heap.object(value).class as usize].is(is::THROWABLE)
    }

    /// Calls a method of an object that PHP calls by itself.
    pub(super) fn call_magic(
        &mut self,
        method: super::classes::Method,
        object: WordVal,
        arguments: &[WordVal],
    ) -> Res<WordVal> {
        let class = self.heap.object(object).class;
        debug_assert!(!matches!(method.callee, Callee::None));
        self.call_sync(method.callee, object, class, arguments)
    }
}

/// Bytes as a trace writes them in a string argument.
fn escaped(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len());
    for &byte in bytes {
        match byte {
            b'\n' => text.push_str("\\n"),
            b'\r' => text.push_str("\\r"),
            b'\t' => text.push_str("\\t"),
            0x0c => text.push_str("\\f"),
            0x0b => text.push_str("\\v"),
            0x1b => text.push_str("\\e"),
            b'\\' => text.push_str("\\\\"),
            b' '..=b'~' => text.push(byte.into()),
            _ => text.push_str(&format!("\\x{byte:02X}")),
        }
    }
    text
}
