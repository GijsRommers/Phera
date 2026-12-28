//! Property storage for reflection-created lazy objects.
//!
//! ```php
//! class Record { public int $id; public string $name; }
//! $record = (new ReflectionClass(Record::class))->newLazyGhost(
//!     static function (Record $record) { $record->name = 'Loaded'; }
//! );
//! (new ReflectionProperty(Record::class, 'id'))
//!     ->setRawValueWithoutLazyInitialization($record, 42);
//! echo $record->id;   // Reads the populated slot without initialization.
//! echo $record->name; // A missing slot reaches the general property handler.
//! ```
//!
//! Cached reads already fall back for absent slots. Cached writes already call
//! a separate policy for absent slots. Lazy objects omit lazy slots, so hits on
//! populated ordinary properties use the same code. A resolved proxy keeps its
//! own table empty and resolves the effective receiver on the general path.
//! Hook caches already dispatch separately from reads and writes of storage.
//! Lazy-capable classes use their existing native-state field, which keeps
//! the ordinary object layout and allocation path intact.

use crate::Shared;
use std::any::Any;
use std::cell::{BorrowError, BorrowMutError, Ref, RefMut};
use std::collections::HashSet;

use crate::{ArrayKey, Object, PhpArray, Value};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LazyStrategy {
    Ghost,
    Proxy,
}

/// Allocated only for objects created or reset through Reflection.
pub enum LazyObject {
    Pending {
        strategy: LazyStrategy,
        initializer: Value,
        prepared: Box<dyn Any>,
        properties: HashSet<ArrayKey>,
        skip_serialization: bool,
    },
    Initializing,
    Proxy(Shared<Object>),
}

impl LazyObject {
    pub(crate) fn into_values(self, work: &mut Vec<Value>) {
        match self {
            Self::Pending { initializer, .. } => work.push(initializer),
            Self::Proxy(instance) => work.push(Value::Object(instance)),
            Self::Initializing => {}
        }
    }
}

struct LazyStorage {
    lazy: Option<Box<LazyObject>>,
    payload: Option<Box<dyn Any>>,
}

impl LazyStorage {
    fn take_values(&mut self, work: &mut Vec<Value>) {
        if let Some(lazy) = self.lazy.take() {
            lazy.into_values(work);
        }
    }
}

impl Drop for LazyStorage {
    fn drop(&mut self) {
        if self.lazy.is_some() {
            let mut work = Vec::new();
            self.take_values(&mut work);
            crate::PhpArray::drop_values(work);
        }
    }
}

/// The lazy state of an object being freed, whose PHP values go to the
/// iterative drop's work list.
pub(crate) fn take_lazy(object: &Object) -> Option<Box<LazyObject>> {
    object
        .native
        .borrow_mut()
        .as_mut()?
        .downcast_mut::<LazyStorage>()?
        .lazy
        .take()
}

impl Object {
    /// Whether none of the object's values can free another object or array
    /// when the object is freed. Its native payload is not asked, apart
    /// from the state of a lazy object.
    #[inline]
    pub(crate) fn holds_no_owners(&self) -> bool {
        self.properties
            .try_borrow()
            .is_ok_and(|properties| properties.holds_no_owners())
            && self.native.try_borrow().is_ok_and(|native| {
                native
                    .as_ref()
                    .is_none_or(|native| !native.is::<LazyStorage>())
            })
    }

    /// Whether PHP regards this wrapper as an uninitialized lazy object.
    pub fn is_uninitialized_lazy(&self) -> bool {
        matches!(self.lazy().as_deref(), Some(LazyObject::Pending { .. }))
    }

    /// Whether PHP skips this object's destructor: a lazy object that was
    /// never initialized has no state to tear down, and an initialized
    /// proxy only forwards to its real instance, whose own destructor runs
    /// when that instance goes. An initialized ghost is an ordinary object.
    ///
    /// ```php
    /// $ghost = $class->newLazyGhost($initializer);
    /// unset($ghost);        // no __destruct, and no initialization
    /// $proxy = $class->newLazyProxy(fn () => new D);
    /// $proxy->n; unset($proxy);   // __destruct runs once, on the real D
    /// ```
    pub fn skips_destructor(&self) -> bool {
        self.lazy().is_some()
    }

    pub fn lazy(&self) -> Option<Ref<'_, LazyObject>> {
        Ref::filter_map(self.native.try_borrow().ok()?, |native| {
            native
                .as_deref()?
                .downcast_ref::<LazyStorage>()?
                .lazy
                .as_deref()
        })
        .ok()
    }

    /// Replace the lazy state while preserving bookkeeping for property references.
    pub fn replace_lazy(&self, state: Option<Box<LazyObject>>) -> Option<Box<LazyObject>> {
        let mut native = self.native.try_borrow_mut().ok()?;
        let (previous, payload) = match native.take() {
            Some(native) => match native.downcast::<LazyStorage>() {
                Ok(mut storage) => (storage.lazy.take(), storage.payload.take()),
                Err(payload) => (None, Some(payload)),
            },
            None => (None, None),
        };
        *native = match state {
            Some(state) => Some(Box::new(LazyStorage {
                lazy: Some(state),
                payload,
            })),
            None => payload,
        };
        previous
    }

    pub fn native_payload(&self) -> Result<Ref<'_, Option<Box<dyn Any>>>, BorrowError> {
        Ok(Ref::map(self.native.try_borrow()?, |native| {
            match native
                .as_ref()
                .and_then(|data| data.downcast_ref::<LazyStorage>())
            {
                Some(storage) => &storage.payload,
                None => native,
            }
        }))
    }

    pub fn native_payload_mut(&self) -> Result<RefMut<'_, Option<Box<dyn Any>>>, BorrowMutError> {
        let native = self.native.try_borrow_mut()?;
        Ok(RefMut::filter_map(native, |native| {
            Some(&mut native.as_mut()?.downcast_mut::<LazyStorage>()?.payload)
        })
        .unwrap_or_else(|native| native))
    }

    /// Temporarily bypass one slot while a reflected raw write coerces its value.
    pub fn set_lazy_property(&self, key: &ArrayKey, lazy: bool) -> bool {
        let Ok(mut native) = self.native.try_borrow_mut() else {
            return false;
        };
        let Some(LazyObject::Pending { properties, .. }) = native
            .as_mut()
            .and_then(|data| data.downcast_mut::<LazyStorage>())
            .and_then(|state| state.lazy.as_deref_mut())
        else {
            return false;
        };
        if lazy {
            properties.insert(key.clone())
        } else {
            properties.remove(key)
        }
    }

    /// Raw property projections such as `(array) $proxy` follow an existing
    /// instance, without running a pending initializer.
    pub fn lazy_properties(&self) -> PhpArray {
        let Some(mut object) = self.lazy_instance() else {
            return self.to_array();
        };
        while let Some(instance) = object.lazy_instance() {
            object = instance;
        }
        object.class.order_lazy_properties(object.to_array())
    }

    pub fn lazy_instance(&self) -> Option<Shared<Object>> {
        match self.lazy().as_deref() {
            Some(LazyObject::Proxy(instance)) => Some(instance.clone()),
            _ => None,
        }
    }
}

/// A lazy object's state in a fork (see `crate::fork`): the initializer and
/// the real instance are copied like any value, and the state the class
/// itself keeps (and the prepared call) through the class's fork hook.
/// `None` when `state` is not a lazy object's.
pub(crate) fn fork_storage(
    object: &Object,
    state: &dyn Any,
    fork: &mut crate::Fork<'_>,
) -> Option<Option<Box<dyn Any>>> {
    let storage = state.downcast_ref::<LazyStorage>()?;
    let lazy = match storage.lazy.as_deref() {
        None => None,
        Some(LazyObject::Initializing) => {
            fork.refuse(object, "a lazy object is being initialized");
            return Some(None);
        }
        Some(LazyObject::Proxy(instance)) => Some(LazyObject::Proxy(fork.object(instance))),
        Some(LazyObject::Pending {
            strategy,
            initializer,
            prepared,
            properties,
            skip_serialization,
        }) => {
            let Some(prepared) = fork.native(object, prepared.as_ref()) else {
                return Some(None);
            };
            Some(LazyObject::Pending {
                strategy: *strategy,
                initializer: fork.value(initializer),
                prepared,
                properties: properties.clone(),
                skip_serialization: *skip_serialization,
            })
        }
    };
    let payload = match storage.payload.as_deref() {
        Some(payload) => match fork.native(object, payload) {
            Some(copy) => Some(copy),
            None => return Some(None),
        },
        None => None,
    };
    Some(Some(Box::new(LazyStorage {
        lazy: lazy.map(Box::new),
        payload,
    })))
}
