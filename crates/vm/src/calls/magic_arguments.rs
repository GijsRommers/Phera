//! The arguments of a call that `__call` or `__callStatic` answers.
//!
//! ```php
//! Cache::get('settings', $default);   // __callStatic('get', ['settings', $default])
//! $builder->whereActive(true, 10);    // __call('whereActive', [true, 10])
//! ```
//!
//! The handler gets them in one array, so they need no window of their own.
//! They are read here first, with nothing changed: when one of them needs
//! code to run, or the VM, the call is prepared the general way from its
//! start. Only [`Machine::take_collected`] changes the caller's registers.

use phera_bytecode::{Instruction, Reg};
use phera_value::{PhpArray, Value};
use smallvec::SmallVec;

use crate::calls::execution_loop::{Machine, Position};
use crate::calls::variadic_calls::collects_whole;
use crate::fast::duplicate;

/// The arguments of one call, and what reading them leaves to do.
pub(super) struct Collected {
    pub(super) list: Value,
    /// Where the result of the call goes.
    pub(super) destination: Reg,
    /// The instruction after the `Call`.
    pub(super) after: usize,
    /// Registers of the caller that the sends empty.
    emptied: SmallVec<[Reg; 6]>,
    /// What the loads between the sends leave in the caller's registers.
    loaded: Loaded,
}

type Loaded = SmallVec<[(Reg, Value); 2]>;

impl Machine<'_> {
    /// Reads the sends from `position` up to the `Call`, and the loads
    /// between them. `None` when one of them is not that simple.
    pub(super) fn collect_arguments(&mut self, position: Position) -> Option<Collected> {
        use Instruction as I;
        let table = self.code;
        let caller = position.frame.function;
        let base = position.frame.base();
        let code = table.instructions(caller);
        let mut values = SmallVec::<[Value; 6]>::new();
        let mut emptied = SmallVec::new();
        let mut loaded = Loaded::new();
        let mut ip = position.ip;
        let (list, destination) = loop {
            let instruction = code.get(ip)?;
            ip += 1;
            let after = Position { ip, ..position };
            match *instruction {
                I::SendLocal { local: src } | I::SendValue { src, .. } => {
                    let value = match loaded.iter().find(|(reg, _)| *reg == src) {
                        Some((_, value)) => value.clone(),
                        None => {
                            let operand = self.registers.slot_at(base + src.index());
                            duplicate(&*operand.as_deref()?.as_ref()?.try_deref().ok()?)
                        }
                    };
                    values.push(value);
                }
                I::SendTake { src, .. } => {
                    let value = match loaded.iter().position(|(reg, _)| *reg == src) {
                        Some(at) => loaded.remove(at).1,
                        None => {
                            let stored = self.registers.stored_at(base + src.index())?.as_ref()?;
                            if stored.is_reference() {
                                return None;
                            }
                            emptied.push(src);
                            duplicate(stored)
                        }
                    };
                    values.push(value);
                }
                I::SendConst { constant } => {
                    let constants = &table.cache(caller).constants;
                    values.push(constants.get(constant.index())?.clone());
                }
                // A key on the path may be in a register loaded just before.
                I::SendPath { path } if loaded.is_empty() => {
                    values.push(self.path_value(after, path)?);
                }
                I::SendSpread { src } if loaded.is_empty() => {
                    let list = self.plain_list(base + src.index())?;
                    if values.is_empty()
                        && let Some(&I::Call { dst, .. }) = code.get(ip)
                        && collects_whole(&list)
                    {
                        ip += 1;
                        break (Value::Array(list), dst);
                    }
                    let (_, elements) = list.list_slots()?;
                    values.extend(elements.iter().flatten().map(duplicate));
                }
                I::Clear { reg } => {
                    if let Some(at) = loaded.iter().position(|(loaded, _)| *loaded == reg) {
                        loaded.remove(at);
                    } else {
                        // Its destructor would come before the call.
                        match self.registers.stored_at(base + reg.index())? {
                            Some(Value::Object(_) | Value::Array(_) | Value::Reference(_)) => {
                                return None;
                            }
                            _ => emptied.push(reg),
                        }
                    }
                }
                I::Call { dst, .. } => {
                    let count = values.len();
                    let list = match count {
                        0 => Value::empty_array(),
                        _ => Value::from(PhpArray::from_values(values, count)),
                    };
                    break (list, dst);
                }
                _ => {
                    let reads_none = matches!(
                        instruction,
                        I::LoadInt { .. }
                            | I::LoadNull { .. }
                            | I::LoadBool { .. }
                            | I::LoadConst { .. }
                            | I::FetchClassName { .. }
                    );
                    if !reads_none && !loaded.is_empty() {
                        return None;
                    }
                    let (dst, value) = match *instruction {
                        I::LoadInt { dst, value } => (dst, Value::Int(i64::from(value))),
                        _ => self.operand(after, instruction)?,
                    };
                    let is_free =
                        matches!(self.registers.stored_at(base + dst.index()), Some(None));
                    if !is_free || loaded.iter().any(|(reg, _)| *reg == dst) {
                        return None;
                    }
                    loaded.push((dst, value));
                }
            }
        };
        Some(Collected {
            list,
            destination,
            after: ip,
            emptied,
            loaded,
        })
    }

    /// Leaves the caller's registers, from `base` up, as the sends and loads
    /// of `collected` do, and gives the list of arguments.
    pub(super) fn take_collected(&mut self, base: usize, collected: Collected) -> Value {
        for reg in collected.emptied {
            drop(self.registers.take_defined(base + reg.index()));
        }
        for (reg, value) in collected.loaded {
            self.registers.put_empty(base + reg.index(), value);
        }
        collected.list
    }
}
