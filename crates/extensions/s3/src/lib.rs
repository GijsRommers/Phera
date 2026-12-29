//! Native S3-compatible object storage for Phera.
#![forbid(unsafe_code)]

mod config;
mod connector;
mod error;
mod operations;
mod sign;
mod transport;
mod xml;

use http::Method;
use phera_extension_api::{
    ClassEntry, ClassHooks, ClassKind, ConstantValue, Context, Extension, MethodEntry, NativeClone,
    NativeError, NativeResult, Object, Param, ParamType, PhpArray, Registry, Value, args,
    value::{Fork, Shared},
};
use std::{any::Any, rc::Rc};

use config::{Config, Options, utf8};
use error::{Error, Result};
use operations::Operation;

pub struct S3;
pub const STUBS: &str = include_str!("../stubs.php");

impl Extension for S3 {
    fn name(&self) -> &'static str {
        "phera-s3"
    }
    fn php_module(&self) -> Option<&'static str> {
        None
    }

    fn register(&self, registry: &mut Registry) {
        error::register(registry);
        const OPTIONS: Param =
            Param::new("options", ParamType::Array).with_default(ConstantValue::EmptyArray);
        const KEY: Param = Param::new("key", ParamType::String);
        const OBJECT: &[Param] = &[KEY, OPTIONS];
        const FILE: &[Param] = &[KEY, Param::new("path", ParamType::String), OPTIONS];
        const PRESIGN: &[Param] = &[
            KEY,
            Param::new("expiresSeconds", ParamType::Int).with_default(ConstantValue::Int(900)),
            OPTIONS,
        ];
        const PUT: &[Param] = &[KEY, Param::new("body", ParamType::String), OPTIONS];
        const COPY: &[Param] = &[
            Param::new("sourceKey", ParamType::String),
            Param::new("destKey", ParamType::String),
            OPTIONS,
        ];
        const DELETE_MANY: &[Param] = &[Param::new("keys", ParamType::Array), OPTIONS];
        const LIST: &[Param] = &[
            Param::new("prefix", ParamType::String).with_default(ConstantValue::String("")),
            OPTIONS,
        ];

        macro_rules! operation {
            ($name:literal,$params:ident,$op:ident,$ret:literal) => {
                MethodEntry::public_async($name, $params, |ctx, this, args| {
                    Box::pin(async move {
                        let config = client(this.as_ref())?;
                        operations::invoke(ctx, &config, &args, Operation::$op)
                            .await
                            .map_err(Error::exception)
                    })
                })
                .returning($ret)
            };
        }
        const METHODS: &[MethodEntry] = &[
            MethodEntry::public(
                "__construct",
                &[Param::new("options", ParamType::Array)],
                construct,
            ),
            operation!("get", OBJECT, Get, "string"),
            operation!("getWithMetadata", OBJECT, GetWithMetadata, "array"),
            operation!("put", PUT, Put, "array"),
            operation!("putFile", FILE, PutFile, "array"),
            operation!("getToFile", FILE, GetToFile, "array"),
            operation!("head", OBJECT, Head, "?array"),
            operation!("exists", OBJECT, Exists, "bool"),
            operation!("delete", OBJECT, Delete, "void"),
            operation!("deleteMany", DELETE_MANY, DeleteMany, "array"),
            operation!("copy", COPY, Copy, "array"),
            operation!("list", LIST, List, "array"),
            MethodEntry::public("presignGet", PRESIGN, |_, this, args| {
                presign(this, args, Method::GET)
            })
            .returning("string"),
            MethodEntry::public("presignPut", PRESIGN, |_, this, args| {
                presign(this, args, Method::PUT)
            })
            .returning("string"),
        ];
        const HOOKS: ClassHooks = ClassHooks {
            clone: Some(NativeClone::Forbidden),
            fork: Some(fork_client),
            forbid_serialization: true,
            ..ClassHooks::EMPTY
        };
        registry.class(ClassEntry {
            kind: ClassKind::FinalClass,
            methods: METHODS,
            hooks: Some(&HOOKS),
            ..ClassEntry::class("Phera\\S3\\Client")
        });
    }
}

// Fork only the immutable configuration. Sockets and in-flight futures
// never enter the snapshot.
fn fork_client(
    _: &Object,
    state: &dyn Any,
    _: &mut Fork<'_>,
) -> std::result::Result<Box<dyn Any>, String> {
    let config = state
        .downcast_ref::<Rc<Config>>()
        .ok_or("S3 client is not initialized")?;
    Ok(Box::new(config.clone()))
}

fn client(this: Option<&Shared<Object>>) -> std::result::Result<Rc<Config>, NativeError> {
    this.and_then(|o| {
        o.native
            .borrow()
            .as_ref()?
            .downcast_ref::<Rc<Config>>()
            .cloned()
    })
    .ok_or_else(|| NativeError::error("Phera\\S3\\Client is not initialized"))
}

fn construct(
    ctx: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let options =
        args::array(arguments, 0).ok_or_else(|| NativeError::type_error("Expected S3 options"))?;
    let config = Config::new(ctx, Options(options)).map_err(Error::exception)?;
    if let Some(object) = this {
        *object.native.borrow_mut() = Some(Box::new(Rc::new(config)));
    }
    Ok(Value::Null)
}

fn presign(this: Option<&Shared<Object>>, arguments: &[Value], method: Method) -> NativeResult {
    let config = client(this)?;
    let ttl = args::int(arguments, 1).unwrap_or(900);
    if !(1..=604800).contains(&ttl) {
        return Err(NativeError::value_error(
            "expiresSeconds must be between 1 and 604800",
        ));
    }
    let empty = PhpArray::new();
    let options = Options(args::array(arguments, 2).map_or(&empty, |a| a));
    let sign_url = || -> Result<Value> {
        let key = utf8(args::bytes(arguments, 0))?;
        let mut req = sign::Request::new(method, config.url(&config.bucket(&options)?, Some(key))?);
        req.headers = options.headers(&[("contentType", "content-type")])?;
        if let Some(value) = options.text("responseContentDisposition")? {
            req.query.push(("response-content-disposition", value));
        }
        let (url, _) = req.sign(
            &config.credentials,
            &sign::now(),
            "UNSIGNED-PAYLOAD",
            Some(ttl),
        )?;
        Ok(Value::from(url.to_string()))
    };
    sign_url().map_err(Error::exception)
}
