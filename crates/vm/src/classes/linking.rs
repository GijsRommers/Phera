//! Native and source declarations inherit the same runtime tables before objects are allocated.

use std::{rc::Rc, sync::Arc};

use phera_bytecode::{ClassId, ClassKind, CompiledUnit, Visibility};
use phera_extension_api::NativeError;

use super::{Class, Method, MethodBody};
use crate::autoload::{ClassMiss, PendingClass, PendingPublication};
use crate::{Vm, code_table::FunctionIndex};

impl Vm {
    /// Hoist only declarations whose dependencies are available; deferred ones execute normally.
    pub(crate) fn hoist_classes(
        &mut self,
        unit: &Arc<CompiledUnit>,
        unit_first: FunctionIndex,
    ) -> Result<(), NativeError> {
        for &index in &unit.hoisted_classes {
            let declaration = &unit.classes[index.index()];
            if declaration.interfaces.is_empty()
                && declaration.parent.is_none_or(|parent| {
                    let parent = self.code.unit_symbol_key(unit_first, parent);
                    self.classes.by_key(parent).is_some()
                })
            {
                if self
                    .classes
                    .by_key(self.code.unit_class_key(unit_first, index))
                    .is_some()
                {
                    continue;
                }
                if let Err(error) = self.link_new_class(unit, unit_first, index) {
                    if ClassMiss::is(&error) {
                        continue;
                    }
                    return Err(error);
                }
                Rc::make_mut(&mut self.prelinked_classes)
                    .insert((Arc::as_ptr(unit) as usize, index.index()));
            }
        }
        Ok(())
    }

    /// Declares class `index` of `unit` if its name is free and another
    /// request linked the same class. `false` has done nothing.
    pub(crate) fn declare_known_class(
        &mut self,
        unit: &Arc<CompiledUnit>,
        unit_first: FunctionIndex,
        index: ClassId,
    ) -> bool {
        let key = self.code.unit_class_key(unit_first, index);
        if self.classes.by_key(key).is_some() {
            return false;
        }
        let Reuse::Entry(entry) = self.reusable_entry(unit, unit_first, index) else {
            return false;
        };
        if !entry.awaits.is_empty() {
            return false;
        }
        self.renew_functions(&entry, unit, unit_first, index);
        self.classes.declare_entry(entry.class.clone());
        true
    }

    /// Runtime declarations are not idempotent; only the exact prelinked instruction is skipped.
    pub(crate) fn declare_class(&mut self, index: ClassId) -> Result<(), NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("class frame"))?;
        let unit_first = self.code.facts(frame.frame.function).unit_first;
        let unit = frame.unit().clone();
        if self
            .prelinked_classes
            .contains(&(Arc::as_ptr(&unit) as usize, index.index()))
        {
            Rc::make_mut(&mut self.prelinked_classes)
                .remove(&(Arc::as_ptr(&unit) as usize, index.index()));
            return Ok(());
        }
        let declaration = &unit.classes[index.index()];
        if let Some(existing) = self
            .classes
            .by_key(self.code.unit_class_key(unit_first, index))
        {
            if declaration.kind == ClassKind::Anonymous {
                return Ok(());
            }
            return Err(super::declaration_errors::link_failure(
                &unit,
                index,
                NativeError::error(self.class_redeclaration_message(existing, &existing.name)),
            ));
        }
        self.link_new_class(&unit, unit_first, index)
            .map_err(|error| ClassMiss::during_declaration(error, &unit, index))
    }

    /// The caller has checked that the declaration's name is available.
    pub(crate) fn link_new_class(
        &mut self,
        unit: &Arc<CompiledUnit>,
        unit_first: FunctionIndex,
        index: ClassId,
    ) -> Result<(), NativeError> {
        match self.reusable_entry(unit, unit_first, index) {
            Reuse::Entry(entry) => {
                self.renew_functions(&entry, unit, unit_first, index);
                if entry.awaits.is_empty() {
                    self.classes.declare_entry(entry.class.clone());
                    return Ok(());
                }
                return Err(ClassMiss::method_signatures(PendingClass {
                    class: entry.class.clone(),
                    unit: unit.clone(),
                    methods: entry.awaits.clone(),
                    requested: Default::default(),
                    publication: PendingPublication::RetryLink.into(),
                }));
            }
            Reuse::Missing(written, kind) => {
                let error = Self::class_miss(written, kind);
                return Err(super::declaration_errors::link_failure(unit, index, error));
            }
            Reuse::Link => {}
        }
        self.classes.begin_link();
        self.code.begin_imports();
        let raised = self.diagnostic_reporter.raised;
        let linked = self.link_class_body(unit, unit_first, index);
        let (dependencies, position) = self.classes.end_link();
        let imports = self.code.end_imports();
        let declaration = &unit.classes[index.index()];
        let (class, awaits, failure) = match linked {
            Ok(()) => (
                position.and_then(|position| self.classes.at_position(position)),
                Rc::default(),
                None,
            ),
            Err(mut error) => {
                if dependencies.is_none() || self.diagnostic_reporter.raised != raised {
                    ClassMiss::keep_pending_shape(&mut error);
                }
                let (class, awaits) = ClassMiss::pending(&error)
                    .filter(|waiting| !waiting.methods.is_empty())
                    .map(|waiting| (waiting.class.clone(), waiting.methods.clone()))
                    .unzip();
                let failure = super::declaration_errors::link_failure(unit, index, error);
                (class, awaits.unwrap_or_default(), Some(failure))
            }
        };
        // A class whose linking raised a diagnostic is linked by each request
        // that declares it, so that each sees the diagnostic (and runs its
        // handler); an anonymous class is the request's. An enum is shared
        // like any class: its case objects are the request's, made on first
        // use (`EnumCases`). Only a file revision from the code cache has a
        // number to key the entry by: `eval`'d code's classes are the request's.
        // So is a class made of one of these: the next request has another
        // parent, which can have the same number.
        let shared = raised == self.diagnostic_reporter.raised
            && unit.metadata.is_some()
            && declaration.kind != ClassKind::Anonymous;
        if shared
            && let Some(dependencies) = dependencies
            && let Some(position) = position
            && let Some(class) = class
            && let Some(held) = self.classes.outside_worker(&class, &dependencies)
        {
            for (number, _, _) in &imports {
                self.code.keep_import(*number);
            }
            self.classes.worker().add(
                unit,
                index.index() as u32,
                position,
                super::worker_classes::EntryFacts {
                    class,
                    lowercase_name: declaration.name.to_ascii_lowercase(),
                    dependencies,
                    imports,
                    held,
                    awaits,
                },
            );
        } else if let Some(position) = position {
            self.classes.lease_position(position);
            if failure.is_none() {
                let key = declaration.name.to_ascii_lowercase();
                self.classes.own_name(&key, position);
            }
        }
        failure.map_or(Ok(()), Err)
    }

    /// A class another request of the worker linked from this declaration,
    /// usable here: every class name its linking looked up is the same class
    /// (or no class) in this request.
    ///
    /// An entry whose lookups match up to a parent, interface or trait of the
    /// declaration that is not declared yet in this request is the common
    /// case of a class the request declares before what it extends (an
    /// autoloader loads `Manager` before its trait). Linking it again would
    /// make the same lookups and miss at that name, so the miss is raised
    /// here, as linking raises it: the autoloader declares the name, and the
    /// declaration then finds the entry usable.
    fn reusable_entry<'a>(
        &self,
        unit: &'a Arc<CompiledUnit>,
        unit_first: FunctionIndex,
        index: ClassId,
    ) -> Reuse<'a> {
        let declaration = &unit.classes[index.index()];
        let missing = std::cell::Cell::new(None);
        let found = self
            .classes
            .worker()
            .find_entry(unit, index.index() as u32, |entry| {
                let (mut waits, mut absent) = (false, false);
                for (key, number) in &entry.dependencies {
                    let now = self.classes.resolve_number(*key);
                    absent |= number.is_none();
                    if now == *number {
                        continue;
                    }
                    if now.is_some() || missing.get().is_some() {
                        return false;
                    }
                    let inherited = self.inherited_dependency(unit, unit_first, declaration, *key);
                    if inherited.is_some() {
                        missing.set(inherited);
                        return false;
                    }
                    // Only a signature names it: linking goes on, and can
                    // still miss a trait.
                    waits = true;
                }
                !waits
                    && entry.held.iter().all(|held| {
                        let now = self.classes.by_number(held.index.number());
                        now.is_some_and(|now| Rc::ptr_eq(now, held))
                    })
                    && !(absent && self.inherits_from_pending_type(&entry.dependencies))
            });
        match (found, missing.take()) {
            (Some(entry), _) => Reuse::Entry(entry),
            (None, Some((written, kind))) => Reuse::Missing(written, kind),
            (None, None) => Reuse::Link,
        }
    }

    /// Writes what linking records in the request again, for a class that
    /// another request linked: its methods' class scope and its composed
    /// trait methods.
    fn renew_functions(
        &mut self,
        entry: &super::worker_classes::EntryFacts,
        unit: &Arc<CompiledUnit>,
        unit_first: FunctionIndex,
        index: ClassId,
    ) {
        let class = &entry.class;
        let declaration = &unit.classes[index.index()];
        for method in &declaration.methods {
            let function = self.code.declared(unit_first, method.function.index());
            self.code.set_declaring_class(function, class.index);
        }
        for property in &declaration.properties {
            if let Some(hooks) = &property.hooks {
                for hook in hooks.get.iter().chain(&hooks.set) {
                    let function = self.code.declared(unit_first, hook.function.index());
                    self.code.set_declaring_class(function, class.index);
                }
            }
        }
        for import in &entry.imports {
            self.code.write_import(import, class.index);
        }
    }

    /// Structural declaration failures are fatal; missing dependencies remain catchable Errors.
    fn link_class_body(
        &mut self,
        unit: &Arc<CompiledUnit>,
        unit_first: FunctionIndex,
        declaration_index: ClassId,
    ) -> Result<(), NativeError> {
        let declaration = &unit.classes[declaration_index.index()];
        let name = &declaration.name;
        let parent = declaration
            .parent
            .map(|symbol| {
                let parent_name = &unit.symbols[symbol.index()].written;
                self.class_for_inheritance(parent_name)
                    .ok_or_else(|| Self::class_miss(parent_name, "Class"))
            })
            .transpose()?;
        if let Some(parent) = &parent {
            let display = name.split('\0').next().unwrap_or(name);
            if parent.kind == ClassKind::Enum {
                return Err(NativeError::error(format!(
                    "Class {display} cannot extend enum {}",
                    parent.display_name()
                )));
            }
            if parent.is_final {
                return Err(NativeError::error(format!(
                    "Class {display} cannot extend final class {}",
                    parent.display_name()
                )));
            }
            if parent.kind == ClassKind::Interface {
                return Err(NativeError::error(format!(
                    "Class {display} cannot extend interface {}",
                    parent.display_name()
                )));
            }
            if parent.kind == ClassKind::Trait {
                return Err(NativeError::error(format!(
                    "Class {display} cannot extend trait {}",
                    parent.display_name()
                )));
            }
            if declaration.is_readonly != parent.is_readonly {
                let (child, inherited) = if declaration.is_readonly {
                    ("Readonly", "non-readonly")
                } else {
                    ("Non-readonly", "readonly")
                };
                return Err(NativeError::error(format!(
                    "{child} class {display} cannot extend {inherited} class {}",
                    parent.display_name()
                )));
            }
        }
        let mut interfaces = declaration
            .interfaces
            .iter()
            .map(|symbol| {
                let interface_name = &unit.symbols[symbol.index()].written;
                let interface = self
                    .class_for_inheritance(interface_name)
                    .ok_or_else(|| Self::class_miss(interface_name, "Interface"))?;
                if interface.kind != ClassKind::Interface {
                    return Err(NativeError::error(format!(
                        "{name} cannot implement {interface_name} - it is not an interface"
                    )));
                }
                Ok(interface)
            })
            .collect::<Result<Vec<_>, NativeError>>()?;
        let mut seen = std::collections::HashSet::new();
        if let Some(duplicate) = interfaces
            .iter()
            .find(|interface| !seen.insert(interface.index))
        {
            let kind = declaration.kind.description();
            return Err(NativeError::error(format!(
                "{kind} {name} cannot implement previously implemented interface {}",
                duplicate.name
            )));
        }
        self.link_enum_interfaces(declaration, &mut interfaces)?;
        if declaration.kind != ClassKind::Interface
            && interfaces
                .iter()
                .any(|interface| interface.is_a("Throwable"))
            && parent
                .as_ref()
                .is_none_or(|parent| !parent.is_a("Throwable"))
        {
            if declaration.kind == ClassKind::Enum {
                return Err(NativeError::error(format!(
                    "Enum {name} cannot implement interface Throwable"
                )));
            }
            return Err(NativeError::error(format!(
                "Class {name} cannot implement interface Throwable, extend Exception or \
                 Error instead"
            )));
        }
        use super::operations::ClassOperations;
        let operations = ClassOperations::link(name, parent.as_deref(), &interfaces);
        if !matches!(declaration.kind, ClassKind::Trait | ClassKind::Interface) {
            let name = super::trait_methods::display(name);
            let iterator = operations.has(ClassOperations::ITERATOR);
            let aggregate = operations.has(ClassOperations::AGGREGATE);
            if iterator && aggregate {
                return Err(NativeError::error(format!(
                    "Class {name} cannot implement both Iterator and IteratorAggregate at the same time"
                )));
            }
            if operations.has(ClassOperations::TRAVERSABLE)
                && !iterator
                && !aggregate
                && !declaration.is_abstract
                && parent.as_ref().is_none_or(|parent| {
                    !parent.operations.has(ClassOperations::TRAVERSABLE) || parent.is_abstract
                })
            {
                let kind = declaration.kind.description();
                return Err(NativeError::Unwind(phera_extension_api::Unwind(Box::new(
                    crate::error_traces::DeclarationFailure {
                        message: format!(
                            "{kind} {name} must implement interface Traversable as part of either Iterator or IteratorAggregate"
                        ),
                        file: "Unknown".into(),
                        line: 0,
                    },
                ))));
            }
        }
        let mut methods = super::methods_in_order::Methods::default();
        let inherited_methods = parent.as_ref().map(|class| &class.methods);
        let mut pending = Vec::new();
        for method in &declaration.methods {
            let method_name = &unit.names[method.name.index()];
            let linked = Rc::new(Method {
                signature: std::cell::OnceCell::new(),
                name: method_name.clone(),
                declaring: name.clone(),
                visibility: method.visibility,
                is_static: method.is_static,
                is_final: method.is_final,
                is_abstract: method.is_abstract,
                body: MethodBody::User(self.code.declared(unit_first, method.function.index())),
            });
            let key = method_name.to_ascii_lowercase();
            if unit.has_link_attributes
                && unit
                    .function_metadata
                    .get(method.function.index())
                    .is_some_and(|metadata| {
                        crate::attribute_diagnostics::attribute(
                            &metadata.declaration.attributes,
                            "Override",
                        )
                        .is_some()
                    })
                && inherited_methods
                    .and_then(|methods| methods.get(&key))
                    .is_none_or(|method| method.visibility == Visibility::Private)
                && !interfaces
                    .iter()
                    .any(|interface| interface.methods.contains_key(&key))
            {
                return Err(super::declaration_errors::method_failure(
                    &self.code,
                    &linked,
                    NativeError::error(format!(
                        "{name}::{method_name}() has #[\\Override] attribute, but no matching parent method exists"
                    )),
                ));
            }
            if let Some((all, inherited)) =
                inherited_methods.and_then(|all| Some((all, all.get(&key)?)))
            {
                let required = (key == "__construct")
                    .then(|| required_constructor(parent.as_deref()))
                    .flatten();
                for inherited in [Some(inherited), required].into_iter().flatten() {
                    super::inheritance_checks::check_override(name, inherited, &linked)
                        .map_err(|error| self.magic_override_error(&linked, error))?;
                }
                let prototype = if key == "__construct" && !inherited.is_abstract {
                    abstract_constructor(parent.as_deref()).unwrap_or(inherited)
                } else {
                    inherited
                };
                if let Some(miss) = self.check_method_contract(prototype, &linked, unit)? {
                    pending.push(((0, all.position(inherited)), miss));
                }
            }
            methods.insert(key, linked);
        }
        let mut enum_info = self.install_enum_methods(declaration, &mut methods)?;
        let traits = self.resolve_traits(declaration)?;
        if !traits.is_empty() {
            let trait_variance = self.compose_trait_methods(
                (declaration, unit),
                &traits,
                &mut methods,
                inherited_methods,
            )?;
            // PHP checks concrete trait imports in the same parent-method order
            // as methods written on the class, then checks the trait requirements.
            pending.extend(
                trait_variance
                    .overrides
                    .into_iter()
                    .map(|(position, miss)| ((0, position), miss)),
            );
            pending.extend(
                trait_variance
                    .requirements
                    .into_iter()
                    .map(|miss| ((1, 0), miss)),
            );
        } else if let Some(inherited) = inherited_methods {
            methods.inherit(inherited);
        }
        if enum_info.is_some() {
            super::enums::check_magic_methods(name, &methods)?;
        }
        if declaration.kind != ClassKind::Trait
            && let Some(method) = methods.get("__tostring")
        {
            if method.visibility != Visibility::Public
                && let MethodBody::User(function) = method.body
            {
                let file = self.code.unit(function).file.clone();
                let line = self.code.function(function).definition_line as usize;
                let message = format!(
                    "Access level to {}::{}() must be public (as in class Stringable)",
                    phera_value::class_display_name(&method.declaring),
                    method.name
                );
                return Err(NativeError::Unwind(phera_extension_api::Unwind(Box::new(
                    crate::error_traces::DeclarationFailure {
                        message,
                        file,
                        line,
                    },
                ))));
            }
            if !interfaces
                .iter()
                .any(|interface| interface.is_a("Stringable"))
                && !parent
                    .as_ref()
                    .is_some_and(|parent| parent.is_a("Stringable"))
                && let Some(stringable) = self.classes.get("Stringable")
            {
                interfaces.push(stringable);
            }
        }
        for (index, interface) in interfaces.iter().enumerate() {
            for (position, method) in interface.methods.values().enumerate() {
                let method_name = &method.name.to_ascii_lowercase();
                if let Some(implementation) = methods.get(method_name) {
                    let native = matches!(method.body, MethodBody::Native(entry) if entry.return_type.is_some());
                    if native
                        || matches!(declaration.kind, ClassKind::Enum | ClassKind::Anonymous)
                        || !traits.is_empty()
                        // A constructor may differ from the parent's.
                        || method_name == "__construct"
                    {
                        super::inheritance_checks::check_override(
                            super::trait_methods::display(name),
                            method,
                            implementation,
                        )
                        .map_err(|error| {
                            if native {
                                super::declaration_errors::method_failure(
                                    &self.code,
                                    implementation,
                                    error,
                                )
                            } else {
                                error
                            }
                        })?;
                    }
                    if let Some(miss) = self.check_method_contract(method, implementation, unit)? {
                        pending.push(((index + 2, position), miss));
                    }
                }
            }
            methods.inherit(&interface.methods);
        }
        super::inheritance_checks::check_abstract(
            name,
            declaration.kind,
            declaration.is_abstract,
            declaration.is_final,
            &methods,
        )?;
        let hooks = super::operations::user_hooks(&methods, parent.as_deref(), operations);
        let mut constants =
            self.link_class_constants(declaration, unit, unit_first, parent.as_ref(), &interfaces)?;
        let (mut defaults, mut static_properties) = self.link_class_properties(
            declaration,
            unit,
            unit_first,
            parent.as_ref(),
            &interfaces,
        )?;
        if !traits.is_empty() {
            self.compose_trait_members(
                declaration,
                unit,
                &traits,
                &mut defaults,
                &mut static_properties,
                &mut constants,
            )?;
        }
        if declaration.kind != ClassKind::Trait {
            self.check_trait_property_overrides(
                declaration,
                unit,
                &traits,
                parent.as_deref(),
                &interfaces,
            )?;
            for property in defaults
                .iter()
                .filter(|property| property.declaring == *name)
            {
                self.check_hook_overrides(property, parent.as_deref(), &interfaces)?;
            }
        }
        self.link_property_contracts(declaration, unit, &interfaces, &mut defaults)?;
        if let Some(enum_info) = &mut enum_info {
            self.link_enum_members(
                declaration,
                unit,
                enum_info,
                &mut defaults,
                &static_properties,
                &mut constants,
            )?;
        }
        let allows_dynamic_properties = declaration.allows_dynamic_properties
            || parent
                .as_ref()
                .is_some_and(|parent| parent.allows_dynamic_properties);
        let is_throwable = parent.as_ref().is_some_and(|parent| parent.is_throwable)
            || interfaces.iter().any(|interface| interface.is_throwable);
        let index = self.classes.next_index();
        for method in &declaration.methods {
            let function = self.code.declared(unit_first, method.function.index());
            self.code.set_declaring_class(function, index);
        }
        for property in &declaration.properties {
            if let Some(hooks) = &property.hooks {
                for hook in hooks.get.iter().chain(&hooks.set) {
                    let function = self.code.declared(unit_first, hook.function.index());
                    self.code.set_declaring_class(function, index);
                }
            }
        }
        let declaration_location = Some((unit_first, declaration_index));
        let operations = operations.with_native_dimensions(hooks.as_deref(), &methods);
        let layout = super::class::property_layout(&defaults);
        let property_template = super::class::property_template(&defaults, layout.as_ref());
        let class = Rc::new_cyclic(|identity| Class {
            index,
            property_access: hooks.as_ref().and_then(|hooks| hooks.property_access),
            hooks,
            operations,
            origin: super::class::ClassOrigin::User,
            identity: identity.clone(),
            ancestors: super::class::ancestor_names(&parent, &interfaces),
            ancestry: super::class::ClassAncestry::linked(index, parent.as_deref(), &interfaces),
            name_value: phera_value::Value::interned(name.as_bytes()),
            name: name.clone(),
            has_native_layout: parent.as_ref().is_some_and(|class| class.has_native_layout),
            parent,
            interfaces,
            trait_names: crate::class_listings::trait_names(&traits),
            traits: traits.into_boxed_slice(),
            enum_info,
            kind: declaration.kind,
            is_abstract: declaration.is_abstract,
            is_throwable,
            is_final: declaration.is_final,
            is_readonly: declaration.is_readonly,
            allows_dynamic_properties,
            property_facts: std::cell::OnceCell::new(),
            constructor: methods.get("__construct").cloned(),
            magic: super::magic::MagicMethods::link(&methods),
            offsets: super::offsets::OffsetMethods::link(operations, &methods),
            methods,
            method_table: std::cell::OnceCell::new(),
            property_table: std::cell::OnceCell::new(),
            constant_table: std::cell::OnceCell::new(),
            static_prop_table: std::cell::OnceCell::new(),
            serialized_fields: std::cell::OnceCell::new(),
            promoted_ctor: std::cell::OnceCell::new(),
            iterator_plan: std::cell::OnceCell::new(),
            evaluated_slot: property_template
                .is_none()
                .then(|| self.class_states.new_defaults()),
            property_template,
            layout,
            property_names: super::property_names::PropertyNames::new(&defaults),
            defaults,
            static_properties,
            constants,
            declaration: declaration_location,
        });
        self.deprecate_legacy_serializable(&class, &unit.file, declaration.line as usize);
        if class.kind == ClassKind::Enum && class.is_a("Serializable") {
            return Err(NativeError::error(format!(
                "Enum {name} cannot implement the Serializable interface"
            )));
        }
        if !pending.is_empty()
            || class
                .parent
                .iter()
                .chain(&class.interfaces)
                .any(|dependency| self.is_pending_class(dependency.index))
        {
            pending.sort_by_key(|(order, _)| *order);
            return Err(ClassMiss::method_signatures(PendingClass {
                class,
                unit: unit.clone(),
                methods: pending.into_iter().map(|(_, miss)| miss).collect(),
                requested: Default::default(),
                publication: std::cell::Cell::new(
                    if unit.metadata.is_some() && declaration.kind != ClassKind::Anonymous {
                        PendingPublication::RetryLink
                    } else {
                        PendingPublication::KeepShape
                    },
                ),
            }));
        }
        self.classes.insert(class);
        Ok(())
    }
}

/// A concrete constructor does not erase an ancestor's abstract signature.
fn abstract_constructor(mut parent: Option<&Class>) -> Option<&Rc<Method>> {
    while let Some(class) = parent {
        if let Some(method) = class
            .methods
            .get("__construct")
            .filter(|method| method.is_abstract)
        {
            return Some(method);
        }
        parent = class.parent.as_deref();
    }
    None
}

/// The constructor that an abstract class or an interface above asks for. It
/// decides how visible a subclass's constructor must be, not the parent's own.
fn required_constructor(parent: Option<&Class>) -> Option<&Rc<Method>> {
    abstract_constructor(parent).or_else(|| {
        std::iter::successors(parent, |class| class.parent.as_deref())
            .flat_map(|class| &class.interfaces)
            .find_map(|interface| interface.methods.get("__construct"))
    })
}

/// What [`Vm::reusable_entry`] found for a declaration.
enum Reuse<'a> {
    /// A class another request linked, usable as it is.
    Entry(Rc<super::worker_classes::EntryFacts>),
    /// Linking would miss this parent, interface or trait: its name as
    /// written and its kind.
    Missing(&'a str, &'static str),
    /// The class must be linked.
    Link,
}

impl Vm {
    /// The name as written and the kind linking reports a miss of it as,
    /// when `key` is the declaration's parent, one of its interfaces or one
    /// of its traits.
    fn inherited_dependency<'a>(
        &self,
        unit: &'a CompiledUnit,
        unit_first: FunctionIndex,
        declaration: &'a phera_bytecode::ClassDeclaration,
        key: phera_bytecode::NameKey,
    ) -> Option<(&'a str, &'static str)> {
        let written =
            |symbol: &phera_bytecode::SymbolId| unit.symbols[symbol.index()].written.as_str();
        let is_key = |symbol: &phera_bytecode::SymbolId| {
            self.code.unit_symbol_key(unit_first, *symbol) == key
        };
        if let Some(parent) = declaration.parent.as_ref().filter(|parent| is_key(parent)) {
            return Some((written(parent), "Class"));
        }
        if let Some(interface) = declaration
            .interfaces
            .iter()
            .find(|interface| is_key(interface))
        {
            return Some((written(interface), "Interface"));
        }
        // A trait is named by its written name: its key is made here, on the
        // way to a miss.
        declaration
            .traits
            .iter()
            .flat_map(|usage| &usage.names)
            .find(|name| {
                let lowercase = name.trim_start_matches('\\').to_ascii_lowercase();
                phera_bytecode::name_keys::key(&lowercase) == key
            })
            .map(|name| (name.as_str(), "Trait"))
    }
}
