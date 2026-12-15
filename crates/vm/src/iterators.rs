//! Iterator state uses compiler-assigned dense slots rather than hashing IDs.

use crate::calls::frame::IteratorState;

/// The `foreach` loops a frame has running, by the slot the compiler gave
/// each loop.
///
/// The slots stay allocated for the next frame at the same depth, so after
/// a function with many loops they outnumber the loops most frames run.
/// `occupied` says which hold a loop, one bit per slot, so that a return
/// asks "any loop running?" with one comparison and clears only the slots
/// that hold one, instead of walking every slot (96 bytes each).
pub(crate) struct Iterators {
    /// A boxed slice, not a `Vec`, so that with `occupied` the table is as
    /// small as a `Vec` alone: a generator moves its frame's side table on
    /// every `yield` and resume. It grows only when a loop needs a slot
    /// past the end.
    slots: Box<[Option<IteratorState>]>,
    /// Bit `i` is set while slot `i` holds a loop, for `i` below
    /// [`OVERFLOW`]; that bit stands for every slot from there up, and
    /// stays set until [`Iterators::clear`].
    occupied: u64,
}

// As small as the `Vec` it replaced (see `slots`).
const _: () = assert!(std::mem::size_of::<Iterators>() == 24);

/// The bit of `occupied` shared by every slot at or past this index.
const OVERFLOW: usize = 63;

/// The bit of `occupied` for slot `index`.
#[inline]
fn bit(index: usize) -> u64 {
    1 << index.min(OVERFLOW)
}

impl Iterators {
    /// Foreach slots grow only when the activation needs more iterator storage.
    pub(crate) fn new(count: u16) -> Self {
        Self {
            slots: std::iter::repeat_with(|| None)
                .take(count as usize)
                .collect(),
            occupied: 0,
        }
    }

    /// Whether no `foreach` is active.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        debug_assert_eq!(
            self.occupied == 0,
            self.slots.iter().all(Option::is_none),
            "the occupied bits disagree with the slots"
        );
        self.occupied == 0
    }

    /// Whether every active `foreach` walks an array, so that ending them
    /// only drops array handles and cursors (no object traversal, no
    /// property hooks).
    pub(crate) fn only_arrays(&self) -> bool {
        self.slots
            .iter()
            .flatten()
            .all(|state| state.traversal.is_none() && state.property_hooks.is_none())
    }

    /// Return releases every iterator owner without freeing its backing storage.
    pub(crate) fn clear(&mut self) {
        let mut occupied = std::mem::take(&mut self.occupied);
        while occupied != 0 {
            let index = occupied.trailing_zeros() as usize;
            occupied &= occupied - 1;
            if index == OVERFLOW {
                if let Some(rest) = self.slots.get_mut(OVERFLOW..) {
                    rest.fill_with(|| None);
                }
            } else if let Some(slot) = self.slots.get_mut(index) {
                *slot = None;
            }
        }
    }

    /// A whole-subject assignment restarts live iterators sharing that reference cell.
    pub(crate) fn restart_for(
        &mut self,
        subject: &phera_value::Value,
        slots: &[Option<phera_value::Value>],
    ) {
        let phera_value::Value::Reference(subject) = subject else {
            return;
        };
        for state in self.slots.iter_mut().flatten() {
            let Some(source) = &state.source else {
                continue;
            };
            let Ok(phera_bytecode::PathBase::Register(register)) = source.base() else {
                continue;
            };
            if let Some(Some(phera_value::Value::Reference(reference))) =
                slots.get(register.index())
                && std::rc::Rc::ptr_eq(subject, reference)
            {
                state.started = false;
                state.position = None;
            }
        }
    }

    /// Transfer the snapshots FastVm can continue. Live references and
    /// object cursors stay in the interpreter.
    pub(crate) fn take_array_snapshots(
        &mut self,
    ) -> impl Iterator<Item = (u16, IteratorState)> + '_ {
        self.slots.iter_mut().enumerate().filter_map(|(id, slot)| {
            let state = slot.as_ref()?;
            if state.snapshot.is_some()
                && state.source.is_none()
                && state.traversal.is_none()
                && state.property_hooks.is_none()
            {
                Some((id as u16, slot.take()?))
            } else {
                None
            }
        })
    }

    /// A compiler-assigned slot replaces any traversal already stored there.
    pub(crate) fn insert(&mut self, index: u16, state: IteratorState) {
        let index = index as usize;
        if self.slots.len() <= index {
            self.grow(index + 1);
        }
        self.slots[index] = Some(state);
        self.occupied |= bit(index);
    }

    /// Whether the slot holds no loop's state.
    pub(crate) fn is_free(&self, index: u16) -> bool {
        self.slots.get(index as usize).is_none_or(Option::is_none)
    }

    /// Ends a by-value loop over an array (or an empty slot): `Some` with
    /// what the slot held. `None`, leaving it in place, for the state of a
    /// by-reference loop or of an object's own iteration, which need more
    /// to end.
    pub(crate) fn take_by_value(&mut self, index: u16) -> Option<Option<IteratorState>> {
        let Some(slot) = self.slots.get_mut(index as usize) else {
            return Some(None);
        };
        match slot {
            Some(state)
                if state.source.is_some()
                    || state.traversal.is_some()
                    || state.property_hooks.is_some() =>
            {
                None
            }
            _ => {
                let taken = slot.take();
                self.vacate(index as usize);
                Some(taken)
            }
        }
    }

    /// Ending foreach transfers its remaining owners out of the activation.
    pub(crate) fn remove(&mut self, index: &u16) -> Option<IteratorState> {
        let taken = self.slots.get_mut(*index as usize)?.take();
        self.vacate(*index as usize);
        taken
    }

    /// Makes room for `len` slots, keeping the loops already there.
    #[cold]
    #[inline(never)]
    fn grow(&mut self, len: usize) {
        let mut slots = std::mem::take(&mut self.slots).into_vec();
        slots.resize_with(len, || None);
        self.slots = slots.into_boxed_slice();
    }

    /// Clears the bit of slot `index`, now empty. The bit past the last
    /// own one stays while another slot it stands for may hold a loop.
    #[inline]
    fn vacate(&mut self, index: usize) {
        if index < OVERFLOW {
            self.occupied &= !bit(index);
        } else {
            self.vacate_overflow();
        }
    }

    /// [`Iterators::vacate`] for a slot past the bits of its own.
    #[cold]
    #[inline(never)]
    fn vacate_overflow(&mut self) {
        if self
            .slots
            .get(OVERFLOW..)
            .is_none_or(|rest| rest.iter().all(Option::is_none))
        {
            self.occupied &= !bit(OVERFLOW);
        }
    }

    /// Borrow a snapshot cursor in place instead of moving the whole state per element.
    pub(crate) fn get_mut(&mut self, index: u16) -> Option<&mut IteratorState> {
        self.slots.get_mut(index as usize)?.as_mut()
    }
}

/// A `foreach` over an array goes on in the fork over the fork's array; one
/// over an object's own iterator cannot be copied.
impl crate::snapshot::ForkCopy for Iterators {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let slots = self
            .slots
            .iter()
            .map(|slot| {
                let state = slot.as_ref()?;
                if state.traversal.is_some() || state.property_hooks.is_some() {
                    fork.refuse_state(
                        "foreach",
                        "Phera\\snapshot() was called inside a foreach over an object",
                    );
                }
                Some(crate::calls::frame::IteratorState {
                    snapshot: state.snapshot.fork_copy(fork),
                    traversal: None,
                    traversal_mode: state.traversal_mode,
                    property_hooks: None,
                    source: state.source.clone(),
                    position: state.position,
                    started: state.started,
                    bulk_resume: state.bulk_resume,
                })
            })
            .collect();
        Iterators {
            occupied: self.occupied,
            slots,
        }
    }
}
