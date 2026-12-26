//! `preg_replace` and `preg_filter`.
//!
//! ```php
//! preg_replace('/(a)/', '[$1]', 'banana');         // "b[a]n[a]n[a]"
//! preg_replace(['/a/', '/b/'], ['b', 'c'], 'a');   // "c": patterns run in turn
//! preg_filter('/x/', 'y', ['ax', 'b']);            // [0 => 'ay']
//! ```
//!
//! `preg_filter` is `preg_replace` that drops the subjects in which nothing
//! was replaced.

use crate::compile::Compiled;
use crate::errors::Error;
use crate::scan::Scanner;
use crate::{cache, errors, matches, replacement};
use phera_extension_api::value::StringBuilder;
use phera_extension_api::{
    Context, LeanPair, LocalFuture, NativeEnv, NativeError, NativeResult, PhpArray, Value, args,
};
use smallvec::SmallVec;
use std::rc::Rc;

pub(crate) fn replace(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    replacing(context, arguments, Function::Replace)
}

pub(crate) fn filter(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    replacing(context, arguments, Function::Filter)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Function {
    Replace,
    Filter,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Replace => "preg_replace",
            Self::Filter => "preg_filter",
        }
    }
}

/// The values of an array argument, or the argument itself.
pub(crate) fn values<C: FromIterator<Value>>(value: &Value) -> C {
    match &*value.deref() {
        Value::Array(array) => array.values().cloned().collect(),
        value => std::iter::once(value.clone()).collect(),
    }
}

/// How many matches PHP's `$limit` lets a pattern replace: a negative
/// limit (the default is -1) means all of them.
pub(crate) fn match_limit(limit: i64) -> usize {
    usize::try_from(limit).unwrap_or(usize::MAX)
}

struct Operation {
    function: Function,
    patterns: SmallVec<[Value; 1]>,
    replacements: SmallVec<[Value; 1]>,
    /// An array of replacements pairs up with the patterns by position (a
    /// missing one is ""); a single replacement serves every pattern.
    pairwise: bool,
    limit: usize,
    /// Matches replaced so far, over all subjects: PHP's `$count`.
    count: usize,
}

fn replacing(
    context: &mut dyn Context,
    arguments: Vec<Value>,
    function: Function,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        run(context, &arguments, function)
            .await
            .map_err(|error| context.native_call_error(function.name(), &arguments, error))
    })
}

/// The synchronous body of `preg_replace` and `preg_filter` for a call
/// whose pattern, replacement and subject are strings or arrays of
/// strings: nothing to convert, so no `__toString` to run.
///
/// ```php
/// preg_replace('/\s+/', ' ', $text, -1, $count);   // synchronous
/// preg_replace('/x/', 'y', $stringable);           // the general body
/// ```
pub(crate) fn select_replace(slots: &[Option<Value>]) -> Option<LeanPair> {
    texts_window(slots).then_some(LeanPair {
        values: replace_texts,
        window: replace_texts,
    })
}

/// [`select_replace`] for `preg_filter`.
pub(crate) fn select_filter(slots: &[Option<Value>]) -> Option<LeanPair> {
    texts_window(slots).then_some(LeanPair {
        values: filter_texts,
        window: filter_texts,
    })
}

/// Pattern, replacement and subject are texts, then maybe `$limit` and
/// the variable for `$count`.
fn texts_window(slots: &[Option<Value>]) -> bool {
    let [pattern, replacement, subject, rest @ ..] = slots else {
        return false;
    };
    [pattern, replacement, subject]
        .into_iter()
        .all(|slot| slot.as_ref().is_some_and(is_texts))
        && matches!(
            rest,
            [] | [Some(Value::Int(_))] | [Some(Value::Int(_)), Some(Value::Reference(_))]
        )
}

/// A string, or an array of strings only.
fn is_texts(value: &Value) -> bool {
    match value {
        Value::String(_) | Value::InternedStr(_) => true,
        Value::Array(values) => values
            .values()
            .all(|value| matches!(value, Value::String(_) | Value::InternedStr(_))),
        _ => false,
    }
}

fn replace_texts(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    replace_texts_as(context, arguments, Function::Replace)
}

fn filter_texts(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    replace_texts_as(context, arguments, Function::Filter)
}

fn replace_texts_as(
    context: &mut dyn NativeEnv,
    arguments: &[impl args::Slot],
    function: Function,
) -> NativeResult {
    run_texts(context, arguments, function).map_err(|error| {
        context.native_call_error(function.name(), &args::to_values(arguments), error)
    })
}

fn run_texts(
    context: &mut dyn NativeEnv,
    arguments: &[impl args::Slot],
    function: Function,
) -> NativeResult {
    let [pattern, template, subject] = [0, 1, 2].map(|index| args::value(arguments, index));
    if pattern.as_str_bytes().is_some()
        && let Some(template) = template.as_str_bytes()
        && let Some(bytes) = subject.as_str_bytes()
    {
        let mut count = 0;
        let result = if let Some(compiled) = cache::get_value(context, function.name(), pattern) {
            let result = substitute(
                &compiled,
                bytes,
                template,
                match_limit(args::int(arguments, 3).unwrap_or(-1)),
                &mut count,
            );
            errors::set(context, result.as_ref().err().copied().unwrap_or_default());
            match result {
                Ok(Some(output)) => Value::from(output),
                Ok(None) if function == Function::Replace => subject.clone(),
                _ => Value::Null,
            }
        } else {
            Value::Null
        };
        return matches::finish(arguments, 4, count, result);
    }
    let mut operation = Operation::new(arguments, function)?;
    let result = if let Some(subjects) = args::array(arguments, 2) {
        let mut output = PhpArray::new();
        for (key, value) in subjects.iter() {
            let result = operation.text_subject(context, value);
            if !result.is_null() {
                output.insert(key, result);
            }
        }
        Value::from(output)
    } else {
        operation.text_subject(context, args::value(arguments, 2))
    };
    matches::finish(arguments, 4, operation.count, result)
}

async fn run(context: &mut dyn Context, arguments: &[Value], function: Function) -> NativeResult {
    let mut operation = Operation::new(arguments, function)?;
    let result = if let Some(subjects) = args::array(arguments, 2) {
        let mut output = PhpArray::new();
        for (key, value) in subjects.iter() {
            let result = operation.subject(context, value).await?;
            if !result.is_null() {
                output.insert(key, result);
            }
        }
        Value::from(output)
    } else {
        operation
            .subject(context, args::value(arguments, 2))
            .await?
    };
    matches::finish(arguments, 4, operation.count, result)
}

impl Operation {
    fn new(arguments: &[impl args::Slot], function: Function) -> Result<Self, NativeError> {
        if args::array(arguments, 0).is_none() && args::array(arguments, 1).is_some() {
            return Err(NativeError::type_error(format!(
                "{}(): Argument #1 ($pattern) must be of type array when argument #2 \
                 ($replacement) is an array, string given",
                function.name()
            )));
        }
        Ok(Self {
            function,
            patterns: values(args::value(arguments, 0)),
            replacements: values(args::value(arguments, 1)),
            pairwise: args::array(arguments, 1).is_some(),
            limit: match_limit(args::int(arguments, 3).unwrap_or(-1)),
            count: 0,
        })
    }

    /// The replacement for the pattern at `index`.
    fn template(&self, index: usize) -> &Value {
        self.replacements
            .get(if self.pairwise { index } else { 0 })
            .unwrap_or(&Value::Null)
    }

    /// Every pattern over one subject, in turn. Null when a pattern does not
    /// compile or a match fails, and for `preg_filter` when nothing matched.
    async fn subject(&mut self, context: &mut dyn Context, value: &Value) -> NativeResult {
        let mut subject = match value.str_ref() {
            Some(string) => string.to_value(),
            None => Value::String(context.stringify(value).await?),
        };
        let count_before = self.count;
        for index in 0..self.patterns.len() {
            let pattern = context.stringify(&self.patterns[index]).await?;
            let template = context.stringify(self.template(index)).await?;
            let compiled = cache::get(context, self.function.name(), pattern.as_bytes());
            if !self.substitute(context, compiled, &mut subject, template.as_bytes()) {
                return Ok(Value::Null);
            }
        }
        Ok(self.finish_subject(subject, count_before))
    }

    /// [`Operation::subject`] when the subject, the patterns and the
    /// replacements are strings; a literal pattern is found by address.
    fn text_subject(&mut self, context: &mut dyn NativeEnv, value: &Value) -> Value {
        let mut subject = value.clone();
        let count_before = self.count;
        for index in 0..self.patterns.len() {
            let compiled = cache::get_value(context, self.function.name(), &self.patterns[index]);
            let template = self.template(index).clone();
            let template = template.as_str_bytes().unwrap_or_default();
            if !self.substitute(context, compiled, &mut subject, template) {
                return Value::Null;
            }
        }
        self.finish_subject(subject, count_before)
    }

    /// Replaces the matches of one pattern in `subject`; false when the
    /// pattern does not compile or a match fails.
    fn substitute(
        &mut self,
        context: &mut dyn NativeEnv,
        compiled: Option<Rc<Compiled>>,
        subject: &mut Value,
        template: &[u8],
    ) -> bool {
        let Some(compiled) = compiled else {
            return false;
        };
        errors::set(context, Error::None);
        let bytes = subject.as_str_bytes().unwrap_or_default();
        match substitute(&compiled, bytes, template, self.limit, &mut self.count) {
            Ok(Some(replaced)) => {
                *subject = Value::from(replaced);
                true
            }
            Ok(None) => true,
            Err(error) => {
                errors::set(context, error);
                false
            }
        }
    }

    /// The replaced subject, or null for `preg_filter` when nothing matched.
    fn finish_subject(&self, subject: Value, count_before: usize) -> Value {
        if self.function == Function::Filter && self.count == count_before {
            return Value::Null;
        }
        subject
    }
}

/// Keep no-match calls free of output storage and template scanning.
/// Once a match is known, classify the template only once per subject.
#[derive(Default)]
struct Output {
    buffer: Option<(StringBuilder, bool)>,
    copied_to: usize,
}

impl Output {
    // Let each scanner supply captures directly, without a dynamic call
    // or a branch on the type of scan for each replacement.
    #[inline(always)]
    fn append(
        &mut self,
        subject: &[u8],
        template: &[u8],
        (start, end): (usize, usize),
        capture: impl Fn(usize) -> Option<(usize, usize)>,
    ) {
        let (output, literal) = self.buffer.get_or_insert_with(|| {
            let literal = !template.iter().any(|byte| matches!(byte, b'\\' | b'$'));
            (StringBuilder::new(), literal)
        });
        if self.copied_to != start {
            output.push(&subject[self.copied_to..start]);
        }
        if *literal {
            if !template.is_empty() {
                output.push(template);
            }
        } else {
            replacement::expand(output, template, |group| {
                capture(group).map(|(from, to)| &subject[from..to])
            });
        }
        self.copied_to = end;
    }

    #[inline]
    fn finish(self, subject: &[u8]) -> Option<StringBuilder> {
        self.buffer.map(|(mut output, _)| {
            if self.copied_to != subject.len() {
                output.push(&subject[self.copied_to..]);
            }
            output
        })
    }
}

/// Replaces up to `limit` matches, counting each in `count` as it goes, so
/// that the count includes the matches before a failing one.
pub(crate) fn substitute(
    compiled: &Compiled,
    subject: &[u8],
    template: &[u8],
    limit: usize,
    count: &mut usize,
) -> Result<Option<StringBuilder>, Error> {
    if limit == 0 {
        return Ok(None);
    }
    let mut output = Output::default();
    if let Some(runs) = &compiled.runs {
        for span in runs.spans(subject).take(limit) {
            output.append(subject, template, span, |group| {
                (group == 0).then_some(span)
            });
            *count += 1;
        }
    } else {
        let mut scanner = Scanner::new(compiled, subject, 0);
        for _ in 0..limit {
            let found = scanner.next_with(|locations, _, _, span| {
                output.append(subject, template, span, |group| locations.get(group));
            });
            let Some(found) = found else { break };
            found?;
            *count += 1;
        }
    }
    Ok(output.finish(subject))
}
