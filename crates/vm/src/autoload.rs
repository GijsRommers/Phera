//! `new App\Service` asks registered SPL callbacks only after class lookup misses.

use std::{borrow::Cow, collections::HashSet, rc::Rc};

use phera_extension_api::{NativeError, Unwind};
use phera_value::{PhpString, Value};

use crate::{Vm, calls::call_state::Callee, classes::Class, error_traces::NativeTrace};

#[derive(Default)]
pub(crate) struct Autoloaders {
    pub(crate) callbacks: Vec<Option<RegisteredLoader>>,
    pub(crate) extensions: Option<String>,
    pub(crate) active: ActiveLoads,
    pub(crate) declaring: Vec<DeclaringClass>,
    pub(super) pending: Vec<PendingClass>,
}

/// The names of the classes that are being loaded: PHP does not ask the
/// autoloaders for one of them again. A load is rarely in more than three
/// others, so this is a list. Fibers end their loads in any order.
#[derive(Default)]
pub(crate) struct ActiveLoads(Vec<PhpString>);

impl ActiveLoads {
    /// Adds `name`. `false` when it is there already, in any case.
    pub(crate) fn insert(&mut self, name: &PhpString) -> bool {
        let is_new = self.position(name).is_none();
        if is_new {
            self.0.push(name.clone());
        }
        is_new
    }

    pub(crate) fn remove(&mut self, name: &PhpString) {
        if let Some(position) = self.position(name) {
            self.0.remove(position);
        }
    }

    /// The innermost load first. Names of one namespace differ at the end.
    fn position(&self, name: &PhpString) -> Option<usize> {
        self.0.iter().rposition(|active| {
            // A load ends with the name it started with.
            active == name
                || active.len() == name.len()
                    && std::iter::zip(active.iter().rev(), name.iter().rev())
                        .all(|(a, b)| a.eq_ignore_ascii_case(b))
        })
    }
}

#[derive(Clone)]
pub(crate) struct RegisteredLoader {
    pub(crate) callee: Callee,
    pub(crate) display: Value,
}

/// Synchronous class-fetch instructions can suspend before they have a class to act on.
///
/// The interpreter runs such an instruction again once the class is loaded
/// (`Vm::resume_class_fetch`). A native call cannot be run again that way,
/// because it has taken its prepared call and arguments by then: the native
/// call boundaries load the class themselves and call the native again
/// (`calls::native_retries`).
pub(crate) struct ClassMiss {
    /// Shared with the autoloaders, which get it as their argument.
    name: PhpString,
    failure: MissFailure,
    declaring: Option<DeclaringClass>,
}

mod method_variance;
pub(crate) use method_variance::{
    DeclaringClass, MethodVariance, PendingClass, PendingPublication,
};

enum MissFailure {
    Lookup(&'static str),
    Member(phera_source::deprecations::ItemKind, String),
    MethodSignatures(PendingClass),
    PropertySignature {
        remaining: Vec<String>,
        failure: crate::error_traces::DeclarationFailure,
    },
}

/// A class whose declaration cannot do without a class that an autoloader
/// failed to load.
pub(crate) struct RequiredDeclaration {
    class: String,
    file: String,
    line: usize,
}

impl ClassMiss {
    /// The one class this miss needs, as the autoloaders are given its
    /// name. `None` for a class that waits for the types of a signature,
    /// and for any other error.
    pub(crate) fn loadable_name(error: &NativeError) -> Option<PhpString> {
        let NativeError::Unwind(Unwind(payload)) = error else {
            return None;
        };
        let miss = payload.downcast_ref::<Self>()?;
        matches!(
            miss.failure,
            MissFailure::Lookup(_) | MissFailure::Member(..)
        )
        .then(|| miss.loaded_name())
    }

    /// The class name without a leading backslash.
    fn loaded_name(&self) -> PhpString {
        match self.name.strip_prefix(b"\\") {
            Some(name) => name.into(),
            None => self.name.clone(),
        }
    }

    /// The class name as the code wrote it.
    pub(crate) fn name(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.name)
    }

    pub(crate) fn keep_pending_shape(error: &mut NativeError) {
        if let NativeError::Unwind(Unwind(payload)) = error
            && let Some(miss) = payload.downcast_mut::<Self>()
            && let MissFailure::MethodSignatures(pending) = &miss.failure
        {
            pending.publication.set(PendingPublication::KeepShape);
        }
    }

    /// The class that waits for the types of its signatures.
    pub(crate) fn pending(error: &NativeError) -> Option<&PendingClass> {
        let NativeError::Unwind(Unwind(payload)) = error else {
            return None;
        };
        match &payload.downcast_ref::<Self>()?.failure {
            MissFailure::MethodSignatures(pending) => Some(pending),
            _ => None,
        }
    }

    pub(crate) fn take(error: NativeError) -> Result<Self, NativeError> {
        match error {
            NativeError::Unwind(Unwind(payload)) => payload
                .downcast::<Self>()
                .map(|miss| *miss)
                .map_err(|payload| NativeError::Unwind(Unwind(payload))),
            error => Err(error),
        }
    }

    pub(crate) fn is(error: &NativeError) -> bool {
        matches!(error, NativeError::Unwind(Unwind(payload)) if payload.is::<Self>())
    }

    pub(crate) fn method_signatures(pending: PendingClass) -> NativeError {
        let name = pending.class.name.as_str();
        NativeError::Unwind(Unwind(Box::new(Self {
            name: name.into(),
            failure: MissFailure::MethodSignatures(pending),
            declaring: None,
        })))
    }

    pub(crate) fn during_declaration(
        mut error: NativeError,
        unit: &std::sync::Arc<phera_bytecode::CompiledUnit>,
        index: phera_bytecode::ClassId,
    ) -> NativeError {
        if let NativeError::Unwind(Unwind(payload)) = &mut error
            && let Some(miss) = payload.downcast_mut::<Self>()
            && !matches!(miss.failure, MissFailure::MethodSignatures(_))
        {
            miss.declaring = Some(DeclaringClass {
                unit: unit.clone(),
                index,
                required: Default::default(),
            });
        }
        error
    }

    pub(crate) fn property_signature(
        names: impl Iterator<Item = String>,
        failure: crate::error_traces::DeclarationFailure,
    ) -> NativeError {
        let mut names = names;
        let Some(name) = names.next() else {
            return NativeError::Unwind(Unwind(Box::new(failure)));
        };
        NativeError::Unwind(Unwind(Box::new(Self {
            name: name.into(),
            failure: MissFailure::PropertySignature {
                remaining: names.collect(),
                failure,
            },
            declaring: None,
        })))
    }

    pub(crate) fn error(self) -> NativeError {
        let name = self.name();
        match self.failure {
            MissFailure::Lookup(kind) => NativeError::error(format!("{kind} \"{name}\" not found")),
            MissFailure::Member(kind, ref member) => {
                crate::unsupported_items::omitted_member(kind, &name, member)
                    .unwrap_or_else(|| NativeError::error(format!("Class \"{name}\" not found")))
            }
            MissFailure::MethodSignatures(ref pending) => pending.methods.first().map_or_else(
                || internal_error!("empty method variance obligation"),
                |method| method.error(method.names.first().map_or(&*name, String::as_str)),
            ),
            MissFailure::PropertySignature { failure, .. } => {
                NativeError::Unwind(Unwind(Box::new(failure)))
            }
        }
    }
}

impl Vm {
    pub(crate) fn has_autoloaders(&self) -> bool {
        !self.autoload.callbacks.is_empty()
    }

    /// This path runs only after the ordinary class table lookup has failed.
    #[cold]
    pub(crate) fn class_miss(name: &str, kind: &'static str) -> NativeError {
        let miss = ClassMiss {
            name: name.into(),
            failure: MissFailure::Lookup(kind),
            declaring: None,
        };
        NativeError::Unwind(Unwind(Box::new(miss)))
    }

    /// The member's policy matters only after autoload has declined the class.
    #[cold]
    pub(crate) fn class_member_miss(
        name: &str,
        kind: phera_source::deprecations::ItemKind,
        member: &str,
    ) -> NativeError {
        NativeError::Unwind(Unwind(Box::new(ClassMiss {
            name: name.into(),
            failure: MissFailure::Member(kind, member.into()),
            declaring: None,
        })))
    }

    /// Most lookups finish immediately. Each failed lookup gets one pass through the loaders.
    pub(crate) async fn lookup_class(
        &mut self,
        name: &str,
    ) -> Result<Option<Rc<Class>>, NativeError> {
        self.lookup_class_from(name, None).await
    }

    pub(crate) async fn lookup_class_from(
        &mut self,
        name: &str,
        origin: Option<(&str, &[Value])>,
    ) -> Result<Option<Rc<Class>>, NativeError> {
        if name.is_empty() || name == "\\" {
            return Ok(None);
        }
        if let Some(class) = self.classes.get(name) {
            return Ok(Some(class));
        }
        let callback_name = name.strip_prefix('\\').unwrap_or(name);
        if let Some(class) = self.load_bundled_class(callback_name).await? {
            return Ok(Some(class));
        }
        if !self.asks_autoloaders(callback_name.as_bytes()) {
            return Ok(None);
        }
        let active = PhpString::from(callback_name);
        if !self.autoload.active.insert(&active) {
            return Ok(None);
        }
        let result = self.call_autoloaders(callback_name, origin).await;
        self.autoload.active.remove(&active);
        result?;
        // Not `get`, which takes a backslash off: `\\Invoice` names no class.
        let loaded = self.classes.get_unqualified(callback_name.as_bytes());
        let loaded = loaded.cloned();
        if loaded.is_some() {
            self.note_autoload(callback_name.as_bytes());
        }
        Ok(loaded)
    }

    /// Whether the autoloaders are asked for a class of this name, which
    /// has no leading backslash.
    pub(crate) fn asks_autoloaders(&self, name: &[u8]) -> bool {
        !self.autoload.callbacks.is_empty() && !name.is_empty() && is_class_name(name)
    }

    /// An autoloader has declared the class `name`. A fork tells its worker
    /// which classes its requests autoload, so that a re-boot can declare
    /// them in the snapshot.
    pub(crate) fn note_autoload(&self, name: &[u8]) {
        if self.snapshot.mode == super::SnapshotMode::Forked
            && let Some(sink) = &self.snapshot.warmup_sink
        {
            let mut list = sink.borrow_mut();
            if !list
                .iter()
                .any(|class| class.as_bytes().eq_ignore_ascii_case(name))
            {
                list.push(String::from_utf8_lossy(name).into_owned());
            }
        }
    }

    /// Read the live list after each call so removing or appending loaders takes effect.
    /// Explicit `spl_autoload_call()` also calls the first loader for an existing name.
    pub(crate) async fn call_autoloaders(
        &mut self,
        name: &str,
        origin: Option<(&str, &[Value])>,
    ) -> Result<(), NativeError> {
        let entered = origin.is_some_and(|(function, arguments)| {
            self.enter_native_trace(NativeTrace::new(function, arguments))
        });
        let result = self.call_autoloaders_in_order(name).await;
        if entered {
            self.native_callback_sites.pop();
        }
        result
    }

    async fn call_autoloaders_in_order(&mut self, name: &str) -> Result<(), NativeError> {
        let mut position = 0;
        while let Some(slot) = self.autoload.callbacks.get(position) {
            let loader = slot.clone();
            position += 1;
            let Some(loader) = loader else { continue };
            self.invoke_resolved_callable(loader.callee, [Value::from(name)])
                .await?;
            // PHP lets go of what the loader returned before the next one runs.
            if self.destructors_due() || self.generator_releases_pending() {
                Box::pin(self.run_destructors()).await?;
            }
            if self.classes.get_unqualified(name.as_bytes()).is_some() {
                break;
            }
        }
        Ok(())
    }

    /// Resume the interrupted operation only after the class is linked. Operands were
    /// already evaluated into registers before the fetch instruction was entered.
    #[cold]
    pub(crate) async fn resume_class_fetch(&mut self, miss: ClassMiss) -> Result<(), NativeError> {
        let completed_declaration = matches!(miss.failure, MissFailure::MethodSignatures(_));
        self.resolve_class_miss(miss).await?;
        if completed_declaration {
            return Ok(());
        }
        self.repeat_class_fetch()
    }

    /// Has the current frame run the instruction again that found no class.
    pub(crate) fn repeat_class_fetch(&mut self) -> Result<(), NativeError> {
        let frame = self
            .call_stack
            .current_mut()
            .ok_or_else(|| internal_error!("class fetch frame"))?;
        let position = frame
            .ip()
            .checked_sub(1)
            .ok_or_else(|| internal_error!("class fetch instruction"))?;
        frame.set_ip(position);
        Ok(())
    }

    /// Loads what a synchronous step that unwound with `miss` was missing:
    /// the class, through the autoloaders, or the classes of a signature.
    /// The error PHP raises when one stays missing.
    pub(crate) async fn resolve_class_miss(
        &mut self,
        mut miss: ClassMiss,
    ) -> Result<(), NativeError> {
        if !self.error_handlers.pending.is_empty() {
            self.drain_error_handlers().await?;
        }
        if let MissFailure::MethodSignatures(pending) = miss.failure {
            return self.finish_pending_class(pending).await;
        }
        let Some(declaration) = self.enter_declaration(&mut miss) else {
            return self.load_class_miss(miss).await;
        };
        let result = self.load_class_miss(miss).await;
        self.leave_declaration(declaration, result)
    }

    /// The place in `Autoloaders::declaring` of the class declaration that
    /// waits for `miss`, which it has while the class is loaded.
    pub(crate) fn enter_declaration(&mut self, miss: &mut ClassMiss) -> Option<usize> {
        let declaring = miss.declaring.take()?;
        self.autoload.declaring.push(declaring);
        Some(self.autoload.declaring.len() - 1)
    }

    /// The load that the class declaration at `depth` waited for ended with
    /// `result`.
    pub(crate) fn leave_declaration(
        &mut self,
        depth: usize,
        result: Result<(), NativeError>,
    ) -> Result<(), NativeError> {
        let required = self.take_declaration(depth);
        result.map_err(|error| self.required_declaration_failure(error, required))
    }

    /// Takes the class declaration at `depth` off `Autoloaders::declaring`.
    /// It is in the answer when a class that was loaded meanwhile needs it.
    pub(crate) fn take_declaration(&mut self, depth: usize) -> Option<RequiredDeclaration> {
        let entry = self.autoload.declaring.get(depth);
        let required = entry
            .filter(|entry| entry.required.get())
            .and_then(|entry| {
                let declaration = entry.unit.classes.get(entry.index.index())?;
                Some(RequiredDeclaration {
                    class: declaration.name.clone(),
                    file: entry.unit.file.clone(),
                    line: declaration.line as usize,
                })
            });
        self.autoload.declaring.truncate(depth);
        required
    }

    /// `error`, with which an autoloader ended, or the fatal error that it
    /// is for the class declaration that needs the class.
    pub(crate) fn required_declaration_failure(
        &self,
        error: NativeError,
        declaration: Option<RequiredDeclaration>,
    ) -> NativeError {
        match declaration {
            Some(RequiredDeclaration { class, file, line }) => {
                self.variance_autoload_failure(error, &class, None, file, line)
            }
            None => error,
        }
    }

    async fn load_class_miss(&mut self, miss: ClassMiss) -> Result<(), NativeError> {
        if let MissFailure::PropertySignature { remaining, .. } = &miss.failure {
            let mut attempted = HashSet::new();
            let name = miss.name();
            let names = std::iter::once(&*name).chain(remaining.iter().map(String::as_str));
            for name in names.clone() {
                if attempted.insert(name.to_ascii_lowercase()) {
                    self.lookup_class(name).await?;
                }
            }
            if names.clone().any(|name| self.classes.get(name).is_none()) {
                return Err(miss.error());
            }
        } else if self.lookup_class(&miss.name()).await?.is_none() {
            return Err(miss.error());
        }
        Ok(())
    }

    /// These callback APIs report a failed class lookup as a TypeError,
    /// retaining the loader's exception as its previous exception.
    pub(crate) async fn load_user_callable(
        &mut self,
        callable: &Value,
        function: &str,
    ) -> Result<(), NativeError> {
        if let Err(error) = self.autoload_callable(callable).await {
            if !crate::destructors::is_thrown(&error) {
                return Err(error);
            }
            let Some(name) = class_of_callable(callable) else {
                return Err(error);
            };
            let missing = NativeError::error(format!(r#"Class "{name}" not found"#));
            let wrapper = if function == "Closure::fromCallable" {
                self.closure_callable_error(callable, missing)
            } else {
                self.invalid_callback(function, 1, "callback", callable, missing, false)
            };
            return Err(self.chain_exceptions(error, wrapper));
        }
        Ok(())
    }

    /// Named static callbacks can trigger the same class lookup before their method is resolved.
    pub(crate) async fn autoload_callable(&mut self, callable: &Value) -> Result<(), NativeError> {
        if self.autoload.callbacks.is_empty() {
            return Ok(());
        }
        if let Some(name) = class_of_callable(callable) {
            // Boxed: most callables name no class, and the future of every
            // callback call embeds this one.
            Box::pin(self.lookup_class(&name)).await?;
        }
        Ok(())
    }
}

/// Whether `name` has only bytes that a class name can have: 16 at once, the
/// last ones together with some of those before.
fn is_class_name(name: &[u8]) -> bool {
    #[inline(always)]
    fn all_fit(bytes: &[u8]) -> bool {
        // Without an early end, so that the compiler can take them together.
        bytes.iter().fold(true, |fit, &byte| {
            fit & (((byte | 0x20).wrapping_sub(b'a') < 26)
                | (byte.wrapping_sub(b'0') < 10)
                | (byte == b'_')
                | (byte == b'\\')
                | (byte >= 128))
        })
    }
    match name.last_chunk::<16>() {
        Some(last) => {
            let (chunks, _) = name.as_chunks::<16>();
            chunks.iter().chain([last]).all(|chunk| all_fit(chunk))
        }
        None => all_fit(name),
    }
}

/// The class that a callable names as text, as `['Lazy', 'go']` and
/// `'Lazy::go'` do. The relative names mean a class that runs already.
fn class_of_callable(callable: &Value) -> Option<String> {
    let name = match &*callable.deref() {
        text @ (Value::InternedStr(_) | Value::String(_)) => {
            let bytes = text.as_str_bytes()?;
            let end = bytes.windows(2).rposition(|pair| pair == b"::")?;
            String::from_utf8_lossy(&bytes[..end]).into_owned()
        }
        Value::Array(values) if values.len() == 2 => {
            let method = values.get(&phera_value::ArrayKey::Int(1))?;
            if !method.deref().is_string() {
                return None;
            }
            let class = values.get(&phera_value::ArrayKey::Int(0))?;
            class.deref().str_ref()?.to_string_lossy()
        }
        _ => return None,
    };
    crate::callable_classes::relative_scope(&name)
        .is_none()
        .then_some(name)
}

impl Vm {
    /// Whether checking `value` against the declared type `ty` loads a class
    /// first: `callable` takes `['Lazy', 'go']` once `Lazy` is there.
    pub(crate) fn needs_callable_class(&self, value: &Value, ty: &phera_bytecode::Type) -> bool {
        ty.mask.intersects(phera_bytecode::TypeMask::CALLABLE)
            && !self.autoload.callbacks.is_empty()
            && !crate::types::accepts_as_is(&value.deref(), ty)
            && class_of_callable(value).is_some_and(|name| self.classes.get_ref(&name).is_none())
    }

    /// Native callback parameters use the loader before validating the method.
    pub(crate) async fn autoload_native_parameters(
        &mut self,
        parameters: &[phera_extension_api::Param],
        arguments: &[Value],
    ) -> Result<(), NativeError> {
        if self.autoload.callbacks.is_empty() {
            return Ok(());
        }
        for (parameter, argument) in parameters.iter().zip(arguments) {
            if parameter.ty == phera_extension_api::ParamType::Callable {
                self.autoload_callable(argument).await?;
            }
        }
        Ok(())
    }
}

impl crate::snapshot::ForkCopy for RegisteredLoader {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        RegisteredLoader {
            callee: self.callee.fork_copy(fork),
            display: fork.value(&self.display),
        }
    }
}

impl crate::snapshot::ForkCopy for Autoloaders {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        Autoloaders {
            callbacks: self.callbacks.fork_copy(fork),
            extensions: self.extensions.clone(),
            active: Default::default(),
            declaring: Default::default(),
            pending: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_class_name_is_checked_to_its_last_byte() {
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"_\\".contains(&byte) || byte > 127;
        for length in 1..40 {
            for place in 0..length {
                for byte in 0..=255 {
                    let mut name = vec![b'a'; length];
                    name[place] = byte;
                    assert_eq!(super::is_class_name(&name), fits(byte), "{byte} at {place}");
                }
            }
        }
    }
}
