//! `Throwable`, `Exception`, `Error` and the classes derived from them.
//!
//! The VM fills in `file`, `line` and `trace` when it creates one of these,
//! because only it knows where execution is. Everything else is here.

use phera_extension_api::value::Shared;

use phera_extension_api::value::{
    Properties, class_display_name, float_to_string_precision14, to_php_string,
};
use phera_extension_api::{
    ArrayKey, ClassEntry, ClassKind, ConstantValue, Context, DirectMethod, LocalFuture,
    MethodEntry, NativeError, NativeResult, Object, Param, ParamType, PhpArray, PropertyEntry,
    PropertyType, Registry, SyncMethod, Value, Visibility, args,
};

/// The two classes that declare the private properties. A method inherited
/// by `RuntimeException` still finds `previous` under `Exception`'s key.
const ROOTS: [&str; 2] = ["Exception", "Error"];

const NO_PARAMS: &[Param] = &[];

const CONSTRUCT_PARAMS: &[Param] = &[
    Param::new("message", ParamType::String).optional(),
    Param::new("code", ParamType::Int).optional(),
    Param::new("previous", ParamType::Object)
        .nullable()
        .optional(),
];

const ERROR_EXCEPTION_PARAMS: &[Param] = &[
    Param::new("message", ParamType::String).optional(),
    Param::new("code", ParamType::Int).optional(),
    Param::new("severity", ParamType::Int).optional(),
    Param::new("filename", ParamType::String)
        .nullable()
        .optional(),
    Param::new("line", ParamType::Int).nullable().optional(),
    Param::new("previous", ParamType::Object)
        .nullable()
        .optional(),
];

/// In PHP's declaration order, which is the order `var_dump` shows.
const PROPERTIES: &[PropertyEntry] = &[
    PropertyEntry::new("message", ConstantValue::String(""), Visibility::Protected),
    PropertyEntry::typed("string", PropertyType::String, Visibility::Private)
        .with_default(ConstantValue::String("")),
    PropertyEntry::new("code", ConstantValue::Int(0), Visibility::Protected),
    PropertyEntry::typed("file", PropertyType::String, Visibility::Protected)
        .with_default(ConstantValue::String("")),
    PropertyEntry::typed("line", PropertyType::Int, Visibility::Protected)
        .with_default(ConstantValue::Int(0)),
    PropertyEntry::typed("trace", PropertyType::Array, Visibility::Private)
        .with_default(ConstantValue::EmptyArray),
    PropertyEntry::typed(
        "previous",
        PropertyType::NullableClass("Throwable"),
        Visibility::Private,
    )
    .with_default(ConstantValue::Null),
];

const SEVERITY: &[PropertyEntry] =
    &[
        PropertyEntry::typed("severity", PropertyType::Int, Visibility::Protected)
            .with_default(ConstantValue::Int(1)),
    ];

const THROWABLE_METHODS: &[MethodEntry] = &[
    MethodEntry::required("getMessage", NO_PARAMS),
    MethodEntry::required("getCode", NO_PARAMS),
    MethodEntry::required("getFile", NO_PARAMS),
    MethodEntry::required("getLine", NO_PARAMS),
    MethodEntry::required("getTrace", NO_PARAMS),
    MethodEntry::required("getPrevious", NO_PARAMS),
    MethodEntry::required("getTraceAsString", NO_PARAMS),
];

const STRINGABLE_METHODS: &[MethodEntry] = &[MethodEntry::required("__toString", NO_PARAMS)];

/// PHP makes the getters final so that code catching an exception can rely
/// on them.
const METHODS: &[MethodEntry] = &[
    MethodEntry::public("__construct", CONSTRUCT_PARAMS, construct).with_direct(construct_direct),
    MethodEntry::public_async("getMessage", NO_PARAMS, get_message)
        .with_reading_direct(|object, _| Field::Message.read(object).filter(is_text))
        .final_(),
    getter("getCode", get_code, |object, _| Field::Code.read(object)),
    getter("getFile", get_file, |object, _| {
        Field::File.read(object).filter(is_text)
    }),
    getter("getLine", get_line, |object, _| {
        Field::Line
            .read(object)
            .filter(|line| matches!(line, Value::Int(_)))
    }),
    getter("getTrace", get_trace, |object, _| Field::Trace.read(object)),
    getter("getPrevious", get_previous, |object, _| {
        Field::Previous.read(object)
    }),
    MethodEntry::public("getTraceAsString", NO_PARAMS, get_trace_as_string).final_(),
    MethodEntry::public("__toString", NO_PARAMS, to_string),
    MethodEntry::public("__wakeup", NO_PARAMS, wakeup).tentative_return("void"),
];

/// A getter that reads one field; the direct form declines when the field is
/// not there, or is a reference.
const fn getter(name: &'static str, method: SyncMethod, direct: DirectMethod) -> MethodEntry {
    MethodEntry::public(name, NO_PARAMS, method)
        .with_reading_direct(direct)
        .final_()
}

const ERROR_EXCEPTION_METHODS: &[MethodEntry] = &[
    MethodEntry::public(
        "__construct",
        ERROR_EXCEPTION_PARAMS,
        construct_error_exception,
    ),
    MethodEntry::public("getSeverity", NO_PARAMS, get_severity).final_(),
];

/// Each class with its parent, parents first.
const DERIVED: &[(&str, &str)] = &[
    ("TypeError", "Error"),
    ("CompileError", "Error"),
    ("ParseError", "CompileError"),
    ("ValueError", "Error"),
    ("ArithmeticError", "Error"),
    ("DivisionByZeroError", "ArithmeticError"),
    ("ArgumentCountError", "TypeError"),
    ("AssertionError", "Error"),
    ("UnhandledMatchError", "Error"),
    ("RequestParseBodyException", "Exception"),
    ("RuntimeException", "Exception"),
    ("LogicException", "Exception"),
    ("BadFunctionCallException", "LogicException"),
    ("BadMethodCallException", "BadFunctionCallException"),
    ("DomainException", "LogicException"),
    ("InvalidArgumentException", "LogicException"),
    ("LengthException", "LogicException"),
    ("OutOfRangeException", "LogicException"),
    ("OutOfBoundsException", "RuntimeException"),
    ("OverflowException", "RuntimeException"),
    ("RangeException", "RuntimeException"),
    ("UnderflowException", "RuntimeException"),
    ("UnexpectedValueException", "RuntimeException"),
    ("JsonException", "Exception"),
];

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        methods: STRINGABLE_METHODS,
        ..ClassEntry::interface("Stringable")
    });
    registry.class(ClassEntry {
        interfaces: &["Stringable"],
        methods: THROWABLE_METHODS,
        ..ClassEntry::interface("Throwable")
    });
    for root in ROOTS {
        registry.class(ClassEntry {
            interfaces: &["Stringable", "Throwable"],
            properties: PROPERTIES,
            methods: METHODS,
            ..ClassEntry::class(root)
        });
    }
    registry.class(ClassEntry {
        parent: Some("Exception"),
        properties: SEVERITY,
        methods: ERROR_EXCEPTION_METHODS,
        ..ClassEntry::class("ErrorException")
    });
    for &(name, parent) in DERIVED {
        registry.class(ClassEntry {
            kind: ClassKind::Class,
            parent: Some(parent),
            ..ClassEntry::class(name)
        });
    }
}

/// PHP checks the historical untyped fields after deserialization.
fn wakeup(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    if let Some(object) = this {
        let message = Object::protected_key("message");
        if object.get(&message).is_some_and(|value| {
            !matches!(
                value,
                Value::InternedStr(_) | Value::String(_) | Value::Null
            )
        }) {
            object.remove(&message);
        }
        let code = field_key(object, "code");
        if object
            .get(&code)
            .is_some_and(|value| !matches!(value, Value::Int(_) | Value::Null))
        {
            object.remove(&code);
        }
    }
    Ok(Value::Null)
}

fn is_error(object: &Object) -> bool {
    object.class.is_instance_of("Error")
}

/// The key of a field that a subclass may have declared anew as public.
fn field_key(object: &Object, name: &str) -> ArrayKey {
    let public = ArrayKey::str(name);
    if object.has(&public) {
        public
    } else {
        Object::protected_key(name)
    }
}

/// A property that every exception has, by its slot in [`PROPERTIES`].
#[derive(Clone, Copy)]
enum Field {
    Message = 0,
    Code = 2,
    File = 3,
    Line = 4,
    Trace = 5,
    Previous = 6,
}

/// The keys of each [`Field`]: one for a protected property, one per root
/// for a private one.
struct FieldKeys([[ArrayKey; 2]; PROPERTIES.len()]);

thread_local! {
    static FIELD_KEYS: FieldKeys = FieldKeys(std::array::from_fn(|slot| {
        let property = &PROPERTIES[slot];
        ROOTS.map(|root| match property.visibility {
            Visibility::Private => Object::private_key(root, property.name),
            _ => Object::protected_key(property.name),
        })
    }));
}

impl Field {
    /// The slot in which `properties` keeps the field. `None` for an object
    /// whose class declares it anew as public.
    #[inline]
    fn slot(self, properties: &Properties) -> Option<usize> {
        let slot = self as usize;
        let declared = properties.layout()?.keys().get(slot)?;
        FIELD_KEYS.with(|keys| keys.0[slot].contains(declared).then_some(slot))
    }

    #[inline]
    fn read(self, object: &Object) -> Option<Value> {
        object.with_properties(|properties| {
            properties
                .slot(self.slot(properties)?)
                .filter(|value| !value.is_reference())
                .cloned()
        })?
    }
}

/// [`construct`] for arguments of the declared types and an object that
/// keeps its fields where [`PROPERTIES`] has them.
fn construct_direct(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let argument = |index: usize| arguments.get(index).and_then(Option::as_ref);
    let previous = argument(2).filter(|previous| !previous.is_null());
    if let Some(Value::Object(previous)) = previous
        && !previous.class.is_instance_of("Throwable")
    {
        return None;
    }
    let fields = [
        (Field::Message, argument(0)),
        (Field::Code, argument(1).filter(|code| is_code(code))),
        (Field::Previous, previous),
    ];
    object.update(|properties| {
        let mut slots = [None; 3];
        for (slot, (field, value)) in slots.iter_mut().zip(fields) {
            if value.is_none() {
                continue;
            }
            let place = field.slot(properties)?;
            // What it replaces is dropped here, so it must own nothing.
            let old = properties.slot(place)?;
            if !(old.is_null() || matches!(old, Value::Int(_)) || old.as_str_bytes().is_some()) {
                return None;
            }
            *slot = Some(place);
        }
        for (slot, (_, value)) in slots.into_iter().zip(fields) {
            if let (Some(slot), Some(value)) = (slot, value) {
                properties.set_slot(slot, value.clone());
            }
        }
        Some(Value::Null)
    })?
}

/// Reads a field that is not private.
fn field(this: Option<&Shared<Object>>, name: &str) -> Value {
    this.and_then(|object| object.get(&field_key(object, name)))
        .unwrap_or(Value::Null)
}

/// Reads such a field for its getter: PHP reports one that was unset, and
/// throws for a typed one.
fn read_field(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    name: &str,
) -> NativeResult {
    let Some(object) = this else {
        return Ok(Value::Null);
    };
    if let Some(value) = object.get(&field_key(object, name)) {
        return Ok(value.deref().clone());
    }
    if matches!(name, "file" | "line") {
        let class = if is_error(object) {
            "Error"
        } else {
            "Exception"
        };
        return Err(NativeError::error(format!(
            "Typed property {class}::${name} must not be accessed before initialization"
        )));
    }
    context.warning(format!(
        "Undefined property: {}::${name}",
        object.class.display_name()
    ));
    Ok(Value::Null)
}

/// Reads a private property, stored under the key of the class that
/// declares it.
fn private(this: Option<&Shared<Object>>, name: &str) -> Value {
    let Some(object) = this else {
        return Value::Null;
    };
    ROOTS
        .iter()
        .find_map(|root| object.get(&Object::private_key(root, name)))
        .unwrap_or(Value::Null)
}

fn set_private(object: &Object, name: &str, value: Value) {
    let key = ROOTS
        .iter()
        .map(|root| Object::private_key(root, name))
        .find(|key| object.has(key))
        .unwrap_or_else(|| Object::private_key(ROOTS[0], name));
    object.set(key, value);
}

/// Whether a constructor stores this argument for `$code`. PHP leaves out 0,
/// also when the caller passed it.
///
/// ```php
/// class NotFound extends Exception { protected $code = 404; }
/// (new NotFound('gone', 0))->getCode(); // 404
/// ```
fn is_code(argument: &Value) -> bool {
    !matches!(argument, Value::Int(0))
}

/// Only what the caller passed is stored: a subclass may have declared its
/// own default for `$message` or `$code`.
fn construct(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let Some(object) = this else {
        return Ok(Value::Null);
    };
    if let Some(message) = args::string(arguments, 0) {
        object.set(field_key(object, "message"), message.to_value());
    }
    if let Some(code) = args::int(arguments, 1).filter(|code| *code != 0) {
        object.set(field_key(object, "code"), Value::Int(code));
    }
    if let Some(previous) = args::object(arguments, 2) {
        set_private(object, "previous", Value::Object(previous.clone()));
    }
    Ok(Value::Null)
}

fn construct_error_exception(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let Some(object) = this else {
        return Ok(Value::Null);
    };
    let given = |index| {
        let value = args::value(arguments, index);
        (args::given(arguments, index) && !value.is_null()).then(|| value.clone())
    };
    let file = given(3);
    // A file without a line gets line 0, not the line of the `new`.
    let line = given(4).or_else(|| file.is_some().then_some(Value::Int(0)));
    let fields = [
        ("message", given(0)),
        ("code", given(1).filter(is_code)),
        ("severity", Some(given(2).unwrap_or(Value::Int(1)))),
        ("file", file),
        ("line", line),
    ];
    for (name, value) in fields {
        if let Some(value) = value {
            object.set(field_key(object, name), value);
        }
    }
    if let Some(previous) = args::object(arguments, 5) {
        set_private(object, "previous", Value::Object(previous.clone()));
    }
    Ok(Value::Null)
}

fn is_text(value: &Value) -> bool {
    value.as_str_bytes().is_some()
}

/// A field that a getter returns as text, whatever a subclass put there.
///
/// ```php
/// class Failure extends Exception { protected $message = ['a']; }
/// (new Failure)->getMessage(); // "Array", with a warning
/// ```
fn text_field(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    name: &str,
) -> NativeResult {
    let value = read_field(context, this, name)?;
    if is_text(&value) || value.is_object() {
        return Ok(value);
    }
    Ok(Value::from(to_php_string(&value, context.diagnostics())?))
}

/// The message of a subclass can be an object with a `__toString()`.
fn get_message(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let value = read_field(context, this.as_ref(), "message")?;
        if is_text(&value) {
            return Ok(value);
        }
        let name = match this.as_deref() {
            Some(object) if is_error(object) => "Error->getMessage",
            _ => "Exception->getMessage",
        };
        context.push_callback_frame(name, this, Vec::new());
        let text = context.stringify(&value).await;
        context.pop_callback_frame();
        Ok(Value::String(text?))
    })
}

/// PDO can store a SQLSTATE string: `$exception->getCode()` must preserve `"42P01"`.
fn get_code(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    read_field(context, this, "code")
}

fn get_file(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    text_field(context, this, "file")
}

fn get_line(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    read_field(context, this, "line")
}

fn get_severity(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    Ok(field(this, "severity"))
}

fn get_trace(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    Ok(private(this, "trace"))
}

fn get_previous(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    Ok(private(this, "previous"))
}

fn get_trace_as_string(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    Ok(Value::from(trace_as_string(&private(this, "trace"))))
}

/// The text PHP prints for an uncaught exception: this exception, preceded
/// by every earlier one in its `previous` chain, oldest first.
fn to_string(
    _context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _arguments: &[Value],
) -> NativeResult {
    let mut chain: Vec<Shared<Object>> = Vec::new();
    let mut current = this.cloned();
    while let Some(object) = current {
        // A cycle in the chain would otherwise never end.
        if chain.iter().any(|seen| Shared::ptr_eq(seen, &object)) {
            break;
        }
        current = match private(Some(&object), "previous") {
            Value::Object(previous) => Some(previous),
            _ => None,
        };
        chain.push(object);
    }

    let mut text: Vec<u8> = Vec::new();
    for (position, object) in chain.iter().rev().enumerate() {
        if position > 0 {
            text.extend_from_slice(b"\n\nNext ");
        }
        text.extend_from_slice(&describe(object));
    }
    // PHP keeps the text in the object, where `var_dump` shows it.
    if let Some(object) = this {
        set_private(object, "string", Value::from(text.clone()));
    }
    Ok(Value::from(text))
}

/// `Class: message in file:line`, then the stack trace. PHP leaves out the
/// colon when there is no message.
fn describe(object: &Shared<Object>) -> Vec<u8> {
    let this = Some(object);
    let mut text = object.class.name().as_bytes().to_vec();
    let message = display(&field(this, "message"));
    if !message.is_empty() {
        text.extend_from_slice(b": ");
        text.extend_from_slice(&message);
    }
    text.extend_from_slice(b" in ");
    text.extend_from_slice(&display(&field(this, "file")));
    text.push(b':');
    text.extend_from_slice(&display(&field(this, "line")));
    text.extend_from_slice(b"\nStack trace:\n");
    text.extend_from_slice(&trace_as_string(&private(this, "trace")));
    text
}

/// A scalar as text, without the warnings a real conversion could raise.
fn display(value: &Value) -> Vec<u8> {
    let mut silent = phera_extension_api::value::NoDiagnostics;
    to_php_string(value, &mut silent)
        .map(|text| text.as_bytes().to_vec())
        .unwrap_or_default()
}

/// One line per frame, `#0 file.php(12): name(arguments)`, then `{main}`.
fn trace_as_string(trace: &Value) -> Vec<u8> {
    let empty = Shared::new(PhpArray::new());
    let frames = match trace {
        Value::Array(frames) => frames,
        _ => &empty,
    };
    let mut text = Vec::new();
    for (number, frame) in frames.values().enumerate() {
        text.extend_from_slice(format!("#{number} ").as_bytes());
        if let Value::Array(frame) = &*frame.deref() {
            frame_line(&mut text, frame);
        }
        text.push(b'\n');
    }
    text.extend_from_slice(format!("#{} {{main}}", frames.len()).as_bytes());
    text
}

fn frame_line(text: &mut Vec<u8>, frame: &PhpArray) {
    let field = |name: &str| {
        frame
            .get(&ArrayKey::str(name))
            .map(|value| value.deref().clone())
    };
    match field("file") {
        Some(file) => {
            text.extend_from_slice(&display(&file));
            let line = field("line").unwrap_or(Value::Int(0));
            text.extend_from_slice(
                format!("({}): ", String::from_utf8_lossy(&display(&line))).as_bytes(),
            );
        }
        None => text.extend_from_slice(b"[internal function]: "),
    }
    // Both class names and closure names can contain an anonymous
    // declaration site. PHP prints these fields as NUL-terminated strings.
    for part in ["class", "type", "function"] {
        if let Some(value) = field(part) {
            if let Some(bytes) = value.as_str_bytes() {
                text.extend_from_slice(bytes.split(|&byte| byte == 0).next().unwrap_or_default());
            } else {
                text.extend_from_slice(&display(&value));
            }
        }
    }
    text.push(b'(');
    if let Some(Value::Array(arguments)) = field("args") {
        let rendered: Vec<Vec<u8>> = arguments.values().map(render_argument).collect();
        text.extend_from_slice(&rendered.join(&b", "[..]));
    }
    text.push(b')');
}

/// An argument as a trace shows it: short and without detail, so a trace
/// stays one line per frame and does not leak whole values.
fn render_argument(value: &Value) -> Vec<u8> {
    /// PHP cuts strings in a trace after this many bytes.
    const SHOWN: usize = 15;
    match &*value.deref() {
        Value::Null => b"NULL".to_vec(),
        Value::Boolean(flag) => flag.get().to_string().into_bytes(),
        Value::Int(int) => int.to_string().into_bytes(),
        Value::Double(float) => float_to_string_precision14(float.get()).into_bytes(),
        Value::InternedStr(_) | Value::String(_) => {
            let bytes = value.deref();
            let bytes = bytes.as_str_bytes().expect("checked string");
            let mut text = vec![b'\''];
            text.extend_from_slice(bytes.get(..SHOWN).unwrap_or(bytes));
            text.extend_from_slice(if bytes.len() > SHOWN { b"...'" } else { b"'" });
            text
        }
        Value::Array(_) => b"Array".to_vec(),
        Value::Object(object) => {
            format!("Object({})", class_display_name(object.class.name())).into_bytes()
        }
        Value::Resource(resource) => format!("Resource id #{}", resource.id).into_bytes(),
        Value::Reference(_) => b"NULL".to_vec(),
    }
}
