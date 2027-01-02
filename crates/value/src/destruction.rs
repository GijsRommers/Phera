//! Handing an object whose class has `__destruct` to the interpreter when
//! its last reference goes away.
//!
//! ```php
//! class Lock {
//!     public function __destruct() { echo "released\n"; }
//! }
//! function work() {
//!     $lock = new Lock;
//!     echo "working\n";
//! }                       // $lock's last reference ends here
//! work();
//! echo "done\n";          // prints: working, released, done
//! ```
//!
//! PHP runs the destructor at the moment the reference count reaches zero,
//! before the next statement. In Phera `Shared` owns the count, and Rust frees
//! the object in `Drop`. A `Drop` cannot run PHP code: it has no interpreter,
//! cannot wait for an asynchronous native call, and by the time it runs the
//! `Shared` is gone, so the object can no longer be passed as `$this`.
//!
//! So the drop hands the object over instead of freeing it:
//!
//! 1. An object whose class declares `__destruct` is created with its
//!    [`Destruction`] set to `Due`. Every other object stays `Never` and
//!    pays one comparison when it is freed, and nothing while it lives.
//! 2. When a `Due` object is dropped, its `Drop` moves the object's contents
//!    (class, properties, native state, and its hold on its id) into a new
//!    `Shared<Object>` marked `Done`, and pushes that onto the request's
//!    [`DoomedObjects`] queue. The id is still taken, so `spl_object_id`
//!    and `var_dump` see the same object.
//! 3. The interpreter looks at the queue after each instruction that can
//!    release a value, and calls `__destruct` on each queued object, in the
//!    order they were released, before it runs the next instruction.
//! 4. After the destructor the interpreter drops its handle. If the
//!    destructor stored `$this` somewhere, the object lives on; because it
//!    is `Done`, its next release frees it without another destructor call,
//!    as in PHP.
//!
//! Nothing here is `unsafe`: the object is rebuilt from moved fields rather
//! than revived. No destructor is lost (the queue owns the object until the
//! interpreter takes it) and none runs twice (only a `Due` object is queued,
//! and the queued copy is `Done`). At the end of a request the pool is
//! closed: objects freed after that are freed without their destructor, as
//! PHP frees what is left after it has run the destructors.

use crate::Shared;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::pin::Pin;
use std::rc::Rc;

use crate::array::PhpArray;
use crate::object::{Identity, Object, ObjectIds};
use crate::value::Value;

mod resource_release;
pub use resource_release::{ReleasedResource, ResourceRelease};

/// Where an object stands with its destructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destruction {
    /// Its class has no `__destruct`.
    Never,
    /// `__destruct` runs when the last reference goes away.
    Due,
    /// `__destruct` has been called, or the request has ended; the next
    /// release frees the object.
    Done,
}

/// A PHP callback due after releasing the last owner of a value.
#[derive(Debug)]
pub enum Doomed {
    Object(Shared<Object>),
    Resource(Box<ReleasedResource>),
    /// The script goes on when this is done.
    Wait(Wait),
    /// The id of an object freed while what it held still waited for its
    /// destructor; see [`DeferredId`].
    Id(DeferredId),
    /// A generator whose `finally` blocks are to run and whose variables
    /// are to be released now; the interpreter keeps it.
    Generator,
    /// The rest of a release that stopped at the object before it in the
    /// queue; see [`Unreleased`].
    Rest(Unreleased),
}

/// What a release started outside PHP, such as the commit of
/// `INSERT ... RETURNING` at the end of its cursor.
pub struct Wait(pub Pin<Box<dyn Future<Output = ()>>>);

impl fmt::Debug for Wait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Wait")
    }
}

/// Values that are still to be released, the next one last.
///
/// PHP releases the values of an array one after the other, and runs the
/// destructor of an object before it looks at the next value:
///
/// ```php
/// $shared = new Named('shared');
/// $list = [new Named('first', $shared), new Named('second'), [$shared]];
/// $shared = null;
/// $list = null;       // first, second, shared
/// ```
///
/// When `first` goes, `shared` has two owners. If the whole list were
/// released before `first` runs its destructor, `first` would be the last
/// owner of `shared`, which would go before `second`. So a release stops at
/// an object that waits for its destructor and leaves the values it did not
/// reach in the queue.
#[derive(Debug)]
pub struct Unreleased(Vec<Value>);

/// Releases what a native state held, the last value first, as an array
/// releases its values: without recursion, and at an object with a
/// destructor the rest waits for the interpreter.
pub fn release_values(values: Vec<Value>) {
    PhpArray::drop_values(values);
}

impl Drop for Unreleased {
    /// Goes on with the release, up to the next destructor.
    fn drop(&mut self) {
        PhpArray::drop_values(std::mem::take(&mut self.0));
    }
}

/// The id of an object that is gone, kept taken until the destructors
/// queued before it have run.
///
/// PHP frees what an object holds before the object itself, and an object
/// it holds that has a destructor runs that destructor right there, so
/// the holder's id is the last one to come free:
///
/// ```php
/// class Lock { function __destruct() {} }
/// class Holder { public $lock; }
/// function work() { $h = new Holder; $h->lock = new Lock; }  // #1 holds #2
/// work();                         // ~Lock runs, #2 is freed, then #1
/// var_dump(new stdClass);         // #1
/// ```
///
/// Here the lock waits in the queue for the interpreter, so the holder's
/// id goes into the queue behind it and comes free when the interpreter
/// reaches it (or when the queue is dropped).
#[derive(Debug)]
pub struct DeferredId {
    pool: Rc<ObjectIds>,
    id: u32,
    incarnated: bool,
}

impl Drop for DeferredId {
    fn drop(&mut self) {
        self.pool.give_back(self.id, self.incarnated);
    }
}

/// The values of a request whose release callback is due, oldest first.
#[derive(Debug, Default)]
pub(crate) struct DoomedObjects {
    queue: RefCell<Vec<Doomed>>,
    /// Set while the queue holds something: the interpreter tests this
    /// after instructions, so it is a plain flag rather than a borrow.
    waiting: Cell<bool>,
    /// The request has ended: objects are freed, not queued.
    closed: Cell<bool>,
    /// How many live objects still have their destructor due. While there
    /// are none, no release can make one due, and the interpreter runs its
    /// fast paths without looking.
    due: Cell<usize>,
    /// When each object with a destructor was made, by its id: the cycle
    /// collector destroys in that order, as an id may be a reused one.
    made: RefCell<Vec<u32>>,
    /// How many such objects the request has made.
    count: Cell<u32>,
}

impl DoomedObjects {
    /// The queue of a fork of `source`'s request: nothing waits in it, and
    /// the objects it copies were made in the same order.
    pub(crate) fn fork(source: &Self) -> Self {
        let queue = Self::default();
        queue.restart(source);
        queue
    }

    pub(crate) fn restart(&self, source: &Self) {
        debug_assert!(self.queue.borrow().is_empty());
        self.due.set(0);
        self.count.set(source.count.get());
        self.made.borrow_mut().clone_from(&source.made.borrow());
        self.waiting.set(false);
        self.closed.set(false);
    }

    /// Whether something waits in the queue for the interpreter (not only
    /// a wake-up for other work). Cheap while nothing does: one flag.
    #[inline]
    pub(crate) fn holds_released(&self) -> bool {
        self.waiting.get()
            && !self.closed.get()
            && self.queue.try_borrow().is_ok_and(|queue| !queue.is_empty())
    }

    /// Queues the id of an object freed after a release still waiting in
    /// the queue (see [`DeferredId`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn defer_id(&self, pool: &Rc<ObjectIds>, id: u32, incarnated: bool) {
        self.push(Doomed::Id(DeferredId {
            pool: pool.clone(),
            id,
            incarnated,
        }));
    }

    /// Numbers a new object with a destructor.
    fn expect(&self, id: u32) {
        self.due.set(self.due.get() + 1);
        let number = self.count.get().wrapping_add(1);
        self.count.set(number);
        if let Ok(mut made) = self.made.try_borrow_mut() {
            let index = id as usize;
            if index >= made.len() {
                made.resize(index + 1, 0);
            }
            made[index] = number;
        }
    }

    fn push(&self, released: Doomed) {
        // The queue is only ever borrowed for a push or a `take`, neither of
        // which can drop an object, so this borrow cannot be taken already.
        if let Ok(mut queue) = self.queue.try_borrow_mut() {
            queue.push(released);
            self.waiting.set(true);
        }
    }
}

impl Object {
    /// Whether the object waits for its destructor.
    pub fn destruction(&self) -> Destruction {
        self.destruction.get()
    }

    /// Marks a new object of a class that declares `__destruct`.
    pub fn expect_destructor(&self) {
        if self.destruction.get() != Destruction::Due {
            self.destruction.set(Destruction::Due);
            if let Some(pool) = &self.pool {
                pool.doomed.expect(self.id);
            }
        }
    }

    /// Puts a fork's copy of an object where its original stands with its
    /// destructor. Its place in the order of creation came with the pool.
    pub(crate) fn stand_as(&self, original: Destruction) {
        self.destruction.set(original);
        if original == Destruction::Due
            && let Some(pool) = &self.pool
        {
            pool.expect_close();
        }
    }

    /// The object's destructor is no longer due (it is queued, has run, or
    /// must not run): one fewer for the pool's count.
    fn no_longer_due(&self) {
        if self.destruction.get() == Destruction::Due
            && let Some(pool) = &self.pool
        {
            let due = &pool.doomed.due;
            due.set(due.get().saturating_sub(1));
        }
    }

    /// The id pool of the object's request, which also says whether a
    /// destructor is due there; `None` for an object made without one.
    pub fn pool(&self) -> Option<Rc<ObjectIds>> {
        self.pool.clone()
    }

    /// Whether releases made before this one still wait for the interpreter.
    /// A release that comes to this object then has to wait behind them.
    #[inline]
    pub fn waits_for_releases(&self) -> bool {
        self.pool
            .as_ref()
            .is_some_and(|pool| pool.doomed.holds_released())
    }

    /// Records that the destructor has run (or must no longer run).
    pub fn mark_destructed(&self) {
        self.no_longer_due();
        self.destruction.set(Destruction::Done);
    }

    /// The contents of an object being dropped, moved into a new object
    /// that waits in the queue for its destructor.
    #[cold]
    #[inline(never)]
    fn hand_over(&mut self) {
        self.no_longer_due();
        // The pool moves with the contents: the id goes back when the new
        // object is freed, and the new object unregisters itself then.
        let taken = &mut self.identity.pool;
        let Some(pool) = taken.take_if(|pool| !pool.doomed.closed.get()) else {
            return;
        };
        let mut identity = Identity::new(Some(pool.clone()), self.id);
        identity.incarnated = true;
        identity.destruction.set(Destruction::Done);
        let origin = self.address();
        let doomed = Shared::new(Object {
            class: self.class.clone(),
            properties: RefCell::new(self.properties.take()),
            native: RefCell::new(self.native.take()),
            attachments: Cell::new(self.attachments.take()),
            identity,
        });
        if let Ok(mut incarnations) = pool.incarnations.try_borrow_mut() {
            let index = self.id as usize;
            if index >= incarnations.len() {
                incarnations.resize_with(index + 1, || None);
            }
            incarnations[index] = Some((origin, Shared::downgrade(&doomed)));
        }
        pool.doomed.push(Doomed::Object(doomed));
    }
}

impl Drop for Object {
    /// An object without a destructor is simply freed (its property table
    /// frees nested values without recursion, see `array::drop`), and its
    /// id goes back to the pool after that, when its last field, the
    /// [`Identity`], is dropped.
    #[inline]
    fn drop(&mut self) {
        if self.destruction.get() == Destruction::Due {
            self.hand_over();
        }
    }
}

impl ObjectIds {
    /// Whether some live object still has its destructor due. While none
    /// has, no release can queue one.
    #[inline]
    pub fn has_due(&self) -> bool {
        self.doomed.due.get() != 0
    }

    /// Sorts objects with a destructor by when they were made.
    pub fn sort_by_age(&self, objects: &mut [Shared<Object>]) {
        let made = self.doomed.made.borrow();
        objects.sort_by_key(|object| made.get(object.id as usize).copied());
    }

    /// Whether releases wait for the interpreter (not only a wake-up for
    /// other work).
    #[inline]
    pub fn holds_released(&self) -> bool {
        self.doomed.holds_released()
    }

    /// Counts a value whose release has work for the interpreter, as one of
    /// an object with a destructor: a generator that has a `finally` block, or
    /// a database cursor that is on a thread.
    pub fn expect_close(&self) {
        self.doomed.due.set(self.doomed.due.get() + 1);
    }

    /// The end of what [`ObjectIds::expect_close`] counted.
    pub fn no_longer_expect_close(&self) {
        self.doomed.due.set(self.doomed.due.get().saturating_sub(1));
    }

    /// A generator was released, which the interpreter has to close.
    pub fn close_generator(&self) {
        if !self.doomed.closed.get() {
            self.doomed.push(Doomed::Generator);
        }
    }

    /// Lets the interpreter wait for `work` before the next instruction. A
    /// request that is over does not.
    pub fn wait_for(&self, work: impl Future<Output = ()> + 'static) {
        if !self.doomed.closed.get() {
            self.doomed.push(Doomed::Wait(Wait(Box::pin(work))));
        }
    }

    /// Leaves the values of a release that stopped for the interpreter, the
    /// next one last. Without one that waits, they are released here.
    pub fn release_later(&self, values: Vec<Value>) {
        let rest = Unreleased(values);
        if !rest.0.is_empty() && self.doomed.holds_released() {
            self.doomed.push(Doomed::Rest(rest));
        }
    }

    /// Whether some object waits for its destructor. Cheap: one flag.
    #[inline]
    pub fn has_doomed(&self) -> bool {
        self.doomed.waiting.get()
    }

    /// Makes the interpreter's check for due destructors fire at the next
    /// instruction boundary, for other work that must happen there (an
    /// automatic cycle collection).
    pub fn wake_interpreter(&self) {
        self.doomed.waiting.set(true);
    }

    /// Moves what waits for the interpreter to `due`, the next one last.
    pub fn take_doomed_into(&self, due: &mut Vec<Doomed>) {
        if !self.doomed.waiting.replace(false) {
            return;
        }
        if let Ok(mut queue) = self.doomed.queue.try_borrow_mut() {
            due.extend(queue.drain(..).rev());
        }
    }

    /// The objects waiting for their destructor, in the order they were
    /// released, leaving the queue empty.
    pub fn take_doomed(&self) -> Vec<Doomed> {
        self.doomed.waiting.set(false);
        self.doomed
            .queue
            .try_borrow_mut()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// The request is over: from now on objects are freed without their
    /// destructor. Returns what was still queued, for the caller to free.
    pub fn close(&self) -> Vec<Doomed> {
        self.doomed.closed.set(true);
        self.take_doomed()
    }
}

#[cfg(test)]
impl Doomed {
    pub(crate) fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    pub(crate) fn object(&self) -> &Shared<Object> {
        let Self::Object(object) = self else {
            panic!("expected an object")
        };
        object
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::rc::Rc;

    use crate::object::{ClassHandle, Object, ObjectIds};
    use crate::{ArrayKey, Value};

    use super::Destruction;

    struct Guard;

    impl ClassHandle for Guard {
        fn name(&self) -> &str {
            "Guard"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    fn guard(ids: &Rc<ObjectIds>) -> crate::Shared<Object> {
        let object = Object::allocate(ids, Rc::new(Guard));
        object.expect_destructor();
        crate::Shared::new(object)
    }

    #[test]
    fn a_released_object_waits_with_its_id_and_properties() {
        let ids = ObjectIds::new();
        let object = guard(&ids);
        object.set(ArrayKey::str("name"), Value::from("lock"));
        drop(object);
        assert!(ids.has_doomed());
        assert_eq!(ids.live(), 1);
        let doomed = ids.take_doomed();
        assert!(!ids.has_doomed());
        assert_eq!(doomed.len(), 1);
        assert_eq!(doomed[0].object().id, 1);
        assert_eq!(doomed[0].object().destruction(), Destruction::Done);
        assert_eq!(
            doomed[0].object().get(&ArrayKey::str("name")),
            Some(Value::from("lock"))
        );
        drop(doomed);
        assert_eq!(ids.live(), 0);
        assert!(!ids.has_doomed());
    }

    #[test]
    fn objects_wait_in_the_order_they_were_released() {
        let ids = ObjectIds::new();
        let (first, second) = (guard(&ids), guard(&ids));
        drop(second);
        drop(first);
        let order: Vec<u32> = ids
            .take_doomed()
            .iter()
            .map(|item| item.object().id)
            .collect();
        assert_eq!(order, vec![2, 1]);
    }

    #[test]
    fn a_slot_walk_stops_releasing_shared_handles_at_the_first_destructor() {
        let ids = ObjectIds::new();
        let shared = guard(&ids);
        let first = guard(&ids);
        let last = guard(&ids);
        let (first_id, last_id) = (first.id, last.id);
        let slots = [
            Some(Value::Object(shared.clone())),
            None,
            Some(Value::Object(first)),
            None,
            Some(Value::Object(shared.clone())),
            Some(Value::Object(last)),
        ];
        crate::PhpArray::release_entries(slots.into_iter());
        let due = ids.take_doomed();
        assert_eq!(due[0].object().id, first_id);
        assert_eq!(crate::Shared::strong_count(&shared), 2);
        drop(due);
        assert_eq!(crate::Shared::strong_count(&shared), 1);
        assert_eq!(ids.take_doomed()[0].object().id, last_id);
        drop(shared);
        drop(ids.take_doomed());
        assert_eq!(ids.live(), 0);
    }

    #[test]
    fn a_closed_pool_frees_instead_of_queueing() {
        let ids = ObjectIds::new();
        let object = guard(&ids);
        assert!(ids.close().is_empty());
        drop(object);
        assert!(!ids.has_doomed());
        assert_eq!(ids.live(), 0);
    }

    /// A chain of 100,000 objects with destructors, released at once, is
    /// queued without recursion: each object is queued whole, with its
    /// properties, and the next one is released only when the interpreter
    /// drops the queued one.
    #[test]
    fn a_long_chain_with_destructors_does_not_recurse() {
        let ids = ObjectIds::new();
        let mut head = Value::Null;
        for _ in 0..100_000 {
            let node = guard(&ids);
            node.set(ArrayKey::str("next"), head);
            head = Value::Object(node);
        }
        drop(head);
        let mut destructed = 0;
        loop {
            let doomed = ids.take_doomed();
            if doomed.is_empty() {
                break;
            }
            destructed += doomed.iter().filter(|item| item.is_object()).count();
        }
        assert_eq!(destructed, 100_000);
        assert_eq!(ids.live(), 0);
    }
}
