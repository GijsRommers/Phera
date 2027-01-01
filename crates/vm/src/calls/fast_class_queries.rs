//! Class queries on an object, answered by the interpreter loop.
//!
//! ```php
//! get_class($this);                     // "App\Models\User"
//! class_uses($model);                   // ["App\Concerns\HasUuids" => ...]
//! method_exists($model, 'getKey');      // true
//! $node instanceof Node || is_a($node, Node::class);
//! ```
//!
//! The VM answers these intrinsics from its class table once the call
//! leaves the loop (`Vm::class_name_call`, `Vm::member_query_call`,
//! `Vm::relation_query_call`). When the first argument is an object, the
//! answer needs nothing but the class table, which the loop borrows: no
//! class name to resolve, so no autoloader can run. A string name that
//! already resolves in the request is equally safe. Leave misses that
//! may autoload, named arguments and coercion to the VM.

use phera_value::Flag;
use std::rc::Rc;

use phera_bytecode::Reg;
use phera_value::Value;

use super::call_state::CallTarget;
use super::execution_loop::{BatchExit, Machine, Position, Step};
use super::prepared_call::PreparedCall;
use crate::Vm;
use crate::class_function::ClassFunction;
use crate::class_listings::class_relations;
use crate::class_relation_queries::{RelationQuery, relation_holds};
use crate::classes::{Class, ClassTable};
use crate::fast::store;
use crate::intrinsics::Intrinsic;

impl Machine<'_> {
    /// `Call` of `get_class`, `get_parent_class`, `class_parents`,
    /// `class_implements`, `class_uses`, `method_exists`, `is_a` or
    /// `is_subclass_of` on an object; `None` for the VM to answer.
    #[inline(never)]
    pub(super) fn class_query_in_loop(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
    ) -> Option<Step> {
        if !call.is_plain() {
            return None;
        }
        if self
            .stack
            .top_named()
            .is_some_and(|named| !named.is_empty())
        {
            return None;
        }
        let CallTarget::Intrinsic(Intrinsic::Class(function)) = self.stack.top_callee()?.target
        else {
            return None;
        };
        let count = call.sent as usize;
        let window = &self.registers.values(call.base(), count)[..];
        if window.len() != count {
            return None;
        }
        let answer = self.classes.plain_class_answer(function, window)?;
        if self
            .registers
            .one(position.frame.base() + destination.index())
            .as_slice()
            .is_empty()
        {
            return None;
        }
        self.stack.pop_plain();
        self.registers.truncate(call.start());
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let _ = store::<true, _>(slots, destination, answer);
        if self.spend_work() {
            self.publish(position.ip);
            return Some(Step::Yield);
        }
        Some(Step::Done(position.ip))
    }
}

impl ClassTable {
    pub(super) fn object_method_exists(
        &self,
        object: &phera_value::Object,
        name: &Value,
    ) -> Option<Value> {
        let class = self.borrow_for_object(object)?;
        let bytes = name.as_str_bytes()?;
        if class.methods.short_lookup(bytes).is_some() {
            return Some(Value::Bool(true));
        }
        let mut buffer = [0; 64];
        let lower = crate::class_member_queries::lowercase_method_bytes(bytes, &mut buffer)?;
        Some(Value::Bool(crate::class_member_queries::method_exists(
            class, true, lower,
        )))
    }

    /// The answer of class query `function` to `args` whose first argument
    /// is an object: it needs nothing but the class table.
    pub(crate) fn object_class_answer(
        &self,
        function: ClassFunction,
        args: &[Option<Value>],
    ) -> Option<Value> {
        Some(match (function, args) {
            (ClassFunction::GetClass, [Some(Value::Object(object))]) => {
                self.borrow_for_object(object)?.name_value.clone()
            }
            (ClassFunction::GetParentClass, [Some(Value::Object(object))]) => self
                .borrow_for_object(object)?
                .parent
                .as_ref()
                .map_or(Value::Bool(false), |parent| parent.name_value.clone()),
            (
                ClassFunction::ClassParents
                | ClassFunction::ClassImplements
                | ClassFunction::ClassUses,
                [Some(Value::Object(object))]
                | [Some(Value::Object(object)), Some(Value::Boolean(_))],
            ) => {
                // `autoload` matters only for a class name.
                let class = self.for_object(object)?;
                class_relations(function, &class)
            }
            (ClassFunction::MethodExists, [Some(Value::Object(object)), Some(name)]) => {
                self.object_method_exists(object, name)?
            }
            (
                ClassFunction::IsA | ClassFunction::IsSubclassOf,
                [Some(Value::Object(object)), Some(target)],
            )
            | (
                ClassFunction::IsA | ClassFunction::IsSubclassOf,
                [
                    Some(Value::Object(object)),
                    Some(target),
                    Some(Value::Boolean(_)),
                ],
            ) => {
                let query = match function {
                    ClassFunction::IsA => RelationQuery::IsA,
                    _ => RelationQuery::IsSubclassOf,
                };
                // `allow_string` matters only for a class name.
                let class = self.borrow_for_object(object);
                Value::Bool(self.loaded_relation(query, class, target.as_str_bytes()?)?)
            }
            _ => return None,
        })
    }

    /// [`Self::object_class_answer`], `spl_object_id($object)`,
    /// `spl_object_hash($object)`, and
    /// `class_uses` / `method_exists` of the name of a class the request
    /// has already loaded: answers that no autoloader, conversion or
    /// diagnostic can change. `None` for anything else.
    pub(crate) fn plain_class_answer(
        &self,
        function: ClassFunction,
        args: &[Option<Value>],
    ) -> Option<Value> {
        match (function, args) {
            (ClassFunction::ObjectId, [Some(Value::Object(object))]) => {
                Some(Value::Int(object.id.into()))
            }
            (ClassFunction::ObjectHash, [Some(Value::Object(object))]) => {
                Some(Value::from(object.handle_hash()))
            }
            (_, [Some(Value::Object(_)), ..]) => self.object_class_answer(function, args),
            (
                ClassFunction::ClassUses
                | ClassFunction::ClassParents
                | ClassFunction::ClassImplements,
                [Some(name @ (Value::String(_) | Value::InternedStr(_)))]
                | [
                    Some(name @ (Value::String(_) | Value::InternedStr(_))),
                    Some(Value::Boolean(_)),
                ],
            ) => Some(class_relations(function, self.loaded_class(name)?)),
            (ClassFunction::GetParentClass, [Some(name)]) => {
                let parent = self.loaded_class(name)?.parent.as_ref();
                Some(parent.map_or(Value::Bool(false), |parent| parent.name_value.clone()))
            }
            (
                ClassFunction::IsA | ClassFunction::IsSubclassOf,
                [Some(name), Some(target), allow @ ..],
            ) => {
                let query = match function {
                    ClassFunction::IsA => RelationQuery::IsA,
                    _ => RelationQuery::IsSubclassOf,
                };
                let allowed = match allow {
                    [] => query.default_allow_string(),
                    [Some(Value::Boolean(allow))] => allow.get(),
                    _ => return None,
                };
                let class = self.loaded_name(name)?;
                let target = target.as_str_bytes()?;
                Some(Value::Bool(
                    allowed && self.loaded_relation(query, Some(class), target)?,
                ))
            }
            (
                ClassFunction::ClassExists
                | ClassFunction::InterfaceExists
                | ClassFunction::TraitExists
                | ClassFunction::EnumExists,
                [Some(name)] | [Some(name), Some(Value::Boolean(_))],
            ) => {
                let Some(class) = self.named_or_absent(name.as_str_bytes()?).ok()? else {
                    return matches!(args, [_, Some(Value::Boolean(Flag::False))])
                        .then_some(Value::Bool(false));
                };
                use phera_bytecode::ClassKind;
                Some(Value::Bool(match function {
                    ClassFunction::ClassExists => class.kind.is_class(),
                    ClassFunction::InterfaceExists => class.kind == ClassKind::Interface,
                    ClassFunction::TraitExists => class.kind == ClassKind::Trait,
                    _ => class.kind == ClassKind::Enum,
                }))
            }
            (
                ClassFunction::MethodExists,
                [
                    Some(class @ (Value::String(_) | Value::InternedStr(_))),
                    Some(name),
                ],
            ) => {
                let class = self.loaded_class(class)?;
                let mut buffer = [0; 64];
                let lower = crate::class_member_queries::lowercase_method_bytes(
                    name.as_str_bytes()?,
                    &mut buffer,
                )?;
                Some(Value::Bool(crate::class_member_queries::method_exists(
                    class, false, lower,
                )))
            }
            (ClassFunction::PropertyExists, [Some(first), Some(name)]) => {
                let class = self.loaded_class(first)?;
                let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
                class_property_answer(class, first, name).map(Value::Bool)
            }
            _ => None,
        }
    }

    /// A direct parent is always a strict superclass. Only probe it for
    /// is_subclass_of, keeping is_a's common exact-class check first.
    /// During linking the ordinary lookup must record name dependencies.
    #[inline]
    fn loaded_relation(
        &self,
        query: RelationQuery,
        class: Option<&Class>,
        target: &[u8],
    ) -> Option<bool> {
        if matches!(query, RelationQuery::IsSubclassOf)
            && let Some(parent) = class.and_then(|class| class.parent.as_deref())
            && parent.name.as_bytes() == target
            && !self.next_index().is_valid()
        {
            return Some(true);
        }
        relation_holds(self, query, class, target)
    }

    fn loaded_name(&self, name: &Value) -> Option<&Rc<Class>> {
        self.named(name.as_str_bytes()?)
    }

    /// Only classes already present in the request. A miss may autoload a
    /// class or raise a warning, through the general call.
    pub(crate) fn loaded_class<'a>(&'a self, value: &'a Value) -> Option<&'a Class> {
        match value {
            Value::Object(object) => object.class.as_any().downcast_ref::<Class>(),
            name => self.loaded_name(name).map(Rc::as_ref),
        }
    }
}

/// `property_exists` where neither the calling scope nor PHP code matters.
/// A lazy object may have to run its initializer first, a native class can
/// answer from its own state, and a name that a parent class declares
/// private stands for a property of its own in each scope.
fn class_property_answer(class: &Class, target: &Value, name: &str) -> Option<bool> {
    let object = match target {
        Value::Object(object) => Some(object),
        _ => None,
    };
    if class.name == phera_extension_api::serialization::INCOMPLETE_CLASS
        || object.is_some_and(|object| {
            object.lazy().is_some() || crate::properties::native_property_access(object).is_some()
        })
    {
        return None;
    }
    let mut inherited_private = false;
    for property in class.defaults.iter().chain(&class.static_properties) {
        if property.name == name {
            if property.visibility != phera_bytecode::Visibility::Private
                || property.declaring == class.name
            {
                return Some(true);
            }
            inherited_private = true;
        }
    }
    match object {
        None => Some(false),
        Some(_) if inherited_private => None,
        Some(_) if name.starts_with('\0') => Some(false),
        Some(object) => Some(object.has(&phera_value::ArrayKey::property_name(name.as_bytes()))),
    }
}

impl Vm {
    /// `get_object_vars` of an object whose properties need no PHP code to
    /// read: no lazy initializer and no property hooks.
    #[inline(never)]
    pub(super) fn object_vars_call(
        &mut self,
        call: PreparedCall,
        destination: Reg,
    ) -> Option<BatchExit> {
        let object = self
            .plain_window(call, &[1])
            .and_then(|window| match window.as_slice() {
                [Some(Value::Object(object))] => Some(object.clone()),
                _ => None,
            });
        let answer = object
            .filter(|object| {
                object.lazy().is_none() && self.hooked_property_class(object).is_none()
            })
            .and_then(|object| {
                self.visible_properties(&object, phera_extension_api::PropertyPurpose::ObjectVars)
                    .ok()
            });
        self.finish_query(answer.map(Value::from), call, destination)
    }

    /// [`ClassTable::plain_class_answer`] for a prepared call that did not
    /// run in the loop.
    #[inline(never)]
    pub(super) fn class_answer_call(
        &mut self,
        function: ClassFunction,
        call: PreparedCall,
        destination: Reg,
    ) -> Option<BatchExit> {
        let named = self.call_stack.top_named();
        let plain = call.is_plain() && named.is_none_or(|named| named.is_empty());
        let count = call.sent as usize;
        let classes = &self.classes;
        let answer = self.registers.with_arguments(call.base(), count, |window| {
            (plain && window.len() == count)
                .then(|| classes.plain_class_answer(function, window))
                .flatten()
        });
        match answer {
            Some(value) if self.call_stack.pop_call().is_ok() => {
                self.registers.truncate(call.start());
                self.set(destination, value);
                None
            }
            _ => Some(BatchExit::NativeCall(destination)),
        }
    }
}
