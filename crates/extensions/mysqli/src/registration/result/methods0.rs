//! PHP signatures for mysqli_result.

use super::super::dispatch;
use crate::result;
use phera_extension_api::{ConstantValue, MethodEntry, Param, ParamType};

pub const ENTRIES: &[MethodEntry] = &[
    MethodEntry::public_async(
        "__construct",
        &[
            Param::new("mysql", ParamType::Class("mysqli")),
            Param::new("result_mode", ParamType::Int)
                .with_constant_default("MYSQLI_STORE_RESULT", ConstantValue::Int(0)),
        ],
        result::construct,
    ),
    MethodEntry::public_async(
        "fetch_object",
        &[
            Param::new("class", ParamType::String).with_default(ConstantValue::String("stdClass")),
            Param::new("constructor_args", ParamType::Array)
                .with_default(ConstantValue::EmptyArray),
        ],
        dispatch::fetch_object,
    )
    .with_ready(dispatch::fetch_object_now)
    .with_quiet(dispatch::fetch_object_quietly)
    .tentative_return("object|false|null"),
    MethodEntry::public_async("close", &[], dispatch::result_async::<{ result::FREE }>)
        .with_ready(dispatch::result_now::<{ result::FREE }>)
        .tentative_return("void"),
    MethodEntry::public_async("free", &[], dispatch::result_async::<{ result::FREE }>)
        .with_ready(dispatch::result_now::<{ result::FREE }>)
        .tentative_return("void"),
    MethodEntry::public_async(
        "free_result",
        &[],
        dispatch::result_async::<{ result::FREE }>,
    )
    .with_ready(dispatch::result_now::<{ result::FREE }>)
    .tentative_return("void"),
    MethodEntry::public_async("fetch_row", &[], dispatch::result_async::<{ result::ROW }>)
        .with_ready(dispatch::result_now::<{ result::ROW }>)
        .with_direct(result::execute_quietly::<{ result::ROW }>)
        .tentative_return("array|false|null"),
    MethodEntry::public_async(
        "fetch_assoc",
        &[],
        dispatch::result_async::<{ result::ASSOC }>,
    )
    .with_ready(dispatch::result_now::<{ result::ASSOC }>)
    .with_direct(result::execute_quietly::<{ result::ASSOC }>)
    .tentative_return("array|false|null"),
    MethodEntry::public_async(
        "fetch_array",
        &[Param::new("mode", ParamType::Int)
            .with_constant_default("MYSQLI_BOTH", ConstantValue::Int(3))],
        dispatch::result_async::<{ result::ARRAY }>,
    )
    .with_ready(dispatch::result_now::<{ result::ARRAY }>)
    .with_direct(result::execute_quietly::<{ result::ARRAY }>)
    .tentative_return("array|false|null"),
    MethodEntry::public_async(
        "fetch_all",
        &[Param::new("mode", ParamType::Int)
            .with_constant_default("MYSQLI_NUM", ConstantValue::Int(2))],
        dispatch::result_async::<{ result::ALL }>,
    )
    .with_ready(dispatch::result_now::<{ result::ALL }>)
    .tentative_return("array"),
    MethodEntry::public_async(
        "fetch_column",
        &[Param::new("column", ParamType::Int).with_default(ConstantValue::Int(0))],
        dispatch::result_async::<{ result::COLUMN }>,
    )
    .with_ready(dispatch::result_now::<{ result::COLUMN }>)
    .with_direct(result::execute_quietly::<{ result::COLUMN }>)
    .returning("string|int|float|false|null"),
    MethodEntry::public(
        "data_seek",
        &[Param::new("offset", ParamType::Int)],
        dispatch::result_method::<{ result::SEEK }>,
    )
    .with_direct(result::execute_quietly::<{ result::SEEK }>)
    .tentative_return("bool"),
    MethodEntry::public(
        "field_seek",
        &[Param::new("index", ParamType::Int)],
        dispatch::result_method::<{ result::FIELD_SEEK }>,
    )
    .with_direct(result::execute_quietly::<{ result::FIELD_SEEK }>)
    .tentative_return("true"),
    MethodEntry::public(
        "fetch_field",
        &[],
        dispatch::result_method::<{ result::FIELD }>,
    )
    .tentative_return("object|false"),
    MethodEntry::public(
        "fetch_field_direct",
        &[Param::new("index", ParamType::Int)],
        dispatch::result_method::<{ result::FIELD_DIRECT }>,
    )
    .tentative_return("object|false"),
    MethodEntry::public(
        "fetch_fields",
        &[],
        dispatch::result_method::<{ result::FIELDS }>,
    )
    .tentative_return("array"),
    MethodEntry::public("getIterator", &[], result::get_iterator).returning("Iterator"),
];
