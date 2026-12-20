//! Built-ins that need a part of the runtime the word VM does not have.

/// What these do shows only through the general VM: its output buffers, its
/// ini settings, its shutdown phase, its autoloaders.
const REFUSED: &[&str] = &[
    "array_multisort",
    "assert",
    "assert_options",
    "clearstatcache",
    "compact",
    "connection_status",
    "debug_print_backtrace",
    "debug_zval_dump",
    "error_clear_last",
    "error_get_last",
    "error_reporting",
    "extract",
    "flush",
    "forward_static_call",
    "forward_static_call_array",
    "get_current_user",
    "get_declared_classes",
    "get_declared_interfaces",
    "get_declared_traits",
    "get_defined_constants",
    "get_defined_functions",
    "get_defined_vars",
    "get_included_files",
    "get_mangled_object_vars",
    "get_required_files",
    "getlastmod",
    "getmygid",
    "getmyinode",
    "getmyuid",
    "getopt",
    "highlight_file",
    "highlight_string",
    "ignore_user_abort",
    "iterator_apply",
    "php_strip_whitespace",
    "register_shutdown_function",
    "register_tick_function",
    "restore_exception_handler",
    "set_exception_handler",
    "set_include_path",
    "set_time_limit",
    "show_source",
    "unregister_tick_function",
];

const REFUSED_PREFIXES: &[&str] = &[
    "gc_",
    "header",
    "http_response",
    "ini_",
    "ob_",
    "opcache_",
    "output_",
    "pcntl_",
    "session_",
    "spl_autoload",
    "stream_wrapper",
];

pub(super) fn needs_the_runtime(name: &str) -> bool {
    REFUSED.binary_search(&name).is_ok()
        || REFUSED_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

/// The functions after which an mbstring kernel may not assume the defaults.
pub(super) fn changes_text_settings(name: &str) -> bool {
    matches!(
        name,
        "mb_internal_encoding" | "mb_substitute_character" | "mb_language" | "mb_detect_order"
    )
}

/// Classes of PHP's own core that the word VM does not have.
pub(super) fn is_core_class(name: &str) -> bool {
    const LACKING: &[&str] = &[
        "allowdynamicproperties",
        "attribute",
        "backedenum",
        "closedgeneratorexception",
        "delayedtargetvalidation",
        "deprecated",
        "fiber",
        "fibererror",
        "generator",
        "internaliterator",
        "nodiscard",
        "override",
        "requestparsebodyexception",
        "returntypewillchange",
        "sensitiveparameter",
        "sensitiveparametervalue",
        "serializable",
        "unitenum",
        "weakmap",
        "weakreference",
    ];
    LACKING.contains(&name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_list_is_sorted_for_the_search() {
        assert!(super::REFUSED.is_sorted());
    }
}
