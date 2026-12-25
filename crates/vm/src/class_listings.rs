//! `get_class_methods($object)` lists visible methods in declaration order.

use phera_bytecode::Visibility;
use phera_extension_api::{NativeError, NativeResult, PropertyPurpose};
use phera_value::{ArrayKey, PhpArray, Value};

use crate::{
    Vm,
    class_intrinsics::ClassFunction,
    classes::{Class, Method},
};

/// Whether a property that has no slot is public under exactly this name:
/// it is no mangled private or protected name, no number, which an array
/// stores as an integer key, and the class has no static property like it.
fn is_plain_dynamic_name(class: &Class, name: &[u8]) -> bool {
    !matches!(name.first(), Some(b'\0' | b'-' | b'0'..=b'9'))
        && !class
            .static_properties
            .iter()
            .any(|property| property.name.as_bytes() == name)
}

impl Vm {
    /// User-facing property enumeration strips visibility prefixes after checking the current scope.
    pub(crate) fn visible_properties(
        &mut self,
        object: &phera_value::Object,
        purpose: PropertyPurpose,
    ) -> Result<phera_value::PhpArray, NativeError> {
        let mut properties =
            phera_extension_api::Context::object_properties(self, object, purpose)?;
        // A projection consisting of exactly the public declared slots and
        // dynamic properties after them is already the requested array.
        // Private shadowing and inherited visibility still need scope
        // resolution below.
        if properties.next_free_index().is_none()
            && let Some(class) = object.class.as_any().downcast_ref::<Class>()
            && class.hooks.is_none()
            && class.defaults.len() <= properties.len()
            && properties.keys().enumerate().all(|(position, key)| {
                key.as_str_bytes()
                    .is_some_and(|name| match class.defaults.get(position) {
                        Some(property) => {
                            property.visibility == Visibility::Public
                                && name == property.name.as_bytes()
                        }
                        None => is_plain_dynamic_name(class, name),
                    })
            })
        {
            properties.reset();
            return Ok(properties);
        }
        let mut result = PhpArray::new();
        for (key, value) in properties.iter() {
            let name = crate::path_update::property_name(&key);
            if self
                .property_key(object, &name)
                .is_ok_and(|resolved| resolved == key)
            {
                // `get_object_vars()` is an array, where `5` is an integer
                // key; `foreach` over the object gives the name.
                let key = if purpose == PropertyPurpose::ObjectVars {
                    ArrayKey::from_string(name.into())
                } else {
                    ArrayKey::str(name)
                };
                result.insert(key, value.clone());
            }
        }
        Ok(result)
    }

    /// Class variables list declaration defaults, including null for uninitialized typed properties.
    pub(crate) async fn class_variables(
        &mut self,
        class: &crate::classes::Class,
        origin: (&str, &[Value]),
    ) -> NativeResult {
        let mut result = phera_value::PhpArray::new();
        let mut ancestry = Vec::new();
        let mut current = Some(class);
        while let Some(class) = current {
            ancestry.push(class.name.as_str());
            current = class.parent.as_deref();
        }
        for declarations in [&class.defaults, &class.static_properties] {
            let mut properties: Vec<_> = declarations.iter().collect();
            properties.sort_by_key(|property| {
                ancestry.iter().position(|name| *name == property.declaring)
            });
            for property in properties {
                let scope = self.current().and_then(|frame| frame.scope());
                let visible = match property.visibility {
                    Visibility::Public => true,
                    Visibility::Private => {
                        scope.is_some_and(|scope| scope.name == property.declaring)
                    }
                    Visibility::Protected => scope.is_some_and(|scope| {
                        self.classes
                            .get_ref(&property.declaring)
                            .is_some_and(|owner| scope.is_related_to(owner))
                    }),
                };
                let key = ArrayKey::str(property.name.as_str());
                if !visible
                    || property
                        .hooks
                        .as_ref()
                        .is_some_and(|hooks| hooks.hooks.is_virtual)
                    || result.contains_key(&key)
                {
                    continue;
                }
                let value = if let Some(initializer) = &property.initializer {
                    loop {
                        match self.evaluate_property_initializer(initializer, property) {
                            Ok(value) => break value,
                            Err(error) => {
                                let miss = crate::autoload::ClassMiss::take(error)?;
                                if self
                                    .lookup_class_from(&miss.name, Some(origin))
                                    .await?
                                    .is_none()
                                {
                                    return Err(miss.error());
                                }
                            }
                        }
                    }
                } else {
                    property.value.deref().clone()
                };
                result.insert(key, value);
            }
        }
        Ok(Value::from(result))
    }

    /// Inherited private declarations only count for objects in their declaring scope.
    pub(crate) fn class_property_exists(
        &self,
        target: &Value,
        class: &crate::classes::Class,
        name: &str,
    ) -> bool {
        class
            .defaults
            .iter()
            .chain(&class.static_properties)
            .any(|property| {
                property.name == name
                    && (property.visibility != Visibility::Private
                        || property.declaring == class.name)
            })
            || matches!(target, Value::Object(object) if
                self.property_key(object, name).is_ok_and(|key| object.has(&key))
            )
    }
}
impl Vm {
    pub(crate) fn class_methods(&self, class: &Class) -> NativeResult {
        let mut methods: Vec<_> = class.methods.values().collect();
        methods.sort_by_key(|method| self.method_listing_order(class, method));
        let mut result = PhpArray::new();
        for method in methods {
            if self.check_method_visibility(method).is_ok() {
                result.push(Value::from(method.name.clone()))?;
            }
        }
        Ok(Value::from(result))
    }
}

/// `class_parents`, `class_implements` or `class_uses` of `class`, keyed by
/// name. A subclass lists inherited interfaces before its own additions.
#[inline(never)]
pub(crate) fn class_relations(operation: ClassFunction, class: &Class) -> Value {
    if matches!(operation, ClassFunction::ClassUses) {
        return class_uses(class);
    }
    if matches!(operation, ClassFunction::ClassImplements)
        && class.parent.is_none()
        && class.interfaces.is_empty()
    {
        return Value::empty_array();
    }
    let mut result = PhpArray::new();
    let mut ancestors = Vec::new();
    let mut parent = class.parent.as_deref();
    while let Some(class) = parent {
        ancestors.push(class);
        parent = class.parent.as_deref();
    }
    if matches!(operation, ClassFunction::ClassParents) {
        for parent in ancestors {
            result.insert(
                ArrayKey::str(parent.name.as_str()),
                parent.name_value.clone(),
            );
        }
    } else {
        for interface in interfaces_in_php_order(class) {
            result.insert(
                ArrayKey::str(interface.name.as_str()),
                interface.name_value.clone(),
            );
        }
    }
    Value::from(result)
}

/// Directly used traits, in linking order, using the class names already
/// stored as PHP strings on the linked traits.
pub(crate) fn class_uses(class: &Class) -> Value {
    Value::Array(class.trait_names.clone())
}

pub(crate) fn trait_names(traits: &[std::rc::Rc<Class>]) -> std::rc::Rc<PhpArray> {
    if traits.is_empty() {
        return PhpArray::empty_rc();
    }
    let mut result = PhpArray::with_map_capacity(traits.len());
    for used in traits {
        let key = match &used.name_value {
            Value::InternedStr(name) => ArrayKey::Interned(name),
            Value::String(name) => ArrayKey::String(name.clone()),
            _ => unreachable!("a linked trait has a string name"),
        };
        result.insert(key, used.name_value.clone());
    }
    std::rc::Rc::new(result)
}

/// Every interface of `class`, in PHP's linked order. User classes with an
/// implements list add their direct interfaces first, then inherited ones.
/// Native classes inherit their parent's list backwards and immediately
/// append each named interface's own interfaces in reverse order.
///
/// ```php
/// interface A {} interface B extends A {} interface C {}
/// class K implements B, C {}
/// class_implements('K');   // B, C, A: the two named ones, then B's parent
/// ```
///
/// A class or interface is worked out after everything it builds on, with
/// a list of work to do in place of recursion.
pub(crate) fn interfaces_in_php_order(class: &Class) -> Vec<&Class> {
    use crate::classes::class::ClassOrigin;

    let mut lists: std::collections::HashMap<&str, Vec<&Class>> = Default::default();
    let mut pending = vec![(class, false)];
    while let Some((current, parts_are_ready)) = pending.pop() {
        if lists.contains_key(current.name.as_str()) {
            continue;
        }
        if !parts_are_ready {
            pending.push((current, true));
            pending.extend(current.parent.iter().map(|parent| (parent.as_ref(), false)));
            pending.extend(
                current
                    .interfaces
                    .iter()
                    .map(|named| (named.as_ref(), false)),
            );
            continue;
        }
        let list_of = |part: &Class| lists.get(part.name.as_str()).cloned().unwrap_or_default();
        let mut list = current.parent.as_deref().map(list_of).unwrap_or_default();
        if current.origin == ClassOrigin::Native {
            list.reverse();
            // Registering a native __toString adds Stringable before inheritance.
            if current
                .methods
                .get("__tostring")
                .is_some_and(|method| method.declaring == current.name)
                && let Some(stringable) = current
                    .interfaces
                    .iter()
                    .map(|named| named.as_ref())
                    .chain(list.iter().copied())
                    .find(|named| named.name == "Stringable")
            {
                list.retain(|named| named.name != "Stringable");
                list.insert(0, stringable);
            }
            for named in &current.interfaces {
                if append_interface(&mut list, named) {
                    for interface in list_of(named).into_iter().rev() {
                        append_interface(&mut list, interface);
                    }
                }
            }
            lists.insert(current.name.as_str(), list);
            continue;
        }
        if current.interfaces.is_empty() {
            list.reverse();
        }
        let inherited = list.len();
        for named in &current.interfaces {
            append_interface(&mut list, named);
        }
        for index in inherited..list.len() {
            let extended = list_of(list[index]);
            for interface in extended.into_iter().rev() {
                append_interface(&mut list, interface);
            }
        }
        lists.insert(current.name.as_str(), list);
    }
    lists.remove(class.name.as_str()).unwrap_or_default()
}

fn append_interface<'a>(list: &mut Vec<&'a Class>, interface: &'a Class) -> bool {
    if list.iter().any(|known| known.name == interface.name) {
        return false;
    }
    list.push(interface);
    true
}

/// PHP lists declared methods before inherited methods, retaining source order within each class.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct MethodOrder {
    /// Zero denotes the requested class, then each successive parent.
    depth: usize,
    /// User function order or the native registration position.
    declaration: usize,
}

impl Vm {
    /// A method's declaring class determines its position independently of hash table order.
    pub(crate) fn method_listing_order(&self, class: &Class, method: &Method) -> MethodOrder {
        let mut ancestor = Some(class);
        let mut depth = 0;
        while let Some(class) = ancestor {
            if class.name == method.declaring {
                break;
            }
            depth += 1;
            ancestor = class.parent.as_deref();
        }
        let declaration = match &method.body {
            crate::classes::MethodBody::User(reference) => reference.index(),
            crate::classes::MethodBody::Enum(operation) => match operation {
                crate::classes::enums::EnumMethod::Cases => usize::MAX - 2,
                crate::classes::enums::EnumMethod::From => usize::MAX - 1,
                crate::classes::enums::EnumMethod::TryFrom => usize::MAX,
            },
            crate::classes::MethodBody::Closure(operation) => {
                crate::closure_methods::ClosureMethod::entries()
                    .iter()
                    .position(|(entry, _)| entry == operation)
                    .unwrap_or(0)
            }
            crate::classes::MethodBody::Native(_) => self
                .registry
                .get_class(&method.declaring)
                .or_else(|| {
                    let generator = &crate::generators::class::ENTRY;
                    (method.declaring == generator.name).then_some(generator)
                })
                .and_then(|class| {
                    class
                        .methods
                        .iter()
                        .position(|entry| entry.name == method.name)
                })
                .unwrap_or(0),
        };
        MethodOrder { depth, declaration }
    }
}
