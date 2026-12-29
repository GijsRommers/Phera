//! Methods and fast paths for `new SplObjectStorage`.
//!
//! ```php
//! $s = new SplObjectStorage;
//! $s->offsetSet(new stdClass, 'record');
//! ```

use phera_extension_api::{
    ClassEntry, ClassHooks, ConstantValue, MethodEntry as Method, NativeClone, Param, ParamType,
    Registry, Value,
};

use super::{CLASS, dimensions, iteration, views};

const OBJECT: Param = Param::new("object", ParamType::Object);
const OFFSET: Param = Param::new("object", ParamType::Mixed);
const INFO: Param = Param::new("info", ParamType::Mixed);
const STORAGE: Param = Param::new("storage", ParamType::Class(CLASS));
const DATA: Param = Param::new("data", ParamType::Array);
const STRING_DATA: Param = Param::new("data", ParamType::String);
const MODE: Param = Param::new("mode", ParamType::Int).with_default(ConstantValue::Int(0));

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        interfaces: &[
            "Countable",
            "SeekableIterator",
            "Serializable",
            "ArrayAccess",
        ],
        hooks: Some(&ClassHooks {
            legacy_unserialize: Some(views::decode_legacy_payload),
            fork: Some(crate::native_state::fork_spl),
            keep: Some(crate::native_state::keep_spl),
            clone: Some(NativeClone::Copy(iteration::clone_storage)),
            compare: Some(views::compare),
            properties: Some(views::view),
            iterator: Some(iteration::create),
            dimensions: Some(dimensions::HANDLERS),
            count: Some(iteration::native_count),
            ..ClassHooks::EMPTY
        }),
        methods: const {
            &[
                Method::public_async(
                    "attach",
                    const { &[OFFSET, INFO.with_default(ConstantValue::Null)] },
                    dimensions::attach_old,
                )
                .tentative_return("void")
                .with_preparation(|c, _, _| {
                    phera_extension_api::deprecated_method(c, "SplObjectStorage::attach")
                }),
                Method::public_async("detach", &[OFFSET], dimensions::detach_old)
                    .tentative_return("void")
                    .with_preparation(|c, _, _| {
                        phera_extension_api::deprecated_method(c, "SplObjectStorage::detach")
                    }),
                Method::public_async("contains", &[OFFSET], dimensions::contains_old)
                    .tentative_return("bool")
                    .with_preparation(|c, _, _| {
                        phera_extension_api::deprecated_method(c, "SplObjectStorage::contains")
                    }),
                Method::public_async("addAll", &[STORAGE], iteration::add_all)
                    .tentative_return("int"),
                Method::public_async("removeAll", &[STORAGE], iteration::remove_all)
                    .tentative_return("int"),
                Method::public_async("removeAllExcept", &[STORAGE], iteration::remove_all_except)
                    .tentative_return("int"),
                Method::public("getInfo", &[], iteration::get_info)
                    .with_reading_direct(|storage, _| iteration::current_info(storage).ok())
                    .tentative_return("mixed"),
                Method::public("setInfo", &[INFO], iteration::set_info).tentative_return("void"),
                Method::public("count", &[MODE], iteration::count)
                    .with_reading_direct(|storage, _| {
                        iteration::stored_count(storage).ok().map(Value::Int)
                    })
                    .tentative_return("int"),
                Method::public("rewind", &[], iteration::rewind)
                    .with_direct(|storage, _| {
                        iteration::rewind_cursor(storage).ok().map(|()| Value::Null)
                    })
                    .tentative_return("void"),
                Method::public("valid", &[], iteration::valid)
                    .with_reading_direct(|storage, _| {
                        iteration::is_valid(storage).ok().map(Value::Bool)
                    })
                    .tentative_return("bool"),
                Method::public("key", &[], iteration::key)
                    .with_reading_direct(|storage, _| iteration::current_key(storage).ok())
                    .tentative_return("int"),
                Method::public("current", &[], iteration::current)
                    .with_reading_direct(|storage, _| iteration::current_object(storage).ok())
                    .tentative_return("object"),
                Method::public("next", &[], iteration::next)
                    .with_direct(|storage, _| {
                        iteration::advance_cursor(storage)
                            .ok()
                            .map(|()| Value::Null)
                    })
                    .tentative_return("void"),
                Method::public(
                    "seek",
                    const { &[Param::new("offset", ParamType::Int)] },
                    iteration::seek,
                )
                .returning("void"),
                Method::public_async("unserialize", &[STRING_DATA], views::legacy_unserialize)
                    .tentative_return("void"),
                Method::public("serialize", &[], views::legacy_serialize)
                    .tentative_return("string"),
                Method::public_async("offsetExists", &[OFFSET], dimensions::offset_exists)
                    .with_reading_direct(dimensions::direct_offset_exists)
                    .tentative_return("bool"),
                Method::public_async("offsetGet", &[OFFSET], dimensions::offset_get)
                    .with_reading_direct(dimensions::direct_offset_get)
                    .tentative_return("mixed"),
                Method::public_async(
                    "offsetSet",
                    const { &[OFFSET, INFO.with_default(ConstantValue::Null)] },
                    dimensions::offset_set,
                )
                .with_direct(dimensions::direct_offset_set)
                .tentative_return("void"),
                Method::public_async("offsetUnset", &[OFFSET], dimensions::offset_unset)
                    .with_direct(dimensions::direct_offset_unset)
                    .tentative_return("void"),
                Method::public("getHash", &[OBJECT], iteration::get_hash)
                    .tentative_return("string"),
                Method::public("__serialize", &[], views::serialize).tentative_return("array"),
                Method::public_async("__unserialize", &[DATA], views::unserialize)
                    .tentative_return("void"),
                Method::public("__debugInfo", &[], views::debug_info).tentative_return("array"),
            ]
        },
        ..ClassEntry::class(CLASS)
    });
}
