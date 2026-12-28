//! Cold declaration queries used by `new ReflectionClass(Foo::class)`.
//!
//! Extensions see owned snapshots and opaque initializer handles. The runtime
//! keeps ownership of linked classes, function bytecode and access checks.

use phera_value::Flag;
use phera_value::{Shared, WeakValue};
use std::rc::Rc;

use phera_value::{ClassHandle, Object, PhpArray, Value};

use crate::{LocalFuture, NativeResult};

pub mod lazy;

#[derive(Clone, Debug, Default)]
pub struct SourceInfo {
    pub file: String,
    pub start_line: u32,
    pub end_line: u32,
    pub doc_comment: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReflectedClassKind {
    Class,
    Interface,
    Trait,
    Enum,
}

#[derive(Clone, Debug)]
pub struct ClassInfo {
    pub id: u32,
    pub name: String,
    pub name_value: Value,
    pub kind: ReflectedClassKind,
    pub source: Option<SourceInfo>,
    pub extension: Option<String>,
    pub parent: Option<String>,
    pub interfaces: Vec<String>,
    pub traits: Vec<String>,
    pub enum_backing: Option<&'static str>,
    pub trait_aliases: Vec<(String, String)>,
    pub modifiers: i64,
    pub is_abstract: bool,
    pub instantiable: bool,
    pub cloneable: bool,
    pub iterable: bool,
    pub anonymous: bool,
    pub constructor: Option<String>,
    /// The constructor only stores its arguments, or there is none, so
    /// that the engine may make an object without calling it.
    pub only_stores_arguments: bool,
    pub attributes: Vec<Rc<AttributeInfo>>,
}

/// A request-local handle to code that evaluates a declaration expression.
#[derive(Clone, Debug)]
pub struct Initializer {
    pub unit: u32,
    pub index: usize,
    pub scope: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AttributeInfo {
    /// At least two occurrences of this name on the same declaration.
    pub repeated: bool,
    pub validation_error: Option<String>,
    pub site: Option<Rc<AttributeSite>>,
    pub name: String,
    /// The name as the value of a reflector's property.
    pub name_value: Value,
    pub arguments: Vec<(Option<String>, AttributeValue)>,
    pub target: AttributeTarget,
}

/// The constructor of an attribute sees the declaration as its PHP caller.
#[derive(Clone, Debug)]
pub struct AttributeSite {
    pub file: String,
    pub line: usize,
    pub strict_types: bool,
}

#[derive(Clone, Debug)]
pub enum AttributeValue {
    Expression(Initializer),
    Literal(Value),
}

pub use phera_source::attributes::{AttributeTarget, builtin_flags, target_names};

#[derive(Clone, Debug, Default)]
pub struct MemberInfo {
    pub name: String,
    pub class: String,
    pub modifiers: i64,
    pub lookup_class: String,
    pub source: Option<SourceInfo>,
    pub attributes: Vec<Rc<AttributeInfo>>,
    pub declared_type: Option<DeclaredType>,
    pub enum_case: bool,
    pub promoted: bool,
    pub has_default: bool,
    pub dynamic: bool,
    pub property: Option<PropertyHandle>,
    /// For a method in a class's member list, where the VM keeps its
    /// reflected function (see [`FunctionTarget::Member`]).
    pub method: Option<MethodHandle>,
    /// For an instance property that is not virtual, where an object keeps
    /// it, for the direct methods of `ReflectionProperty`.
    pub slot_access: Option<SlotAccess>,
    /// PHP strings shared by property reflectors of this declaration.
    pub property_names: Option<[Value; 2]>,
}

/// A declared type as PHP code wrote it (`?int`, `Foo|null`), with what its
/// reflectors show. Each `getType()` makes a new object, which only shares
/// that: it is worked out once.
#[derive(Clone, Debug, Default)]
pub struct DeclaredType {
    text: String,
    reflected: std::cell::OnceCell<Rc<ReflectedType>>,
}

impl DeclaredType {
    /// What the type's reflectors show, from `describe` the first time.
    pub fn reflected(&self, describe: impl FnOnce(&str) -> ReflectedType) -> &Rc<ReflectedType> {
        self.reflected.get_or_init(|| Rc::new(describe(&self.text)))
    }
}

impl From<String> for DeclaredType {
    fn from(text: String) -> Self {
        Self {
            text,
            reflected: std::cell::OnceCell::new(),
        }
    }
}

impl From<&str> for DeclaredType {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl std::ops::Deref for DeclaredType {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Display for DeclaredType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// What a `ReflectionType` shows of its type.
#[derive(Debug)]
pub struct ReflectedType {
    /// `?int`, `int|string`.
    pub text: String,
    /// The class of the reflector.
    pub kind: ReflectorKind,
    /// The name without the `?`, as a PHP value (`getName()`).
    pub name: Value,
}

/// The reflector classes the engine makes objects of often: it finds each by
/// its number instead of its name, and gives a new object its property
/// values as it makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ReflectorKind {
    Class,
    Enum,
    Function,
    Method,
    Parameter,
    Property,
    Attribute,
    NamedType,
    UnionType,
    IntersectionType,
}

impl ReflectorKind {
    /// Every kind, in declaration order: `ALL[n] as usize == n`.
    pub const ALL: [Self; 10] = [
        Self::Class,
        Self::Enum,
        Self::Function,
        Self::Method,
        Self::Parameter,
        Self::Property,
        Self::Attribute,
        Self::NamedType,
        Self::UnionType,
        Self::IntersectionType,
    ];

    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Class => "ReflectionClass",
            Self::Enum => "ReflectionEnum",
            Self::Function => "ReflectionFunction",
            Self::Method => "ReflectionMethod",
            Self::Parameter => "ReflectionParameter",
            Self::Property => "ReflectionProperty",
            Self::Attribute => "ReflectionAttribute",
            Self::NamedType => "ReflectionNamedType",
            Self::UnionType => "ReflectionUnionType",
            Self::IntersectionType => "ReflectionIntersectionType",
        }
    }

    /// Its declared properties, in order.
    pub const fn properties(self) -> &'static [&'static str] {
        match self {
            Self::Method | Self::Property => &["name", "class"],
            Self::Class | Self::Enum | Self::Function | Self::Parameter | Self::Attribute => {
                &["name"]
            }
            Self::NamedType | Self::UnionType | Self::IntersectionType => &[],
        }
    }
}

/// Constructor arguments that are already available without evaluating PHP.
pub enum ConstructionArguments<'a> {
    Array(&'a PhpArray),
    /// An attribute's, with what each of them evaluates to.
    Attribute(&'a AttributeInfo, &'a [Value]),
}

/// An instance slot in the reflector's layout and the types a write may
/// store there. Another layout can have an overriding property at the
/// same index, with different hooks, visibility or types.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotAccess {
    pub slot: usize,
    pub layout: Rc<phera_value::PropertyLayout>,
    /// `None` when every write must take the general path.
    pub writes: Option<SlotWrites>,
    /// Reading or writing the property runs its `get` or `set` hook. The
    /// raw reads and writes (`getRawValue()`, `setRawValue()`) do not.
    pub has_get_hook: bool,
    pub has_set_hook: bool,
}

/// What a write may store in a property without a conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotWrites {
    /// The built-in types the declaration allows.
    pub mask: phera_bytecode::TypeMask,
    /// The classes it names, in lowercase: an object is accepted when it is
    /// of one of them, or of all for `A&B`.
    pub classes: Box<[Box<str>]>,
    pub intersection: bool,
    /// Only a property without a value may be written.
    pub is_readonly: bool,
}

impl SlotAccess {
    /// Whether an object with these `properties` is of the class the
    /// reflector was made for.
    #[inline]
    pub fn is_own_layout(&self, properties: &crate::value::Properties) -> bool {
        properties
            .layout()
            .is_some_and(|layout| Rc::ptr_eq(layout, &self.layout))
    }

    /// The property's value if the object's layout matches the reflector.
    #[inline]
    pub fn read<'a>(&self, properties: &'a crate::value::Properties) -> Option<Option<&'a Value>> {
        self.is_own_layout(properties)
            .then(|| properties.slot(self.slot))
    }

    /// Whether a write may store `value` as it is: a type the declaration
    /// accepts without a conversion, and not a PHP reference.
    pub fn accepts(&self, value: &Value) -> bool {
        use phera_bytecode::TypeMask;
        let Some(writes) = &self.writes else {
            return false;
        };
        let own = match value {
            Value::Null => TypeMask::NULL,
            Value::Boolean(Flag::True) => TypeMask::TRUE,
            Value::Boolean(Flag::False) => TypeMask::FALSE,
            Value::Int(_) => TypeMask::INT,
            Value::Double(_) => TypeMask::FLOAT,
            Value::InternedStr(_) | Value::String(_) => TypeMask::STRING,
            Value::Array(_) => TypeMask::ARRAY,
            Value::Object(object) => {
                return writes.mask.intersects(TypeMask::OBJECT) || writes.names(object);
            }
            _ => return false,
        };
        writes.mask.intersects(own)
    }
}

impl SlotWrites {
    /// Whether the classes the declaration names accept `object`.
    fn names(&self, object: &crate::value::Object) -> bool {
        let mut classes = self.classes.iter();
        if self.intersection {
            classes.all(|name| object.class.is_instance_of(name))
        } else {
            classes.any(|name| object.class.is_instance_of(name))
        }
    }
}

/// A method by its place in the member list of a linked class: the class's
/// number and the method's position. The VM keeps the reflected function
/// of each in a column of that class, so that `getMethods()` finds them
/// without a name. Valid only for the current PHP request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MethodHandle {
    pub class: u32,
    pub index: u32,
}

/// A property slot in a linked class, valid only for the current PHP request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PropertyHandle {
    pub class: u32,
    pub slot: PropertySlot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertySlot {
    Instance(usize),
    Static(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum MemberKind {
    Method,
    Property,
    Constant,
}

/// Request-local immutable member snapshots shared by distinct reflector objects.
pub type Members = Rc<Vec<Rc<MemberInfo>>>;

/// A linked class handle avoids looking up its name again on each reflection call.
pub enum ClassSelector<'a> {
    Linked(u32),
    Name(&'a str),
}

/// Observes a generator without running any PHP instructions.
#[derive(Clone, Copy)]
pub enum GeneratorQuery {
    Line,
    File,
    This,
    Executing,
    Closed,
    Trace(i64),
}

/// Finish a Reflection reader with the initialized instance after PHP has run.
pub type LazyReflectionRead =
    Box<dyn FnOnce(&mut dyn crate::Context, Shared<Object>) -> NativeResult>;

/// Introspection and privileged operations requested by PHP's Reflection extension.
pub trait ReflectionContext {
    /// Allocate a built-in reflector with its declared PHP slots populated.
    fn reflect_allocate(&mut self, _: ReflectorKind, _: &[Value]) -> Option<Shared<Object>> {
        None
    }

    /// Construct a plain user object if its constructor can complete using only
    /// the supplied values and the class's linked property slots.
    fn reflect_construct_plain(
        &mut self,
        _: &ClassInfo,
        _: ConstructionArguments<'_>,
    ) -> Option<Value> {
        None
    }

    /// The value of an initializer whose code is compiled, when it can be
    /// known without running that code.
    fn reflect_initializer_literal(&mut self, _: &Initializer) -> Option<Value> {
        None
    }

    /// Reads a generator's declaration even after its activation closes.
    fn reflect_generator_function(
        &self,
        object: &Object,
    ) -> Result<FunctionTarget, crate::NativeError>;

    /// Reads a live generator's location, receiver, delegate or backtrace.
    fn reflect_generator(&mut self, object: &Shared<Object>, query: GeneratorQuery)
    -> NativeResult;

    /// Gets a declared global constant without emitting its read-time deprecation.
    fn reflect_constant(&self, name: &str) -> Result<ConstantInfo, crate::NativeError>;

    /// Returns a constant's PHP value without changing its metadata or emitting a diagnostic.
    fn reflect_constant_value(&self, name: &str) -> NativeResult;

    /// Gets the signature of a resolved function, method, or closure.
    fn reflect_function(
        &mut self,
        target: &FunctionTarget,
    ) -> Result<Rc<FunctionInfo>, crate::NativeError>;

    /// Invokes the exact reflected implementation using PHP's internal call rules.
    fn reflect_invoke(
        &mut self,
        target: FunctionTarget,
        receiver: Option<Shared<Object>>,
        args: PhpArray,
    ) -> LocalFuture<'_, NativeResult>;

    /// Makes a Closure from the reflected implementation and optional receiver.
    fn reflect_closure(
        &mut self,
        target: FunctionTarget,
        receiver: Option<Shared<Object>>,
    ) -> NativeResult;

    /// Reads a closure's current lexical captures.
    fn reflect_closure_uses(&self, function: &FunctionTarget) -> NativeResult;

    /// Reads static variables and closure captures for a callable.
    fn reflect_statics(&mut self, target: &FunctionTarget) -> NativeResult;

    /// Finds the method's prototype in parent classes and interfaces.
    fn reflect_prototype(&self, method: &MemberInfo) -> Option<MemberInfo>;

    /// Looks up the metadata of a shipped PHP module.
    fn reflect_extension(&self, name: &str) -> Option<ExtensionInfo>;

    /// Writes a dynamic property through the engine's regular mutation rules.
    fn reflect_dynamic_property_write(
        &mut self,
        object: Shared<Object>,
        name: &str,
        value: Value,
    ) -> NativeResult;

    /// Finds a loaded class, as in `new ReflectionClass(Service::class)`.
    fn reflect_loaded_class(&mut self, name: &str) -> Option<Rc<ClassInfo>>;

    /// Finds the class carried by an object, as in `new ReflectionClass($object)`.
    fn reflect_object_class(&mut self, object: &Object) -> Option<Rc<ClassInfo>>;

    /// Loads a class by name, with PHP autoloading.
    fn reflect_class<'a>(
        &'a mut self,
        name: &'a str,
    ) -> LocalFuture<'a, Result<Rc<ClassInfo>, crate::NativeError>>;

    /// Lists visible reflection members in declaration order, including non-public members.
    fn reflect_members(&mut self, class: ClassSelector<'_>, kind: MemberKind) -> Members;

    /// Reads a reflected object's stored properties, which initializes lazy objects.
    fn reflect_after_initialization(
        &mut self,
        object: Shared<Object>,
        read: LazyReflectionRead,
    ) -> NativeResult;

    /// Checks for an instance property using the engine's property-existence rules.
    fn reflect_instance_has_property(
        &mut self,
        object: Shared<Object>,
        name: String,
    ) -> NativeResult;

    /// Reads a constant using its declaring scope rather than the caller's scope.
    fn reflect_class_constant(&mut self, class: &str, name: &str) -> NativeResult;

    /// Creates an instance, optionally forwarding arguments to its constructor.
    fn reflect_construct(
        &mut self,
        class: &ClassInfo,
        args: Option<PhpArray>,
    ) -> LocalFuture<'_, NativeResult>;

    /// Creates an instance without invoking its constructor (synchronous fast path).
    fn reflect_new_instance_without_constructor(&mut self, class: &ClassInfo) -> NativeResult;

    fn reflect_make_lazy(
        &mut self,
        class: &ClassInfo,
        request: lazy::MakeLazy,
    ) -> LocalFuture<'_, NativeResult>;

    fn reflect_lazy_object(
        &mut self,
        object: Shared<Object>,
        query: lazy::LazyClassQuery,
    ) -> NativeResult;

    fn reflect_lazy_property(
        &mut self,
        member: &MemberInfo,
        object: Shared<Object>,
        operation: lazy::LazyPropertyOperation,
    ) -> NativeResult;

    fn reflect_write_lazy_property(
        &mut self,
        member: Rc<MemberInfo>,
        object: Shared<Object>,
        value: Value,
    ) -> LocalFuture<'_, NativeResult>;

    /// Attribute construction applies the declaration's scalar typing and location.
    fn reflect_construct_attribute(
        &mut self,
        class: &ClassInfo,
        args: PhpArray,
        site: Option<Rc<AttributeSite>>,
    ) -> LocalFuture<'_, NativeResult>;

    /// Evaluates one compiled declaration expression in its lexical scope.
    fn reflect_evaluate(&mut self, initializer: Initializer) -> LocalFuture<'_, NativeResult>;

    /// Finds a declared getter or setter without exposing it in the method table.
    fn reflect_property_hook(
        &self,
        member: &MemberInfo,
        kind: PropertyHookKind,
    ) -> Option<FunctionTarget>;

    fn reflect_hook_prototype(
        &self,
        property: PropertyHandle,
        kind: PropertyHookKind,
    ) -> Option<FunctionTarget>;

    fn reflect_property_settable_type(&self, member: &MemberInfo) -> Option<DeclaredType>;

    /// Reads a live object property, with no caller visibility check.
    fn reflect_property_read(
        &mut self,
        member: &MemberInfo,
        object: Option<Shared<Object>>,
        mode: PropertyRead,
    ) -> NativeResult;

    /// Writes a live property, maintaining typed and readonly property rules.
    fn reflect_property_write(
        &mut self,
        member: &MemberInfo,
        object: Option<Shared<Object>>,
        value: Value,
        mode: PropertyWrite,
    ) -> NativeResult;
}

#[derive(Clone, Copy, Debug)]
pub enum PropertyWrite {
    Value,
    Raw,
    RawWithoutInitialization,
}

#[derive(Clone, Copy, Debug)]
pub enum PropertyRead {
    Raw,
    Value,
    Initialized,
    Default,
}

/// The registered surface of an extension.
#[derive(Clone)]
pub struct ExtensionInfo {
    pub name: String,
    pub version: String,
    pub classes: Vec<String>,
    pub functions: Vec<String>,
    pub constants: PhpArray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertyHookKind {
    Get,
    Set,
}

impl PropertyHookKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Set => "set",
        }
    }
}

// A reflective call keeps its target even when the object passed to invoke is a subclass.
#[derive(Clone)]
pub enum FunctionTarget {
    Named(String),
    Method {
        class: String,
        name: String,
    },
    /// A method selected by a constructor after the class was linked.
    LinkedMethod {
        class: u32,
        name: String,
    },
    /// A method of a class's member list, by its place (`getMethods()`).
    Member(MethodHandle),
    PropertyHook {
        property: PropertyHandle,
        kind: PropertyHookKind,
    },
    Closure(WeakValue<Object>),
    /// The implicit __invoke method exists only on a concrete Closure object.
    ClosureInvoke(WeakValue<Object>),
}

#[derive(Clone)]
pub enum ParameterDefault {
    Literal(Value),
    Expression(Initializer),
    NativeEnumCase {
        class: &'static str,
        case: &'static str,
    },
}

impl From<AttributeValue> for ParameterDefault {
    fn from(value: AttributeValue) -> Self {
        match value {
            AttributeValue::Literal(value) => Self::Literal(value),
            AttributeValue::Expression(initializer) => Self::Expression(initializer),
        }
    }
}

#[derive(Clone)]
pub struct ParameterInfo {
    pub name: String,
    pub position: usize,
    pub declared_type: Option<DeclaredType>,
    pub by_reference: bool,
    pub can_pass_by_value: bool,
    pub variadic: bool,
    pub optional: bool,
    pub promoted: bool,
    pub default: Option<ParameterDefault>,
    pub default_constant: Option<String>,
    pub default_display: Option<String>,
    pub internal: bool,
    pub attributes: Vec<Rc<AttributeInfo>>,
    /// `name` as a PHP value, made once.
    pub name_value: std::cell::OnceCell<Value>,
}

impl ParameterInfo {
    pub fn name_value(&self) -> &Value {
        self.name_value
            .get_or_init(|| Value::from(self.name.as_str()))
    }
}

/// A function as one reflector shows it: what its declaration says, and the
/// class or the closure it was reflected through.
#[derive(Clone)]
pub struct FunctionInfo {
    pub target: FunctionTarget,
    pub member: Option<MemberInfo>,
    pub declaration: Rc<FunctionDeclaration>,
    pub is_static: bool,
    pub is_closure: bool,
    pub anonymous: bool,
    pub closure_this: Option<WeakValue<Object>>,
    pub closure_scope: Option<Rc<dyn ClassHandle>>,
    pub closure_called: Option<Rc<dyn ClassHandle>>,
}

impl std::ops::Deref for FunctionInfo {
    type Target = FunctionDeclaration;

    fn deref(&self) -> &FunctionDeclaration {
        &self.declaration
    }
}

/// What the declaration of a function says, shared by the reflectors of all
/// closures it made.
#[derive(Default)]
pub struct FunctionDeclaration {
    pub name: String,
    pub source: Option<SourceInfo>,
    pub extension: Option<String>,
    pub parameters: Vec<ParameterInfo>,
    pub returns_reference: bool,
    pub return_type: Option<DeclaredType>,
    pub tentative_return_type: Option<DeclaredType>,
    pub is_generator: bool,
    pub deprecated: bool,
    pub attributes: Vec<Rc<AttributeInfo>>,
    /// See [`FunctionInfo::names`].
    pub names: std::cell::OnceCell<[Value; 2]>,
}

impl FunctionInfo {
    /// The function's name, and for a method its class's, as the values of
    /// a reflector's properties: made once, shared by its reflectors.
    pub fn names(&self) -> &[Value] {
        let names = self.names.get_or_init(|| {
            [
                Value::from(self.name.as_str()),
                self.member
                    .as_ref()
                    .map_or(Value::Null, |member| Value::from(member.class.as_str())),
            ]
        });
        &names[..1 + usize::from(self.member.is_some())]
    }
}

#[derive(Clone)]
pub struct ConstantInfo {
    pub name: String,
    pub source: Option<SourceInfo>,
    pub extension: Option<String>,
    pub deprecated: bool,
    pub attributes: Vec<Rc<AttributeInfo>>,
}
