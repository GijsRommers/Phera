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

use phera_bytecode::Reg;
use phera_value::Value;

use super::call_state::CallTarget;
use super::execution_loop::{Machine, Position, Step};
use super::prepared_call::PreparedCall;
use crate::class_function::ClassFunction;
use crate::class_listings::class_relations;
use crate::class_relation_queries::{RelationQuery, relation_holds};
use crate::fast::store_value;
use crate::intrinsics::Intrinsic;
use crate::vm_val::VmVal;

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
        let window = self.registers.window_vals(call.base(), count);
        if window.len() != count {
            return None;
        }
        let answer = self.plain_class_answer_vm(function, window)?;
        let dst_slot = position.frame.base() + destination.index();
        if !self.registers.has_window(dst_slot, 1) {
            return None;
        }
        self.stack.pop_plain();
        self.registers.truncate(call.start());
        let base = position.frame.base();
        let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
        let _ = store_value::<true, _>(slots, rc_bits, base, heap, destination, answer);
        if self.spend_work() {
            self.publish(position.ip);
            return Some(Step::Yield);
        }
        Some(Step::Done(position.ip))
    }

    /// Zero-copy `VmVal` version of [`Self::plain_class_answer`].
    pub(crate) fn plain_class_answer_vm(
        &self,
        function: ClassFunction,
        args: &[VmVal],
    ) -> Option<Value> {
        let heap = &self.registers.heap;
        let first = *args.first()?;
        if let Some(object) = heap.as_object(first) {
            return Some(match (function, args.len()) {
                (ClassFunction::ObjectId, 1) => Value::Int(object.id.into()),
                (ClassFunction::GetClass, 1) => {
                    self.classes.for_object(object)?.name_value.clone()
                }
                (ClassFunction::GetParentClass, 1) => self
                    .classes
                    .for_object(object)?
                    .parent
                    .as_ref()
                    .map_or(Value::Bool(false), |parent| parent.name_value.clone()),
                (
                    ClassFunction::ClassParents
                    | ClassFunction::ClassImplements
                    | ClassFunction::ClassUses,
                    1,
                ) => {
                    let class = self.classes.for_object(object)?;
                    class_relations(function, &class)
                }
                (
                    ClassFunction::ClassParents
                    | ClassFunction::ClassImplements
                    | ClassFunction::ClassUses,
                    2,
                ) if args[1].as_bool().is_some() => {
                    let class = self.classes.for_object(object)?;
                    class_relations(function, &class)
                }
                (ClassFunction::MethodExists, 2) => {
                    let mut buf = [0u8; 5];
                    let name = std::str::from_utf8(heap.str_bytes(args[1], &mut buf)?).ok()?;
                    let class = self.classes.for_object(object)?;
                    let mut buffer = [0; 64];
                    let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
                    Value::Bool(crate::class_member_queries::method_exists(
                        &class, true, lower,
                    ))
                }
                (ClassFunction::IsA | ClassFunction::IsSubclassOf, 2) => {
                    let query = match function {
                        ClassFunction::IsA => RelationQuery::IsA,
                        _ => RelationQuery::IsSubclassOf,
                    };
                    let mut buf = [0u8; 5];
                    let target = std::str::from_utf8(heap.str_bytes(args[1], &mut buf)?).ok()?;
                    let class = self.classes.for_object(object);
                    Value::Bool(relation_holds(self.classes, query, class, target))
                }
                (ClassFunction::IsA | ClassFunction::IsSubclassOf, 3)
                    if args[2].as_bool().is_some() =>
                {
                    let query = match function {
                        ClassFunction::IsA => RelationQuery::IsA,
                        _ => RelationQuery::IsSubclassOf,
                    };
                    let mut buf = [0u8; 5];
                    let target = std::str::from_utf8(heap.str_bytes(args[1], &mut buf)?).ok()?;
                    let class = self.classes.for_object(object);
                    Value::Bool(relation_holds(self.classes, query, class, target))
                }
                _ => return None,
            });
        }
        let mut buf0 = [0u8; 5];
        let name_bytes = heap.str_bytes(first, &mut buf0)?;
        let name = std::str::from_utf8(name_bytes).ok()?;
        match (function, args.len()) {
            (
                ClassFunction::ClassUses
                | ClassFunction::ClassParents
                | ClassFunction::ClassImplements,
                1,
            ) => Some(class_relations(function, self.classes.get_ref(name)?)),
            (
                ClassFunction::ClassUses
                | ClassFunction::ClassParents
                | ClassFunction::ClassImplements,
                2,
            ) if args[1].as_bool().is_some() => {
                Some(class_relations(function, self.classes.get_ref(name)?))
            }
            (
                ClassFunction::ClassExists
                | ClassFunction::InterfaceExists
                | ClassFunction::TraitExists
                | ClassFunction::EnumExists,
                1 | 2,
            ) => {
                if args.len() == 2 && args[1].as_bool().is_none() {
                    return None;
                }
                let Some(class) = self.classes.get_ref(name) else {
                    return (args.len() == 2 && args[1].as_bool() == Some(false))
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
            (ClassFunction::MethodExists, 2) => {
                let class = self.classes.get_ref(name)?;
                let mut buf1 = [0u8; 5];
                let method = std::str::from_utf8(heap.str_bytes(args[1], &mut buf1)?).ok()?;
                let mut buffer = [0; 64];
                let lower = crate::class_member_queries::lowercase_method(method, &mut buffer)?;
                Some(Value::Bool(crate::class_member_queries::method_exists(
                    class, false, lower,
                )))
            }
            _ => None,
        }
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
                self.classes.for_object(object)?.name_value.clone()
            }
            (ClassFunction::GetParentClass, [Some(Value::Object(object))]) => self
                .classes
                .for_object(object)?
                .parent
                .as_ref()
                .map_or(Value::Bool(false), |parent| parent.name_value.clone()),
            (
                ClassFunction::ClassParents
                | ClassFunction::ClassImplements
                | ClassFunction::ClassUses,
                [Some(Value::Object(object))] | [Some(Value::Object(object)), Some(Value::Bool(_))],
            ) => {
                // `autoload` matters only for a class name.
                let class = self.classes.for_object(object)?;
                class_relations(function, &class)
            }
            (ClassFunction::MethodExists, [Some(Value::Object(object)), Some(name)]) => {
                // Only a valid UTF-8 name, as in `Vm::member_answer`.
                let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
                let class = self.classes.for_object(object)?;
                let mut buffer = [0; 64];
                let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
                Value::Bool(crate::class_member_queries::method_exists(
                    &class, true, lower,
                ))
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
                    Some(Value::Bool(_)),
                ],
            ) => {
                let query = match function {
                    ClassFunction::IsA => RelationQuery::IsA,
                    _ => RelationQuery::IsSubclassOf,
                };
                // `allow_string` matters only for a class name.
                let target = std::str::from_utf8(target.as_str_bytes()?).ok()?;
                let class = self.classes.for_object(object);
                Value::Bool(relation_holds(self.classes, query, class, target))
            }
            _ => return None,
        })
    }

    /// [`Self::object_class_answer`], `spl_object_id($object)`, and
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
            (_, [Some(Value::Object(_)), ..]) => self.object_class_answer(function, args),
            (
                ClassFunction::ClassUses
                | ClassFunction::ClassParents
                | ClassFunction::ClassImplements,
                [Some(name @ (Value::String(_) | Value::InternedStr(_)))]
                | [
                    Some(name @ (Value::String(_) | Value::InternedStr(_))),
                    Some(Value::Bool(_)),
                ],
            ) => Some(class_relations(function, self.loaded_class(name)?)),
            (
                ClassFunction::ClassExists
                | ClassFunction::InterfaceExists
                | ClassFunction::TraitExists
                | ClassFunction::EnumExists,
                [Some(name)] | [Some(name), Some(Value::Bool(_))],
            ) => {
                let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
                let Some(class) = self.classes.get_ref(name) else {
                    return matches!(args, [_, Some(Value::Bool(false))])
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
                let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
                let mut buffer = [0; 64];
                let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
                Some(Value::Bool(crate::class_member_queries::method_exists(
                    class, false, lower,
                )))
            }
            _ => None,
        }
    }
}
