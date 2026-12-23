//! `ob_get_status(true)` reports active buffers from outermost to innermost.

use phera_extension_api::{
    NativeEnv, NativeError, NativeResult, Param, ParamType, args, prepare_call,
};
use phera_value::{PhpArray, Value};

use crate::Vm;

use super::{Buffer, DEFAULT_NAME, Operation, STDFLAGS};

#[derive(Clone, Copy)]
pub(crate) enum OutputFunction {
    Start,
    Contents,
    GetClean,
    GetFlush,
    Length,
    Level,
    Status,
    ListHandlers,
    Clean,
    FlushBuffer,
    EndClean,
    EndFlush,
    ImplicitFlush,
    Flush,
}

impl OutputFunction {
    pub(crate) const ALL: &[Self] = &[
        Self::Start,
        Self::Contents,
        Self::GetClean,
        Self::GetFlush,
        Self::Length,
        Self::Level,
        Self::Status,
        Self::ListHandlers,
        Self::Clean,
        Self::FlushBuffer,
        Self::EndClean,
        Self::EndFlush,
        Self::ImplicitFlush,
        Self::Flush,
    ];

    pub(crate) fn resolve(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|function| function.name() == name)
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Start => "ob_start",
            Self::Contents => "ob_get_contents",
            Self::GetClean => "ob_get_clean",
            Self::GetFlush => "ob_get_flush",
            Self::Length => "ob_get_length",
            Self::Level => "ob_get_level",
            Self::Status => "ob_get_status",
            Self::ListHandlers => "ob_list_handlers",
            Self::Clean => "ob_clean",
            Self::FlushBuffer => "ob_flush",
            Self::EndClean => "ob_end_clean",
            Self::EndFlush => "ob_end_flush",
            Self::ImplicitFlush => "ob_implicit_flush",
            Self::Flush => "flush",
        }
    }

    pub(crate) const fn parameters(self) -> &'static [Param] {
        const START: &[Param] = &[
            Param::new("callback", ParamType::Mixed)
                .nullable()
                .optional(),
            Param::new("chunk_size", ParamType::Int).optional(),
            Param::new("flags", ParamType::Int).optional(),
        ];
        const STATUS: &[Param] = &[Param::new("full_status", ParamType::Bool).optional()];
        const IMPLICIT: &[Param] = &[Param::new("enable", ParamType::Bool).optional()];

        match self {
            Self::Start => START,
            Self::Status => STATUS,
            Self::ImplicitFlush => IMPLICIT,
            _ => &[],
        }
    }

    /// What the function does to the innermost buffer, if anything.
    fn operation(self) -> Option<Operation> {
        Some(match self {
            Self::GetClean => Operation::GetClean,
            Self::GetFlush => Operation::GetFlush,
            Self::Clean => Operation::Clean,
            Self::FlushBuffer => Operation::Flush,
            Self::EndClean => Operation::EndClean,
            Self::EndFlush => Operation::EndFlush,
            _ => return None,
        })
    }
}

impl Vm {
    pub(crate) async fn output_function(
        &mut self,
        function: OutputFunction,
        mut arguments: Vec<Value>,
    ) -> NativeResult {
        prepare_call(function.name(), function.parameters(), &mut arguments, self)?;
        let operation = match function {
            OutputFunction::Start => return self.start_buffer(&arguments).await,
            OutputFunction::Flush => {
                self.flush_transport().await?;
                return Ok(Value::Null);
            }
            _ => match function.operation() {
                Some(operation) => operation,
                None => return self.output_answer(function, &arguments),
            },
        };
        self.change_buffer(function, operation).await
    }

    /// Whether the call starts or empties a buffer without a handler, or
    /// only reads the buffers' state.
    pub(crate) fn output_runs_at_once(
        &self,
        function: OutputFunction,
        callback: Option<&Value>,
        size: Option<&Value>,
    ) -> bool {
        match function {
            // A handler hears of `ob_start(null, null)` before the buffer
            // starts, so that call waits for it.
            OutputFunction::Start => {
                self.output_writer.buffers.running.is_none()
                    && matches!(callback, None | Some(Value::Null))
                    && (size.is_none() || self.error_handlers.error.is_none())
            }
            OutputFunction::Flush => false,
            _ => function
                .operation()
                .is_none_or(|operation| callback.is_none() && self.discards_at_once(operation)),
        }
    }

    pub(crate) fn output_at_once(
        &mut self,
        function: OutputFunction,
        mut arguments: Vec<Value>,
    ) -> NativeResult {
        prepare_call(function.name(), function.parameters(), &mut arguments, self)?;
        if matches!(function, OutputFunction::Start) {
            return Ok(self.push_buffer(DEFAULT_NAME.to_string(), None, &arguments));
        }
        match function.operation() {
            Some(operation) => self.discard_at_once(operation),
            None => self.output_answer(function, &arguments),
        }
    }

    /// The functions that only read or set the state of the buffers.
    fn output_answer(&mut self, function: OutputFunction, arguments: &[Value]) -> NativeResult {
        let stack = &self.output_writer.buffers.stack;
        Ok(match function {
            OutputFunction::Contents => stack.last().map_or(Value::Bool(false), |buffer| {
                Value::from(buffer.bytes.as_slice())
            }),
            OutputFunction::Length => stack.last().map_or(Value::Bool(false), |buffer| {
                Value::Int(buffer.bytes.len() as i64)
            }),
            OutputFunction::Level => Value::Int(stack.len() as i64),
            OutputFunction::Status => {
                if !args::bool(arguments, 0).unwrap_or(false)
                    && let Some(buffer) = stack.last()
                {
                    return Ok(buffer.status(stack.len() - 1));
                }
                let mut statuses = PhpArray::new();
                for (level, buffer) in stack.iter().enumerate() {
                    statuses.push(buffer.status(level))?;
                }
                Value::from(statuses)
            }
            OutputFunction::ListHandlers => {
                let mut names = PhpArray::new();
                for buffer in stack {
                    names.push(Value::from(buffer.name.as_str()))?;
                }
                Value::from(names)
            }
            OutputFunction::ImplicitFlush => {
                self.output_writer
                    .set_implicit_flush(args::bool(arguments, 0).unwrap_or(true));
                Value::Null
            }
            _ => return Err(internal_error!("output function")),
        })
    }

    async fn start_buffer(&mut self, arguments: &[Value]) -> NativeResult {
        self.check_output_handler("ob_start", arguments)?;
        let callable = args::value(arguments, 0);
        let (name, callback) = if callable.is_null() {
            (DEFAULT_NAME.to_string(), None)
        } else {
            self.autoload_callable(callable).await?;
            match self.resolve_native_callback("ob_start", 1, "callback", callable) {
                Ok(callee) => (handler_name(callable, &callee.name), Some(callee)),
                Err(NativeError::Throw { message, .. }) => {
                    let detail = message
                        .split_once("valid callback, ")
                        .map_or(message.as_str(), |(_, detail)| detail);
                    self.warn(format!("ob_start(): {detail}"));
                    self.notice("ob_start(): Failed to create buffer".into());
                    return Ok(Value::Bool(false));
                }
                Err(error) => return Err(error),
            }
        };
        // What the check reported is not for the new buffer.
        if !self.error_handlers.pending.is_empty() {
            self.drain_error_handlers().await?;
        }
        Ok(self.push_buffer(name, callback, arguments))
    }

    fn push_buffer(
        &mut self,
        name: String,
        callback: Option<crate::calls::call_state::Callee>,
        arguments: &[Value],
    ) -> Value {
        let chunk = args::int(arguments, 1).unwrap_or(0).max(0) as usize;
        let flags = args::int(arguments, 2).unwrap_or(STDFLAGS);
        self.output_writer
            .buffers
            .stack
            .push(Buffer::new(name, callback, chunk, flags));
        Value::Bool(true)
    }
}

fn handler_name(value: &Value, resolved: &str) -> String {
    match &*value.deref() {
        Value::InternedStr(name) => name.to_string_lossy(),
        Value::String(name) => name.to_string_lossy(),
        Value::Object(object) if object.class.name() != "Closure" => {
            format!("{}::__invoke", object.class.name())
        }
        _ => resolved.to_owned(),
    }
}
