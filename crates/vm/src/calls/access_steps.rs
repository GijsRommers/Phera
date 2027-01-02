//! Reads and writes of elements and properties, and array literals, on the
//! registers of the running frame.
//!
//! ```php
//! $value = $this->options[$group][$key] ?? null;    // path_reads
//! $totals[$key] += $amount;                         // element_write_steps
//! return ['id' => $id, 'name' => $name];            // array_literals
//! ```
//!
//! None of these runs PHP code or gives a message. They need the registers
//! and what is cached for the running function ([`Running`]), and do the
//! whole access in one walk. An access they decline has done nothing: the
//! handlers behind them run it.

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{Instruction, PathBase, PathId, Reg};
use phera_value::{ArrayKey, Object, Value};

use crate::calls::array_literals::{array_literal_step, unpack, unpack_all};
use crate::calls::element_write_steps::{OneElement, element_write_step, one_element_step};
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::Tail;
use crate::classes::Class;
use crate::classes::class_state::{ClassStates, StaticSlot};
use crate::code_table::CodeTable;
use crate::fast::ScalarStep;
use crate::function_facts::FunctionFacts;
use crate::unit_caches::{PropSite, PropSiteCell, SiteRecord};

/// A property found by a name that is a value.
pub(super) enum Named {
    Declared(PropSite),
    /// One that the class does not declare, and whether it can be read and
    /// written without a magic method or a message.
    Undeclared {
        key: ArrayKey,
        reads: bool,
        writes: bool,
    },
}

/// What these steps know of the running frame.
#[derive(Clone, Copy)]
pub(super) struct Running<'a> {
    pub(super) code: &'a CodeTable,
    pub(super) facts: &'a FunctionFacts,
    pub(super) frame: Frame,
    pub(super) statics: &'a ClassStates,
    /// Whether the request has lazy objects.
    pub(super) lazy: bool,
}

impl Running<'_> {
    /// The property site of the function's path `path`.
    #[inline(always)]
    fn prop_site(&self, path: PathId) -> Option<&PropSiteCell> {
        self.code.unit_cache(self.facts).prop_site(self.facts, path)
    }

    /// The object that a path from `base` starts at.
    #[inline(always)]
    fn object<'s, const FIXED: bool>(
        &self,
        slots: &'s Tail<'_, FIXED>,
        base: PathBase,
    ) -> Option<&'s Shared<Object>> {
        let object = match base {
            PathBase::Register(register) => slots.stored(register),
            PathBase::This { .. } if self.frame.kind() != CallKind::Function => slots.receiver(),
            _ => None,
        };
        match object {
            Some(Value::Object(object)) => Some(object),
            _ => None,
        }
    }

    /// The object that a path from `base` starts at, and its property whose
    /// name is in register `name`: `$row->$column`.
    #[inline(always)]
    pub(super) fn named<'s, const FIXED: bool>(
        &self,
        slots: &'s Tail<'_, FIXED>,
        base: PathBase,
        name: Reg,
    ) -> Option<(&'s Shared<Object>, Named)> {
        let object = self.object(slots, base)?;
        let key = match slots.stored(name)? {
            Value::InternedStr(name) => ArrayKey::Interned(name),
            Value::String(name) => ArrayKey::String(name.clone()),
            _ => return None,
        };
        // PHP refuses such a name; the layout has them for private properties.
        if self.lazy && object.lazy().is_some() || key.as_str_bytes()?.first() == Some(&0) {
            return None;
        }
        let scope = self.scope()?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let table = class.property_table();
        let declared = object.with_properties(|properties| match properties.layout() {
            Some(layout) => Some(layout.slot(&key)),
            None => class.defaults.is_empty().then_some(None),
        })??;
        let hidden = || {
            table
                .has_hidden()
                .then(|| hidden_slot(class, key.as_str_bytes()?))?
        };
        let Some(slot) = declared.or_else(hidden) else {
            return Some((
                object,
                Named::Undeclared {
                    key,
                    reads: table.allows_dynamic_read(),
                    writes: table.allows_dynamic_write(),
                },
            ));
        };
        let property = table.by_slot(slot)?;
        if !property.open_to(self.facts.class().filter(|_| scope != PropSite::NO_SCOPE)) {
            return None;
        }
        let site = table.site(property, SiteRecord::address(&object.class), scope)?;
        Some((object, Named::Declared(site)))
    }

    /// The object that a path from `base` starts at, and the site of path
    /// `path` when it describes a property of that object which the running
    /// scope may reach, with `access` (one of the `PROP_*` flags).
    #[inline(always)]
    pub(super) fn site<'s, const FIXED: bool>(
        &self,
        slots: &'s Tail<'_, FIXED>,
        base: PathBase,
        path: PathId,
        access: u32,
    ) -> Option<(&'s Shared<Object>, PropSite)> {
        let object = self.object(slots, base)?;
        let scope = self.scope()?;
        let site = self.prop_site(path)?.get();
        (site.holds_for(object, matches!(base, PathBase::This { .. }))
            && site.scope_flags & (PropSite::SCOPE_MASK | access) == scope | access
            && !(self.lazy && object.lazy().is_some()))
        .then_some((object, site))
    }

    /// The scope bits of a site that the running frame may use.
    #[inline(always)]
    fn scope(&self) -> Option<u32> {
        match self.frame.kind() {
            CallKind::Function => Some(PropSite::NO_SCOPE),
            CallKind::Method | CallKind::Constructor => {
                Some(PropSite::scope_bits(self.facts.class()))
            }
            // A closure's scope is not in its code.
            CallKind::Closure => None,
        }
    }

    /// The site of path `path`, when it knows which static property that
    /// names for the running scope.
    #[inline(always)]
    pub(super) fn static_site(&self, path: PathId) -> Option<PropSite> {
        let site = self.prop_site(path)?.get();
        let scope = self.scope()?;
        (self.statics.serves(site) && site.scope_flags == scope | PropSite::PROP_READABLE)
            .then_some(site)
    }

    /// The value of the static property of `site`, once it has one.
    #[inline(always)]
    pub(super) fn static_cell(&self, site: PropSite) -> Option<&RefCell<Shared<RefCell<Value>>>> {
        self.statics.value(StaticSlot(u32::from(site.slot)))
    }
}

impl ClassStates {
    /// Whether `site` is that of a static property which its path names for
    /// every called class.
    #[inline(always)]
    pub(crate) fn serves(&self, site: PropSite) -> bool {
        site.class == PropSite::STATIC
            || site.class == PropSite::LATE_STATIC
                && !self.varies_by_called(StaticSlot(u32::from(site.slot)))
    }

    /// The value of the static property in `slot`, once it has one.
    #[inline(always)]
    pub(crate) fn value(&self, slot: StaticSlot) -> Option<&RefCell<Shared<RefCell<Value>>>> {
        let property = self.existing_slot(slot)?;
        (property.initialized.get() && property.value_initialized.get())
            .then_some(&property.reference)
    }
}

impl<'a> Machine<'a> {
    /// What the steps need of the frame at `position`, whose function has
    /// `facts`.
    #[inline(always)]
    pub(super) fn running<'f>(&self, position: &Position, facts: &'f FunctionFacts) -> Running<'f>
    where
        'a: 'f,
    {
        Running {
            code: self.code,
            facts,
            frame: position.frame,
            statics: self.class_states,
            lazy: self.classes.has_lazy_objects,
        }
    }

    /// Runs `step` on the running frame. It says how it went and where the
    /// loop goes on; `None` when it declines.
    #[inline(always)]
    pub(super) fn access(
        &mut self,
        position: Position,
        step: impl FnOnce(&Running<'_>, Tail<'_>, usize) -> (ScalarStep, usize),
    ) -> Option<Step> {
        let facts = self.code.facts(position.frame.function);
        let running = self.running(&position, facts);
        let slots = self.registers.frame_mut(position.frame.base());
        match step(&running, slots, position.ip) {
            (ScalarStep::Fallback, _) => None,
            // The loop looks for a due destructor after every step.
            (_, next) => Some(Step::Done(next)),
        }
    }

    /// The assignments and `unset()` of a place that a path names.
    #[inline(never)]
    pub(super) fn write_place<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        let table = self.code;
        let paths = |path| table.path(facts, path);
        let slots = self.registers.frame_mut(position.frame.base());
        let code = &facts.instructions[..];
        match one_element_step::<GUARDED, _>(instruction, paths, code, slots, position.ip) {
            OneElement::Written(next) => Step::Done(next),
            OneElement::OfObject => self.write_element_of_object::<GUARDED>(instruction, position),
            OneElement::Other => self.write_other_place::<GUARDED>(instruction, position),
        }
    }

    /// `$object[$key] = $value` and `unset($object[$key])`: the object's own
    /// elements first, which no array write has to be tried for.
    #[inline(never)]
    fn write_element_of_object<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
    ) -> Step {
        let step = match *instruction {
            Instruction::AssignPath { path, src } => {
                self.write_dimension_path(*position, path, src)
            }
            Instruction::UnsetPath { path } => self.unset_dimension_path(*position, path),
            _ => Step::Slow,
        };
        match step {
            Step::Slow => self.further_step::<GUARDED>(instruction, position),
            done => done,
        }
    }

    #[inline(never)]
    fn write_other_place<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
    ) -> Step {
        self.access(*position, |running, slots, ip| {
            element_write_step::<GUARDED, _>(instruction, running, slots, ip)
        })
        .unwrap_or_else(|| self.further_step::<GUARDED>(instruction, position))
    }

    /// `[...$first, ...$second]`: an `ArraySpread`, or the `NewArray` of a
    /// literal that has one, together with those that follow it at once.
    #[inline(never)]
    pub(super) fn unpack_arrays<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        let mut slots = self.registers.frame_mut(position.frame.base());
        match *instruction {
            Instruction::NewArray { dst, capacity } => {
                let code = &facts.instructions[..];
                let next = unpack_all(dst, code, slots.lent(), position.ip);
                if next.is_none() {
                    let array = crate::arrays::new_array(capacity);
                    crate::fast::store::<GUARDED, _>(&mut slots, dst, array);
                }
                Step::Done(next.unwrap_or(position.ip))
            }
            Instruction::ArraySpread { array, src } if unpack(slots, array, src) => {
                Step::Done(position.ip)
            }
            _ => Step::Slow,
        }
    }

    /// `NewArray`, `ArrayFill`, and an `ArraySet` or `ArrayPush` on its own.
    #[inline(never)]
    pub(super) fn build_array<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        if let Instruction::NewArray { dst, capacity: 2 } = *instruction
            && let Some(step) =
                self.call_written_pair::<GUARDED>(*position, (&facts.instructions[..], dst))
        {
            return step;
        }
        let constants = &self.code.unit_cache(facts).constants[..];
        let slots = self.registers.frame_mut(position.frame.base());
        let code = &facts.instructions[..];
        let ip = position.ip;
        match array_literal_step::<GUARDED, _>(instruction, (code, constants), slots, ip) {
            Some(next) => Step::Done(next),
            None if matches!(instruction, Instruction::NewArray { .. }) => {
                self.unpack_arrays::<GUARDED>(instruction, position, facts)
            }
            None => self.value_step::<GUARDED>(instruction, position),
        }
    }
}

/// The slot of the protected or private property `name` of `class`. Of two
/// with that name, the first one: the caller checks which one its scope means.
#[inline(never)]
fn hidden_slot(class: &Class, name: &[u8]) -> Option<usize> {
    class
        .defaults
        .iter()
        .position(|property| property.name.as_bytes() == name)
}
