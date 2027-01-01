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
//! For one string pattern and one string subject, [`Single`] drives the
//! scan directly. [`Replacement`] also handles arrays. Both implement
//! [`CallbackLoop`] and yield a [`LoopStep`] to call PHP, convert an object
//! to a string or return a result. The VM runs the steps on its own frame
//! stack when it can. Otherwise [`drive`] awaits each call here.
//!
//! When a callback throws, PHP still matches the remaining subjects of an
//! array, and counts their matches, but calls no callback; the exception is
//! thrown when the call ends ([`Replacement::abandon`]).

use phera_extension_api::value::Shared;
use smallvec::{SmallVec, smallvec};
use std::cell::RefCell;
use std::rc::Rc;

use crate::compile::Compiled;
use crate::errors::Error;
use crate::flags::CaptureFlags;
use crate::scan::Cursor;
use crate::{cache, callable, errors, matches, replace};
use phera_extension_api::value::to_php_string;
use phera_extension_api::{
    ArrayKey, CallbackLoop, Context, LocalFuture, LoopStep, NativeError, NativeResult, PhpArray,
    StrRef, Value, args,
};

/// `preg_replace_callback()`, when the VM cannot run its callback on the
/// frame stack: the same loop, stepped here.
pub(crate) fn replace(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    if let Some(single) = Single::from_arguments(&arguments) {
        return Box::pin(drive(context, single));
    }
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
    if let Some(single) = Single::from_arguments(arguments) {
        return Some(Box::new(single));
    }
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
async fn drive(context: &mut dyn Context, mut replacement: impl CallbackLoop) -> NativeResult {
    let mut step = replacement.start(context);
    loop {
        let returned = match step {
            LoopStep::Done(result) => return result,
            LoopStep::Call { callback, argument } => {
                context
                    .call(&replacement.callbacks()[callback], vec![argument])
                    .await
            }
            LoopStep::Stringify(value) => context.stringify(&value).await.map(Value::String),
            LoopStep::CallMethod { object, method } => {
                context
                    .call_protocol_method(object, method, Vec::new())
                    .await
            }
            LoopStep::View(request) => Err(request.suspend()),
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

/// One callback applies all its patterns in sequence. In the array form
/// each callback has exactly one pattern at the same index.
enum Patterns {
    Sequence(SmallVec<[Value; 1]>),
    PerCallback(SmallVec<[Stage; 1]>),
}

impl Patterns {
    fn name(&self) -> &'static str {
        match self {
            Self::Sequence(_) => "preg_replace_callback",
            Self::PerCallback(_) => "preg_replace_callback_array",
        }
    }

    fn for_stage(&self, stage: usize) -> &[Value] {
        match self {
            Self::Sequence(patterns) => patterns,
            Self::PerCallback(stages) => std::slice::from_ref(&stages[stage].pattern),
        }
    }
}

struct Stage {
    pattern: Value,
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

impl Scan {
    fn new(compiled: Rc<Compiled>, left: usize) -> Self {
        Self {
            compiled,
            cursor: Cursor::new(0),
            left,
            output: None,
            copied_to: 0,
            span: (0, 0),
        }
    }

    #[inline]
    fn next(
        &mut self,
        text: StrRef<'_>,
        flags: CaptureFlags,
        abandoned: bool,
    ) -> Option<Result<Value, Error>> {
        if self.left == 0 {
            return None;
        }
        let compiled = &self.compiled;
        let subject = text.as_bytes();
        // Release the scratch borrow before PHP can reenter this pattern.
        let mut scratch = compiled.matcher.locations();
        self.cursor.next_with(
            compiled,
            subject,
            &mut scratch,
            |locations, position, retry, span| {
                self.span = span;
                self.left -= 1;
                if abandoned {
                    return Value::Null;
                }
                let mark = compiled
                    .marks
                    .as_deref()
                    .and_then(|marks| marks.find(subject, position, retry, span));
                matches::row_from_locations(text, locations, compiled, flags, mark)
            },
        )
    }

    fn replace_match(&mut self, subject: &[u8], replacement: &Value) {
        let (start, end) = self.span;
        let output = self
            .output
            .get_or_insert_with(|| Vec::with_capacity(subject.len()));
        output.extend_from_slice(&subject[self.copied_to..start]);
        output.extend_from_slice(text_bytes(replacement));
        self.copied_to = end;
    }

    fn finish(&mut self, text: &mut Value) {
        if let Some(mut output) = self.output.take() {
            output.extend_from_slice(&text_bytes(text)[self.copied_to..]);
            *text = Value::from(output);
        }
    }
}

/// One pattern and one subject need no stage, array iterator or pattern list.
/// The VM resolves the callback before start, even for a miss. A hit keeps
/// the same cursor across calls into PHP.
struct Single {
    callback: Value,
    pattern: Value,
    text: Value,
    options: Options,
    scan: Option<Scan>,
}

impl Single {
    #[inline]
    fn from_arguments(arguments: &[Value]) -> Option<Self> {
        let [pattern, callback, text, rest @ ..] = arguments else {
            return None;
        };
        if rest.len() > 3
            || pattern.str_ref().is_none()
            || text.str_ref().is_none()
            || !is_int_if_given(rest, 0)
            || !is_int_if_given(rest, 2)
            || callable::invalid_reason(callback).is_some()
        {
            return None;
        }
        Some(Self {
            callback: callback.clone(),
            pattern: pattern.clone(),
            text: text.clone(),
            options: Options::new(rest),
            scan: None,
        })
    }

    #[inline]
    fn advance(&mut self, context: &mut dyn Context) -> LoopStep {
        let scan = self.scan.as_mut().expect("started single scan");
        let text = self.text.str_ref().expect("single string subject");
        match scan.next(text, self.options.flags, false) {
            Some(Ok(argument)) => {
                return LoopStep::Call {
                    callback: 0,
                    argument,
                };
            }
            Some(Err(error)) => {
                errors::set(context, error);
                self.text = Value::Null;
            }
            None => scan.finish(&mut self.text),
        }
        self.options.write_count(self.options.limit - scan.left);
        LoopStep::Done(Ok(std::mem::take(&mut self.text)))
    }
}

impl CallbackLoop for Single {
    fn callbacks(&self) -> &[Value] {
        std::slice::from_ref(&self.callback)
    }

    fn start(&mut self, context: &mut dyn Context) -> LoopStep {
        let Some(compiled) = cache::get_value(context, "preg_replace_callback", &self.pattern)
        else {
            self.options.write_count(0);
            return LoopStep::Done(Ok(Value::Null));
        };
        errors::set(context, Error::None);
        self.scan = Some(Scan::new(compiled, self.options.limit));
        self.advance(context)
    }

    fn resume(&mut self, context: &mut dyn Context, returned: Value) -> LoopStep {
        // A Stringify step resumes here with the converted string.
        let replacement = match text_of(context, returned) {
            Ok(text) => text,
            Err(step) => return step,
        };
        let scan = self.scan.as_mut().expect("callback has a match");
        scan.replace_match(text_bytes(&self.text), &replacement);
        self.advance(context)
    }

    fn abandon(&mut self, context: &mut dyn Context) {
        errors::set(context, Error::Internal);
        if let Some(scan) = &self.scan {
            self.options.write_count(self.options.limit - scan.left);
        }
    }
}

/// The optional arguments following the subject in both functions.
struct Options {
    limit: usize,
    count: Option<Shared<RefCell<Value>>>,
    flags: CaptureFlags,
}

impl Options {
    fn new(rest: &[Value]) -> Self {
        Self {
            limit: replace::match_limit(args::int(rest, 0).unwrap_or(-1)),
            count: args::reference(rest, 1).cloned(),
            flags: CaptureFlags::parse(args::int(rest, 2).unwrap_or(0)),
        }
    }

    fn write_count(&self, count: usize) {
        if let Some(cell) = &self.count {
            *cell.borrow_mut() = Value::Int(count as i64);
        }
    }
}

fn text_of(context: &mut dyn Context, value: Value) -> Result<Value, LoopStep> {
    let value = match value {
        Value::Reference(_) => value.deref().clone(),
        value => value,
    };
    match value {
        Value::String(_) | Value::InternedStr(_) => Ok(value),
        Value::Object(_) => Err(LoopStep::Stringify(value)),
        value => match to_php_string(&value, context.diagnostics()) {
            Ok(text) => Ok(Value::String(text)),
            Err(error) => Err(LoopStep::Done(Err(error.into()))),
        },
    }
}

/// `preg_replace_callback` or `preg_replace_callback_array` in progress.
pub(crate) struct Replacement {
    callbacks: SmallVec<[Value; 1]>,
    patterns: Patterns,
    options: Options,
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
        callbacks: SmallVec<[Value; 1]>,
        patterns: Patterns,
        input: &Value,
        options: &[Value],
    ) -> Self {
        Self {
            callbacks,
            patterns,
            options: Options::new(options),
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
        let patterns = replace::values(args::value(arguments, 0));
        Self::new(
            smallvec![args::value(arguments, 1).clone()],
            Patterns::Sequence(patterns),
            args::value(arguments, 2),
            arguments.get(3..).unwrap_or_default(),
        )
    }

    /// `preg_replace_callback_array($pattern, $subject, $limit, $count,
    /// $flags)`.
    fn callback_array(arguments: &[Value]) -> Self {
        let mut callbacks = SmallVec::new();
        let mut stages = SmallVec::new();
        if let Some(patterns) = args::array(arguments, 0) {
            callbacks.reserve_exact(patterns.len());
            stages.reserve_exact(patterns.len());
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
                stages.push(Stage { pattern, refused });
                callbacks.push(callback.clone());
            }
        }
        Self::new(
            callbacks,
            Patterns::PerCallback(stages),
            args::value(arguments, 1),
            arguments.get(2..).unwrap_or_default(),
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
        let Some(callback) = self.callbacks.get(self.stage) else {
            // Every stage is done (`preg_replace_callback_array` with no
            // patterns gets here first).
            let result = std::mem::take(&mut self.input);
            return Some(self.finish(result));
        };
        let name = self.patterns.name();
        // The VM checks the callback of `preg_replace_callback()`, but not
        // the ones inside an array.
        match &self.patterns {
            Patterns::PerCallback(stages) => {
                let refused = stages[self.stage].refused.or_else(|| {
                    (!callback.is_object()
                        && context
                            .validate_callback(name, 1, "pattern", callback)
                            .is_err())
                    .then_some("must contain only valid callbacks")
                });
                if let Some(reason) = refused {
                    return Some(LoopStep::Done(Err(NativeError::type_error(format!(
                        "{name}(): Argument #1 ($pattern) {reason}"
                    )))));
                }
            }
            Patterns::Sequence(_) => {
                if let Some(reason) = callable::invalid_reason(callback) {
                    return Some(LoopStep::Done(Err(NativeError::type_error(format!(
                        "preg_replace_callback(): Argument #2 ($callback) must be a valid callback, \
                         {reason}"
                    )))));
                }
            }
        }
        // A string needs no conversion and can become the working text directly.
        if self.input.str_ref().is_some() {
            self.text = std::mem::take(&mut self.input);
            self.subjects = Subjects::One(None);
            self.pattern = 0;
            self.phase = Phase::Pattern;
            return None;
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
        match self.convert_or_wait(context, value, Waiting::Subject) {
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
        let Some(pattern) = self.patterns.for_stage(self.stage).get(self.pattern) else {
            // Every pattern has run over this subject.
            let text = std::mem::take(&mut self.text);
            if matches!(self.subjects, Subjects::One(_)) {
                return self.finish_stage(text);
            }
            self.finish_subject(text);
            return None;
        };
        if pattern.str_ref().is_some() && !self.abandoned {
            let compiled = cache::get_value(context, self.patterns.name(), pattern);
            self.start_scan(context, compiled);
            return None;
        }
        match self.convert_or_wait(context, pattern.clone(), Waiting::Pattern) {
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
            cache::get_value(context, self.patterns.name(), pattern)
        };
        self.start_scan(context, compiled);
    }

    fn start_scan(&mut self, context: &mut dyn Context, compiled: Option<Rc<Compiled>>) {
        let Some(compiled) = compiled else {
            self.finish_subject(Value::Null);
            return;
        };
        errors::set(context, Error::None);
        self.scan = Some(Scan::new(compiled, self.options.limit));
        self.phase = Phase::Scanning;
    }

    fn next_match(&mut self, context: &mut dyn Context) -> Option<LoopStep> {
        let scan = self.scan.as_mut()?;
        let text = self.text.str_ref().expect("a scan has a string subject");
        let found = scan.next(text, self.options.flags, self.abandoned);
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
            callback: self.stage,
            argument: row,
        })
    }

    /// `value` as a string value, converted here unless it is an object:
    /// then the step that asks for its `__toString()`, whose result comes
    /// back to `resume` as `waiting`.
    fn convert_or_wait(
        &mut self,
        context: &mut dyn Context,
        value: Value,
        waiting: Waiting,
    ) -> Result<Value, LoopStep> {
        let result = text_of(context, value);
        if matches!(result, Err(LoopStep::Stringify(_))) {
            self.waiting = waiting;
        }
        result
    }

    fn replace_match(&mut self, replacement: &Value) {
        if let Some(scan) = &mut self.scan {
            scan.replace_match(text_bytes(&self.text), replacement);
        }
    }

    /// The next pattern runs on the text the current one made.
    fn finish_pattern(&mut self) {
        if let Some(mut scan) = self.scan.take() {
            scan.finish(&mut self.text);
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
        match self.patterns {
            Patterns::Sequence(_) => {
                self.options.write_count(self.count);
                Some(LoopStep::Done(Ok(result)))
            }
            // A stage that throws, or makes null, ends the call, without
            // `$count`.
            Patterns::PerCallback(_) if self.abandoned || result.is_null() => {
                Some(LoopStep::Done(Ok(Value::Null)))
            }
            Patterns::PerCallback(_) => {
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
        self.options.write_count(self.total);
        LoopStep::Done(Ok(result))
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
            Waiting::Callback => {
                match self.convert_or_wait(context, returned, Waiting::Replacement) {
                    Ok(replacement) => self.replace_match(&replacement),
                    Err(step) => return step,
                }
            }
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
