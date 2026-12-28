//! `preg_replace_callback` and `preg_replace_callback_array`.
//!
//! ```php
//! preg_replace_callback('/\d+/', fn($m) => $m[0] * 2, 'a1 b22');  // "a2 b44"
//! preg_replace_callback_array(
//!     ['/a/' => fn($m) => 'b', '/b/' => fn($m) => 'c'],
//!     'a',
//! );                                                              // "c"
//! ```
//!
//! The callback is PHP code, called once per match. Both functions are a
//! [`Replacement`]: a state that never calls PHP itself but says what it
//! needs next (a [`LoopStep`]: call the callback with this match, turn this
//! object into a string, or done). The VM steps it with the callback on its
//! own frame stack when it can (a [`CallbackLoop`], see
//! `phera_extension_api::callback_loop`), which saves the cost of an async
//! call per match; otherwise [`drive`] steps it here, awaiting each call.
//!
//! When a callback throws, PHP still matches the remaining subjects of an
//! array, and counts their matches, but calls no callback; the exception is
//! thrown when the call ends ([`Replacement::abandon`]).

use phera_extension_api::value::Shared;
use std::rc::Rc;

use crate::compile::Compiled;
use crate::errors::Error;
use crate::flags::CaptureFlags;
use crate::scan::Cursor;
use crate::{cache, callable, errors, matches, replace};
use phera_extension_api::value::to_php_string;
use phera_extension_api::{
    ArrayKey, CallbackLoop, Context, LocalFuture, LoopStep, NativeError, NativeResult, PhpArray,
    Value, args,
};

/// `preg_replace_callback()`, when the VM cannot run its callback on the
/// frame stack: the same [`Replacement`], stepped here.
pub(crate) fn replace(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(drive(context, Replacement::callback(&arguments)))
}

/// `preg_replace_callback_array()`, likewise.
pub(crate) fn replace_array(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let replacement = Replacement::callback_array(&arguments);
        for callback in &replacement.callbacks {
            context.load_callback(callback).await?;
        }
        drive(context, replacement).await
    })
}

/// `preg_replace_callback()` as a callback loop, when the call is the
/// usual kind: strings or arrays where the VM passes them on unchanged, and
/// a callback of the right shape. Anything else is left to [`replace`],
/// where the VM converts the arguments first.
pub(crate) fn replace_loop(arguments: &[Value]) -> Option<Box<dyn CallbackLoop>> {
    let plain = (3..=6).contains(&arguments.len())
        && is_string_or_array(&arguments[0])
        && callable::invalid_reason(&arguments[1]).is_none()
        && is_string_or_array(&arguments[2])
        && is_int_if_given(arguments, 3)
        && is_int_if_given(arguments, 5);
    plain.then(|| Box::new(Replacement::callback(arguments)) as Box<dyn CallbackLoop>)
}

/// `preg_replace_callback_array()` as a callback loop, likewise; also only
/// when every key is a pattern and every value a callback of the right
/// shape, since PHP checks those one at a time as it goes.
pub(crate) fn replace_array_loop(arguments: &[Value]) -> Option<Box<dyn CallbackLoop>> {
    let plain = (2..=5).contains(&arguments.len())
        && args::array(arguments, 0).is_some_and(|patterns| {
            patterns.iter().all(|(key, callback)| {
                !matches!(key, ArrayKey::Int(_)) && callable::invalid_reason(callback).is_none()
            })
        })
        && is_string_or_array(&arguments[1])
        && is_int_if_given(arguments, 2)
        && is_int_if_given(arguments, 4);
    plain.then(|| Box::new(Replacement::callback_array(arguments)) as Box<dyn CallbackLoop>)
}

fn is_string_or_array(value: &Value) -> bool {
    matches!(
        value,
        Value::String(_) | Value::InternedStr(_) | Value::Array(_)
    )
}

fn is_int_if_given(arguments: &[Value], index: usize) -> bool {
    arguments
        .get(index)
        .is_none_or(|value| matches!(value, Value::Int(_)))
}

/// Steps `replacement` to its end, awaiting what each step asks for.
async fn drive(context: &mut dyn Context, mut replacement: Replacement) -> NativeResult {
    let mut step = replacement.start(context);
    loop {
        let returned = match step {
            LoopStep::Done(result) => return result,
            LoopStep::Call { callback, argument } => {
                let callback = replacement.callbacks[callback].clone();
                context.call(&callback, vec![argument]).await
            }
            LoopStep::Stringify(value) => context.stringify(&value).await.map(Value::String),
        };
        step = match returned {
            Ok(value) => replacement.resume(context, value),
            Err(error) => {
                replacement.abandon(context);
                return Err(error);
            }
        };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Function {
    Callback,
    CallbackArray,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Callback => "preg_replace_callback",
            Self::CallbackArray => "preg_replace_callback_array",
        }
    }
}

/// One pass over the subject: `preg_replace_callback` makes one with all
/// its patterns, `preg_replace_callback_array` one per pattern, each with
/// its own callback.
struct Stage {
    patterns: Vec<Value>,
    /// The callback's number in [`Replacement::callbacks`].
    callback: usize,
    /// Why PHP refuses this stage of `preg_replace_callback_array` (an
    /// integer key, a value that is no callback), found when it starts.
    refused: Option<&'static str>,
}

/// Where a [`Replacement`] is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The stage numbered `stage` is next.
    Stage,
    /// The next subject of the stage is next.
    Subject,
    /// The pattern numbered `pattern` is next on the current subject.
    Pattern,
    /// `scan` finds the matches of a pattern in the current subject.
    Scanning,
}

/// What the value the next [`Replacement::resume`] gets is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Waiting {
    Nothing,
    /// What the callback returned for the current match.
    Callback,
    /// That value, an object, as a string.
    Replacement,
    /// The current subject, an object, as a string.
    Subject,
    /// The current pattern, an object, as a string.
    Pattern,
}

/// The subjects of the current stage.
enum Subjects {
    /// One subject: the stage ends with what it becomes. `Some` until it
    /// starts.
    One(Option<Value>),
    /// The values of an array, in order: the stage ends with the array of
    /// what each becomes, by key, without those that became null.
    Many {
        array: Shared<PhpArray>,
        /// The slot of the current value; `None` past the end.
        position: Option<usize>,
        key: ArrayKey,
        output: PhpArray,
    },
}

/// A pattern being matched in the current subject.
struct Scan {
    compiled: Rc<Compiled>,
    cursor: Cursor,
    /// How many more matches `$limit` lets this pattern replace.
    left: usize,
    /// The subject with the matches so far replaced, up to `copied_to`;
    /// `None` until the first, so that a subject without a match is kept as
    /// it is, not copied.
    output: Option<Vec<u8>>,
    copied_to: usize,
    /// Where the current match is, for its replacement.
    span: (usize, usize),
}

/// `preg_replace_callback` or `preg_replace_callback_array` in progress.
pub(crate) struct Replacement {
    function: Function,
    callbacks: Vec<Value>,
    stages: Vec<Stage>,
    limit: usize,
    flags: CaptureFlags,
    /// The `$count` argument: a reference when the caller passed one.
    count_argument: Option<Value>,
    /// Matches over the finished stages: `preg_replace_callback_array`'s
    /// `$count`.
    total: usize,
    /// Matches in this stage: `preg_replace_callback`'s `$count`.
    count: usize,
    /// A callback threw: the remaining subjects are still matched and
    /// counted, but call no callback and become null.
    abandoned: bool,
    phase: Phase,
    waiting: Waiting,
    stage: usize,
    /// What the next stage starts from: the `$subject` argument, then what
    /// the stage before made of it.
    input: Value,
    subjects: Subjects,
    pattern: usize,
    /// The current subject as replaced so far: a string.
    text: Value,
    scan: Option<Scan>,
}

impl Replacement {
    fn new(
        function: Function,
        callbacks: Vec<Value>,
        stages: Vec<Stage>,
        input: &Value,
        options: [Option<&Value>; 3],
    ) -> Self {
        let [limit, count, flags] = options;
        let int = |value: Option<&Value>| match value {
            Some(Value::Int(value)) => Some(*value),
            _ => None,
        };
        Self {
            function,
            callbacks,
            stages,
            limit: replace::match_limit(int(limit).unwrap_or(-1)),
            flags: CaptureFlags::parse(int(flags).unwrap_or(0)),
            count_argument: count.filter(|value| value.is_reference()).cloned(),
            total: 0,
            count: 0,
            abandoned: false,
            phase: Phase::Stage,
            waiting: Waiting::Nothing,
            stage: 0,
            input: input.clone(),
            subjects: Subjects::One(None),
            pattern: 0,
            text: Value::Null,
            scan: None,
        }
    }

    /// `preg_replace_callback($pattern, $callback, $subject, $limit,
    /// $count, $flags)`.
    fn callback(arguments: &[Value]) -> Self {
        let stage = Stage {
            patterns: replace::values(args::value(arguments, 0)),
            callback: 0,
            refused: None,
        };
        Self::new(
            Function::Callback,
            vec![args::value(arguments, 1).clone()],
            vec![stage],
            args::value(arguments, 2),
            [arguments.get(3), arguments.get(4), arguments.get(5)],
        )
    }

    /// `preg_replace_callback_array($pattern, $subject, $limit, $count,
    /// $flags)`.
    fn callback_array(arguments: &[Value]) -> Self {
        let mut callbacks = Vec::new();
        let mut stages = Vec::new();
        if let Some(patterns) = args::array(arguments, 0) {
            callbacks.reserve(patterns.len());
            stages.reserve(patterns.len());
            for (key, callback) in patterns.iter() {
                let (pattern, refused) = match key {
                    ArrayKey::Interned(pattern) => (Value::InternedStr(pattern), None),
                    ArrayKey::String(pattern) => (Value::String(pattern), None),
                    ArrayKey::Int(_) => (
                        Value::Null,
                        Some("must contain only string patterns as keys"),
                    ),
                };
                let refused = refused.or_else(|| {
                    callable::invalid_reason(callback).map(|_| "must contain only valid callbacks")
                });
                stages.push(Stage {
                    patterns: vec![pattern],
                    callback: callbacks.len(),
                    refused,
                });
                callbacks.push(callback.clone());
            }
        }
        Self::new(
            Function::CallbackArray,
            callbacks,
            stages,
            args::value(arguments, 1),
            [arguments.get(2), arguments.get(3), arguments.get(4)],
        )
    }

    /// Runs until PHP code is needed or the call is done.
    fn advance(&mut self, context: &mut dyn Context) -> LoopStep {
        loop {
            let step = match self.phase {
                Phase::Stage => self.start_stage(context),
                Phase::Subject => self.start_subject(context),
                Phase::Pattern => self.start_pattern(context),
                Phase::Scanning => self.next_match(context),
            };
            if let Some(step) = step {
                return step;
            }
        }
    }

    fn start_stage(&mut self, context: &mut dyn Context) -> Option<LoopStep> {
        let Some(stage) = self.stages.get(self.stage) else {
            // Every stage is done (`preg_replace_callback_array` with no
            // patterns gets here first).
            let result = std::mem::take(&mut self.input);
            return Some(self.finish(result));
        };
        let name = self.function.name();
        // The VM checks the callback of `preg_replace_callback()`, but not
        // the ones inside an array.
        let refused = stage.refused.or_else(|| {
            let callback = &self.callbacks[stage.callback];
            let unchecked = self.function == Function::CallbackArray && !callback.is_object();
            let checked = !unchecked
                || context
                    .validate_callback(name, 1, "pattern", callback)
                    .is_ok();
            (!checked).then_some("must contain only valid callbacks")
        });
        if let Some(reason) = refused {
            return Some(LoopStep::Done(Err(NativeError::type_error(format!(
                "{name}(): Argument #1 ($pattern) {reason}"
            )))));
        }
        if self.function == Function::Callback
            && let Some(reason) = callable::invalid_reason(&self.callbacks[0])
        {
            return Some(LoopStep::Done(Err(NativeError::type_error(format!(
                "preg_replace_callback(): Argument #2 ($callback) must be a valid callback, \
                 {reason}"
            )))));
        }
        let input = std::mem::take(&mut self.input);
        self.subjects = match &*input.deref() {
            Value::Array(array) => Subjects::Many {
                position: array.first_position(),
                array: array.clone(),
                key: ArrayKey::Int(0),
                output: PhpArray::new(),
            },
            _ => Subjects::One(Some(input.clone())),
        };
        self.phase = Phase::Subject;
        None
    }

    fn start_subject(&mut self, context: &mut dyn Context) -> Option<LoopStep> {
        let value = match &mut self.subjects {
            Subjects::One(value) => match value.take() {
                Some(value) => value,
                // Its subject is done: so is the stage.
                None => {
                    let result = std::mem::take(&mut self.text);
                    return self.finish_stage(result);
                }
            },
            Subjects::Many {
                array,
                position,
                key,
                output,
            } => match position.and_then(|position| array.entry_at(position)) {
                Some((at, value)) => {
                    *key = at;
                    value.deref().clone()
                }
                None => {
                    let output = std::mem::take(output);
                    return self.finish_stage(Value::from(output));
                }
            },
        };
        match self.text_of(context, value, Waiting::Subject) {
            Ok(text) => {
                self.text = text;
                self.pattern = 0;
                self.phase = Phase::Pattern;
                None
            }
            Err(step) => Some(step),
        }
    }

    fn start_pattern(&mut self, context: &mut dyn Context) -> Option<LoopStep> {
        let stage = &self.stages[self.stage];
        let Some(pattern) = stage.patterns.get(self.pattern) else {
            // Every pattern has run over this subject.
            let text = std::mem::take(&mut self.text);
            self.finish_subject(text);
            return None;
        };
        match self.text_of(context, pattern.clone(), Waiting::Pattern) {
            Ok(pattern) => {
                self.compile(context, &pattern);
                None
            }
            Err(step) => Some(step),
        }
    }

    /// Compiles `pattern` (a string) and starts matching it.
    fn compile(&mut self, context: &mut dyn Context, pattern: &Value) {
        let compiled = if self.abandoned {
            // While an exception is pending PHP gives no new warnings.
            let settings = crate::settings::read(context);
            let found = match pattern {
                Value::InternedStr(literal) => cache::lookup_literal(literal, settings),
                pattern => cache::lookup(text_bytes(pattern), settings),
            };
            match found {
                Ok(compiled) => Some(compiled),
                Err(_) => {
                    errors::set(context, Error::Internal);
                    None
                }
            }
        } else {
            cache::get_value(context, self.function.name(), pattern)
        };
        let Some(compiled) = compiled else {
            self.finish_subject(Value::Null);
            return;
        };
        errors::set(context, Error::None);
        self.scan = Some(Scan {
            cursor: Cursor::new(0),
            compiled,
            left: self.limit,
            output: None,
            copied_to: 0,
            span: (0, 0),
        });
        self.phase = Phase::Scanning;
    }

    fn next_match(&mut self, context: &mut dyn Context) -> Option<LoopStep> {
        let scan = self.scan.as_mut()?;
        let text = self.text.str_ref().expect("a scan has a string subject");
        let subject = text.as_bytes();
        let found = if scan.left == 0 {
            None
        } else {
            let compiled = &scan.compiled;
            // The match array owns its values before PHP can reenter this pattern.
            let mut scratch = compiled.matcher.locations();
            scan.cursor.next_with(
                compiled,
                subject,
                &mut scratch,
                |locations, position, retry, span| {
                    scan.span = span;
                    if self.abandoned {
                        return Value::Null;
                    }
                    let mark = compiled
                        .marks
                        .as_deref()
                        .and_then(|marks| marks.find(subject, position, retry, span));
                    matches::row_from_locations(text, locations, compiled, self.flags, mark)
                },
            )
        };
        let row = match found {
            None => {
                self.finish_pattern();
                return None;
            }
            Some(Err(error)) => {
                errors::set(context, error);
                self.finish_subject(Value::Null);
                return None;
            }
            Some(Ok(row)) => row,
        };
        self.count += 1;
        scan.left -= 1;
        // With an exception pending (from a callback on an earlier subject
        // of the array), PHP still matches but calls no callback, and the
        // subject becomes null.
        if self.abandoned {
            errors::set(context, Error::Internal);
            self.finish_subject(Value::Null);
            return None;
        }
        self.waiting = Waiting::Callback;
        Some(LoopStep::Call {
            callback: self.stages[self.stage].callback,
            argument: row,
        })
    }

    /// `value` as a string value, converted here unless it is an object:
    /// then the step that asks for its `__toString()`, whose result comes
    /// back to `resume` as `waiting`.
    fn text_of(
        &mut self,
        context: &mut dyn Context,
        value: Value,
        waiting: Waiting,
    ) -> Result<Value, LoopStep> {
        let value = match value {
            Value::Reference(_) => value.deref().clone(),
            value => value,
        };
        match value {
            Value::String(_) | Value::InternedStr(_) => Ok(value),
            Value::Object(_) => {
                self.waiting = waiting;
                Err(LoopStep::Stringify(value))
            }
            value => match to_php_string(&value, context.diagnostics()) {
                Ok(text) => Ok(Value::String(text)),
                Err(error) => Err(LoopStep::Done(Err(error.into()))),
            },
        }
    }

    /// The current match becomes `replacement`, a string.
    fn replace_match(&mut self, replacement: &Value) {
        let subject = text_bytes(&self.text);
        let Some(scan) = self.scan.as_mut() else {
            return;
        };
        let (start, end) = scan.span;
        let output = scan
            .output
            .get_or_insert_with(|| Vec::with_capacity(subject.len()));
        output.extend_from_slice(&subject[scan.copied_to..start]);
        output.extend_from_slice(text_bytes(replacement));
        scan.copied_to = end;
    }

    /// The current pattern has no more matches: the next one runs on what
    /// it made of the subject.
    fn finish_pattern(&mut self) {
        if let Some(scan) = self.scan.take()
            && let Some(mut output) = scan.output
        {
            output.extend_from_slice(&text_bytes(&self.text)[scan.copied_to..]);
            self.text = Value::from(output);
        }
        self.pattern += 1;
        self.phase = Phase::Pattern;
    }

    /// The current subject becomes `result`: its replaced text, or null
    /// when a pattern did not compile or a match failed.
    fn finish_subject(&mut self, result: Value) {
        self.scan = None;
        match &mut self.subjects {
            Subjects::One(_) => self.text = result,
            Subjects::Many {
                array,
                position,
                key,
                output,
            } => {
                if !result.is_null() {
                    output.insert(key.clone(), result);
                }
                *position = position.and_then(|position| array.next_position(position));
            }
        }
        self.phase = Phase::Subject;
    }

    /// The stage made `result` of its subject.
    fn finish_stage(&mut self, result: Value) -> Option<LoopStep> {
        match self.function {
            Function::Callback => {
                self.write_count(self.count);
                Some(LoopStep::Done(Ok(result)))
            }
            // A stage that throws, or makes null, ends the call, without
            // `$count`.
            Function::CallbackArray if self.abandoned || result.is_null() => {
                Some(LoopStep::Done(Ok(Value::Null)))
            }
            Function::CallbackArray => {
                self.total += std::mem::take(&mut self.count);
                self.stage += 1;
                self.input = result;
                self.phase = Phase::Stage;
                None
            }
        }
    }

    /// After the last stage of `preg_replace_callback_array`.
    fn finish(&mut self, result: Value) -> LoopStep {
        self.write_count(self.total);
        LoopStep::Done(Ok(result))
    }

    fn write_count(&self, count: usize) {
        if let Some(argument) = &self.count_argument {
            matches::assign(std::slice::from_ref(argument), 0, Value::Int(count as i64));
        }
    }
}

impl CallbackLoop for Replacement {
    fn callbacks(&self) -> &[Value] {
        &self.callbacks
    }

    fn start(&mut self, context: &mut dyn Context) -> LoopStep {
        self.advance(context)
    }

    fn resume(&mut self, context: &mut dyn Context, returned: Value) -> LoopStep {
        let waiting = std::mem::replace(&mut self.waiting, Waiting::Nothing);
        match waiting {
            Waiting::Callback => match self.text_of(context, returned, Waiting::Replacement) {
                Ok(replacement) => self.replace_match(&replacement),
                Err(step) => return step,
            },
            Waiting::Replacement => self.replace_match(&returned),
            Waiting::Subject => {
                self.text = returned;
                self.pattern = 0;
                self.phase = Phase::Pattern;
            }
            Waiting::Pattern => self.compile(context, &returned),
            Waiting::Nothing => {}
        }
        self.advance(context)
    }

    fn abandon(&mut self, context: &mut dyn Context) {
        self.abandoned = true;
        self.waiting = Waiting::Nothing;
        errors::set(context, Error::Internal);
        if self.phase != Phase::Stage {
            self.finish_subject(Value::Null);
        }
        // The rest runs without PHP code: no callback is called now, and
        // a subject or pattern that needs its `__toString()` ends it there.
        let _ = self.advance(context);
    }
}

/// The bytes of a string value.
fn text_bytes(value: &Value) -> &[u8] {
    match value {
        Value::String(text) => text.as_bytes(),
        Value::InternedStr(text) => text.as_bytes(),
        _ => &[],
    }
}
