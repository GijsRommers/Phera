use super::*;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

thread_local! {
    static TOTALS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

pub(super) fn allocated() {
    let (a, d) = TOTALS.get();
    TOTALS.set((a + 1, d));
}

pub(super) fn deallocated() {
    let (a, d) = TOTALS.get();
    assert!(a > d);
    TOTALS.set((a, d + 1));
}

fn counted(run: impl FnOnce()) -> usize {
    let (before, freed) = TOTALS.get();
    assert_eq!(before, freed);
    run();
    let (a, d) = TOTALS.get();
    assert_eq!(a, d, "live allocations after scenario");
    a - before
}

struct Runtime;
type V = TaggedWord<Runtime>;
impl Family for Runtime {
    type Interned = [u8; 3];
    type String = String;
    type Array = Vec<V>;
    type Object = Probe;
    type Resource = ();
    type Reference = RefCell<V>;
}

#[repr(align(128))]
struct Probe(Option<Box<dyn FnOnce()>>);

impl Drop for Probe {
    fn drop(&mut self) {
        if let Some(run) = self.0.take() {
            run();
        }
    }
}

#[inline(never)]
fn duplicate(value: &V) -> V {
    value.duplicate()
}

#[test]
fn layout_and_non_owning_words() {
    assert_eq!(size_of::<V>(), 16);
    assert_eq!(size_of::<Option<V>>(), 16);
    assert_eq!(align_of::<V>(), 8);
    assert_eq!(size_of::<Allocation<[u64; 6]>>(), 64);
    assert_eq!(offset_of!(Allocation<Probe>, value), 128);
    static TEXT: [u8; 3] = *b"a\0z";
    let n = counted(|| {
        for v in [
            V::null(),
            V::boolean(true),
            V::int(-1),
            V::double(-0.0),
            V::interned(&TEXT),
        ] {
            let other = duplicate(&v);
            assert!((v.tag() as u64) < FIRST_RC);
            assert_eq!(other.tag(), v.tag());
            assert!(other.strong_count().is_none());
            assert!(other.weak_count().is_none());
            assert!(other.downgrade().is_none());
            assert!(!v.ptr_eq(&other));
            assert!(other.get(V::OBJECT).is_none());
        }
        assert!(ptr::eq(
            V::interned(&TEXT).clone().as_interned().unwrap(),
            &TEXT
        ));
        for n in [i64::MIN, -1, 0, 1, i64::MAX] {
            assert_eq!(duplicate(&V::int(n)).as_int(), Some(n));
        }
        for bits in [0, 1, 1 << 63, 0x7ff8_1234_5678_9abc, u64::MAX] {
            assert_eq!(
                duplicate(&V::double(f64::from_bits(bits)))
                    .as_double()
                    .unwrap()
                    .to_bits(),
                bits
            );
        }
        for flag in [true, false] {
            assert_eq!(V::boolean(flag).as_bool(), Some(flag));
        }
    });
    assert_eq!(n, 0);
}

#[test]
fn typed_projections_and_graph_identity() {
    let n = counted(|| {
        let values = [
            V::new(V::STRING, "x".to_owned()),
            V::new(V::ARRAY, vec![V::int(42)]),
            V::new(V::OBJECT, Probe(None)),
            V::new(V::RESOURCE, ()),
            V::new(V::REFERENCE, RefCell::new(V::null())),
        ];
        for (index, v) in values.iter().enumerate() {
            let tag = FIRST_RC + index as u64;
            assert_eq!(v.tag() as u64, tag);
            assert_eq!(v.header().unwrap().kind as u64, tag);
            assert_eq!(v.get(V::STRING).is_some(), index == 0);
            assert_eq!(v.get(V::ARRAY).is_some(), index == 1);
            assert_eq!(v.get(V::OBJECT).is_some(), index == 2);
            assert_eq!(v.get(V::RESOURCE).is_some(), index == 3);
            assert_eq!(v.get(V::REFERENCE).is_some(), index == 4);
            let weak = v.downgrade().unwrap();
            assert_eq!(v.identity(), Some(weak.identity()));
            let w2 = weak.clone();
            assert_eq!(v.weak_count(), Some(2));
            let other = w2.upgrade().unwrap();
            assert!(v.ptr_eq(&other));
            let third = duplicate(&other);
            assert_eq!(v.strong_count(), Some(3));
            drop((third, other, w2, weak));
            assert_eq!(v.strong_count(), Some(1));
            assert_eq!(v.weak_count(), Some(0));
        }
        let cell = values[4].clone();
        *cell.get(V::REFERENCE).unwrap().borrow_mut() = values[0].clone();
        assert!(
            values[4]
                .get(V::REFERENCE)
                .unwrap()
                .borrow()
                .ptr_eq(&values[0])
        );
    });
    assert_eq!(n, 5);
}

#[test]
fn cow_and_unwrap_dissociate_observers() {
    let n = counted(|| {
        let mut a = V::new(V::ARRAY, vec![V::int(4)]);
        let id = a.identity();
        assert!(a.get_mut(V::STRING).is_none());
        assert!(a.make_mut(V::STRING).is_none());
        a.make_mut(V::ARRAY).unwrap().push(V::null());
        assert_eq!(a.identity(), id);
        let b = a.clone();
        assert!(a.get_mut(V::ARRAY).is_none());
        let mut a = a.try_unwrap(V::ARRAY).err().unwrap();
        let weak = a.downgrade().unwrap();
        a.make_mut(V::ARRAY).unwrap().clear();
        assert_ne!(a.identity(), id);
        assert!(weak.upgrade().unwrap().ptr_eq(&b));
        assert_eq!(b.get(V::ARRAY).unwrap().len(), 2);
        let mut b = b.try_unwrap(V::STRING).err().unwrap();
        assert!(b.get_mut(V::ARRAY).is_none());
        let buffer = b.get(V::ARRAY).unwrap().as_ptr();
        assert_eq!(b.make_mut(V::ARRAY).unwrap().as_ptr(), buffer);
        assert!(weak.upgrade().is_none());
        let other = b.downgrade().unwrap();
        let items = b.try_unwrap(V::ARRAY).ok().unwrap();
        assert!(other.upgrade().is_none());
        assert_eq!(items[0].as_int(), Some(4));
    });
    assert_eq!(n, 3);
}

#[test]
fn destructor_cannot_upgrade_self_and_can_publish_another_owner() {
    for panic in [false, true] {
        let n = counted(|| {
            let observer = Rc::new(RefCell::new(None::<WeakWord<Runtime>>));
            let published = Rc::new(RefCell::new(None));
            let (me, out) = (observer.clone(), published.clone());
            let other = V::new(V::STRING, "alive".to_owned());
            let obj = V::new(
                V::OBJECT,
                Probe(Some(Box::new(move || {
                    let weak = me.take().unwrap();
                    assert!(weak.upgrade().is_none());
                    drop(weak);
                    out.replace(Some(other.clone()));
                    drop(other);
                    if panic {
                        panic!("destructor unwind");
                    }
                }))),
            );
            observer.replace(obj.downgrade());
            let result = catch_unwind(AssertUnwindSafe(|| drop(obj)));
            assert_eq!(result.is_err(), panic);
            let survivor = published.take().unwrap();
            assert_eq!(survivor.strong_count(), Some(1));
            assert_eq!(survivor.get(V::STRING).unwrap(), "alive");
        });
        assert_eq!(n, 2);
    }
}

#[test]
fn weak_outlives_panicking_payload() {
    let n = counted(|| {
        let v = V::new(V::OBJECT, Probe(Some(Box::new(|| panic!("unwind")))));
        let weak = v.downgrade().unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| drop(v))).is_err());
        assert!(weak.clone().upgrade().is_none());
        let (a, d) = TOTALS.get();
        assert_eq!(a - d, 1);
    });
    assert_eq!(n, 1);
}

#[test]
fn clone_reentry_and_unwind_are_transactional() {
    struct Custom;
    type Word = TaggedWord<Custom>;
    impl Family for Custom {
        type String = Reenter;
        type Array = ();
        type Object = ();
        type Resource = ();
        type Reference = ();
        type Interned = ();
    }
    struct Reenter(Rc<RefCell<Option<Word>>>, bool);
    impl Clone for Reenter {
        fn clone(&self) -> Self {
            drop(self.0.take());
            assert!(!self.1, "clone unwind");
            Self(self.0.clone(), false)
        }
    }
    for panic in [false, true] {
        counted(|| {
            let slot = Rc::new(RefCell::new(None));
            let mut word = Word::new(Word::STRING, Reenter(slot.clone(), panic));
            let weak = word.downgrade().unwrap();
            slot.replace(Some(word.clone()));
            let result = catch_unwind(AssertUnwindSafe(|| {
                word.make_mut(Word::STRING).unwrap();
            }));
            assert_eq!(result.is_err(), panic);
            assert_eq!(weak.upgrade().is_some(), panic);
            assert_eq!(word.strong_count(), Some(1));
        });
    }
}

#[test]
fn near_limit_counts_do_not_wrap() {
    counted(|| {
        let word = V::new(V::RESOURCE, ());
        let header = word.header().unwrap();
        for counter in [&header.strong, &header.weak] {
            counter.set(u32::MAX - 1);
            retain(counter);
            assert_eq!(counter.get(), u32::MAX);
            counter.set(1);
        }
    });
}

// A subprocess is needed to observe an actual abort. Miri cannot spawn.
#[cfg(all(unix, not(miri)))]
#[test]
fn overflow_aborts() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    const CHILD: &str = "PHERA_VALUE_REPR_OVERFLOW_TEST";
    if let Ok(case) = std::env::var(CHILD) {
        let word = V::new(V::RESOURCE, ());
        let h = word.header().unwrap();
        match case.as_str() {
            "strong" => {
                h.strong.set(u32::MAX);
                drop(word.clone());
            }
            "weak" => {
                h.weak.set(u32::MAX);
                drop(word.downgrade());
            }
            "upgrade" => {
                let weak = word.downgrade().unwrap();
                h.strong.set(u32::MAX);
                drop(weak.upgrade());
            }
            _ => panic!("unexpected case"),
        }
        panic!("overflow did not abort");
    }
    for case in ["strong", "weak", "upgrade"] {
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::overflow_aborts"])
            .env(CHILD, case)
            .status()
            .unwrap();
        assert_eq!(status.signal(), Some(6));
    }
}

#[test]
fn stress_repeated_nested_clone_split_and_release() {
    let rounds = if cfg!(miri) { 64 } else { 100_000 };
    let n = counted(|| {
        for i in 0..rounds {
            let s = V::new(V::STRING, format!("item-{i}"));
            let original = V::new(V::ARRAY, vec![s.clone(), s.clone()]);
            let weak = original.downgrade().unwrap();
            let mut fork = original.clone();
            fork.make_mut(V::ARRAY).unwrap()[0]
                .make_mut(V::STRING)
                .unwrap()
                .push('!');
            assert_eq!(s.strong_count(), Some(4));
            drop(original);
            assert!(weak.upgrade().is_none());
            assert_eq!(s.strong_count(), Some(2));
            assert_eq!(fork.get(V::ARRAY).unwrap()[0].strong_count(), Some(1));
        }
    });
    assert_eq!(n, 4 * rounds);
}

#[test]
fn moving_out_a_unique_owner_releases_only_the_allocation() {
    let calls = Rc::new(Cell::new(0));
    let n = counted(|| {
        let marker = calls.clone();
        let value = V::new(
            V::OBJECT,
            Probe(Some(Box::new(move || marker.set(marker.get() + 1)))),
        );
        let payload = value.try_unwrap(V::OBJECT).ok().unwrap();
        let (a, d) = TOTALS.get();
        assert_eq!(a, d);
        assert_eq!(calls.get(), 0);
        drop(payload);
    });
    assert_eq!(n, 1);
    assert_eq!(calls.get(), 1);
}

#[test]
fn trial_deletion_can_break_a_cycle_before_final_release() {
    let n = counted(|| {
        let link = V::new(V::REFERENCE, RefCell::new(V::null()));
        let weak = link.downgrade().unwrap();
        *link.get(V::REFERENCE).unwrap().borrow_mut() = link.clone();
        drop(link);
        let root = weak.upgrade().unwrap();
        assert_eq!(root.strong_count(), Some(2));
        let cycle = root.get(V::REFERENCE).unwrap().replace(V::null());
        assert!(cycle.ptr_eq(&root));
        drop((cycle, root));
        assert!(weak.upgrade().is_none());
    });
    assert_eq!(n, 1);
}

impl Payload<Runtime> for String {
    const KIND: Kind<Runtime, Self> = V::STRING;
}
impl Payload<Runtime> for Probe {
    const KIND: Kind<Runtime, Self> = V::OBJECT;
}

#[test]
fn conditional_release_preserves_the_final_owner_and_observers() {
    type S = Shared<Runtime, String>;
    let allocations = counted(|| {
        let owner = S::new("live".into());
        let observer = S::downgrade(&owner);
        let word = S::into_word(owner.clone());
        assert!(S::release_unless_last(owner).is_ok());
        assert_eq!(observer.strong_count(), 1);
        let last = S::from_word(word).ok().unwrap();
        let last = S::release_unless_last(last).unwrap_err();
        assert_eq!(last.as_str(), "live");
        assert!(S::ptr_eq(&last, &observer.upgrade().unwrap()));
        drop(last);
        assert!(observer.upgrade().is_none());
    });
    assert_eq!(allocations, 1);
}

#[test]
fn typed_make_mut_reuses_the_sole_owner() {
    type S = Shared<Runtime, String>;
    let allocations = counted(|| {
        let mut s = S::new("one".into());
        let address = S::as_ptr(&s);
        S::make_mut(&mut s).push('!');
        assert_eq!(S::as_ptr(&s), address);
        assert_eq!(s.as_str(), "one!");
    });
    assert_eq!(allocations, 1);
}

#[test]
fn typed_handles_share_counts_and_transfer_ownership() {
    type S = Shared<Runtime, String>;
    type W = Weak<Runtime, String>;
    assert_eq!(size_of::<S>(), 8);
    assert_eq!(size_of::<W>(), 8);
    assert!(W::new().upgrade().is_none());
    assert_eq!(
        counted(|| {
            let mut s = S::new("one".into());
            let observer = S::downgrade(&s);
            assert!(S::get_mut(&mut s).is_none());
            let word = S::into_word(s.clone());
            assert_eq!(word.strong_count(), Some(2));
            let word = Shared::<Runtime, Probe>::from_word(word).err().unwrap();
            let other = S::from_word(word).ok().unwrap();
            assert!(S::ptr_eq(&other, &s));
            assert_eq!(S::as_ptr(&other), observer.as_ptr());
            S::make_mut(&mut s).push('!');
            assert_eq!(s.as_str(), "one!");
            assert_eq!(other.as_str(), "one");
            assert!(S::ptr_eq(&other, &observer.upgrade().unwrap()));
            let failed = S::try_unwrap(other.clone()).unwrap_err();
            assert_eq!(observer.strong_count(), 2);
            drop(failed);
            drop(other);
            drop(s);
        }),
        2
    );
}

#[test]
fn typed_move_dissociates_weak_and_cannot_resurrect() {
    type S = Shared<Runtime, String>;
    assert_eq!(
        counted(|| {
            let mut s = S::new("one".into());
            let buffer = s.as_bytes().as_ptr();
            let observer = S::downgrade(&s);
            let another = observer.clone();
            assert!(observer.ptr_eq(&another));
            assert_eq!(S::weak_count(&s), 2);
            assert_eq!(S::make_mut(&mut s).as_bytes().as_ptr(), buffer);
            assert!(another.upgrade().is_none());
            assert_eq!(observer.strong_count(), 0);
            let last = S::downgrade(&s);
            assert_eq!(S::try_unwrap(s).unwrap(), "one");
            assert!(last.upgrade().is_none());
        }),
        2
    );
    type O = Shared<Runtime, Probe>;
    let watch = Rc::new(RefCell::new(Weak::<Runtime, Probe>::new()));
    let own = watch.clone();
    assert_eq!(
        counted(|| {
            let obj = O::new(Probe(Some(Box::new(move || {
                assert!(own.borrow().upgrade().is_none());
                panic!("typed destructor");
            }))));
            *watch.borrow_mut() = O::downgrade(&obj);
            assert!(catch_unwind(AssertUnwindSafe(|| drop(obj))).is_err());
            assert!(watch.borrow().upgrade().is_none());
            drop(watch);
        }),
        1
    );
}

#[test]
fn detaching_rechecks_ownership_after_reserving_storage() {
    assert_eq!(
        counted(|| {
            let v = V::new(V::STRING, "live".into());
            let observer = v.downgrade().unwrap();
            // Model an upgrade between the first uniqueness check and the move.
            let other = observer.upgrade().unwrap();
            assert!(V::detach(V::STRING, v.data).is_none());
            assert_eq!(other.get(V::STRING).unwrap(), "live");
            assert_eq!(v.strong_count(), Some(2));
        }),
        2
    );
}
