//! The parameters of each `preg_*` function, which the VM checks and
//! converts before the call. `$matches` and `$count` are by reference.

use crate::{callbacks, errors, grep, matching, quote, replace, split};
use phera_extension_api::{DependsOn, FunctionEntry, Param, ParamType, Registry};

pub(crate) fn register(registry: &mut Registry) {
    const MATCH: &[Param] = &[
        Param::new("pattern", ParamType::String),
        Param::new("subject", ParamType::String),
        Param::new("matches", ParamType::Mixed).by_ref().optional(),
        Param::new("flags", ParamType::Int).optional(),
        Param::new("offset", ParamType::Int).optional(),
    ];

    const REPLACE: &[Param] = &[
        Param::new("pattern", ParamType::ArrayOrString),
        Param::new("replacement", ParamType::ArrayOrString),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("limit", ParamType::Int).optional(),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
    ];

    const CALLBACK: &[Param] = &[
        Param::new("pattern", ParamType::ArrayOrString),
        Param::new("callback", ParamType::Callable),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("limit", ParamType::Int).optional(),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
        Param::new("flags", ParamType::Int).optional(),
    ];

    const CALLBACK_ARRAY: &[Param] = &[
        Param::new("pattern", ParamType::Array),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("limit", ParamType::Int).optional(),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
        Param::new("flags", ParamType::Int).optional(),
    ];

    const SPLIT: &[Param] = &[
        Param::new("pattern", ParamType::String),
        Param::new("subject", ParamType::String),
        Param::new("limit", ParamType::Int).optional(),
        Param::new("flags", ParamType::Int).optional(),
    ];

    const QUOTE: &[Param] = &[
        Param::new("str", ParamType::String),
        Param::new("delimiter", ParamType::String)
            .nullable()
            .optional(),
    ];

    const GREP: &[Param] = &[
        Param::new("pattern", ParamType::String),
        Param::new("array", ParamType::Array),
        Param::new("flags", ParamType::Int).optional(),
    ];
    registry.string_output_function(
        FunctionEntry::lean("preg_match", MATCH, matching::single).depends_on(DependsOn::Success),
        matching::single,
        matching::borrowed_single,
    );
    registry.register_lean_selector("preg_replace", replace::select_replace);
    registry.register_lean_selector("preg_filter", replace::select_filter);
    registry.function(
        FunctionEntry::lean("preg_match_all", MATCH, matching::all).depends_on(DependsOn::Success),
    );
    registry.function(FunctionEntry::asynchronous(
        "preg_replace",
        REPLACE,
        replace::replace,
    ));
    registry.function(FunctionEntry::asynchronous(
        "preg_filter",
        REPLACE,
        replace::filter,
    ));
    // Their callbacks run on the VM's frame stack when they can.
    registry.function_with_callback_loop(
        FunctionEntry::asynchronous("preg_replace_callback", CALLBACK, callbacks::replace),
        callbacks::replace_loop,
    );
    registry.function_with_callback_loop(
        FunctionEntry::asynchronous(
            "preg_replace_callback_array",
            CALLBACK_ARRAY,
            callbacks::replace_array,
        ),
        callbacks::replace_array_loop,
    );
    registry.function(FunctionEntry::lean("preg_split", SPLIT, split::split));
    registry.function(
        FunctionEntry::lean("preg_quote", QUOTE, quote::quote).depends_on(DependsOn::Arguments),
    );
    registry.function(FunctionEntry::asynchronous("preg_grep", GREP, grep::grep));
    registry.function(FunctionEntry::lean("preg_last_error", &[], errors::last));
    registry.function(FunctionEntry::lean(
        "preg_last_error_msg",
        &[],
        errors::message,
    ));
    registry.read_in_place(&[
        ("preg_match_all", matching::all),
        ("preg_split", split::split),
        ("preg_quote", quote::quote),
    ]);
}
