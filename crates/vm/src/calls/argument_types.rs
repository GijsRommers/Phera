//! PHP parameter coercion after argument evaluation.

use super::callback_binding::ArgumentOrigin;
use crate::{Vm, types};
use phera_bytecode::{Reg, TypeId};
use phera_extension_api::{NativeEnv, NativeError, NativeResult};
use phera_value::Value;

impl Vm {
    /// Coercion of a reference updates its cell so the caller observes it.
    ///
    /// A deprecation the coercion raises ("Implicit conversion from float
    /// 1.5 to int loses precision") belongs to the callee, as in PHP, where
    /// the parameter's receive raises it: `declared_at` is where the
    /// function is declared. Only scalars take it over, and an array for a
    /// `callable` ("Callables of the form ... are deprecated"), since
    /// checking one runs no PHP code whose own diagnostics must keep their
    /// lines.
    #[inline]
    pub(crate) fn check_argument(
        &mut self,
        value: Value,
        declaration_type: &phera_bytecode::Type,
        function: &str,
        index: usize,
        parameter: (&str, Option<&crate::classes::MethodContext>),
        declared_at: crate::diagnostics::SourceLocation,
    ) -> NativeResult {
        let crate::diagnostics::SourceLocation { file, line } = self.location();
        let origin = self.argument_origin;
        let (parameter, scope) = parameter;
        let runs_no_php = match &*value.deref() {
            Value::Object(_) | Value::Resource(_) => false,
            Value::Array(_) => declaration_type
                .mask
                .intersects(phera_bytecode::TypeMask::CALLABLE),
            _ => true,
        };
        let caller_location = runs_no_php.then(|| self.diagnostic_location.replace(declared_at));
        let result = types::coerce_in_scope(
            value.deref().clone(),
            declaration_type,
            self.strict_types().into(),
            self,
            scope,
        );
        if let Some(caller_location) = caller_location {
            self.diagnostic_location = caller_location;
        }
        let result = result.map_err(|error| {
            let suffix = origin.location_suffix(&file, line);
            argument_error(error, function, index, parameter, &suffix)
        })?;
        if let Value::Reference(reference) = value {
            *reference
                .try_borrow_mut()
                .map_err(|_| internal_error!("argument reference"))? = result;
            Ok(Value::Reference(reference))
        } else {
            Ok(result)
        }
    }

    /// Whether the check of a default runs PHP code: the `__toString()` of an
    /// object for a `string`, or the autoloader for a callable's class.
    pub(crate) fn default_needs_code(&self, local: Reg, ty: TypeId) -> bool {
        let value = self.get(local);
        self.current()
            .and_then(|frame| frame.unit().types.get(ty.index()))
            .is_some_and(|declared| {
                crate::types::check_may_run_code(&value, declared)
                    && (self.needs_string_coercion(&value, declared, self.checking_of_defaults())
                        || self.needs_callable_class(&value, declared))
            })
    }

    fn checking_of_defaults(&self) -> types::TypeChecking {
        self.calling_frame()
            .is_some_and(|caller| caller.function().strict_types)
            .into()
    }

    /// `function f(int $limit = LIMIT)`: PHP checks the value of a default
    /// that is no literal as it checks an argument the caller passed. The
    /// caller's `strict_types` decides whether a scalar converts.
    pub(crate) fn check_default(&mut self, local: Reg, ty: TypeId) -> NativeResult {
        let frame = self.current().ok_or_else(|| internal_error!("frame"))?;
        let entry = frame.frame.function;
        let unit = self.code.unit(entry).clone();
        let declared = unit
            .types
            .get(ty.index())
            .ok_or_else(|| internal_error!("type"))?;
        let relative =
            self.code.cache(entry).type_scopes[ty.index()] == types::DeclarationScope::Relative;
        let context = (relative || declared.mask.intersects(phera_bytecode::TypeMask::CALLABLE))
            .then(|| frame.method())
            .flatten();
        let scoped = context
            .as_ref()
            .filter(|_| relative)
            .map(|context| crate::closure_types::parameter_type(declared, context));
        let checking = self.checking_of_defaults();
        types::coerce_in_scope(
            self.get(local),
            scoped.as_ref().unwrap_or(declared),
            checking,
            self,
            context.as_ref(),
        )
        .map_err(|error| {
            let function = self.code.function(entry);
            let name = function.locals[local.index()];
            let index = function
                .parameters
                .iter()
                .position(|parameter| parameter.name == name)
                .unwrap_or_default();
            let suffix = self.calling_frame().map_or_else(String::new, |caller| {
                let file = &self.code.unit(caller.frame.function).file;
                ArgumentOrigin::Php.location_suffix(file, caller.line())
            });
            let scope = self.current().and_then(|frame| frame.scope());
            let scope = scope.map(|scope| scope.name.as_str());
            let function = types::argument_function_name(self.code.function_name(entry), scope);
            argument_error(error, &function, index, &unit.names[name.index()], &suffix)
        })
    }
}

/// The TypeError of an argument names the function and the parameter.
fn argument_error(
    error: NativeError,
    function: &str,
    index: usize,
    parameter: &str,
    location_suffix: &str,
) -> NativeError {
    match error {
        NativeError::Throw { class, message, .. } => {
            let number = index + 1;
            let label = if parameter.is_empty() {
                String::new()
            } else {
                format!(" (${parameter})")
            };
            NativeError::throw(
                class,
                format!("{function}(): Argument #{number}{label} {message}{location_suffix}"),
            )
        }
        other => other,
    }
}
