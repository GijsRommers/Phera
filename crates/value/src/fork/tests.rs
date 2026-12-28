//! The copier keeps sharing, cycles and ids, and copies only what it must.

use crate::Shared;
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use super::{Fork, NativeFork};
use crate::{ArrayKey, ClassHandle, Object, ObjectIds, PhpArray, Value, WeakObject};

struct Node;

impl ClassHandle for Node {
    fn name(&self) -> &str {
        "Node"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Native state of the tests: a number is copied, a string refused.
struct Natives;

impl NativeFork for Natives {
    fn fork_native(
        &self,
        _object: &Object,
        state: &dyn Any,
        _fork: &mut Fork<'_>,
    ) -> Result<Box<dyn Any>, String> {
        match state.downcast_ref::<i64>() {
            Some(number) => Ok(Box::new(*number)),
            None => Err("an open file".into()),
        }
    }

    fn fork_resource(
        &self,
        _resource: &crate::object::Resource,
        _fork: &mut Fork<'_>,
    ) -> Result<crate::object::Resource, String> {
        Err("a file".into())
    }
}

fn object(ids: &Rc<ObjectIds>) -> Shared<Object> {
    Shared::new(Object::allocate(ids, Rc::new(Node)))
}

fn property(object: &Object, name: &str) -> Value {
    object.get(&ArrayKey::str(name)).unwrap_or_default()
}

fn as_object(value: &Value) -> Shared<Object> {
    match value {
        Value::Object(object) => object.clone(),
        other => panic!("not an object: {other:?}"),
    }
}

/// `$a->self = $a; $root = [$a, $a]`: one copy, still a cycle, same id.
#[test]
fn sharing_cycles_and_ids_survive() {
    let ids = ObjectIds::new();
    let a = object(&ids);
    a.set(ArrayKey::str("self"), Value::Object(a.clone()));
    let mut root = PhpArray::new();
    root.push(Value::Object(a.clone())).ok();
    root.push(Value::Object(a.clone())).ok();
    let root = Value::Array(Shared::new(root));

    let mut fork = Fork::new(&ids, &Natives);
    let copy = fork.value(&root);
    let copies = fork.finish().expect("nothing refused");
    assert_eq!(copies.len(), 1);
    let Value::Array(copy) = copy else { panic!() };
    let first = as_object(copy.get(&ArrayKey::Int(0)).unwrap());
    let second = as_object(copy.get(&ArrayKey::Int(1)).unwrap());
    assert!(Shared::ptr_eq(&first, &second));
    assert!(!Shared::ptr_eq(&first, &a));
    assert_eq!(first.id, a.id);
    assert!(Shared::ptr_eq(
        &as_object(&property(&first, "self")),
        &first
    ));
    // Writes to the copy do not reach the original.
    first.set(ArrayKey::str("x"), Value::Int(1));
    assert!(a.get(&ArrayKey::str("x")).is_none());
}

/// An array of scalars is shared; one that holds an object is rebuilt.
#[test]
fn arrays_are_shared_unless_they_hold_identity() {
    let ids = ObjectIds::new();
    let mut scalars = PhpArray::new();
    scalars.push(Value::Int(1)).ok();
    let scalars = Shared::new(scalars);
    let mut nested = PhpArray::new();
    nested.push(Value::Array(scalars.clone())).ok();
    let mut inner = PhpArray::new();
    inner.push(Value::Object(object(&ids))).ok();
    nested.push(Value::Array(Shared::new(inner))).ok();
    let nested = Shared::new(nested);

    let mut fork = Fork::new(&ids, &Natives);
    let Value::Array(copy) = fork.value(&Value::Array(nested.clone())) else {
        panic!()
    };
    fork.finish().expect("nothing refused");
    assert!(!Shared::ptr_eq(&copy, &nested));
    let Some(Value::Array(shared)) = copy.get(&ArrayKey::Int(0)) else {
        panic!()
    };
    assert!(Shared::ptr_eq(shared, &scalars));
}

/// A reference cell is copied once and stays one cell for both holders.
#[test]
fn reference_cells_are_copied_once() {
    let ids = ObjectIds::new();
    let cell = Shared::new(RefCell::new(Value::Int(5)));
    let mut array = PhpArray::new();
    array.push(Value::Reference(cell.clone())).ok();
    array.push(Value::Reference(cell.clone())).ok();
    let mut fork = Fork::new(&ids, &Natives);
    let Value::Array(copy) = fork.value(&Value::Array(Shared::new(array))) else {
        panic!()
    };
    fork.finish().expect("nothing refused");
    let (Some(Value::Reference(a)), Some(Value::Reference(b))) =
        (copy.get(&ArrayKey::Int(0)), copy.get(&ArrayKey::Int(1)))
    else {
        panic!()
    };
    assert!(Shared::ptr_eq(a, b) && !Shared::ptr_eq(a, &cell));
    *a.borrow_mut() = Value::Int(6);
    assert!(matches!(*cell.borrow(), Value::Int(5)));
}

/// A million objects in a chain are copied without deep recursion.
#[test]
fn a_long_chain_is_copied_without_recursion() {
    let ids = ObjectIds::new();
    let mut head = Value::Null;
    for step in 0..1_000_000 {
        let node = object(&ids);
        let next = if step % 2 == 0 {
            head
        } else {
            Value::Reference(Shared::new(RefCell::new(head)))
        };
        node.set(ArrayKey::str("next"), next);
        head = Value::Object(node);
    }
    let mut fork = Fork::new(&ids, &Natives);
    let copy = fork.value(&head);
    assert_eq!(
        fork.finish().map(|copies| copies.len()).ok(),
        Some(1_000_000)
    );
    drop(copy);
}

/// Native state goes through the hook; a refusal names the class.
#[test]
fn native_state_is_forked_or_refused() {
    let ids = ObjectIds::new();
    let counter = object(&ids);
    *counter.native.borrow_mut() = Some(Box::new(41_i64));
    let mut fork = Fork::new(&ids, &Natives);
    let copy = as_object(&fork.value(&Value::Object(counter.clone())));
    fork.finish().expect("numbers are copied");
    assert_eq!(
        copy.native
            .borrow()
            .as_ref()
            .and_then(|n| n.downcast_ref::<i64>()),
        Some(&41)
    );

    let file = object(&ids);
    *file.native.borrow_mut() = Some(Box::new("handle"));
    let mut fork = Fork::new(&ids, &Natives);
    fork.value(&Value::Object(file.clone()));
    let refusal = fork.finish().expect_err("strings are refused");
    assert_eq!(refusal.class, "Node");
    assert_eq!(refusal.address, Shared::as_ptr(&file) as usize);
}

/// A weak handle follows its object into the fork, or dies with it.
#[test]
fn weak_handles_follow_copies() {
    let ids = ObjectIds::new();
    let target = object(&ids);
    let handle = WeakObject::new(&target);
    let mut fork = Fork::new(&ids, &Natives);
    let copy = as_object(&fork.value(&Value::Object(target.clone())));
    let copied_handle = fork.weak(&handle);
    fork.finish().expect("nothing refused");
    assert!(Shared::ptr_eq(&copied_handle.upgrade().unwrap(), &copy));

    let gone = WeakObject::new(&object(&ids));
    let mut fork = Fork::new(&ids, &Natives);
    assert!(fork.weak(&gone).upgrade().is_none());
}

#[test]
fn snapshot_slots_distinguish_objects_with_the_same_id() {
    let ids = ObjectIds::new();
    let first = object(&ids);
    let second = object(&ids);
    first.set(ArrayKey::str("peer"), Value::Object(second.clone()));
    let mut capture = Fork::new(&ids, &Natives);
    let first = capture.object(&first);
    let second = capture.object(&second);
    capture.drain();
    let layout = capture.snapshot_layout(2);
    let tracked = capture.finish_weak(2).unwrap();
    assert!(
        tracked[0]
            .upgrade()
            .is_some_and(|obj| Shared::ptr_eq(&obj, &first))
    );
    assert!(
        tracked[1]
            .upgrade()
            .is_some_and(|obj| Shared::ptr_eq(&obj, &second))
    );

    let detached = Shared::new(Object::new(first.id, Rc::new(Node)));
    let mut fork = Fork::with_layout(&ids, &Natives, 2, Some(&layout));
    let detached_copy = fork.object(&detached);
    let first_copy = fork.object(&first);
    assert!(!Shared::ptr_eq(&detached_copy, &first_copy));
    assert!(Shared::ptr_eq(&first_copy, &fork.object(&first)));
    assert_eq!(fork.identity(first.identity()), Some(first_copy.identity()));
    fork.drain();
    let second_copy = as_object(&property(&first_copy, "peer"));
    assert!(!Shared::ptr_eq(&second_copy, &second));
    assert_eq!(
        fork.identity(second.identity()),
        Some(second_copy.identity())
    );
}

#[test]
fn inline_leaf_properties_share_until_write_and_aliased_slots_fork_together() {
    use crate::Properties;
    let ids = Rc::new(ObjectIds::default());
    let array = Shared::new(PhpArray::from_values([Value::Int(7)], 1));
    let original = Properties::from_inline_slots(
        None,
        2,
        [
            Some(Value::Array(array.clone())),
            Some(Value::Int(2)),
            None,
            None,
        ],
    );
    let snapshot = original.fork_with(&mut Fork::new(&ids, &Natives));
    let mut left = snapshot.fork_with(&mut Fork::new(&ids, &Natives));
    let right = snapshot.fork_with(&mut Fork::new(&ids, &Natives));
    let slot = snapshot.slot_entry_fast(0).unwrap();
    assert!(std::ptr::eq(slot, left.slot_entry_fast(0).unwrap()));
    assert!(std::ptr::eq(slot, right.slot_entry_fast(0).unwrap()));
    *left.slot_entry_mut_fast(1).unwrap() = Some(Value::Int(9));
    assert!(!std::ptr::eq(slot, left.slot_entry_fast(0).unwrap()));
    assert_eq!(right.slot(1), Some(&Value::Int(2)));
    assert_eq!(snapshot.slot(1), Some(&Value::Int(2)));

    let cell = Shared::new(RefCell::new(Value::Int(11)));
    let alias = Value::Reference(cell.clone());
    let nested = Shared::new(PhpArray::from_values([alias.clone()], 1));
    let original = Properties::from_inline_slots(
        None,
        3,
        [
            Some(Value::Array(nested)),
            Some(alias.clone()),
            Some(alias),
            None,
        ],
    );
    let mut capture = Fork::new(&ids, &Natives);
    let snapshot = original.fork_with(&mut capture);
    capture.finish().unwrap();
    let mut request = Fork::new(&ids, &Natives);
    let child = snapshot.fork_with(&mut request);
    request.finish().unwrap();
    let Some(Value::Reference(first)) = child.slot(1) else {
        panic!()
    };
    let Some(Value::Reference(second)) = child.slot(2) else {
        panic!()
    };
    assert!(Shared::ptr_eq(first, second));
    let Some(Value::Array(nested)) = child.slot(0) else {
        panic!()
    };
    let Some(Value::Reference(element)) = nested.get(&ArrayKey::Int(0)) else {
        panic!()
    };
    assert!(Shared::ptr_eq(first, element));
    *first.borrow_mut() = Value::Int(42);
    assert_eq!(*cell.borrow(), Value::Int(11));
    let Some(Value::Reference(saved)) = snapshot.slot(1) else {
        panic!()
    };
    assert_eq!(*saved.borrow(), Value::Int(11));
}

/// A loop by reference that a snapshot was taken in goes on in each fork's
/// own array, whichever of the two is copied first.
#[test]
fn a_loop_by_reference_goes_on_in_the_copy() {
    let ids = ObjectIds::new();
    let mut array: Shared<PhpArray> =
        Shared::new((0..12).map(|n| (ArrayKey::Int(n), Value::Int(n))).collect());
    let walk = crate::LiveWalk::start();
    let round = |walk: &crate::LiveWalk, array: &mut Shared<PhpArray>| {
        let array = Shared::make_mut(array);
        let from = walk.position_in(array);
        let position = array.live_from(from)?;
        walk.go_to(position + 1);
        Some(array.entry_at(position)?.0)
    };
    for _ in 0..8 {
        round(&walk, &mut array);
    }
    for array_first in [true, false] {
        let mut fork = Fork::new(&ids, &Natives);
        let (mut copy, copied_walk) = if array_first {
            let copy = fork.array(&array);
            (copy, fork.live_walk(&walk))
        } else {
            let walk = fork.live_walk(&walk);
            (fork.array(&array), walk)
        };
        fork.finish().unwrap();
        assert!(!Shared::ptr_eq(&copy, &array));
        let changed = Shared::make_mut(&mut copy);
        for key in 0..7 {
            changed.remove(&ArrayKey::Int(key));
        }
        changed.push(Value::Null).unwrap();
        assert_eq!(round(&copied_walk, &mut copy), Some(ArrayKey::Int(8)));
    }
    assert_eq!(round(&walk, &mut array), Some(ArrayKey::Int(8)));
}

/// The elements that the loop still has to come to are references for every
/// owner of the array, also in the fork, and still plain to PHP code.
#[test]
fn a_loop_over_a_shared_array_goes_on_in_the_copy() {
    let ids = ObjectIds::new();
    let mut array: Shared<PhpArray> =
        Shared::new((0..3).map(|n| (ArrayKey::Int(n), Value::Int(n))).collect());
    let walk = crate::LiveWalk::start();
    walk.copied();
    assert!(matches!(
        walk.next_element(&mut array),
        crate::LiveRound::Element(..)
    ));
    let owner = array.clone();
    let mut fork = Fork::new(&ids, &Natives);
    let (mut copy, other) = (fork.array(&array), fork.array(&owner));
    let copied_walk = fork.live_walk(&walk);
    fork.finish().unwrap();
    assert!(Shared::ptr_eq(&copy, &other));
    let raw = |at| PhpArray::raw_element(other.value_at(at).unwrap()).is_reference();
    assert!(!raw(1));
    let crate::LiveRound::Element(_, Value::Reference(cell)) = copied_walk.next_element(&mut copy)
    else {
        panic!()
    };
    *cell.borrow_mut() = Value::Int(42);
    assert_eq!(*other.value_at(1).unwrap().deref(), Value::Int(42));
    assert_eq!(*array.value_at(1).unwrap().deref(), Value::Int(1));
    assert!(raw(1) && !raw(2));
}
