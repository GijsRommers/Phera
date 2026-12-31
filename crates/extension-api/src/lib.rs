//! The contract between the runtime and native code.
//!
//! A native function sees PHP values (from `phera-value`) and a [`Context`],
//! never the VM's frames or bytecode, so the VM can change its internals
//! without breaking extensions.

mod arguments;
mod callback_loop;
mod class;
mod context;
mod error;
mod function;
pub mod native_parameters;
mod object_handlers;
mod registry;
mod request_references;
pub use request_references::register_cycle_fork;
pub mod serialization;
mod state;
pub mod testing;
pub mod traversal;
pub mod web_log;
mod working_directory;

pub use phera_bytecode::{BinaryOp as NativeBinaryOp, UnaryOp as NativeUnaryOp};
pub use phera_source::{CompileDiagnostic, CompileDiagnosticKind, CompileDiagnosticSite};
pub use phera_value as value;
pub use phera_value::ObjectCast as NativeCastKind;
pub use phera_value::{
    ArrayKey, Diagnostics, Double, Flag, InternedStr, Object, PhpArray, PhpString, RowShape,
    StrRef, Value,
};

pub use arguments::{
    args, argument_is_ready, prepare_arguments, prepare_call, prepare_single_argument,
    prepare_single_argument_with, separate_arrays,
};
pub use callback_loop::{CallbackLoop, CallbackLoopFn, LoopStep};
pub use class::{
    AsyncMethod, AttributeMethod, ClassEntry, ClassKind, DirectMethod, MethodEntry, MethodEnv,
    MethodPreparation, MethodReturn, NativeMethod, NativePropertyAccess, NativePropertyMutation,
    NativePropertyRead, NativeStringProperty, PrepareMethod, PropertyEntry, PropertyType,
    QuietMethod, ReadyMethod, SyncMethod, Visibility, WindowMethod,
};
pub use context::{
    ColumnProperty, Context, GeneratorOperation, LocalFuture, NativeEnv, OutputDiagnostics,
    PropertyView, RequestCallback, before_output, write_after_diagnostics,
};
mod property_view_request;
mod ready;
pub use error::{NativeError, NativeResult, Unwind};
pub use function::{
    AsyncFn, DependsOn, FunctionEntry, LeanFn, LeanPair, LeanSelector, NativeFn, NativeId,
    NativeNumericParameter, Param, ParamType, QuietFunction, Selector, SyncBody, SyncFn,
    SyncSelector, WindowFn, deprecated_method,
};
pub use object_handlers::{
    ClassHooks, DimensionReferenceMode, DirectDimensions, ElementUpdate, IteratorFactory,
    NativeBinary, NativeClone, NativeCompare, NativeComparison, NativeCount, NativeCycleTrace,
    NativeDimensions, NativeForkHook, NativeIterator, NativeKeepHook, NativeRelease,
    PropertyProjection, PropertyPurpose, fork_clone, fork_refused_handle,
};
pub use property_view_request::{PropertyViewContinuation, PropertyViewRequest};
pub use ready::finish_now;
pub use registry::{
    BundledSource, ConstantValue, InPlace, Registry, ResourceFork, StringOutputFn, StringWindowFn,
    folded_name,
};
pub use state::{
    ImageSeal, ProcessCancellation, RequestState, StateFork, StateSlot, copy_state, fresh_state,
    next_state_slot,
};
pub use working_directory::WorkingDirectory;

/// The iconv errors that PHP reports differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconvFailure {
    UnknownConversion,
    IncompleteCharacter,
    IllegalCharacter,
}

pub type IconvConvert = fn(&[u8], &str, &str) -> Result<Vec<u8>, IconvFailure>;

/// Byte conversion for `iconv()` and `convert.iconv.*`, without PHP diagnostics.
#[derive(Clone, Copy)]
pub struct IconvConverter {
    pub convert: IconvConvert,
    pub stream: fn(&str, &str) -> Option<Box<dyn IconvStream>>,
}

/// A filter converter keeps its shift state between buckets until flushed.
pub trait IconvStream: Send {
    fn convert(&mut self, bytes: &[u8], flush: bool, limit: usize) -> std::io::Result<Vec<u8>>;
}

/// The PHP version exposed by the engine and its built-in modules.
pub const PHP_VERSION: &str = "8.5.14";

/// A compile-time linked bundle of PHP functions and constants.
pub trait Extension {
    fn name(&self) -> &'static str;

    /// PHP module name. SAPI services may have no separate PHP module.
    fn php_module(&self) -> Option<&'static str> {
        Some(self.name())
    }

    /// What `phpversion('name')` reports, for a module that has a version of
    /// its own: phpredis says "6.3.0". Modules that ship with PHP report
    /// PHP's version, which is the default.
    fn module_version(&self) -> Option<&'static str> {
        None
    }

    fn register(&self, registry: &mut Registry);
}

pub mod fiber;
pub mod ini;
pub mod reflection;
pub mod websocket;
pub mod zend_sort;
