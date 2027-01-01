//! Native parameters keep PHP declarations such as `str_pad($string, $length)`.

use phera_value::Value;

use crate::{ConstantValue, Context, LocalFuture, NativeEnv, NativeResult};

/// A native function that finishes without waiting for anything.
///
/// By-reference parameters arrive as [`Value::Reference`]; the function writes
/// through the reference to change the caller's variable.
pub type SyncFn = fn(&mut dyn Context, &[Value]) -> NativeResult;

/// A native function that only computes a value: it reads its arguments and
/// the request's extension state, may warn, and may write through a
/// by-reference argument, but needs nothing else of the runtime (no output,
/// no PHP callback, no class lookup).
///
/// ```php
/// preg_match('/(\d+)/', 'ab 12', $matches); // a lean function
/// ```
///
/// The interpreter loop runs one without leaving the loop, with a small
/// [`NativeEnv`] of its own; the VM runs the same function with itself as
/// the environment.
pub type LeanFn = fn(&mut dyn NativeEnv, &[Value]) -> NativeResult;

/// A lean body reading a VM register window whose signature has already been checked.
pub type WindowFn = fn(&mut dyn NativeEnv, &[Option<Value>]) -> NativeResult;

/// Select a synchronous body for already typed arguments. For example,
/// `str_replace('a', 'b', $text)` cannot call PHP when all three are strings.
pub type SyncSelector = fn(&[Option<Value>]) -> Option<SyncFn>;

/// [`SyncSelector`] for a body that is a [`LeanFn`]: `sprintf('%d', 3)`
/// formats scalars without calling PHP.
pub type LeanSelector = fn(&[Option<Value>]) -> Option<LeanPair>;

/// One lean implementation in both forms its callers need: for bound
/// arguments, and for the registers of the call, which it then reads where
/// they are.
#[derive(Clone, Copy)]
pub struct LeanPair {
    pub values: LeanFn,
    pub window: WindowFn,
}

/// An operation on the arguments where they are, without the VM. A declined
/// operation (`None`) has no effects.
pub type QuietFunction = fn(&mut dyn crate::MethodEnv, &[Option<Value>]) -> Option<Value>;

/// The selector an asynchronous function registered for its synchronous
/// shapes (see [`crate::Registry::register_sync_selector`]).
#[derive(Clone, Copy)]
pub enum Selector {
    Full(SyncSelector),
    Lean(LeanSelector),
    /// Borrowed argument window. A declined operation has no effects.
    Quiet(QuietFunction, Option<SyncSelector>),
}

impl Selector {
    /// The synchronous body for arguments of this shape, if there is one.
    #[inline]
    pub fn select(self, slots: &[Option<Value>]) -> Option<SyncBody> {
        match self {
            Self::Full(select) => select(slots).map(SyncBody::Full),
            Self::Lean(select) => select(slots).map(|pair| SyncBody::Lean(pair.values)),
            Self::Quiet(_, fallback) => fallback?(slots).map(SyncBody::Full),
        }
    }
}

/// The body of a native function that finishes without waiting: one that
/// needs the whole [`Context`], or a [`LeanFn`].
#[derive(Clone, Copy)]
pub enum SyncBody {
    Full(SyncFn),
    Lean(LeanFn),
}

impl SyncBody {
    /// Run the body with the whole runtime as its context.
    #[inline]
    pub fn call(self, context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
        match self {
            Self::Full(body) => body(context, arguments),
            Self::Lean(body) => body(context, arguments),
        }
    }

    /// The same function as a [`NativeFn`].
    pub fn native_fn(self) -> NativeFn {
        match self {
            Self::Full(body) => NativeFn::Sync(body),
            Self::Lean(body) => NativeFn::Lean(body),
        }
    }
}

/// A native function that may wait: for I/O, a timer, or a PHP callback. The
/// interpreter awaits it, which lets other requests run on the same thread
/// meanwhile. It must never block the thread instead.
pub type AsyncFn = for<'a> fn(&'a mut dyn Context, Vec<Value>) -> LocalFuture<'a, NativeResult>;

#[derive(Clone, Copy)]
pub enum NativeFn {
    Sync(SyncFn),
    /// A synchronous function that needs only a [`NativeEnv`].
    Lean(LeanFn),
    DeprecatedSync(SyncFn),
    DeprecatedAsync(AsyncFn),
    Async(AsyncFn),
}

/// Emit an installed method's catalog notice before its argument binder runs.
pub fn deprecated_method(
    context: &mut dyn Context,
    name: &str,
) -> Result<crate::MethodPreparation, crate::NativeError> {
    use phera_source::deprecations::{ItemKind, kept_notice};
    if let Some(message) = kept_notice(ItemKind::Method, name) {
        context.deprecated(message.into());
    }
    Ok(crate::MethodPreparation::Default)
}

/// The declared type of a parameter, used to coerce and check arguments before
/// the function runs, with PHP's rules and PHP's error messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    /// A parameter with no declaration. It accepts the same values as `mixed`.
    Untyped,
    Mixed,
    Bool,
    Int,
    Float,
    String,
    Array,
    Object,
    /// Printed as object, checked against the reflected class by the method.
    ReflectedObject,
    /// `object|array`
    ObjectOrArray,
    Class(&'static str),
    /// `RoundingMode|int`
    RoundingModeOrInt,
    Callable,
    Iterable,
    /// `int|float`
    Number,
    /// `int|string`
    IntOrString,
    /// A native numeric object or one of its scalar inputs.
    NativeNumeric(&'static NativeNumericParameter),
    /// `array|int`
    ArrayOrInt,
    /// `array|string`
    ArrayOrString,
    /// `object|string`
    ObjectOrString,
    /// `OpenSSLCertificate|string`
    CertificateOrString,
    /// `Closure|string`
    ClosureOrString,
    /// `string|int|float`, used by phpredis blocking pop timeouts.
    StringOrNumber,
    /// `array|int|float`, used by geographic search shapes.
    ArrayOrNumber,
    /// `array|float`, used by sorted-set scores or options.
    ArrayOrFloat,
    /// `array|bool`, used by sorted-set range options.
    ArrayOrBool,
    /// `array|object`
    ArrayOrObject,
    /// A PHP declaration with named classes or interfaces and an optional
    /// string arm. Nullability is supplied separately by Param.
    ClassUnion(&'static str),
}

/// Early validation for a native numeric type's string input.
pub type NumericStringError = fn(&[u8]) -> Option<&'static str>;

/// Native numeric types can reject malformed strings while preparing a call.
/// This preserves the order of validation and coercion for later arguments.
#[derive(Debug)]
pub struct NativeNumericParameter {
    pub class: &'static str,
    pub declaration: &'static str,
    pub type_error: &'static str,
    pub string_error: Option<NumericStringError>,
}

impl PartialEq for NativeNumericParameter {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for NativeNumericParameter {}

impl ParamType {
    pub fn name(self) -> &'static str {
        crate::arguments::type_text(self)
    }

    pub fn union_accepts_class(self, class: &dyn phera_value::ClassHandle) -> bool {
        match self {
            Self::ClassUnion(declaration) => declaration
                .split('|')
                .filter(|name| *name != "string")
                .any(|name| class.is_instance_of(name)),
            _ => false,
        }
    }

    pub fn union_accepts_string(self) -> bool {
        matches!(self, Self::ClassUnion(declaration) if declaration.split('|').any(|member| member == "string"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    /// Without the `$`. Used for named arguments and in error messages.
    pub name: &'static str,
    pub ty: ParamType,
    pub nullable: bool,
    null_coercion: NullCoercion,
    arity: ArgumentCount,
    pub rejects_nul: bool,
    pub optional: bool,
    /// Fills a skipped position when a later named argument is supplied.
    pub default: Option<ConstantValue>,
    /// The constant spelling PHP uses in a declaration, when the value is symbolic.
    pub default_name: Option<&'static str>,
    /// The reflected value comes from this build's registration.
    pub platform_default: bool,
    pub by_ref: bool,
    reference_mode: ReferenceMode,
    pub(crate) raw_reference: bool,
    pub(crate) separates: bool,
    /// Replace the argument value in PHP traces.
    pub sensitive: bool,
    pub variadic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NullCoercion {
    Declared,
    Scalar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentCount {
    Parameters,
    Handler,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReferenceMode {
    Required,
    Preferred,
}

impl Param {
    pub const fn new(name: &'static str, ty: ParamType) -> Self {
        Self {
            name,
            ty,
            nullable: false,
            null_coercion: NullCoercion::Declared,
            arity: ArgumentCount::Parameters,
            rejects_nul: false,
            optional: false,
            default: None,
            default_name: None,
            platform_default: false,
            by_ref: false,
            reference_mode: ReferenceMode::Required,
            raw_reference: false,
            separates: false,
            sensitive: false,
            variadic: false,
        }
    }

    /// PHP validates NUL bytes in paths before parsing the next argument.
    pub const fn without_nul(mut self) -> Self {
        self.rejects_nul = true;
        self
    }

    pub const fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    /// A native parser may coerce an explicit null despite a nullable declaration.
    /// For example, `mb_encode_mimeheader($text, null)` coerces null to an empty charset.
    pub const fn coerce_nullable_scalar(mut self) -> Self {
        self.nullable = true;
        self.null_coercion = NullCoercion::Scalar;
        self
    }

    pub const fn accepts_null(self) -> bool {
        self.nullable && matches!(self.null_coercion, NullCoercion::Declared)
    }

    /// On the first parameter, preserve a handler's own argument count checks.
    ///
    /// Some signatures have multiple call forms, such as `mt_rand()` and
    /// `mt_rand($min, $max)`. The reflected parameters describe both forms.
    pub const fn arity_checked_by_handler(mut self) -> Self {
        self.arity = ArgumentCount::Handler;
        self
    }

    pub(crate) const fn uses_parameter_arity(&self) -> bool {
        matches!(self.arity, ArgumentCount::Parameters)
    }

    /// The parameter has a default; the function sees a shorter argument slice
    /// when it is left out.
    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub const fn with_default(mut self, default: ConstantValue) -> Self {
        self.optional = true;
        self.default = Some(default);
        self.default_name = None;
        self.platform_default = false;
        self
    }

    pub const fn with_constant_default(
        mut self,
        name: &'static str,
        default: ConstantValue,
    ) -> Self {
        self = self.with_default(default);
        self.default_name = Some(name);
        self
    }

    /// Register a named default whose value depends on the target platform.
    pub const fn with_platform_constant_default(
        mut self,
        name: &'static str,
        default: ConstantValue,
    ) -> Self {
        self = self.with_constant_default(name, default);
        self.platform_default = true;
        self
    }

    pub const fn by_ref(mut self) -> Self {
        self.by_ref = true;
        self.reference_mode = ReferenceMode::Required;
        self
    }

    /// Bind a writable argument, but accept a temporary by value.
    pub const fn prefer_ref(mut self) -> Self {
        self.by_ref = true;
        self.reference_mode = ReferenceMode::Preferred;
        self
    }

    /// PHP makes the array of the variable its own while it reads the
    /// arguments, so also when a later one is refused:
    ///
    /// ```php
    /// $copy = $list;
    /// try { sort($list, []); } catch (TypeError) {}   // $list no longer shares with $copy
    /// ```
    ///
    /// Only a reference that nothing but the array holds shows it. The
    /// function itself sees to a call that goes through.
    pub const fn separated(mut self) -> Self {
        self.separates = true;
        self
    }

    pub const fn requires_ref(self) -> bool {
        self.by_ref && matches!(self.reference_mode, ReferenceMode::Required)
    }

    /// Preserve the declared type for reflection and let the native function check
    /// the original referenced value and report its own diagnostic.
    pub const fn raw_by_ref(mut self) -> Self {
        self = self.by_ref();
        self.raw_reference = true;
        self
    }

    pub const fn sensitive(mut self) -> Self {
        self.sensitive = true;
        self
    }

    /// Collects all remaining arguments. Must be the last parameter.
    pub const fn variadic(mut self) -> Self {
        self.variadic = true;
        self.optional = true;
        self
    }
}

/// A native function together with its signature.
#[derive(Clone, Copy)]
pub struct FunctionEntry {
    pub name: &'static str,
    pub params: &'static [Param],
    pub handler: NativeFn,
    /// Its position in the registry's list of functions, given when it is
    /// registered (see [`crate::Registry::function_at`]).
    pub id: NativeId,
    /// Whether every request gets the same answer.
    pub depends_on: DependsOn,
}

/// What decides a function's answer. A worker keeps the state of an
/// application's first steps for its next requests (the automatic
/// checkpoint), and only calls that do the same in each of them can be part
/// of it.
///
/// ```php
/// $file = strtr($class, '\\\\', '/') . '.php';   // Arguments
/// $root = getcwd();                             // Worker
/// $start = microtime(true);                     // Unknown: never kept
/// ```
///
/// A declaration also promises that the function has no effect but on its
/// result, its by-reference arguments, its object and what the VM keeps for
/// the script, such as its handlers: no output, no write, no change of an
/// extension's state. A diagnostic is allowed, because it ends the kept part
/// by itself. So is a callback: PHP code is judged one instruction at a time,
/// and a built-in one by its own declaration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DependsOn {
    /// The request, the clock, a random number, a file, or nobody looked.
    #[default]
    Unknown,
    /// Its arguments. It does not use [`crate::RequestState`], which debug
    /// builds check while they look for a checkpoint.
    Arguments,
    /// Its arguments and what is the same for the whole worker until a call
    /// that ends the kept part changes it: the working directory, which is
    /// also checked before a checkpoint is used, and extension settings such
    /// as `mb_internal_encoding()`.
    Worker,
    /// As [`DependsOn::Worker`] while it succeeds. A failure is null or false
    /// and also changes the extension's state (`preg_last_error()`), so it
    /// ends the kept part.
    Success,
}

/// The number of a registered native function: its index in the registry's
/// flat list, so that a prepared call can name the function in four bytes
/// and find it again without hashing its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeId(pub u32);

impl NativeId {
    /// A function not (yet) in a registry.
    pub const NONE: Self = Self(u32::MAX);
}

impl NativeFn {
    /// The synchronous body of a function that is not deprecated.
    #[inline]
    pub fn sync_body(self) -> Option<SyncBody> {
        match self {
            Self::Sync(body) => Some(SyncBody::Full(body)),
            Self::Lean(body) => Some(SyncBody::Lean(body)),
            Self::DeprecatedSync(_) | Self::DeprecatedAsync(_) | Self::Async(_) => None,
        }
    }
}

impl FunctionEntry {
    /// A synchronous function that needs only a [`NativeEnv`] (see [`LeanFn`]).
    pub const fn lean(name: &'static str, params: &'static [Param], handler: LeanFn) -> Self {
        Self {
            name,
            params,
            handler: NativeFn::Lean(handler),
            id: NativeId::NONE,
            depends_on: DependsOn::Unknown,
        }
    }

    pub const fn sync(name: &'static str, params: &'static [Param], handler: SyncFn) -> Self {
        Self {
            name,
            params,
            handler: NativeFn::Sync(handler),
            id: NativeId::NONE,
            depends_on: DependsOn::Unknown,
        }
    }

    /// A retained deprecated function dispatches its notice before argument parsing.
    pub const fn deprecated_sync(
        name: &'static str,
        params: &'static [Param],
        handler: SyncFn,
    ) -> Self {
        Self {
            name,
            params,
            handler: NativeFn::DeprecatedSync(handler),
            id: NativeId::NONE,
            depends_on: DependsOn::Unknown,
        }
    }

    /// Emit PHP's notice before validating arguments, then run an async handler.
    pub const fn deprecated_async(
        name: &'static str,
        params: &'static [Param],
        handler: AsyncFn,
    ) -> Self {
        Self {
            name,
            params,
            handler: NativeFn::DeprecatedAsync(handler),
            id: NativeId::NONE,
            depends_on: DependsOn::Unknown,
        }
    }

    pub const fn asynchronous(
        name: &'static str,
        params: &'static [Param],
        handler: AsyncFn,
    ) -> Self {
        Self {
            name,
            params,
            handler: NativeFn::Async(handler),
            id: NativeId::NONE,
            depends_on: DependsOn::Unknown,
        }
    }

    /// Declares what the function's answer depends on.
    pub const fn depends_on(mut self, depends_on: DependsOn) -> Self {
        self.depends_on = depends_on;
        self
    }

    /// Whether the body awaits PHP code its caller passed to it: a trace
    /// taken in that code shows the function.
    pub(crate) fn calls_back(&self) -> bool {
        matches!(
            self.handler,
            NativeFn::Async(_) | NativeFn::DeprecatedAsync(_)
        ) && self
            .params
            .iter()
            .any(|param| matches!(param.ty, ParamType::Callable))
    }

    /// How many arguments a call must pass at least.
    pub fn min_args(&self) -> usize {
        self.params.iter().filter(|param| !param.optional).count()
    }

    /// How many arguments a call may pass at most; `None` if variadic.
    pub fn max_args(&self) -> Option<usize> {
        match self.params.last() {
            Some(last) if last.variadic => None,
            _ => Some(self.params.len()),
        }
    }
}
