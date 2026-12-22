//! Command plans contain owned wire bytes and the PHP reply shape, never PHP values.
mod collections;
mod geo;
mod server;
mod sort;
mod sorted;
mod streams;
mod strings;

use crate::connection::{exception, string};
use crate::options::{Options, Serializer};
use crate::reply::Shape;
use crate::resp::{
    WireArg, WireCmd, write_array_header, write_bulk, write_bulk_pair, write_cmd_incr,
    write_cmd_key, write_cmd_set,
};
use phera_extension_api::{Context, NativeError, Value};

pub struct Plan {
    pub command: WireCmd,
    pub shape: Shape,
    pub fields: Vec<Vec<u8>>,
}

pub struct Builder<'a> {
    pub command: WireCmd,
    pub shape: Shape,
    pub fields: Vec<Vec<u8>>,
    pub options: &'a Options,
}

impl<'a> Builder<'a> {
    pub fn new(verb: &str, args: &[Value], options: &'a Options) -> Self {
        let payload = args
            .iter()
            .filter_map(Value::as_str_bytes)
            .map(<[u8]>::len)
            .sum::<usize>();
        let command = WireCmd::with_capacity(payload + args.len() * 8, verb);
        Self {
            command,
            shape: Shape::Raw,
            fields: Vec::new(),
            options,
        }
    }

    fn finish(self) -> Plan {
        Plan {
            command: self.command,
            shape: self.shape,
            fields: self.fields,
        }
    }

    pub fn key(&mut self, value: &Value) {
        if let Some(bytes) = value.as_str_bytes() {
            self.key_bytes(bytes);
        } else {
            self.key_bytes(string(value).as_bytes());
        }
    }

    fn key_bytes(&mut self, bytes: &[u8]) {
        let prefix = &self.options.prefix;
        if prefix.is_empty() {
            self.command.arg_bytes(bytes);
        } else {
            self.command.arg_pair(prefix, bytes);
        }
    }

    pub fn arg(&mut self, value: &Value) {
        match value {
            Value::InternedStr(s) => {
                self.command.arg_bytes(s.as_bytes());
            }
            Value::String(s) => {
                self.command.arg_bytes(s.as_bytes());
            }
            Value::Int(i) => {
                self.command.arg(*i);
            }
            Value::Boolean(v) => {
                self.command.arg(i32::from(v.get()));
            }
            _ => {
                self.command.arg(string(value));
            }
        }
    }

    pub fn token(&mut self, value: impl WireArg) {
        self.command.arg(value);
    }

    pub async fn value(
        &mut self,
        context: &mut dyn Context,
        value: &Value,
    ) -> Result<(), NativeError> {
        let serializer = self.options.reply.serializer;
        if let (Serializer::None, Some(bytes)) = (serializer, value.as_str_bytes()) {
            self.command.arg_bytes(bytes);
        } else {
            self.command
                .arg(crate::options::serialize(context, serializer, value).await?);
        }
        Ok(())
    }

    pub fn keys(&mut self, args: &[Value]) {
        for value in args {
            if let Value::Array(values) = value {
                for (_, value) in values.iter() {
                    self.key(value);
                }
            } else {
                self.key(value);
            }
        }
    }

    pub fn args(&mut self, args: &[Value]) {
        for value in args {
            if let Value::Array(values) = value {
                for (_, value) in values.iter() {
                    self.arg(value);
                }
            } else {
                self.arg(value);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Family {
    Get,
    Set,
    Mget,
    Hgetall,
    Increment,
    Strings,
    Collections,
    Sorted,
    Streams,
    Geo,
    Server,
    Sort,
}

#[derive(Clone, Copy)]
pub struct Command {
    pub family: Family,
    pub name: &'static str,
    pub verb: &'static str,
}

impl Command {
    /// Returns the reply `Shape` if this command can be encoded directly into a
    /// target wire buffer (socket `write_buf` or pipeline `wire`) without
    /// allocating an intermediate `WireCmd` or `Plan`.
    #[inline]
    pub fn can_encode_direct(self, args: &[Value], options: &Options) -> Option<Shape> {
        match self.family {
            Family::Collections if self.name == "hget" && args.len() == 2 => {
                args[0].as_str_bytes()?;
                args[1].as_str_bytes()?;
                Some(Shape::Value)
            }
            Family::Collections if matches!(self.name, "lpop" | "rpop") && args.len() == 1 => {
                args[0].as_str_bytes().map(|_| Shape::Value)
            }
            Family::Get => args.first()?.as_str_bytes().map(|_| Shape::Value),
            Family::Hgetall => args.first()?.as_str_bytes().map(|_| Shape::Pairs),
            Family::Set
                if args.len() == 2 && matches!(options.reply.serializer, Serializer::None) =>
            {
                let _ = args[0].as_str_bytes()?;
                let _ = args[1].as_str_bytes()?;
                Some(Shape::Raw)
            }
            Family::Increment => args.first()?.as_str_bytes().map(|_| Shape::Raw),
            Family::Mget => match args {
                [Value::Array(_)] => Some(Shape::Values),
                _ => None,
            },
            _ => None,
        }
    }

    /// Encodes a command previously validated by `can_encode_direct` directly
    /// into `out` in RESP2 wire format.
    #[inline]
    pub fn encode_direct_into(self, args: &[Value], prefix: &[u8], out: &mut Vec<u8>) {
        match self.family {
            Family::Collections if self.name == "hget" => {
                write_array_header(out, 3);
                write_bulk(out, b"HGET");
                write_bulk_pair(out, prefix, args[0].as_str_bytes().unwrap_or_default());
                write_bulk(out, args[1].as_str_bytes().unwrap_or_default());
            }
            Family::Get | Family::Collections => {
                let key = args[0].as_str_bytes().unwrap_or_default();
                write_cmd_key(out, self.verb.as_bytes(), prefix, key);
            }
            Family::Hgetall => {
                let key = args[0].as_str_bytes().unwrap_or_default();
                write_cmd_key(out, b"HGETALL", prefix, key);
            }
            Family::Set => {
                let key = args[0].as_str_bytes().unwrap_or_default();
                let val = args[1].as_str_bytes().unwrap_or_default();
                write_cmd_set(out, prefix, key, val);
            }
            Family::Increment => {
                let key = args[0].as_str_bytes().unwrap_or_default();
                let by = crate::connection::number(args.get(1), 1.0) as i64;
                write_cmd_incr(out, self.verb.as_bytes(), prefix, key, by);
            }
            Family::Mget => {
                let Value::Array(keys) = &args[0] else {
                    unreachable!("validated by can_encode_direct")
                };
                write_array_header(out, (keys.len() + 1) as u32);
                write_bulk(out, b"MGET");
                for (_, value) in keys.iter() {
                    if let Some(bytes) = value.as_str_bytes() {
                        if prefix.is_empty() {
                            write_bulk(out, bytes);
                        } else {
                            write_bulk_pair(out, prefix, bytes);
                        }
                    } else {
                        let owned = string(value);
                        if prefix.is_empty() {
                            write_bulk(out, owned.as_bytes());
                        } else {
                            write_bulk_pair(out, prefix, owned.as_bytes());
                        }
                    }
                }
            }
            _ => unreachable!("only direct families reach encode_direct_into"),
        }
    }

    pub fn build_ready(self, args: &[Value], options: &Options) -> Option<Plan> {
        let mut builder = match self.family {
            Family::Set if matches!(options.reply.serializer, Serializer::None) => {
                let bytes = args[1].as_str_bytes()?;
                let mut builder = Builder::new(self.verb, args, options);
                builder.key(&args[0]);
                builder.command.arg_bytes(bytes);
                strings::set_options(&mut builder, args.get(2));
                return Some(builder.finish());
            }
            Family::Get | Family::Mget | Family::Hgetall | Family::Increment => {
                Builder::new(self.verb, args, options)
            }
            _ => return None,
        };
        match self.family {
            Family::Get => {
                builder.key(&args[0]);
                builder.shape = Shape::Value;
            }
            Family::Mget => {
                builder.keys(args);
                builder.shape = Shape::Values;
            }
            Family::Hgetall => {
                builder.key(&args[0]);
                builder.shape = Shape::Pairs;
            }
            Family::Increment => {
                builder.key(&args[0]);
                builder.token(crate::connection::number(args.get(1), 1.0) as i64);
            }
            _ => unreachable!("only ready command families build a plan here"),
        }
        Some(builder.finish())
    }

    pub async fn build(
        self,
        context: &mut dyn Context,
        args: &[Value],
        options: &Options,
    ) -> Result<Plan, NativeError> {
        let name = self.name;
        let verb = if name == "rawcommand" {
            string(&args[0])
        } else {
            String::new()
        };
        let mut builder = Builder::new(
            if verb.is_empty() { self.verb } else { &verb },
            args,
            options,
        );
        let found = match self.family {
            Family::Set | Family::Strings => {
                strings::build(name, context, args, &mut builder).await?
            }
            Family::Collections => collections::build(name, context, args, &mut builder).await?,
            Family::Sorted => sorted::build(name, context, args, &mut builder).await?,
            Family::Streams => streams::build(name, context, args, &mut builder).await?,
            Family::Geo => geo::build(name, args, &mut builder)?,
            Family::Server => server::build(name, args, &mut builder)?,
            Family::Sort => sort::build(name, args, &mut builder),
            _ => unreachable!("ready commands are built before starting the future"),
        };
        if !found {
            return Err(exception(format!("Redis::{name} is not implemented yet")));
        }
        Ok(builder.finish())
    }
}

pub fn array(value: Option<&Value>) -> Option<&phera_extension_api::PhpArray> {
    match value {
        Some(Value::Array(a)) => Some(a),
        _ => None,
    }
}

pub fn option<'a>(value: Option<&'a Value>, name: &str) -> Option<&'a Value> {
    array(value)?.iter().find_map(|(key, value)| {
        key.as_str_bytes()
            .filter(|bytes| bytes.eq_ignore_ascii_case(name.as_bytes()))
            .map(|_| value)
    })
}

pub fn flags(builder: &mut Builder<'_>, value: Option<&Value>) {
    if let Some(options) = array(value) {
        for (key, value) in options.iter() {
            match key {
                phera_extension_api::ArrayKey::Int(_) => {
                    builder.token(string(value).to_uppercase())
                }
                phera_extension_api::ArrayKey::Interned(key) => {
                    builder.token(key.to_string_lossy().to_uppercase());
                    if let Value::Array(items) = value {
                        for (_, item) in items.iter() {
                            builder.arg(item);
                        }
                    } else {
                        builder.arg(value);
                    }
                }
                phera_extension_api::ArrayKey::String(key) => {
                    builder.token(key.to_string_lossy().to_uppercase());
                    if let Value::Array(items) = value {
                        for (_, item) in items.iter() {
                            builder.arg(item);
                        }
                    } else {
                        builder.arg(value);
                    }
                }
            }
        }
    }
}
