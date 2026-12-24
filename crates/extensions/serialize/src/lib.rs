//! PHP's native value format, e.g. `serialize([true]) === 'a:1:{i:0;b:1;}'`.

mod decode;
mod encode;
mod incomplete;
pub mod wire;

pub use decode::sequence::{Decoded, decode_entries, decode_value};
pub use decode::try_unserialize;
pub use encode::encode_value;
pub use encode::sequence::SequenceEncoder;

use phera_extension_api::{ClassEntry, Extension, MethodEntry, Param, ParamType, Registry};

pub struct Serialize;

const SERIALIZE_PARAMS: &[Param] = &[Param::new("value", ParamType::Mixed)];
const UNSERIALIZE_PARAMS: &[Param] = &[
    Param::new("data", ParamType::String),
    Param::new("options", ParamType::Array).optional(),
];
const SERIALIZABLE: ClassEntry = ClassEntry {
    methods: &[
        MethodEntry::required("serialize", &[]),
        MethodEntry::required("unserialize", &[Param::new("data", ParamType::String)]),
    ],
    ..ClassEntry::interface("Serializable")
};

impl Extension for Serialize {
    fn name(&self) -> &'static str {
        "serialize"
    }

    fn php_module(&self) -> Option<&'static str> {
        None
    }

    fn register(&self, registry: &mut Registry) {
        // How a fork of a snapshot gets this extension's request state.
        registry.fork_state::<crate::encode::SerializationSlots>(phera_extension_api::fresh_state);
        registry.function_with_callback_frame(
            "serialize",
            SERIALIZE_PARAMS,
            |context, arguments| {
                Box::pin(async move { encode::serialize(context, &arguments).await })
            },
        );
        registry.function_with_callback_frame(
            "unserialize",
            UNSERIALIZE_PARAMS,
            |context, arguments| {
                Box::pin(async move { decode::unserialize(context, &arguments).await })
            },
        );
        registry.register_quiet("serialize", encode::quiet);
        registry.register_quiet("unserialize", decode::quiet);
        registry.class(SERIALIZABLE);
        registry.class(incomplete::CLASS);
    }
}
