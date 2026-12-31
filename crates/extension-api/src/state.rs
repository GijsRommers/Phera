//! Storage that lives as long as one request.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

/// What extensions remember during a request: the response headers, the
/// output buffers, an open session.
///
/// Each extension defines its own state type and reaches it through that
/// type, so extensions cannot touch each other's state and the VM needs to
/// know none of them:
///
/// ```
/// use phera_extension_api::RequestState;
///
/// #[derive(Default)]
/// struct Counter(u32);
///
/// let mut state = RequestState::default();
/// state.get_or_default::<Counter>().0 += 1;
/// assert_eq!(state.get::<Counter>().map(|counter| counter.0), Some(1));
/// ```
///
/// State that native functions read on every call (the mbstring encoding,
/// the PCRE limits) gets a fixed place with [`crate::state_slot!`] and is
/// read with [`RequestState::slot_or_default`]: one index into a flat table
/// instead of a search by type.
#[derive(Default)]
pub struct RequestState {
    /// State of types without a fixed place, in the order it was made; a
    /// request has a few dozen at most, searched by type.
    others: Vec<Slot>,
    /// State of [`StateSlot`] types, at the index their slot names.
    slotted: Vec<Option<Slot>>,
    /// How often a function asked for its state, to check what a
    /// registration says of it (see [`crate::DependsOn`]).
    #[cfg(debug_assertions)]
    uses: std::cell::Cell<u32>,
}

/// One extension's state, with its type and that type's name for error
/// messages.
struct Slot {
    type_id: TypeId,
    value: Box<dyn Any>,
    name: &'static str,
    /// The [`StateFork`] that made this value, for
    /// [`RequestState::fork_frozen`].
    fork: Option<StateFork>,
}

impl Slot {
    fn new<T: Default + 'static>() -> Self {
        Slot {
            type_id: TypeId::of::<T>(),
            value: Box::new(T::default()),
            name: std::any::type_name::<T>(),
            fork: None,
        }
    }
}

/// A state type with a fixed index in every [`RequestState`] of the
/// process. Implement it with [`crate::state_slot!`].
pub trait StateSlot: Default + 'static {
    /// This type's index; the same for the whole process.
    fn slot() -> usize;
}

/// Gives a state type a fixed place in [`RequestState`]:
///
/// ```
/// use phera_extension_api::RequestState;
///
/// #[derive(Default)]
/// struct Settings {
///     limit: u32,
/// }
/// phera_extension_api::state_slot!(Settings);
///
/// let mut state = RequestState::default();
/// state.slot_or_default::<Settings>().limit = 7;
/// assert_eq!(state.slot::<Settings>().map(|settings| settings.limit), Some(7));
/// // The ordinary lookups find it too.
/// assert_eq!(state.get::<Settings>().map(|settings| settings.limit), Some(7));
/// ```
#[macro_export]
macro_rules! state_slot {
    ($state:ty) => {
        impl $crate::StateSlot for $state {
            #[inline]
            fn slot() -> usize {
                static SLOT: ::std::sync::OnceLock<usize> = ::std::sync::OnceLock::new();
                *SLOT.get_or_init($crate::next_state_slot)
            }
        }
    };
}

/// Hands out the next free slot index; used by [`state_slot!`].
#[doc(hidden)]
pub fn next_state_slot() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// How a fork of a snapshot gets an extension's state; registered with
/// [`crate::Registry::fork_state`]. `None` means the fork starts without
/// it, as a new request does ([`fresh_state`]); [`copy_state`] copies it.
pub type StateFork = fn(&dyn Any, &mut phera_value::Fork<'_>) -> Option<Box<dyn Any>>;

/// The fork starts without this state, as a new request would.
pub fn fresh_state(_state: &dyn Any, _fork: &mut phera_value::Fork<'_>) -> Option<Box<dyn Any>> {
    None
}

/// The fork gets a clone of this state; for state that holds no PHP value.
pub fn copy_state<T: Clone + 'static>(
    state: &dyn Any,
    _fork: &mut phera_value::Fork<'_>,
) -> Option<Box<dyn Any>> {
    Some(Box::new(state.downcast_ref::<T>()?.clone()))
}

/// Where a state value is kept.
#[derive(Clone, Copy)]
enum Place {
    Other(usize),
    Slotted(usize),
}

/// The value as a `T`. A slot holds the type it was made for; if that were
/// ever not so, it starts over with a fresh value instead of panicking.
fn downcast_or_reset<T: Default + 'static>(slot: &mut Slot) -> &mut T {
    // The slot's own copy of the type is a plain read; each question to the
    // value itself is an indirect call.
    if slot.type_id != TypeId::of::<T>() {
        *slot = Slot::new::<T>();
    }
    match slot.value.downcast_mut::<T>() {
        Some(state) => state,
        None => unreachable!("a slot names the type of its value"),
    }
}

impl RequestState {
    /// How often state was asked for; always 0 in a release build.
    #[inline(always)]
    pub fn uses(&self) -> u32 {
        #[cfg(debug_assertions)]
        return self.uses.get();
        #[cfg(not(debug_assertions))]
        0
    }

    #[inline(always)]
    fn count_use(&self) {
        #[cfg(debug_assertions)]
        self.uses.set(self.uses.get().wrapping_add(1));
    }

    fn place(&self, id: TypeId) -> Option<Place> {
        if let Some(index) = self.others.iter().position(|slot| slot.type_id == id) {
            return Some(Place::Other(index));
        }
        self.slotted
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|slot| slot.type_id == id))
            .map(Place::Slotted)
    }

    fn at(&mut self, place: Place) -> &mut Slot {
        match place {
            Place::Other(index) => &mut self.others[index],
            Place::Slotted(index) => match &mut self.slotted[index] {
                Some(slot) => slot,
                None => unreachable!("a slotted place always holds state"),
            },
        }
    }

    /// The state of type `T`, created on first use.
    #[inline]
    pub fn get_or_default<T: Default + 'static>(&mut self) -> &mut T {
        self.count_use();
        let place = match self.place(TypeId::of::<T>()) {
            Some(place) => place,
            None => {
                self.others.push(Slot::new::<T>());
                Place::Other(self.others.len() - 1)
            }
        };
        downcast_or_reset(self.at(place))
    }

    /// The state of type `T`, if anything created it.
    #[inline]
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.count_use();
        let slot = match self.place(TypeId::of::<T>())? {
            Place::Other(index) => &self.others[index],
            Place::Slotted(index) => self.slotted[index].as_ref()?,
        };
        slot.value.downcast_ref()
    }

    /// The state of slotted type `T`, created on first use: one index into
    /// the slot table.
    #[inline]
    pub fn slot_or_default<T: StateSlot>(&mut self) -> &mut T {
        self.count_use();
        let index = T::slot();
        let filled = matches!(self.slotted.get(index), Some(Some(_)));
        if !filled {
            self.fill_slot::<T>(index);
        }
        match &mut self.slotted[index] {
            Some(slot) => downcast_or_reset(slot),
            None => unreachable!("the slot was just filled"),
        }
    }

    /// The state of slotted type `T`, if anything created it.
    #[inline]
    pub fn slot<T: StateSlot>(&self) -> Option<&T> {
        self.count_use();
        match self.slotted.get(T::slot()) {
            Some(Some(slot)) => slot.value.downcast_ref(),
            // Made through `get_or_default` before its slot was used: then
            // it is among the others, and nowhere else.
            _ => {
                let id = TypeId::of::<T>();
                self.others
                    .iter()
                    .find(|slot| slot.type_id == id)
                    .and_then(|slot| slot.value.downcast_ref())
            }
        }
    }

    /// Puts `T`'s state in its slot: the value an ordinary lookup made
    /// earlier, or a fresh one.
    #[cold]
    #[inline(never)]
    fn fill_slot<T: StateSlot>(&mut self, index: usize) {
        if self.slotted.len() <= index {
            self.slotted.resize_with(index + 1, || None);
        }
        let id = TypeId::of::<T>();
        let slot = match self.others.iter().position(|slot| slot.type_id == id) {
            Some(earlier) => self.others.remove(earlier),
            None => Slot::new::<T>(),
        };
        self.slotted[index] = Some(slot);
    }

    /// Removes and returns the state of type `T`. The runtime uses this after
    /// a request to collect what an extension gathered.
    pub fn take<T: 'static>(&mut self) -> Option<T> {
        self.count_use();
        let slot = match self.place(TypeId::of::<T>())? {
            Place::Other(index) => self.others.swap_remove(index),
            Place::Slotted(index) => self.slotted[index].take()?,
        };
        slot.value.downcast().ok().map(|state| *state)
    }

    /// The state of a fork of a snapshot: each extension's state as its
    /// registered [`StateFork`] makes it. A type with no registered fork
    /// cannot be copied safely; its name is the error.
    pub fn fork(
        &self,
        forks: &HashMap<TypeId, StateFork>,
        fork: &mut phera_value::Fork<'_>,
    ) -> Result<RequestState, &'static str> {
        self.fork_by(|slot| forks.get(&slot.type_id).copied(), fork)
    }

    /// The same for a state that [`RequestState::fork`] made with these very
    /// `forks`, as each request gets from its snapshot: only state that came
    /// after that is looked up.
    pub fn fork_frozen(
        &self,
        forks: &HashMap<TypeId, StateFork>,
        fork: &mut phera_value::Fork<'_>,
    ) -> Result<RequestState, &'static str> {
        self.fork_by(
            |slot| slot.fork.or_else(|| forks.get(&slot.type_id).copied()),
            fork,
        )
    }

    fn fork_by(
        &self,
        registered: impl Fn(&Slot) -> Option<StateFork>,
        fork: &mut phera_value::Fork<'_>,
    ) -> Result<RequestState, &'static str> {
        let copy_slot = |slot: &Slot, fork: &mut phera_value::Fork<'_>| {
            let make = registered(slot).ok_or(slot.name)?;
            Ok(make(slot.value.as_ref(), fork).map(|value| Slot {
                // Of the value itself: `downcast_or_reset` relies on it.
                type_id: value.as_ref().type_id(),
                value,
                name: slot.name,
                fork: Some(make),
            }))
        };
        let mut copy = RequestState {
            others: Vec::with_capacity(self.others.len()),
            slotted: Vec::with_capacity(self.slotted.len()),
            #[cfg(debug_assertions)]
            uses: Default::default(),
        };
        for slot in &self.others {
            copy.others.extend(copy_slot(slot, fork)?);
        }
        for slot in &self.slotted {
            let forked = match slot {
                Some(slot) => copy_slot(slot, fork)?,
                None => None,
            };
            copy.slotted.push(forked);
        }
        Ok(copy)
    }
}

/// Child resources can check this flag at teardown after a PHP execution timeout.
#[derive(Clone, Default)]
pub struct ProcessCancellation(Arc<AtomicBool>);

impl ProcessCancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Stored in [`RequestState`] when a request runs from a strict AOT image that
/// forbids runtime code evaluation or dynamic class aliasing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageSeal {
    pub forbid_eval: bool,
    pub forbid_class_alias: bool,
}

#[cfg(test)]
mod tests {
    use super::{RequestState, StateFork, copy_state, fresh_state};
    use std::any::TypeId;
    use std::collections::HashMap;

    #[derive(Clone, Default, Debug, PartialEq)]
    struct Hot(u32);
    crate::state_slot!(Hot);

    #[derive(Clone, Default, Debug, PartialEq)]
    struct AlsoHot(&'static str);
    crate::state_slot!(AlsoHot);

    #[derive(Clone, Default, Debug, PartialEq)]
    struct Cold(u32);

    struct NoNatives;
    impl phera_value::NativeFork for NoNatives {
        fn fork_native(
            &self,
            _object: &phera_value::Object,
            _state: &dyn std::any::Any,
            _fork: &mut phera_value::Fork<'_>,
        ) -> Result<Box<dyn std::any::Any>, String> {
            Err("no native objects here".into())
        }
        fn fork_resource(
            &self,
            _resource: &phera_value::Resource,
            _fork: &mut phera_value::Fork<'_>,
        ) -> Result<phera_value::Resource, String> {
            Err("no resources here".into())
        }
    }

    #[test]
    fn slotted_and_searched_state_are_one_value_per_type() {
        let mut state = RequestState::default();
        assert!(state.slot::<Hot>().is_none());
        state.slot_or_default::<Hot>().0 = 3;
        state.slot_or_default::<AlsoHot>().0 = "also";
        state.get_or_default::<Cold>().0 = 9;
        // The ordinary lookups reach slotted state, and the other way round.
        assert_eq!(state.get::<Hot>(), Some(&Hot(3)));
        state.get_or_default::<Hot>().0 += 1;
        assert_eq!(state.slot::<Hot>(), Some(&Hot(4)));
        assert_eq!(state.slot::<AlsoHot>(), Some(&AlsoHot("also")));
        assert_eq!(state.get::<Cold>(), Some(&Cold(9)));
        assert_eq!(state.take::<Hot>(), Some(Hot(4)));
        assert!(state.slot::<Hot>().is_none());
        assert_eq!(state.slot_or_default::<Hot>(), &mut Hot(0));
    }

    #[test]
    fn state_made_before_its_slot_moves_into_it() {
        let mut state = RequestState::default();
        state.get_or_default::<AlsoHot>().0 = "early";
        assert_eq!(state.slot::<AlsoHot>(), Some(&AlsoHot("early")));
        assert_eq!(state.slot_or_default::<AlsoHot>().0, "early");
        state.slot_or_default::<AlsoHot>().0 = "late";
        assert_eq!(state.get::<AlsoHot>(), Some(&AlsoHot("late")));
    }

    #[test]
    fn a_fork_copies_or_drops_each_state_as_registered() {
        let mut state = RequestState::default();
        state.slot_or_default::<Hot>().0 = 7;
        state.slot_or_default::<AlsoHot>().0 = "request only";
        state.get_or_default::<Cold>().0 = 5;
        let mut forks: HashMap<TypeId, StateFork> = HashMap::new();
        forks.insert(TypeId::of::<Hot>(), copy_state::<Hot>);
        forks.insert(TypeId::of::<AlsoHot>(), fresh_state);
        forks.insert(TypeId::of::<Cold>(), copy_state::<Cold>);
        let ids = phera_value::ObjectIds::default();
        let mut fork = phera_value::Fork::new(&ids, &NoNatives);
        let mut copy = state
            .fork(&forks, &mut fork)
            .expect("every type has a fork");
        assert_eq!(copy.slot::<Hot>(), Some(&Hot(7)));
        assert!(copy.slot::<AlsoHot>().is_none());
        assert_eq!(copy.get::<Cold>(), Some(&Cold(5)));
        // The fork's state is its own.
        copy.slot_or_default::<Hot>().0 = 8;
        assert_eq!(state.slot::<Hot>(), Some(&Hot(7)));
        // A type without a registered fork refuses the copy by name.
        forks.remove(&TypeId::of::<Hot>());
        let mut fork = phera_value::Fork::new(&ids, &NoNatives);
        let refused = state.fork(&forks, &mut fork).err().expect("refused");
        assert!(refused.ends_with("Hot"), "{refused}");
    }

    #[test]
    fn a_fork_that_makes_another_type_starts_over() {
        let mut state = RequestState::default();
        state.slot_or_default::<Hot>().0 = 7;
        state.get_or_default::<Cold>().0 = 5;
        let forks: HashMap<TypeId, StateFork> = HashMap::from([
            (
                TypeId::of::<Hot>(),
                (|_, _| Some(Box::new(Cold(1)))) as StateFork,
            ),
            (TypeId::of::<Cold>(), |_, _| Some(Box::new(Hot(2)))),
        ]);
        let ids = phera_value::ObjectIds::default();
        let mut fork = phera_value::Fork::new(&ids, &NoNatives);
        let mut copy = state.fork(&forks, &mut fork).expect("both have a fork");
        assert_eq!(copy.slot_or_default::<Hot>(), &mut Hot(0));
        assert_eq!(copy.get_or_default::<Cold>(), &mut Cold(0));
    }

    #[test]
    fn a_fork_of_a_fork_follows_the_forks_it_is_given() {
        let mut state = RequestState::default();
        state.slot_or_default::<Hot>().0 = 7;
        state.get_or_default::<Cold>().0 = 5;
        let copies: HashMap<TypeId, StateFork> = HashMap::from([
            (TypeId::of::<Hot>(), copy_state::<Hot> as StateFork),
            (TypeId::of::<Cold>(), copy_state::<Cold>),
        ]);
        let ids = phera_value::ObjectIds::default();
        let mut fork = phera_value::Fork::new(&ids, &NoNatives);
        let mut copy = state.fork(&copies, &mut fork).expect("both are copied");

        let fresh: HashMap<TypeId, StateFork> = HashMap::from([
            (TypeId::of::<Hot>(), fresh_state as StateFork),
            (TypeId::of::<Cold>(), fresh_state),
        ]);
        let second = copy.fork(&fresh, &mut fork).expect("both start over");
        assert!(second.slot::<Hot>().is_none());
        assert!(second.get::<Cold>().is_none());

        let mut others = copies.clone();
        others.remove(&TypeId::of::<Hot>());
        let refused = copy.fork(&others, &mut fork).err().expect("refused");
        assert!(refused.ends_with("Hot"), "{refused}");
        let mut others = copies.clone();
        others.remove(&TypeId::of::<Cold>());
        let refused = copy.fork(&others, &mut fork).err().expect("refused");
        assert!(refused.ends_with("Cold"), "{refused}");

        // A snapshot's requests: what is new since is still looked up.
        copy.slot_or_default::<AlsoHot>().0 = "new";
        let refused = copy.fork_frozen(&copies, &mut fork).err();
        assert!(refused.expect("refused").ends_with("AlsoHot"));
        let _ = copy.take::<AlsoHot>();
        let request = copy.fork_frozen(&copies, &mut fork).expect("as before");
        assert_eq!(request.slot::<Hot>(), Some(&Hot(7)));
        assert_eq!(request.get::<Cold>(), Some(&Cold(5)));
    }
}
