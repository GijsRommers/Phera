use phera_extension_api::value::{NoDiagnostics, PropertyScope, split_property_key, to_php_string};
use phera_extension_api::{
    ArrayKey, Context, FunctionEntry, LocalFuture, MethodEnv, NativeResult, Param, ParamType,
    Registry, Value, args, write_after_diagnostics,
};

use super::{Container, Place, Style, spaces, walk};

pub(crate) fn register(registry: &mut Registry) {
    const PARAMS: &[Param] = &[
        Param::new("value", ParamType::Mixed),
        Param::new("return", ParamType::Bool).optional(),
    ];
    registry.function(FunctionEntry::asynchronous("print_r", PARAMS, print_r));
    registry.register_quiet("print_r", quiet);
}

/// Arrays inside each other that [`quiet`] prints before it leaves the value
/// to the walker, which keeps its own stack.
const PLAIN_DEPTH: usize = 32;

/// `print_r($value, true)` of scalars and arrays of them, which needs
/// nothing from the request.
fn quiet(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [Some(value), Some(Value::Boolean(returned))] = slots else {
        return None;
    };
    if !returned.get() {
        return None;
    }
    let mut out = Vec::new();
    print_plain(&mut out, value, 0)?;
    Some(Value::from(out))
}

/// Prints what the walker prints for this value; `None` for an object, a
/// reference or a value nested too deep.
fn print_plain(out: &mut Vec<u8>, value: &Value, depth: usize) -> Option<()> {
    let array = match value {
        Value::Array(array) if depth < PLAIN_DEPTH => array,
        Value::Array(_) | Value::Object(_) | Value::Reference(_) => return None,
        scalar => {
            print_scalar(out, scalar);
            return Some(());
        }
    };
    out.extend_from_slice(b"Array\n");
    open_entries(out, depth);
    for (key, item) in array.iter() {
        spaces(out, 8 * (depth + 1) - 4);
        out.push(b'[');
        match &key {
            ArrayKey::Int(number) => push_int(out, *number),
            key => out.extend_from_slice(key.as_str_bytes()?),
        }
        out.extend_from_slice(b"] => ");
        print_plain(out, item, depth + 1)?;
        out.push(b'\n');
    }
    close_entries(out, depth);
    Some(())
}

/// Scalars print as their string form, without the warnings a real
/// conversion would raise.
fn print_scalar(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Int(number) => push_int(out, *number),
        Value::String(_) | Value::InternedStr(_) => {
            out.extend_from_slice(value.as_str_bytes().unwrap_or_default());
        }
        _ => {
            if let Ok(text) = to_php_string(value, &mut NoDiagnostics) {
                out.extend_from_slice(text.as_bytes());
            }
        }
    }
}

fn push_int(out: &mut Vec<u8>, number: i64) {
    use std::io::Write;
    // Writing to a Vec cannot fail.
    let _ = write!(out, "{number}");
}

fn open_entries(out: &mut Vec<u8>, depth: usize) {
    spaces(out, 8 * depth);
    out.extend_from_slice(b"(\n");
}

fn close_entries(out: &mut Vec<u8>, depth: usize) {
    spaces(out, 8 * depth);
    out.extend_from_slice(b")\n");
}

fn print_r(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(render(context, arguments))
}

async fn render(context: &mut dyn Context, arguments: Vec<Value>) -> NativeResult {
    let arguments = &arguments;
    let mut out = Vec::new();
    walk(
        &mut PrintR(arguments),
        &mut out,
        args::value(arguments, 0),
        context,
    )
    .await?;
    if args::bool(arguments, 1).unwrap_or(false) {
        Ok(Value::from(out))
    } else {
        write_after_diagnostics(context, &out).await?;
        Ok(Value::Bool(true))
    }
}

struct PrintR<'a>(&'a [Value]);

impl PrintR<'_> {
    fn head(container: &Container) -> String {
        match container {
            Container::Array(_) => "Array\n".to_string(),
            Container::Object(object) if object.class.is_enum() => {
                let backing = match object.get(&ArrayKey::str("value")) {
                    Some(Value::InternedStr(_) | Value::String(_)) => ":string",
                    Some(Value::Int(_)) => ":int",
                    _ => "",
                };
                format!("{} Enum{backing}\n", object.class.name())
            }
            Container::Object(object) => format!(
                "{} Object\n",
                phera_extension_api::value::class_display_name(object.class.name())
            ),
        }
    }
}

impl Style for PrintR<'_> {
    fn call_site(&self) -> (&'static str, &[Value]) {
        ("print_r", self.0)
    }

    fn scalar(
        &mut self,
        out: &mut Vec<u8>,
        value: &Value,
        _place: Place,
        _context: &mut dyn Context,
    ) {
        print_scalar(out, value);
    }

    fn open(&mut self, out: &mut Vec<u8>, container: &Container, _len: usize, place: Place) {
        out.extend_from_slice(Self::head(container).as_bytes());
        open_entries(out, place.depth);
    }

    fn key(&mut self, out: &mut Vec<u8>, key: &ArrayKey, container: &Container, depth: usize) {
        spaces(out, 8 * depth - 4);
        out.push(b'[');
        match (key, container) {
            (ArrayKey::Int(int), _) => push_int(out, *int),
            (ArrayKey::Interned(_) | ArrayKey::String(_), Container::Array(_)) => {
                out.extend_from_slice(key.as_str_bytes().expect("checked string key"));
            }
            // A property shows who may see it: [name:protected] or
            // [name:Class:private].
            (ArrayKey::Interned(_) | ArrayKey::String(_), Container::Object(_)) => {
                let (name, scope) =
                    split_property_key(key.as_str_bytes().expect("checked string key"));
                out.extend_from_slice(name);
                match scope {
                    PropertyScope::Public => {}
                    PropertyScope::Protected => out.extend_from_slice(b":protected"),
                    PropertyScope::Private(class) => {
                        out.push(b':');
                        out.extend_from_slice(
                            class.split(|byte| *byte == 0).next().unwrap_or(class),
                        );
                        out.extend_from_slice(b":private");
                    }
                }
            }
        }
        out.extend_from_slice(b"] => ");
    }

    fn after_entry(&mut self, out: &mut Vec<u8>) {
        out.push(b'\n');
    }

    fn close(&mut self, out: &mut Vec<u8>, _container: &Container, depth: usize) {
        close_entries(out, depth);
    }

    fn recursion(
        &mut self,
        out: &mut Vec<u8>,
        container: &Container,
        _place: Place,
        _context: &mut dyn Context,
    ) {
        out.extend_from_slice(Self::head(container).as_bytes());
        out.extend_from_slice(b" *RECURSION*");
    }
}
