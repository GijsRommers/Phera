//! PHP form encoding, e.g. `http_build_query(['a' => [true]])` is `a%5B0%5D=1`.

use foldhash::HashSet;
use phera_extension_api::value::{Shared, push_integer};
use smallvec::SmallVec;

use phera_extension_api::{
    ArrayKey, ConstantValue, FunctionEntry, NativeEnv, NativeResult, Param, ParamType, PhpArray,
    Value, args, value::to_php_string,
};

use crate::strings::url::{Encoding, encode_into};

pub(super) const ENTRY: FunctionEntry = FunctionEntry::lean(
    "http_build_query",
    &[
        Param::new("data", ParamType::ObjectOrArray),
        Param::new("numeric_prefix", ParamType::String).with_default(ConstantValue::String("")),
        Param::new("arg_separator", ParamType::String)
            .nullable()
            .optional(),
        Param::new("encoding_type", ParamType::Int).optional(),
    ],
    build,
);

/// The frames own their arrays so that traversal never borrows through PHP references.
struct Frame {
    entries: Shared<PhpArray>,
    next: Option<usize>,
    parent_key_length: usize,
    identity: Identity,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Identity {
    Array(*const PhpArray),
    Object(*const phera_extension_api::value::Object),
}

impl Frame {
    fn new(value: &Value, parent_key_length: usize) -> Option<Self> {
        let (entries, identity) = match value {
            Value::Array(array) => (array.clone(), Identity::Array(Shared::as_ptr(array))),
            Value::Object(object) => (
                Shared::new(object.to_array()),
                Identity::Object(Shared::as_ptr(object)),
            ),
            _ => return None,
        };
        Some(Self {
            next: entries.first_position(),
            entries,
            parent_key_length,
            identity,
        })
    }
}

/// The stack already contains the identities on a short path. Build an
/// index only when the path spills, to keep deep inputs linear as well.
#[derive(Default)]
struct Path {
    frames: SmallVec<[Frame; 4]>,
    active: Option<HashSet<Identity>>,
}

impl Path {
    fn push(&mut self, child: Frame) -> bool {
        if self.frames.len() == self.frames.inline_size() && self.active.is_none() {
            self.active = Some(self.frames.iter().map(|frame| frame.identity).collect());
        }
        let fresh = match &mut self.active {
            Some(active) => active.insert(child.identity),
            None => !self
                .frames
                .iter()
                .any(|frame| frame.identity == child.identity),
        };
        if fresh {
            self.frames.push(child);
        }
        fresh
    }
}

fn push_key(out: &mut Vec<u8>, key: &ArrayKey, prefix: &[u8], nested: bool, encoding: Encoding) {
    if nested {
        out.extend_from_slice(b"%5B");
    }
    match key {
        ArrayKey::Int(index) => {
            if !nested {
                out.extend_from_slice(prefix);
            }
            push_integer(out, *index);
        }
        ArrayKey::Interned(name) => encode_into(out, name.as_bytes(), encoding),
        ArrayKey::String(name) => encode_into(out, name.as_bytes(), encoding),
    }
    if nested {
        out.extend_from_slice(b"%5D");
    }
}

fn build(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let Some(root) = Frame::new(&args::value(arguments, 0).deref(), 0) else {
        return Ok(Value::from(""));
    };
    let numeric_prefix = args::bytes(arguments, 1);
    let configured;
    let separator = if let Some(separator) = args::string(arguments, 2) {
        separator.as_bytes()
    } else {
        configured = context.ini_get(b"arg_separator.output");
        configured
            .as_ref()
            .map_or(b"&".as_slice(), |s| s.as_bytes())
    };
    let encoding = if args::int(arguments, 3).unwrap_or(1) as i32 == 2 {
        Encoding::Raw
    } else {
        Encoding::Form
    };

    // Estimate a short key/value pair per field, bounded because some
    // inputs consist entirely of skipped or nested entries.
    let mut query = Vec::with_capacity(root.entries.len().min(64) * 16);
    let mut path = Path::default();
    path.frames.push(root);
    let mut prefix = Vec::new();
    while let Some((frame, parents)) = path.frames.split_last_mut() {
        let nested = !parents.is_empty();
        let Some(position) = frame.next else {
            if let Some(active) = &mut path.active {
                active.remove(&frame.identity);
            }
            prefix.truncate(frame.parent_key_length);
            path.frames.pop();
            continue;
        };
        frame.next = frame.entries.next_position(position);
        let Some((key, value)) = frame.entries.entry_at(position) else {
            continue;
        };
        let is_object = matches!(frame.identity, Identity::Object(_));
        if is_object
            && key
                .as_str_bytes()
                .is_some_and(|name| name.starts_with(b"\0"))
        {
            continue;
        }
        let value = value.try_deref()?;
        if matches!(&*value, Value::Null | Value::Resource(_)) {
            continue;
        }

        let numeric = if is_object { &[] } else { numeric_prefix };
        // Only containers need a reusable prefix. Write a scalar's key
        // straight into the result, even if its parent has an empty name.
        if let Some(child) = Frame::new(&value, prefix.len()) {
            drop(value);
            if path.push(child) {
                push_key(&mut prefix, &key, numeric, nested, encoding);
            }
            continue;
        }
        if !query.is_empty() {
            query.extend_from_slice(separator);
        }
        query.extend_from_slice(&prefix);
        push_key(&mut query, &key, numeric, nested, encoding);
        query.push(b'=');
        match &*value {
            Value::Boolean(boolean) => query.push(if boolean.get() { b'1' } else { b'0' }),
            Value::Int(number) => push_integer(&mut query, *number),
            Value::InternedStr(s) => encode_into(&mut query, s.as_bytes(), encoding),
            Value::String(s) => encode_into(&mut query, s.as_bytes(), encoding),
            other => {
                let string = to_php_string(other, context.diagnostics())?;
                encode_into(&mut query, string.as_bytes(), encoding);
            }
        }
    }
    Ok(Value::from(query))
}
