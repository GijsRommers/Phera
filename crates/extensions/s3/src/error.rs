use phera_extension_api::{
    ArrayKey, ClassEntry, Context, MethodEntry, NativeError, NativeResult, Object, PropertyEntry,
    PropertyType, Registry, Value, Visibility, value::Shared,
};

const CLASS: &str = "Phera\\S3\\S3Exception";

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub struct Error {
    pub status: u16,
    pub code: String,
    pub message: String,
    pub id: String,
}

impl Error {
    pub fn new(code: &str, message: impl ToString) -> Self {
        Self {
            status: 0,
            code: code.into(),
            message: message.to_string(),
            id: String::new(),
        }
    }
    pub fn invalid(message: impl ToString) -> Self {
        Self::new("InvalidArgument", message)
    }
    pub fn transport(message: impl ToString) -> Self {
        Self::new("TransportError", message)
    }
    pub fn retryable(&self) -> bool {
        self.status == 429
            || (500..600).contains(&self.status)
            || (self.status == 0 && matches!(self.code.as_str(), "TransportError" | "Timeout"))
    }
    pub fn exception(self) -> NativeError {
        NativeError::throw(CLASS, self.message)
            .with_code(i64::from(self.status))
            .with_property("errorCode", Value::from(self.code))
            .with_property("requestId", Value::from(self.id))
    }
}
impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::new("FileError", error)
    }
}
impl From<http::header::InvalidHeaderValue> for Error {
    fn from(_: http::header::InvalidHeaderValue) -> Self {
        Self::invalid("Invalid header value")
    }
}

pub fn register(registry: &mut Registry) {
    const PROPS: &[PropertyEntry] = &[
        PropertyEntry::typed("errorCode", PropertyType::String, Visibility::Public).readonly(),
        PropertyEntry::typed("requestId", PropertyType::String, Visibility::Public).readonly(),
    ];
    const METHODS: &[MethodEntry] = &[
        MethodEntry::public("getStatusCode", &[], status).returning("int"),
        MethodEntry::public("getErrorCode", &[], code).returning("string"),
        MethodEntry::public("getRequestId", &[], id).returning("string"),
    ];
    registry.class(ClassEntry {
        parent: Some("RuntimeException"),
        properties: PROPS,
        methods: METHODS,
        ..ClassEntry::class(CLASS)
    });
}

fn status(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(this
        .and_then(|o| o.get(&Object::protected_key("code")))
        .unwrap_or(Value::Int(0)))
}
fn code(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(this
        .and_then(|o| o.get(&ArrayKey::str("errorCode")))
        .unwrap_or_else(|| Value::from("")))
}
fn id(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(this
        .and_then(|o| o.get(&ArrayKey::str("requestId")))
        .unwrap_or_else(|| Value::from("")))
}
