//! PHP values and their semantics: strings, arrays, conversions, comparison
//! and arithmetic. See `docs/architecture.md`, section 3.

mod array;
mod attachments;
mod convert;
mod cycles;
mod destruction;
mod error;
mod float_format;
mod fork;
mod integer_text;
mod intern;
mod key_hashes;
mod lazy_object;
pub mod memory;
pub mod names;
mod object;
mod ops;
mod properties;
mod release_check;
mod scalar;
mod shared;
pub mod stack;
mod string;
pub mod val8;
mod value;
mod weak_object;

pub use array::{
    ArrayKey, DistinctEntries, KeyRef, LiveRound, LiveWalk, MapAddOutcome, PhpArray, RowShape,
    forget_dead_references, reference_taken,
};
pub use attachments::Attachment;
pub use convert::{
    NumVal, NumericParse, cast_to_bool, float_to_int_cast, float_to_key_int, is_numeric,
    parse_numeric, strtod_prefix, to_array, to_bool, to_float, to_int, to_php_string,
    to_string_value,
};
pub use cycles::{Garbage, find_garbage};
pub use destruction::{Destruction, Doomed, ResourceRelease, release_values};
pub use error::{
    CollectDiagnostics, DiagnosticKind, Diagnostics, ErrorKind, NoDiagnostics, OpError,
};
pub use float_format::{
    float_repr, float_repr_with_precision, float_to_string_precision14, with_float_repr,
};
pub use fork::{Fork, Held, NativeFork, PreparedGraph, RecyclePlan, Refusal, SnapshotLayout};
pub use integer_text::{integer_digits, integer_string, power_of_two_digits, push_integer};
pub use intern::{InternedStr, ShortStr, StrRef};
pub use key_hashes::{Candidates, KeyHashes, key_hash};
pub use lazy_object::{LazyObject, LazyStrategy};
pub use object::{
    ClassHandle, Identity, Object, ObjectCast, ObjectIds, PropertyScope, Resource, SlotRead,
    class_display_name, split_property_key,
};
pub use ops::compare::{smart_strcmp, threeway};
pub use ops::{
    ConvFail, LazyComparison, ObjectComparator, ObjectComparison, ObjectOperands, StringComparison,
    StringComparisonStep, add, binop_type_error, bitwise_and, bitwise_not, bitwise_or, bitwise_xor,
    compare, compare_after_error, compare_op, compare_with_objects, compare_with_string_objects,
    concat, decrement, div, increment, less, less_equal, loose_equals, loose_equals_with_objects,
    modulo, mul, negate, pow, shift_left, shift_right, strict_equals, sub, try_get_long,
    try_identical_leaf, unary_plus,
};
pub use properties::{DeferredProperty, Properties, PropertyLayout};
pub use release_check::releases_run_code;
pub use scalar::{Double, Flag};
pub use shared::{Shared, WeakValue};
pub use string::{PhpString, StringBuilder, TextKind};
pub use value::{Value, ValueRef};
pub use weak_object::WeakObject;
