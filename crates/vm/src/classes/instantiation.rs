//! Allocation prepares constructors before sends and shallow clones preserve nested handles.

use phera_bytecode::{ClassKind, Reg, SymbolId, Target};
use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::{Object, Value};

use crate::Vm;
use std::rc::Rc;

impl Vm {
    /// Resolve a compiler symbol without namespace fallback, as PHP class names require.
    pub(crate) fn class_symbol(&self, symbol: SymbolId) -> Result<String, NativeError> {
        let name = self
            .current()
            .and_then(|frame| frame.unit().symbols.get(symbol.index()))
            .map(|symbol| symbol.written.clone())
            .ok_or_else(|| internal_error!("class symbol"))?;
        let context = self.current().and_then(|frame| frame.method());
        match name.as_str() {
            "self" | "static" => {
                let context = context.ok_or_else(|| {
                    NativeError::error(format!(
                        "Cannot access \"{name}\" when no class scope is active"
                    ))
                })?;
                Ok(if name == "self" {
                    context.scope.name.clone()
                } else {
                    context.called.name.clone()
                })
            }
            "parent" => context
                .and_then(|context| context.scope.parent.clone())
                .map(|parent| parent.name.clone())
                .ok_or_else(|| {
                    NativeError::error(
                        "Cannot access \"parent\" when current class scope has no parent",
                    )
                }),
            _ => Ok(name),
        }
    }

    /// Literal class cache is keyed by unit/symbol, filled after successful lookup.
    /// Relative keywords bypass it. Linked classes cannot be replaced in a request,
    /// and the unit/class owners keep identities alive until request teardown.
    /// Populate defaults root-first before resolving the inherited constructor.
    pub(crate) fn new_object(&mut self, symbol: SymbolId) -> Result<(), NativeError> {
        let frame = self.current().ok_or_else(|| internal_error!("new site"))?;
        let written = &frame
            .unit()
            .symbols
            .get(symbol.index())
            .ok_or_else(|| internal_error!("new symbol"))?
            .written;
        if matches!(written.as_str(), "self" | "parent" | "static") {
            return match self.symbol_class(symbol)? {
                Some(class) => self.new_linked_object(class),
                None => self.new_named_object(&self.class_symbol(symbol)?),
            };
        }
        let class = match self
            .code
            .unit_symbol_class(frame.frame.function, symbol, &self.classes)
        {
            Some(class) => class.clone(),
            None => self
                .classes
                .get(written)
                .ok_or_else(|| Self::class_miss(written, "Class"))?,
        };
        self.new_linked_object(class)
    }

    /// Computed and literal allocation share defaults, visibility and abstract checks.
    pub(crate) fn new_named_object(&mut self, name: &str) -> Result<(), NativeError> {
        let class = self
            .classes
            .get(name)
            .ok_or_else(|| Self::class_miss(name, "Class"))?;
        self.new_linked_object(class)
    }

    /// Mirrors named allocation after lookup; visibility and abstract checks stay shared.
    pub(crate) fn new_linked_object(&mut self, class: Rc<super::Class>) -> Result<(), NativeError> {
        if class.origin == crate::classes::class::ClassOrigin::Closure {
            return Err(NativeError::error(
                "Instantiation of class Closure is not allowed",
            ));
        }
        if class.name == "Generator" {
            return Err(NativeError::error(
                crate::generators::class::INSTANTIATION_ERROR,
            ));
        }
        if matches!(class.kind, ClassKind::Interface | ClassKind::Trait) {
            let kind = if class.kind == ClassKind::Trait {
                "trait"
            } else {
                "interface"
            };
            return Err(NativeError::error(format!(
                "Cannot instantiate {kind} {}",
                class.display_name()
            )));
        }
        if class.is_abstract {
            return Err(NativeError::error(format!(
                "Cannot instantiate abstract class {}",
                class.display_name()
            )));
        }
        if class.kind == ClassKind::Enum {
            return Err(NativeError::error(format!(
                "Cannot instantiate enum {}",
                class.display_name()
            )));
        }
        Self::check_script_construction(&class)?;
        let properties = if let Some(template) = self.classes.template(&class) {
            template.clone()
        } else {
            let mut properties = phera_value::Properties::for_class(&*class);
            for property in &class.defaults {
                if property.initialized {
                    let value = if let Some(initializer) = &property.initializer {
                        self.evaluate_property_initializer(initializer, property)?
                    } else {
                        property.value.clone()
                    };
                    properties.insert(property.key.clone(), value);
                }
            }
            self.classes.keep_template(&class, properties.clone());
            properties
        };
        let object = self
            .classes
            .allocate_with_properties(class.clone(), properties);
        if class.is_throwable {
            self.initialize_throwable(&object, crate::exceptions::TraceOrigin::Construction)?;
        }
        let Some(constructor) = class.constructor.clone() else {
            self.prepare_constructed_object(object);
            return Ok(());
        };
        if constructor.visibility == phera_bytecode::Visibility::Public
            && let Some(scope) = super::method_lookup::declaring_class(&class, &constructor)
        {
            if class.is_throwable && self.construct_directly(&constructor, &object) {
                return Ok(());
            }
            let resolved = super::method_lookup::ResolvedMethod {
                method: constructor,
                scope,
            };
            let invocation = super::Invocation::Constructor;
            return self.prepare_resolved_method(class, Some(object), resolved, invocation);
        }
        let prepared = self.prepare_method(
            class,
            Some(object.clone()),
            "__construct",
            super::Invocation::Constructor,
        );
        // A constructor that may not be called leaves an object that was
        // never constructed: PHP runs no destructor for it.
        if prepared.is_err() {
            object.mark_destructed();
        }
        prepared
    }

    /// `new Exception($message)` with arguments that are at hand: runs the
    /// built-in constructor on them and goes on after its `Call`. `false`
    /// with nothing changed when the arguments have to be evaluated or
    /// converted first.
    fn construct_directly(&mut self, constructor: &super::Method, object: &Shared<Object>) -> bool {
        use crate::calls::native_signature::{DIRECT_SITE_ARGUMENTS, direct_site, run_direct};
        use phera_bytecode::Instruction as I;
        let super::MethodBody::Native(entry) = constructor.body else {
            return false;
        };
        let Some(frame) = self.current() else {
            return false;
        };
        let (function, base, start) = (frame.frame.function, frame.base(), frame.ip());
        let code = self.code.instructions(function);
        let mut arguments: [Option<Value>; DIRECT_SITE_ARGUMENTS] = [None, None, None];
        let mut count = 0;
        let destination = loop {
            let value = match code.get(start + count) {
                Some(
                    &(I::SendLocal { local: src }
                    | I::SendValue { src, .. }
                    | I::SendTake { src, .. }),
                ) => match self.registers.stored_at(base + src.index()) {
                    Some(Some(value)) if !value.is_reference() => value.clone(),
                    _ => return false,
                },
                Some(I::SendConst { constant }) => {
                    match self.code.cache(function).constants.get(constant.index()) {
                        Some(literal) => literal.clone(),
                        None => return false,
                    }
                }
                Some(&I::Call { dst, .. }) => break dst,
                _ => return false,
            };
            let Some(argument) = arguments.get_mut(count) else {
                return false;
            };
            *argument = Some(value);
            count += 1;
        };
        let Some((handler, masks)) = direct_site(entry, count) else {
            return false;
        };
        if run_direct((handler, &masks), object, &arguments[..count]).is_none() {
            return false;
        }
        for ip in start..start + count {
            if let Some(&I::SendTake { src, .. }) = code.get(ip) {
                drop(self.registers.take_defined(base + src.index()));
            }
        }
        self.set(destination, Value::Object(object.clone()));
        self.jump(phera_bytecode::Target((start + count + 1) as u32))
            .is_ok()
    }

    pub(crate) fn check_script_construction(class: &super::Class) -> Result<(), NativeError> {
        if let Some(message) = class
            .hooks
            .as_ref()
            .and_then(|hooks| hooks.construction_error)
        {
            return Err(NativeError::error(message));
        }
        Ok(())
    }

    /// Unknown names simply fail membership tests rather than raising a missing-class error.
    pub(crate) fn instance_of(
        &mut self,
        destination: Reg,
        source: Reg,
        symbol: SymbolId,
    ) -> Result<(), NativeError> {
        let matches = self.instance_of_symbol(source, symbol)?;
        self.set(destination, Value::Bool(matches));
        Ok(())
    }

    /// `$value instanceof Name`. Only an object is an instance: for any
    /// other value the name is not even resolved, so `self` outside a
    /// class raises no error there, as in PHP.
    fn instance_of_symbol(&mut self, source: Reg, symbol: SymbolId) -> Result<bool, NativeError> {
        let value = self.read_local(source);
        if !matches!(value, Value::Object(_)) {
            return Ok(false);
        }
        let class = self.symbol_class(symbol)?;
        Ok(self.is_instance(&value, class.as_deref()))
    }

    /// Whether `value` is an object of `target`, a class extending it or
    /// one implementing it, by the classes' numbers: no name is compared.
    fn is_instance(&self, value: &Value, target: Option<&super::Class>) -> bool {
        let (Value::Object(object), Some(target)) = (value, target) else {
            return false;
        };
        match object.class.as_any().downcast_ref::<super::Class>() {
            Some(class) => class.derives_from_index(target.index),
            None => self
                .classes
                .get_ref(object.class.name())
                .is_some_and(|class| class.derives_from_index(target.index)),
        }
    }

    /// The class a class symbol of the running code names, without copying
    /// or hashing its name: `self`, `static` and `parent` as the frame sees
    /// them, any other name by its key. `Ok(None)` for a name no class of
    /// the request has (nothing is autoloaded); PHP's error for a relative
    /// name the frame has no class for.
    pub(crate) fn symbol_class(
        &self,
        symbol: SymbolId,
    ) -> Result<Option<Rc<super::Class>>, NativeError> {
        match self.relative_class(symbol) {
            Some(Some(class)) => return Ok(Some(class)),
            // PHP's error, or the class a trait method's own name means.
            Some(None) => return Ok(self.classes.get(&self.class_symbol(symbol)?)),
            None => {}
        }
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("class symbol"))?;
        if let Some(class) =
            self.code
                .unit_symbol_class(frame.frame.function, symbol, &self.classes)
        {
            return Ok(Some(class.clone()));
        }
        let written = &frame
            .unit()
            .symbols
            .get(symbol.index())
            .ok_or_else(|| internal_error!("class symbol"))?
            .written;
        Ok(self.classes.get(written))
    }

    /// The four `instanceof` branches, out of line: one arm of `execute`
    /// leads here, so that its other arms keep their shape.
    #[cold]
    #[inline(never)]
    pub(crate) fn instance_of_branches(
        &mut self,
        instruction: phera_bytecode::Instruction,
        work: &mut usize,
    ) -> Result<(), NativeError> {
        use phera_bytecode::Instruction as I;
        match instruction {
            I::InstanceOfBranch { src, class, target } => {
                self.instance_of_branch(src, class, target, false, work)
            }
            I::InstanceOfBranchIf { src, class, target } => {
                self.instance_of_branch(src, class, target, true, work)
            }
            I::DynamicInstanceOfBranch { src, class, target } => {
                self.dynamic_instance_of_branch(src, class, target, false, work)
            }
            I::DynamicInstanceOfBranchIf { src, class, target } => {
                self.dynamic_instance_of_branch(src, class, target, true, work)
            }
            _ => Err(internal_error!("instanceof branch")),
        }
    }

    /// `instanceof` whose answer only decides a jump: compute it exactly as
    /// `instance_of` does, then jump when it equals `when`.
    fn instance_of_branch(
        &mut self,
        source: Reg,
        symbol: SymbolId,
        target: Target,
        when: bool,
        work: &mut usize,
    ) -> Result<(), NativeError> {
        let matches = self.instance_of_symbol(source, symbol)?;
        if matches == when {
            if self.backward(target) {
                *work += 1;
            }
            self.jump(target)?;
        }
        Ok(())
    }

    /// $this is not a local variable and is unavailable in a static/global frame.
    pub(crate) fn fetch_this(&mut self, destination: Reg) -> Result<(), NativeError> {
        let receiver = self
            .current()
            .and_then(|frame| frame.this().cloned())
            .ok_or_else(|| NativeError::error("Using $this when not in object context"))?;
        self.set(destination, Value::Object(receiver));
        Ok(())
    }
}

impl Vm {
    /// The class a relative symbol names in the running frame: `self`,
    /// `static`, `parent`, or a trait method's own class. `Some(None)` when
    /// the frame has no such class; `None` for a symbol that names a class
    /// by its name.
    pub(crate) fn relative_class(&self, symbol: SymbolId) -> Option<Option<Rc<super::Class>>> {
        let frame = self.current()?;
        let name = &frame.unit().symbols.get(symbol.index())?.written;
        Some(match name.as_str() {
            phera_bytecode::TRAIT_CLASS_NAME => self
                .code
                .facts(frame.frame.function)
                .class()
                .map(|class| self.classes.class(class))
                .or_else(|| frame.scope())
                .cloned(),
            "self" => frame.scope().cloned(),
            "static" => frame.called(),
            "parent" => frame.scope().and_then(|scope| scope.parent.clone()),
            _ => return None,
        })
    }

    /// Mirrors class_symbol's binding rules while sharing immutable PHP name strings.
    pub(crate) fn class_symbol_value(&self, symbol: SymbolId) -> Result<Value, NativeError> {
        match self.relative_class(symbol) {
            Some(Some(class)) => Ok(class.name_value.clone()),
            // Preserve exact diagnostics for missing relative scopes in the resolver.
            Some(None) => self.class_symbol(symbol).map(Value::from),
            None => self
                .current()
                .and_then(|frame| frame.cache().class_names.get(symbol.index()).cloned())
                .ok_or_else(|| internal_error!("class name cache")),
        }
    }
}
