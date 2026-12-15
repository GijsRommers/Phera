//! What a built-in function called with `CallNativeDirect` returns, where
//! PHP fixes it to null, bool, int or float.
//!
//! ```php
//! if (preg_match('/^\d+$/', $input, $match)) { ... }   // int|false
//! ```
//!
//! Releasing such a result frees nothing and runs no destructor, so the
//! `Clear` that releases its temporary on each arm of the branch can go
//! (see `clear_flow`). Only built-ins whose declared PHP return type
//! admits no string, array, object or resource are listed: a direct call
//! always reaches the global built-in of that name.

/// What a call of the global built-in `name` (lowercase) leaves in its
/// destination: `Some(false)` for null, bool or int only, `Some(true)` when
/// it may also be a float, `None` when it is not known to be a scalar.
pub(crate) fn scalar_result(name: &str) -> Option<bool> {
    let integral = matches!(
        name,
        "strlen"
            | "mb_strlen"
            | "count"
            | "sizeof"
            | "strpos"
            | "stripos"
            | "strrpos"
            | "strripos"
            | "mb_strpos"
            | "mb_stripos"
            | "mb_strrpos"
            | "mb_strripos"
            | "mb_strwidth"
            | "mb_substr_count"
            | "substr_count"
            | "preg_match"
            | "preg_match_all"
            | "preg_last_error"
            | "in_array"
            | "array_key_exists"
            | "key_exists"
            | "array_is_list"
            | "is_null"
            | "is_int"
            | "is_integer"
            | "is_long"
            | "is_float"
            | "is_double"
            | "is_string"
            | "is_bool"
            | "is_array"
            | "is_object"
            | "is_numeric"
            | "is_callable"
            | "is_iterable"
            | "is_countable"
            | "is_scalar"
            | "is_resource"
            | "is_a"
            | "is_subclass_of"
            | "is_nan"
            | "is_finite"
            | "is_infinite"
            | "str_contains"
            | "str_starts_with"
            | "str_ends_with"
            | "ctype_alnum"
            | "ctype_alpha"
            | "ctype_cntrl"
            | "ctype_digit"
            | "ctype_graph"
            | "ctype_lower"
            | "ctype_print"
            | "ctype_punct"
            | "ctype_space"
            | "ctype_upper"
            | "ctype_xdigit"
            | "method_exists"
            | "property_exists"
            | "function_exists"
            | "class_exists"
            | "interface_exists"
            | "trait_exists"
            | "enum_exists"
            | "defined"
            | "extension_loaded"
            | "ord"
            | "intdiv"
            | "intval"
            | "boolval"
            | "strcmp"
            | "strcasecmp"
            | "strncmp"
            | "strncasecmp"
            | "strnatcmp"
            | "strnatcasecmp"
            | "strspn"
            | "strcspn"
            | "spl_object_id"
            | "version_compare"
            | "json_last_error"
            | "error_reporting"
            | "checkdate"
            | "file_exists"
            | "is_file"
            | "is_dir"
            | "is_link"
            | "is_readable"
            | "is_writable"
            | "is_writeable"
            | "is_executable"
            | "crc32"
            | "levenshtein"
            | "mt_rand"
            | "rand"
            | "random_int"
            | "mt_getrandmax"
            | "getrandmax"
            | "iterator_count"
            | "gc_enabled"
    );
    if integral {
        return Some(false);
    }
    matches!(
        name,
        "floatval" | "doubleval" | "floor" | "ceil" | "fmod" | "fdiv" | "sqrt" | "round"
    )
    .then_some(true)
}
