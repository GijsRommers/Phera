//! PHP signatures for mysqli_result.

mod functions0;
mod methods0;

use super::dispatch;
use crate::result;
use phera_extension_api::{ClassEntry, MethodEntry, Registry, SyncSelector};
use phera_extension_api::{ClassHooks, NativeClone};

const HOOKS: ClassHooks = ClassHooks {
    clone: Some(NativeClone::Forbidden),
    fork: Some(result::fork_result),
    property_access: Some(&result::ACCESS),
    iterator: Some(result::iterator),
    ..ClassHooks::EMPTY
};

pub fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        methods: &METHODS,
        interfaces: &["IteratorAggregate"],
        hooks: Some(&HOOKS),
        ..ClassEntry::class("mysqli_result")
    });
    for &entry in functions0::ENTRIES {
        registry.function(entry);
    }
    // For a result whose rows are all in memory, as most are.
    for (name, selector) in [
        (
            "mysqli_free_result",
            dispatch::select_result_proc::<{ result::FREE }> as SyncSelector,
        ),
        (
            "mysqli_fetch_row",
            dispatch::select_result_proc::<{ result::ROW }>,
        ),
        (
            "mysqli_fetch_assoc",
            dispatch::select_result_proc::<{ result::ASSOC }>,
        ),
        (
            "mysqli_fetch_array",
            dispatch::select_result_proc::<{ result::ARRAY }>,
        ),
        (
            "mysqli_fetch_all",
            dispatch::select_result_proc::<{ result::ALL }>,
        ),
        (
            "mysqli_fetch_column",
            dispatch::select_result_proc::<{ result::COLUMN }>,
        ),
        ("mysqli_fetch_object", dispatch::select_fetch_object),
    ] {
        registry.register_sync_selector(name, selector);
    }
}

const METHODS: [MethodEntry; 16] = {
    let mut methods = [methods0::ENTRIES[0]; 16];
    let mut index = 0;
    let groups = [methods0::ENTRIES];
    let mut group = 0;
    while group < groups.len() {
        let mut item = 0;
        while item < groups[group].len() {
            methods[index] = groups[group][item];
            index += 1;
            item += 1;
        }
        group += 1;
    }
    methods
};
