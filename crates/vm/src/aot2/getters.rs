//! `__get()` called by compiled code.
//!
//! ```php
//! str_pad((string) abs($this->$unit), 2, '0');   // Carbon::__get('month')
//! ```
//!
//! A read that finds no property is bridged, like everything unusual. When
//! all it does is call a plain `__get()`, no frame of the interpreter is
//! needed for it: the method is called as any other, with the guard that
//! makes the same read inside it an ordinary one.

use phera_value::Shared;

use phera_bytecode::{FetchMode, Instruction, PathBase, PathId, Reg, Step};
use phera_value::{ArrayKey, InternedStr, Object, Value};

use super::abi::{Aot2Exit, Aot2Val, ShadowFrame};
use super::calls::{PhpCall, This};
use crate::Vm;
use crate::calls::fast_magic::plain_magic_get;
use crate::calls::prepared_call::CallKind;
use crate::classes::Class;
use crate::code_table::FunctionIndex;
use crate::magic_properties::{PropertyGuard, PropertyHook, guarded};

/// A read that calls `__get()`.
struct Getter {
    object: Shared<Object>,
    handle: u32,
    key: ArrayKey,
    argument: Option<Aot2Val>,
    function: FunctionIndex,
}

/// The register and the path of a read whose only question is a property.
pub(super) fn read_at(instruction: Instruction) -> Option<(Reg, PathId)> {
    match instruction {
        Instruction::Fetch {
            dst,
            path,
            mode: FetchMode::Read,
        }
        | Instruction::FetchProp {
            dst,
            path,
            mode: FetchMode::Read,
            ..
        } => Some((dst, path)),
        _ => None,
    }
}

impl Vm {
    /// The one instruction at which the waiting body bridges, when it reads
    /// a property that `__get()` answers. `None` leaves everything as it was.
    pub(super) fn call_getter(
        &mut self,
        (function, frame): (FunctionIndex, ShadowFrame),
        end: usize,
        (written, slots): (usize, &[u16]),
        regs: &mut [Aot2Val],
    ) -> Option<Aot2Exit> {
        let pc = frame.resume_pc as usize;
        if end != pc + 1 {
            return None;
        }
        let (dst, path) = read_at(*self.code.instructions(function).get(pc)?)?;
        let place = slots[..written]
            .iter()
            .position(|&slot| usize::from(slot) == dst.index())?;
        let Getter {
            object,
            handle,
            key,
            argument,
            function: callee,
        } = self.getter((function, frame), path, (slots, regs))?;
        // The guard owns its key. A computed name is already in the
        // caller's window and can be lent to PHP as is.
        let (name, take) = match argument {
            Some(word) => (word, 0),
            None => (self.request_heap_mut().import(key.to_name_value()), 1),
        };
        let guards = self.property_guards.len();
        self.property_guards.push(PropertyGuard {
            object: Shared::downgrade(&object),
            name: key,
            hook: PropertyHook::Get,
        });
        // `$a = $a->b` can give up the only other reference to the object.
        let call = PhpCall {
            function: callee,
            this: This::Object(handle),
            kind: CallKind::Method,
        };
        let exit = self.call_php(call, &[name], take);
        match exit {
            Aot2Exit::Return(value) => {
                self.property_guards.truncate(guards);
                let old = std::mem::replace(&mut regs[place], value);
                if old.is_rc() {
                    self.request_heap_mut().dec(old);
                }
                Some(Aot2Exit::Return(Aot2Val::NULL))
            }
            Aot2Exit::Exception => {
                self.property_guards.truncate(guards);
                Some(exit)
            }
            Aot2Exit::DECLINED if self.aot2.recorded.is_empty() => {
                self.property_guards.truncate(guards);
                None
            }
            Aot2Exit::Deopt { .. } => {
                // The guard goes with the frame of the method.
                if self.aot2.answer.is_some()
                    || !self.mark_left_callee(|extras| extras.magic_guards = 1)
                {
                    self.property_guards.truncate(guards);
                }
                Some(exit)
            }
        }
    }

    fn getter(
        &mut self,
        (function, frame): (FunctionIndex, ShadowFrame),
        path: PathId,
        (slots, regs): (&[u16], &[Aot2Val]),
    ) -> Option<Getter> {
        let path = self.code.function(function).paths.get(path.index())?;
        let [step] = path.steps.as_slice() else {
            return None;
        };
        let word = |reg: Reg| {
            let at = slots
                .iter()
                .position(|&slot| usize::from(slot) == reg.index())?;
            Some(regs[at])
        };
        let handle = match path.base {
            PathBase::This { .. } if frame.flags & ShadowFrame::STATIC_CLASS == 0 => {
                frame.this_handle
            }
            PathBase::Register(reg) => {
                let word = word(reg)?;
                word.is_object().then(|| word.handle())?
            }
            _ => return None,
        };
        let object = self.request_heap().object(handle)?;
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let (key, argument) = match *step {
            Step::Property(name) => {
                let cache = self.code.cache(function);
                let key = cache.names.get(name.index())?.key.clone();
                let argument = match key {
                    ArrayKey::Interned(name) => Some(Aot2Val::interned_str(name.id())),
                    _ => None,
                };
                (key, argument)
            }
            Step::DynamicProperty(reg) => {
                let name = word(reg)?;
                let key = if let Some(id) = name.interned_id() {
                    ArrayKey::Interned(InternedStr::from_id(id))
                } else {
                    let Value::String(text) = self.request_heap().export(name) else {
                        return None;
                    };
                    ArrayKey::String(text)
                };
                (key, Some(name))
            }
            _ => return None,
        };
        let depth = self.call_stack.depth() + self.aot2.shadows.len();
        if depth >= self.frame_limit
            || guarded(
                &self.property_guards,
                object,
                &key,
                PropertyHook::Get,
                self.classes.has_lazy_objects,
            )
            || object.with_properties(|properties| {
                let others = properties.others();
                others.is_some_and(|others| others.get(&key).is_some())
            })?
        {
            return None;
        }
        let object = object.clone();
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let func = frame.func_id;
        let function = match key {
            ArrayKey::Interned(name) => {
                let place = (object.class.class_index(), name.id(), func);
                self.remembered_getter(place, |vm| vm.magic_getter(class, &key, func))
            }
            _ => self.magic_getter(class, &key, func),
        }?;
        Some(Getter {
            object,
            handle,
            key,
            argument,
            function,
        })
    }

    /// The `__get()` that answers for a property `class` does not declare,
    /// as far as function `func` can see.
    #[inline(never)]
    fn magic_getter(&self, class: &Class, key: &ArrayKey, func: u32) -> Option<FunctionIndex> {
        if class.property_access.is_some() {
            return None;
        }
        let getter = plain_magic_get(&self.code, class)?;
        let name = match key {
            ArrayKey::Interned(name) => name.as_bytes(),
            ArrayKey::String(name) => name.as_bytes(),
            ArrayKey::Int(_) => return None,
        };
        let name = std::str::from_utf8(name).ok()?;
        let scope = self.aot2_scope(func).map(|scope| self.classes.class(scope));
        let scope = scope.map(|scope| scope.name.as_str());
        (!name.starts_with('\0')
            && class.instance_property_named(name, scope).is_none()
            && !class.static_properties.iter().any(|it| it.name == name))
        .then_some(getter)
    }
}
