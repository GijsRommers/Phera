//! `$attribute->newInstance()` runs the attribute's constructor on the
//! interpreter's frame stack.
//!
//! ```php
//! #[Route('/orders', methods: ['GET'])]
//! function orders() {}
//! (new ReflectionFunction('orders'))->getAttributes()[0]->newInstance();
//! ```
//!
//! Frameworks make such objects in every request. The method is a native
//! loop of one step (`calls::native_loops`): its callback is the constructor
//! and its result the object. The constructor's window is filled from the
//! declaration here, by parameter name where the attribute names one, and a
//! parameter in between keeps the default its function gives it.
//!
//! That is for an attribute whose arguments are known values that the
//! parameters take as they are. Whatever PHP converts, evaluates, loads or
//! refuses goes through the method's async handler, with nothing changed.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{ClassKind, Reg, Visibility};
use phera_extension_api::reflection::{AttributeInfo, AttributeValue, ConstructionArguments};
use phera_extension_api::{AttributeMethod, NativeError};
use phera_value::{Object, Value};
use smallvec::SmallVec;

use crate::Vm;
use crate::calls::call_state::CallTarget;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame::Frame;
use crate::calls::frame_extras::ArgumentFacts;
use crate::calls::native_loop_callbacks::{argument_type_fits, by_value_code};
use crate::calls::native_loops::{Kind, NativeLoop};
use crate::calls::prepared_call::CallKind;
use crate::classes::{Class, Method, MethodBody, class::ClassOrigin};
use crate::code_table::FunctionIndex;
use crate::error_traces::NativeCaller;
use crate::function_facts::FunctionShape;

/// Constructor arguments by the parameter they are for.
type Bound = SmallVec<[(usize, Value); 6]>;

impl Vm {
    /// The innermost prepared call, of a method that constructs the
    /// attribute `accept` answers. `None`, with nothing changed, leaves it to
    /// the method's handler.
    #[inline(never)]
    pub(super) fn start_attribute(
        &mut self,
        destination: Reg,
        accept: AttributeMethod,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let call = *self.call_stack.top_call()?;
        let receiver = match self.call_stack.top_callee().map(|callee| &callee.target) {
            Some(CallTarget::Method { context, .. }) if call.sent == 0 => context.receiver.clone(),
            _ => None,
        };
        let Some(receiver) = receiver else {
            return Ok(None);
        };
        if self.debugger.is_some()
            || self.destructors_due()
            || !self.error_handlers.pending.is_empty()
            || (self.classes.has_lazy_objects && receiver.lazy().is_some())
            || phera_value::stack::exhausted()
            || self.call_stack.nests_too_deep(&self.code)
            || self.check_frame_limit().is_err()
        {
            return Ok(None);
        }
        let Some((class, attribute)) = accept(self, &receiver) else {
            return Ok(None);
        };
        let Some(values) = self.known_values(&attribute) else {
            return Ok(None);
        };
        let arguments = ConstructionArguments::Attribute(&attribute, &values);
        if let Some(object) = self.construct_plain_reflected(class, arguments) {
            self.call_stack.pop_call()?;
            self.registers.truncate(call.start());
            self.set(destination, object);
            return Ok(Some(None));
        }
        let Some((class, constructor, function)) = self.attribute_constructor(class) else {
            return Ok(None);
        };
        let Some(bound) = self.bind_attribute(function, &attribute, values) else {
            return Ok(None);
        };
        let Some(template) = self.classes.template(&class).cloned() else {
            return Ok(None);
        };
        let scope = match constructor.declaring == class.name {
            true => Some(class.clone()),
            false => self.classes.get(&constructor.declaring),
        };
        let Some(scope) = scope else {
            return Ok(None);
        };

        // From here on the constructor runs.
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        let site = NativeCaller::Method {
            name: "ReflectionAttribute->newInstance",
            object: receiver,
            arguments: self.call_stack.native_arguments(),
            declaration: attribute.site.clone(),
        };
        self.push_native_callback(site);
        let object = self
            .classes
            .allocate_with_properties(class.clone(), template);
        let callee = self.reflection_callee(class, scope, constructor, Some(object.clone()));
        let depth = self.call_stack.depth() + 1;
        self.call_stack.native_loops.push(NativeLoop {
            carry: Value::Object(object.clone()),
            ..NativeLoop::new(depth, destination, Kind::Construct, callee)
        });
        self.enter_constructor(function, object, bound);
        Ok(Some(None))
    }

    /// What the attribute's arguments evaluate to, unless that takes PHP
    /// code.
    fn known_values(&mut self, attribute: &AttributeInfo) -> Option<SmallVec<[Value; 6]>> {
        attribute
            .arguments
            .iter()
            .map(|(_, argument)| match argument {
                AttributeValue::Literal(value) => Some(value.clone()),
                AttributeValue::Expression(initializer) => {
                    self.ready_reflection_literal(initializer)
                }
            })
            .collect()
    }

    /// The class numbered `class` with the constructor written in PHP that
    /// makes its objects, when that runs as an ordinary frame.
    fn attribute_constructor(&self, class: u32) -> Option<(Rc<Class>, Rc<Method>, FunctionIndex)> {
        let class = self.classes.by_number(class)?;
        let constructor = class.constructor.as_ref()?;
        let MethodBody::User(function) = constructor.body else {
            return None;
        };
        let plain = class.origin == ClassOrigin::User
            && matches!(class.kind, ClassKind::Class | ClassKind::Anonymous)
            && !class.is_abstract
            && !class.is_throwable
            && class.hooks.is_none()
            && constructor.visibility == Visibility::Public
            && self.code.facts(function).shape == FunctionShape::Plain
            && by_value_code(&self.code, function);
        plain.then(|| (class.clone(), constructor.clone(), function))
    }

    /// Finds the parameter of each argument. `None` for a list or a value
    /// that PHP refuses or converts.
    fn bind_attribute(
        &self,
        function: FunctionIndex,
        attribute: &AttributeInfo,
        values: SmallVec<[Value; 6]>,
    ) -> Option<Bound> {
        let parameters = &self.code.function(function).parameters;
        let names = &self.code.unit(function).names;
        let mut bound = Bound::new();
        let mut named = false;
        for (position, ((name, _), value)) in attribute.arguments.iter().zip(values).enumerate() {
            let index = match name {
                Some(name) => {
                    named = true;
                    parameters
                        .iter()
                        .position(|it| names[it.name.index()].as_bytes() == name.as_bytes())?
                }
                None if named => return None,
                None => position,
            };
            let parameter = parameters.get(index)?;
            if bound.iter().any(|(taken, _)| *taken == index)
                || value.is_reference()
                || (parameter.ty.is_some()
                    && !argument_type_fits(&self.code, &self.classes, function, index, &value))
            {
                return None;
            }
            bound.push((index, value));
        }
        let required = usize::from(self.code.facts(function).required);
        let given = bound.iter().filter(|(index, _)| *index < required).count();
        (given == required).then_some(bound)
    }

    /// Pushes the constructor's frame, as a prepared call with the same
    /// arguments does (`Vm::enter_prepared_call`).
    fn enter_constructor(&mut self, function: FunctionIndex, object: Shared<Object>, bound: Bound) {
        let facts = self.code.facts(function);
        let parameters = usize::from(facts.parameters);
        let start = self.registers.len();
        let base = start + CallKind::Method.prefix();
        let passed = bound.iter().map(|(index, _)| index + 1).max().unwrap_or(0);
        self.registers
            .grow_to(base + crate::calls::pending::window_of(facts));
        self.registers.put_empty(start, Value::Object(object));
        for (index, value) in bound {
            self.registers.put_empty(base + index, value);
        }
        let mut frame = Frame::of_kind(function, CallKind::Method, base, None);
        frame.mark_native_loop();
        self.push_php_frame(frame);
        if passed != parameters {
            self.call_stack.current_extras_mut().arguments = ArgumentFacts {
                supplied: Some(passed),
                count: Some(passed),
            };
        }
    }
}
