//! Declared types: what a value must be, and how PHP converts it.

use phera_bytecode::{TypeId, TypeMask};
use phera_value::{CollectDiagnostics, Diagnostics, NumVal, Value};

use super::classes::is;
use super::frame::NONE;
use super::val::WordVal;
use super::{Res, WordVm};

impl WordVm<'_> {
    /// `get_debug_type()`: how messages name the type of a value.
    pub fn type_name(&self, value: WordVal) -> String {
        let value = self.heap.deref(value);
        if value.is_object() {
            let class = &self.classes[self.heap.object(value).class as usize].display;
            return phera_value::class_display_name(class).to_owned();
        }
        match value.type_bit() {
            TypeMask::NULL => "null",
            TypeMask::FALSE | TypeMask::TRUE => "bool",
            TypeMask::INT => "int",
            TypeMask::FLOAT => "float",
            TypeMask::STRING => "string",
            TypeMask::ARRAY => "array",
            _ => "resource",
        }
        .to_owned()
    }

    /// Makes a value fit a declared type: `Ok` with the value or what it
    /// converts to, `Err` with the value when it does not fit. The caller
    /// owns the value before and after.
    pub(super) fn coerce(
        &mut self,
        value: WordVal,
        ty: TypeId,
        strict: bool,
    ) -> Res<Result<WordVal, WordVal>> {
        let scope = if self.frames.is_empty() {
            NONE
        } else {
            self.scope()
        };
        self.coerce_in(value, ty, strict, scope)
    }

    /// The same for the type of a property or a constant: `self` in it is
    /// the class that declares the member, whatever code is running.
    pub(super) fn coerce_in(
        &mut self,
        value: WordVal,
        ty: TypeId,
        strict: bool,
        scope: u32,
    ) -> Res<Result<WordVal, WordVal>> {
        let program = self.program;
        let declared = &program.unit.types[ty.index()];
        let mask = declared.mask;
        if mask.intersects(value.type_bit()) || mask == TypeMask::MIXED {
            return Ok(Ok(value));
        }
        if value.is_object() && self.matches_classes(value, ty, scope) {
            return Ok(Ok(value));
        }
        if mask.intersects(TypeMask::ITERABLE) && self.is_iterable(value)
            || mask.intersects(TypeMask::VOID) && value.is_null()
            || mask.intersects(TypeMask::CALLABLE) && self.is_callable(value)?
        {
            return Ok(Ok(value));
        }
        if let Some(integer) = self.heap.as_int(value)
            && mask.intersects(TypeMask::FLOAT)
        {
            // Also under strict types.
            self.drop_quietly(value);
            return Ok(Ok(WordVal::float(integer as f64)));
        }
        if strict || value.is_null() || value.is_array() || value.is_resource() {
            return Ok(Err(value));
        }
        self.coerce_scalar(value, mask)
    }

    fn is_iterable(&self, value: WordVal) -> bool {
        value.is_array()
            || value.is_object()
                && self.classes[self.heap.object(value).class as usize]
                    .is(is::ITERATOR | is::AGGREGATE)
    }

    pub(super) fn is_callable(&mut self, value: WordVal) -> Res<bool> {
        match self.resolve_callable(value)? {
            None => Ok(false),
            Some(pending) => {
                for value in [pending.this, pending.closure, pending.magic] {
                    self.drop_quietly(value);
                }
                Ok(true)
            }
        }
    }

    /// Whether an object is of a class the type names. `scope` is the class
    /// that `self` means.
    pub(super) fn matches_classes(&self, value: WordVal, ty: TypeId, scope: u32) -> bool {
        let declared = &self.program.unit.types[ty.index()];
        let class = self.heap.object(value).class;
        let matches = |name: &phera_bytecode::NameId| {
            let name = self.lower_names[name.index()];
            let named = if name == self.words.self_ {
                Some(scope)
            } else if name == self.words.static_ {
                self.frames.last().map(|frame| frame.called_class)
            } else if name == self.words.parent {
                self.classes.get(scope as usize).map(|class| class.parent)
            } else {
                self.class_names.get(&name).copied()
            };
            named.is_some_and(|named| named != NONE && self.is_subclass(class, named))
        };
        if declared.display.contains('(') {
            return self.matches_alternatives(class, &declared.display);
        }
        if declared.intersection {
            return !declared.classes.is_empty() && declared.classes.iter().all(matches);
        }
        declared.classes.iter().any(matches)
    }

    /// `(A&B)|C`: whether a class has every name of one alternative.
    fn matches_alternatives(&self, class: u32, display: &str) -> bool {
        let is_a = |name: &str| {
            let lower = name.to_ascii_lowercase();
            let known = self.heap.strings.find_interned(lower.as_bytes());
            known
                .and_then(|name| self.class_names.get(&name))
                .is_some_and(|&named| self.is_subclass(class, named))
        };
        display
            .split('|')
            .any(|group| group.trim_matches(['(', ')']).split('&').all(is_a))
    }

    /// PHP's weak mode: `"5"` for an `int`, `1` for a `string`.
    pub(super) fn coerce_scalar(
        &mut self,
        value: WordVal,
        mask: TypeMask,
    ) -> Res<Result<WordVal, WordVal>> {
        if value.is_object() {
            // Only `__toString` converts, and only to a string.
            let class = self.heap.object(value).class;
            let method = self.classes[class as usize].magic.to_string;
            if !mask.intersects(TypeMask::STRING) || method.is_none() {
                return Ok(Err(value));
            }
            let text = self.to_string_value(value);
            self.drop_quietly(value);
            return text.map(Ok);
        }
        let Some(scalar) = self.to_value(value) else {
            return Ok(Err(value));
        };
        let mut diagnostics = CollectDiagnostics::default();
        let converted = weakly(&scalar, mask, &mut diagnostics);
        let reported = self.report(diagnostics);
        self.or_drop(reported, value)?;
        match converted {
            Some(converted) => {
                self.drop_quietly(value);
                Ok(Ok(self.from_value(&converted)?))
            }
            None => Ok(Err(value)),
        }
    }

    /// What a refused value is, for a message about a property.
    pub(super) fn given(&self, value: WordVal) -> String {
        match value {
            WordVal::TRUE => "true".to_owned(),
            WordVal::FALSE => "false".to_owned(),
            value => self.type_name(value),
        }
    }

    /// A type as errors write it: `self` is the name of the class.
    pub(super) fn type_display(&self, ty: TypeId, scope: u32) -> String {
        let display = &self.program.unit.types[ty.index()].display;
        let expanded = crate::types::expanded_iterable_display(display);
        let Some(class) = self.classes.get(scope as usize) else {
            return expanded;
        };
        let parent = self
            .classes
            .get(class.parent as usize)
            .map(|parent| &parent.display);
        // Names are kept apart by what cannot be in a name.
        expanded
            .split_inclusive(['|', '&', '(', ')', '?'])
            .map(|part| {
                let name = part.trim_end_matches(['|', '&', '(', ')', '?']);
                let resolved = match name.to_ascii_lowercase().as_str() {
                    "self" => Some(&class.display),
                    "parent" => parent,
                    _ => None,
                };
                resolved.map_or_else(|| part.to_owned(), |class| part.replacen(name, class, 1))
            })
            .collect()
    }

    /// A value for a typed property, or the `TypeError` for it.
    pub(super) fn coerce_property(
        &mut self,
        value: WordVal,
        ty: TypeId,
        class: u32,
        slot: u32,
    ) -> Res<WordVal> {
        let property = &self.classes[class as usize].properties[slot as usize];
        let (declaring, name) = (property.declaring, property.name);
        self.coerce_member(value, ty, declaring, name)
    }

    pub(super) fn coerce_member(
        &mut self,
        value: WordVal,
        ty: TypeId,
        declaring: u32,
        name: WordVal,
    ) -> Res<WordVal> {
        let strict = !self.frames.is_empty() && self.function().source.strict_types;
        match self.coerce_in(value, ty, strict, declaring)? {
            Ok(value) => Ok(value),
            Err(value) => {
                let given = self.given(value);
                self.drop_quietly(value);
                let message = format!(
                    "Cannot assign {given} to property {}::${} of type {}",
                    self.classes[declaring as usize].display,
                    self.text(name),
                    self.type_display(ty, declaring),
                );
                self.throw_error("TypeError", message)
            }
        }
    }
}

/// The scalar a scalar becomes for a declaration, or `None` when the types
/// do not allow it. PHP tries `int`, `float`, `string` and `bool` in this
/// order, except that a string written as a float prefers `float`.
fn weakly(value: &Value, mask: TypeMask, diagnostics: &mut CollectDiagnostics) -> Option<Value> {
    let number = value.as_str_bytes().map(phera_value::parse_numeric);
    let is_numeric = match value.as_str_bytes() {
        Some(bytes) => phera_value::is_numeric(bytes),
        None => true,
    };
    let written_as_float = number.is_some_and(|n| matches!(n.value, Some(NumVal::Float(_))));
    let int = |diagnostics: &mut CollectDiagnostics| {
        (mask.intersects(TypeMask::INT) && is_numeric)
            .then(|| weak_int(value, diagnostics))
            .flatten()
    };
    let float = |diagnostics: &mut CollectDiagnostics| {
        (mask.intersects(TypeMask::FLOAT) && is_numeric)
            .then(|| phera_value::to_float(value, diagnostics).ok())
            .flatten()
            .map(Value::Float)
    };
    let converted = if written_as_float {
        float(diagnostics).or_else(|| int(diagnostics))
    } else {
        int(diagnostics).or_else(|| float(diagnostics))
    };
    if converted.is_some() {
        return converted;
    }
    if mask.intersects(TypeMask::STRING) {
        return phera_value::to_string_value(value, diagnostics).ok();
    }
    // `false` or `true` alone in a union accepts only that one value.
    mask.contains(TypeMask::BOOL).then(|| {
        if matches!(value, Value::Float(float) if float.is_nan()) {
            diagnostics.warning("unexpected NAN value was coerced to bool".to_owned());
        }
        Value::Bool(phera_value::to_bool(value))
    })
}

/// The integer a scalar becomes for `int`: `"7"` and `2.0` do, `1e30` and
/// `NAN` do not, and `1.5` does with a deprecation.
fn weak_int(value: &Value, diagnostics: &mut CollectDiagnostics) -> Option<Value> {
    /// 2 to the power 63: the first float above every integer.
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;

    let written = value.as_str_bytes();
    let float = match (value, written.map(phera_value::parse_numeric)) {
        (Value::Float(float), _) => *float,
        (_, Some(number)) => match number.value {
            Some(NumVal::Float(float)) => float,
            _ => return phera_value::to_int(value, diagnostics).ok().map(Value::Int),
        },
        _ => return phera_value::to_int(value, diagnostics).ok().map(Value::Int),
    };
    if !(-LIMIT..LIMIT).contains(&float) {
        return None;
    }
    let int = float as i64;
    if int as f64 != float {
        diagnostics.deprecated(match written {
            Some(text) => format!(
                "Implicit conversion from float-string \"{}\" to int loses precision",
                String::from_utf8_lossy(text)
            ),
            None => format!(
                "Implicit conversion from float {} to int loses precision",
                phera_value::float_repr(float)
            ),
        });
    }
    Some(Value::Int(int))
}
