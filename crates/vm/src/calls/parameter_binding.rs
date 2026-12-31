//! Finish a filled window without moving positional parameters a second time.

use phera_value::Shared;

use phera_bytecode::ArgumentLayout;
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, PhpArray, PhpString, Value};

use crate::calls::call_view::ArgumentSlots;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::frame_extras::ArgumentFacts;
use crate::calls::prepared_call::{CallFlags, PreparedCall};
use crate::code_table::FunctionIndex;
use crate::{Vm, types};

impl Vm {
    /// Missing parameters and coercions are deferred until all argument expressions finish.
    ///
    /// Sets `announced` if this reported the callee's `#[Deprecated]`.
    pub(crate) fn bind_window(
        &mut self,
        entry: FunctionIndex,
        call: &PreparedCall,
        slots: ArgumentSlots,
        extra_named: &[(usize, PhpString)],
        announced: &mut bool,
    ) -> Result<(), NativeError> {
        let facts = self.code.facts(entry);
        let function = self.code.function(entry);
        let deferred = call.flags.contains(CallFlags::DEFERRED_CHECKS);
        if call.is_plain()
            && call.sent >= u32::from(facts.required)
            && function.argument_layout == ArgumentLayout::Fixed
        {
            return Ok(());
        }
        // Named arguments may leave a required parameter open below the last
        // one passed. PHP reports that gap before it checks any type.
        if let Some(index) = self.parameter_left_open(entry, call, slots) {
            let name = function.parameters[index].name;
            self.bound_parameter = index as u32;
            return Err(NativeError::argument_count_error(format!(
                "{}(): Argument #{} (${}) not passed",
                self.code.function_name(entry),
                index + 1,
                self.code.unit(entry).names[name.index()]
            )));
        }
        let parameters = function.parameters.len();
        if !*announced {
            *announced = self.announce_call(entry);
        }
        for index in 0..parameters {
            self.bound_parameter = index as u32;
            let parameter = &self.code.function(entry).parameters[index];
            if parameter.variadic {
                self.collect_variadic((entry, call, slots), index, extra_named)?;
                break;
            }
            let has_default = parameter.has_default;
            let value = self.registers.one(slots.slot(index)).as_slice()[0].clone();
            let Some(value) = value else {
                if has_default {
                    continue;
                }
                return Err(self.missing_argument(entry, call));
            };
            if deferred {
                let value = self.check_window_argument((entry, call), index, index, value)?;
                self.registers.put(slots.base + index, value);
            }
        }
        Ok(())
    }

    /// The first required parameter without an argument below the last one passed.
    pub(super) fn parameter_left_open(
        &self,
        entry: FunctionIndex,
        call: &PreparedCall,
        slots: ArgumentSlots,
    ) -> Option<usize> {
        let parameters = &self.code.function(entry).parameters;
        let passed = (call.counted as usize).min(parameters.len());
        parameters[..passed]
            .iter()
            .enumerate()
            .position(|(index, parameter)| {
                !parameter.has_default
                    && !parameter.variadic
                    && self.registers.one(slots.slot(index)).as_slice()[0].is_none()
            })
    }

    /// Variadics consume the parameter slot and surplus region into one PHP array.
    fn collect_variadic(
        &mut self,
        (entry, call, slots): (FunctionIndex, &PreparedCall, ArgumentSlots),
        index: usize,
        extra_named: &[(usize, PhpString)],
    ) -> Result<(), NativeError> {
        let mut values = PhpArray::new();
        let mut failure = None;
        // The names follow the positions, also when an unpacked list with
        // positions came after one with names.
        let name_of = |offset: usize| extra_named.iter().find(|(slot, _)| *slot == offset);
        let order = (index..call.sent as usize)
            .filter(|&offset| extra_named.is_empty() || name_of(offset).is_none())
            .chain(extra_named.iter().map(|&(slot, _)| slot));
        for offset in order {
            let value = self.registers.one(slots.slot(offset)).as_slice()[0]
                .clone()
                .unwrap_or_default();
            // After one that is refused, PHP keeps the others as they came:
            // the trace shows them.
            let checked = if failure.is_none() && call.flags.contains(CallFlags::DEFERRED_CHECKS) {
                self.check_window_argument((entry, call), index, offset, value.clone())
            } else {
                Ok(value.clone())
            };
            let key = name_of(offset).map(|(_, name)| ArrayKey::String(name.clone()));
            let stored = checked.as_ref().unwrap_or(&value).clone();
            match key {
                Some(key) => {
                    values.insert(key, stored);
                }
                None => {
                    values.push(stored)?;
                }
            }
            if let Err(error) = checked {
                failure = Some(error);
            }
        }
        self.registers
            .put(slots.base + index, Value::Array(Shared::new(values)));
        failure.map_or(Ok(()), Err)
    }

    /// The arguments for the variadic parameter `index`, unchecked.
    #[cold]
    pub(super) fn passed_variadic(
        &self,
        call: &PreparedCall,
        slots: ArgumentSlots,
        index: usize,
        extra_named: &[(usize, PhpString)],
    ) -> PhpArray {
        let mut values = PhpArray::new();
        for offset in index..call.sent as usize {
            let Some(value) = self.registers.one(slots.slot(offset)).as_slice()[0].clone() else {
                continue;
            };
            match extra_named.iter().find(|(slot, _)| *slot == offset) {
                Some((_, name)) => {
                    values.insert(ArrayKey::String(name.clone()), value);
                }
                None => {
                    let _ = values.push(value);
                }
            }
        }
        values
    }

    /// Relative class types use the callee's lexical scope while strictness comes from the caller.
    pub(super) fn check_window_argument(
        &mut self,
        (entry, call): (FunctionIndex, &PreparedCall),
        index: usize,
        offset: usize,
        value: Value,
    ) -> Result<Value, NativeError> {
        let parameter = &self.code.function(entry).parameters[index];
        let Some(declaration) = parameter.ty else {
            return Ok(value);
        };
        let unit = self.code.unit(entry);
        let cache = self.code.cache(entry);
        let scope = cache.type_scopes[declaration.index()];
        let declared = &unit.types[declaration.index()];
        if types::accepts_as_is(&value, declared)
            || types::closure_for_callable(&value, declared)
            || (declared.mask.intersects(phera_bytecode::TypeMask::CALLABLE)
                && crate::callables::is_public_method_pair(&self.classes, &value))
        {
            return Ok(value);
        }
        if scope == types::DeclarationScope::Absolute
            && self.matches_declared_class_type(entry, declaration, &value)
        {
            return Ok(value);
        }
        // The coercion below may run PHP code (a `__toString`), so it gets
        // its own owner of the unit instead of a borrow of the code table.
        let unit = unit.clone();
        let name = match parameter.variadic {
            true => String::new(),
            false => unit.names[parameter.name.index()].clone(),
        };
        let function_name = types::argument_function_name(
            self.code.function_name(entry),
            self.prepared_context(entry, call)
                .method()
                .as_ref()
                .map(|context| context.scope.name.as_str()),
        );
        let declared = &unit.types[declaration.index()];
        let context = (scope == types::DeclarationScope::Relative
            || declared.mask.intersects(phera_bytecode::TypeMask::CALLABLE))
        .then(|| self.prepared_context(entry, call).method())
        .flatten();
        let scoped = context
            .as_ref()
            .filter(|_| scope == types::DeclarationScope::Relative)
            .map(|context| crate::closure_types::parameter_type(declared, context));
        let ty = scoped.as_ref().unwrap_or(declared);
        let declared_at = crate::diagnostics::SourceLocation {
            file: unit.file.clone(),
            line: self.code.function(entry).parameters[index].line as usize,
        };
        self.check_argument(
            value,
            ty,
            &function_name,
            offset,
            (&name, context.as_ref()),
            declared_at,
        )
    }

    /// Arity errors keep the caller's source location and the complete supplied arity.
    pub(crate) fn missing_argument(
        &self,
        entry: FunctionIndex,
        call: &PreparedCall,
    ) -> NativeError {
        let context = self.prepared_context(entry, call).method();
        let scope = context.as_ref().map(|context| context.scope.name.as_str());
        let name = types::return_function_name(self.code.function_name(entry), scope);
        // PHP prints it as a C string, and the name of a closure of an
        // anonymous class has a NUL in it.
        let name = name.split('\0').next().unwrap_or_default();
        let supplied = call.counted;
        let function = self.code.function(entry);
        let required = function
            .parameters
            .iter()
            .filter(|parameter| !parameter.has_default && !parameter.variadic)
            .count();
        let optional = function
            .parameters
            .iter()
            .any(|parameter| parameter.has_default);
        let qualifier = if !optional { "exactly" } else { "at least" };
        let location = if self.argument_origin == ArgumentOrigin::Callback {
            String::new()
        } else {
            let location = self.location();
            format!(" in {} on line {}", location.file, location.line)
        };
        NativeError::argument_count_error(format!(
            "Too few arguments to function {}(), {supplied} passed{location} and \
             {qualifier} {required} expected",
            name,
        ))
    }

    /// How the call passed its arguments, when the frame must remember it:
    /// fewer or more arguments than parameters, or named variadic entries.
    pub(crate) fn window_argument_facts(
        &self,
        function: FunctionIndex,
        call: &PreparedCall,
    ) -> Option<ArgumentFacts> {
        let parameters = self.code.function(function).parameters.len();
        let (supplied, counted) = (call.sent as usize, call.counted as usize);
        let facts = ArgumentFacts {
            supplied: (supplied != parameters).then_some(supplied),
            count: (counted != parameters).then_some(counted),
        };
        (facts.supplied.is_some() || facts.count.is_some()).then_some(facts)
    }
}
