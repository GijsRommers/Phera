//! `json_encode` as a state that the VM steps (`CallbackLoop`).
//!
//! ```php
//! json_encode($rows);   // each row: public function jsonSerialize(): mixed
//! ```
//!
//! The encoder keeps its own stack of work, so it can stop at any object.
//! Here it hands `jsonSerialize()` to the VM, which enters it as an ordinary
//! frame and comes back with the result. The async handler
//! ([`super::json_encode`]) writes the same: both decide in
//! [`Encoder::open`] what an object becomes.

use phera_extension_api::value::Shared;
use phera_extension_api::{
    CallbackLoop, Context, LoopStep, NativeError, Object, PropertyPurpose, Value,
};

use super::object::{Opened, SERIALIZE};
use super::traversal::Work;
use super::{Encoder, EncodingView};
use crate::recursion::Serializing;

/// The object whose `jsonSerialize()` runs.
struct Waiting {
    object: Shared<Object>,
    level: usize,
    guard: Serializing,
}

struct Encoding {
    /// Gone once the call has its result.
    encoder: Option<Encoder>,
    waiting: Option<Waiting>,
}

/// The loop for a value that can hold objects, with options that need no
/// conversion. Anything else goes to the other encoders.
pub(crate) fn start(arguments: &[Value]) -> Option<Box<dyn CallbackLoop>> {
    let (value, options) = arguments.split_first()?;
    if !matches!(value, Value::Object(_) | Value::Array(_))
        || options.len() > 2
        || !options.iter().all(|option| matches!(option, Value::Int(_)))
    {
        return None;
    }
    let mut encoder = Encoder::new(arguments);
    encoder.work.push(Work::value(value.clone(), 0));
    encoder.arguments = arguments.to_vec();
    Some(Box::new(Encoding {
        encoder: Some(encoder),
        waiting: None,
    }))
}

impl Encoding {
    /// Writes up to the next object that needs PHP code, or to the end.
    fn run(&mut self, context: &mut dyn Context) -> LoopStep {
        while let Some((object, level)) = self.encoder.as_mut().and_then(Encoder::advance) {
            match self.open(context, object, level) {
                Ok(None) => {}
                Ok(Some(step)) => return step,
                Err(error) => {
                    self.abandon(context);
                    return LoopStep::Done(Err(error));
                }
            }
        }
        match self.encoder.take() {
            Some(encoder) => LoopStep::Done(encoder.finish(context)),
            None => LoopStep::Done(Ok(Value::Bool(false))),
        }
    }

    fn open(
        &mut self,
        context: &mut dyn Context,
        object: Shared<Object>,
        level: usize,
    ) -> Result<Option<LoopStep>, NativeError> {
        let Some(encoder) = &mut self.encoder else {
            return Ok(None);
        };
        match encoder.open(context, &object, level)? {
            Opened::Written => Ok(None),
            Opened::Serialized(guard) => {
                self.waiting = Some(Waiting {
                    object: object.clone(),
                    level,
                    guard,
                });
                Ok(Some(LoopStep::CallMethod {
                    object,
                    method: SERIALIZE,
                }))
            }
            Opened::Properties => self.properties(context, object, level),
        }
    }

    /// Opens an object that is written as its properties. Hooks and an
    /// initializer end the loop.
    fn properties(
        &mut self,
        context: &mut dyn Context,
        object: Shared<Object>,
        level: usize,
    ) -> Result<Option<LoopStep>, NativeError> {
        let Some(mut encoder) = self.encoder.take() else {
            return Ok(None);
        };
        if !encoder.recurses(&object) {
            if context.property_view_runs_code(&object, PropertyPurpose::Json) {
                let view = EncodingView { object, level };
                return Ok(Some(LoopStep::View(encoder.view_request(view))));
            }
            match context.object_properties(&object, PropertyPurpose::Json) {
                Ok(properties) => encoder.object_entries(object, level, Shared::new(properties)),
                Err(error) => {
                    self.encoder = Some(encoder);
                    return Err(error);
                }
            }
        }
        self.encoder = Some(encoder);
        Ok(None)
    }
}

impl CallbackLoop for Encoding {
    fn callbacks(&self) -> &[Value] {
        &[]
    }

    fn start(&mut self, context: &mut dyn Context) -> LoopStep {
        self.run(context)
    }

    fn resume(&mut self, context: &mut dyn Context, returned: Value) -> LoopStep {
        if let Some(waiting) = self.waiting.take()
            && let Some(encoder) = &mut self.encoder
        {
            let Waiting {
                object,
                level,
                guard,
            } = waiting;
            if !encoder.open_serialized(&object, guard, returned, level) {
                match self.properties(context, object, level) {
                    Ok(None) => {}
                    Ok(Some(step)) => return step,
                    Err(error) => {
                        self.abandon(context);
                        return LoopStep::Done(Err(error));
                    }
                }
            }
        }
        self.run(context)
    }

    fn abandon(&mut self, context: &mut dyn Context) {
        if let Some(encoder) = self.encoder.take() {
            encoder.record_exception(context);
        }
        self.waiting = None;
    }
}
