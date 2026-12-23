//! A compiled file and the tables shared by its functions.

use crate::{Function, FunctionId, NameId};

/// One compiled PHP file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompiledUnit {
    /// Cold metadata for constants declared with `const`.
    pub constant_metadata:
        std::collections::HashMap<String, crate::reflection::DeclarationMetadata>,
    /// The path the file was compiled from, as `__FILE__` reports it.
    pub file: String,
    /// Non-fatal declaration diagnostics are emitted when this file is compiled for execution.
    pub declaration_warnings: Vec<DeclarationWarning>,
    /// Scanner diagnostics replayed in the request that executes this file.
    pub scanner_diagnostics: Vec<phera_source::CompileDiagnostic>,
    /// The file's top-level code.
    pub main: Function,
    /// Every function the file declares, in source order.
    pub functions: Vec<Function>,
    /// Reflection metadata for functions, indexed by their local function number.
    pub function_metadata: Vec<crate::reflection::FunctionMetadata>,
    /// Only these units need the class linker to read attribute metadata.
    pub has_link_attributes: bool,
    /// Validated declaration expressions are compiled only when reflection reads them.
    pub reflection_initializers: Vec<crate::reflection::InitializerSource>,
    /// Files with a comment span or deferred initializer keep the original source.
    pub reflection_lines: Option<phera_source::LineTable>,
    /// Original bytes, retained once for doc comments and deferred initializers.
    pub reflection_source: Option<Box<[u8]>>,
    /// Source class declarations; runtime linking is request-local.
    pub classes: Vec<crate::ClassDeclaration>,
    /// Unconditional declarations eligible for dependency-aware prelinking.
    pub hoisted_classes: Vec<crate::ClassId>,
    /// The functions declared unconditionally at the top level. PHP makes
    /// these callable before the file starts running.
    pub hoisted: Vec<FunctionId>,
    pub constants: Vec<Constant>,
    /// Variable names, parameter names and other identifiers, each stored
    /// once.
    pub names: Vec<String>,
    /// Functions and constants the code refers to by name.
    pub symbols: Vec<Symbol>,
    pub types: Vec<Type>,
    /// Call and lookup facts prepared once for code retained by the web runtime.
    pub metadata: Option<std::sync::Arc<crate::UnitMetadata>>,
    /// Closed-world whole-program facts attached by `phera build`.
    pub facts: Option<std::sync::Arc<crate::facts::UnitBuildFacts>>,
    /// BLAKE2b-128 hash of the original PHP source bytes (`None` for `eval()`
    /// or synthetically constructed units), used to bind native AOT bodies.
    pub source_hash: Option<[u8; 16]>,
}

impl CompiledUnit {
    /// Roughly what the code takes in memory: what grows with the source.
    pub fn memory_bytes(&self) -> u64 {
        let functions = std::iter::once(&self.main).chain(&self.functions);
        let bytes = size_of::<Self>()
            + functions.map(Function::memory_bytes).sum::<usize>()
            + size_of_val(self.constants.as_slice())
            + size_of_val(self.symbols.as_slice())
            + size_of_val(self.types.as_slice())
            + self
                .names
                .iter()
                .map(|name| size_of::<String>() + name.len())
                .sum::<usize>()
            + self.reflection_source.as_ref().map_or(0, |it| it.len());
        bytes as u64
    }
}

/// A literal value. Converted to a PHP value by the VM when loaded.
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    /// PHP strings are bytes, not necessarily UTF-8.
    String(Vec<u8>),
    /// An array literal made only of literals, in source order.
    Array(Vec<(ConstantKey, Constant)>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConstantKey {
    /// No key was written: the next free integer.
    Next,
    Int(i64),
    String(Vec<u8>),
}

/// A function or constant mentioned by name, as the compiler resolved it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Symbol {
    /// The fully qualified name, without a leading backslash. Function names
    /// are lowercased, because PHP ignores their case; constant names keep
    /// theirs except for the namespace part.
    pub name: String,
    /// An unqualified name inside a namespace (`strlen` in `namespace App`)
    /// means `App\strlen` if that exists and the global `strlen` otherwise.
    /// This is the global name to try second.
    pub fallback: Option<String>,
    /// The name as the source wrote it, for error messages.
    pub written: String,
}

/// A declared type: `int`, `?string`, `int|float`, `Foo&Bar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    /// The built-in types the declaration allows.
    pub mask: TypeMask,
    /// The class names it allows, lowercased and fully qualified.
    pub classes: Vec<NameId>,
    /// Whether `classes` must all match (`A&B`) rather than any (`A|B`).
    pub intersection: bool,
    /// The type as PHP prints it in a `TypeError`: `?int`, `string|int`.
    pub display: String,
}

/// The built-in types in the order PHP prints them in a union. Class names
/// come before all of them, in the order they were written.
const UNION_ORDER: &[&str] = &[
    "static", "callable", "object", "array", "string", "int", "float", "bool", "false", "true",
    "void", "never", "null",
];

/// A declared type as PHP prints it: the members of a union in PHP's own
/// order, whatever order the source has them in, and `T|null` as `?T`.
///
/// ```text
/// int|string            string|int
/// null|float|Countable  Countable|float|null
/// null|int              ?int
/// ```
///
/// An intersection keeps its written bound order. Inside a union it is
/// parenthesized so its members read as one alternative.
pub fn union_in_php_order(written: &str) -> String {
    let mut members: Vec<&str> = written.trim_start_matches('?').split('|').collect();
    if written.starts_with('?') {
        members.push("null");
    }
    // A stable sort: class names share rank 0 and keep their written order.
    members.sort_by_key(|member| {
        UNION_ORDER
            .iter()
            .position(|builtin| builtin == member)
            .map_or(0, |position| position + 1)
    });
    members.dedup();
    match members.as_slice() {
        [single, "null"] if !single.contains('&') => format!("?{single}"),
        many if many.len() > 1 && written.contains('&') => many
            .iter()
            .map(|member| {
                if member.contains('&') && !member.starts_with('(') {
                    std::borrow::Cow::Owned(format!("({member})"))
                } else {
                    std::borrow::Cow::Borrowed(*member)
                }
            })
            .collect::<Vec<_>>()
            .join("|"),
        _ => members.join("|"),
    }
}

/// A set of built-in types, one bit each, so a type check is a bit test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeMask(pub u16);

impl TypeMask {
    pub const NULL: TypeMask = TypeMask(1);
    pub const FALSE: TypeMask = TypeMask(1 << 1);
    pub const TRUE: TypeMask = TypeMask(1 << 2);
    pub const BOOL: TypeMask = TypeMask(Self::FALSE.0 | Self::TRUE.0);
    pub const INT: TypeMask = TypeMask(1 << 3);
    pub const FLOAT: TypeMask = TypeMask(1 << 4);
    pub const STRING: TypeMask = TypeMask(1 << 5);
    pub const ARRAY: TypeMask = TypeMask(1 << 6);
    pub const OBJECT: TypeMask = TypeMask(1 << 7);
    pub const CALLABLE: TypeMask = TypeMask(1 << 8);
    pub const ITERABLE: TypeMask = TypeMask(1 << 9);
    /// Only as a return type: the function returns nothing.
    pub const VOID: TypeMask = TypeMask(1 << 10);
    /// Only as a return type: the function never returns.
    pub const NEVER: TypeMask = TypeMask(1 << 11);
    /// Only as a return type: an instance of the called class.
    pub const STATIC: TypeMask = TypeMask(1 << 12);
    pub const MIXED: TypeMask = TypeMask(
        Self::NULL.0
            | Self::BOOL.0
            | Self::INT.0
            | Self::FLOAT.0
            | Self::STRING.0
            | Self::ARRAY.0
            | Self::OBJECT.0,
    );

    pub const fn contains(self, other: TypeMask) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn intersects(self, other: TypeMask) -> bool {
        self.0 & other.0 != 0
    }

    pub const fn union(self, other: TypeMask) -> TypeMask {
        TypeMask(self.0 | other.0)
    }
}

// A unit is shared between worker threads through an `Arc`.
const _: fn() = || {
    fn shared_between_threads<T: Send + Sync>() {}
    shared_between_threads::<CompiledUnit>();
};

/// PHP reports these before executing file code, even for declarations in an untaken branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationWarning {
    pub message: String,
    pub line: u32,
}

#[cfg(test)]
mod tests {
    use super::union_in_php_order;

    #[test]
    fn built_in_types_follow_php_order_and_class_names_stay_first() {
        assert_eq!(union_in_php_order("int|string"), "string|int");
        assert_eq!(
            union_in_php_order("null|float|bool|int|array|string|Countable|Stringable"),
            "Countable|Stringable|array|string|int|float|bool|null"
        );
        assert_eq!(union_in_php_order("B|A|false"), "B|A|false");
    }

    #[test]
    fn one_type_or_null_is_written_with_a_question_mark() {
        assert_eq!(union_in_php_order("null|int"), "?int");
        assert_eq!(union_in_php_order("?int"), "?int");
        assert_eq!(union_in_php_order("int"), "int");
        assert_eq!(union_in_php_order("int|string|null"), "string|int|null");
    }

    #[test]
    fn intersections_are_left_as_written() {
        assert_eq!(union_in_php_order("B&A"), "B&A");
        assert_eq!(union_in_php_order("(B&A)|null"), "(B&A)|null");
    }
}
