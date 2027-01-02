//! Include resolution and sharing caller variable references.

use std::path::Path;

use phera_bytecode::{IncludeKind, Reg};
use phera_extension_api::{NativeError, WorkingDirectory};
use phera_value::Value;

use crate::include_lookup::{
    IncludeDirectory, IncludeLoad, IncludeLookup, RelativeInclude, StreamInclude, path_spelling,
};
use crate::{CodeLoadError, Vm, diagnostics::SourceLocation};

fn empty_path() -> NativeError {
    NativeError::value_error("Path must not be empty")
}

impl Vm {
    /// An `include` with nothing to wait for, in the interpreter's loop: the
    /// path is absolute, and the worker has the file and need not look at it
    /// again. `false` has done nothing, and [`Vm::include`] does it all.
    ///
    /// ```php
    /// spl_autoload_register(function ($class) use ($files) { include $files[$class]; });
    /// ```
    #[inline(never)]
    pub(crate) fn include_known_file(
        &mut self,
        destination: Reg,
        path: Reg,
        kind: IncludeKind,
    ) -> Result<bool, NativeError> {
        if self.include_state.stream_wrappers || !self.error_handlers.pending.is_empty() {
            return Ok(false);
        }
        let Some(Value::String(name)) = self.read_defined_local(path) else {
            return Ok(false);
        };
        let Some(loader) = self.include_state.loader() else {
            return Ok(false);
        };
        let spelling = path_spelling(name.as_bytes());
        if !Path::new(&spelling).is_absolute() {
            return Ok(false);
        }
        let policy = self.include_state.policy;
        // No file has a path with a NUL byte, so the worker has none either.
        let load = loader.load_include(IncludeLookup::Absolute(&spelling), policy);
        let IncludeLoad::Cached(unit) = load else {
            return Ok(false);
        };
        self.enter_include(destination, unit, kind)?;
        Ok(true)
    }

    /// Execute included top-level code with references to the caller scope.
    pub(crate) async fn include(
        &mut self,
        destination: Reg,
        path: Reg,
        kind: IncludeKind,
    ) -> Result<(), NativeError> {
        let once = loads_once(kind);
        self.refuse_missing_operand(path, empty_path).await?;
        let name = self.stringify_value(&self.get(path)).await?;
        if name.is_empty() && !once {
            return Err(empty_path());
        }
        // PHP opens no file for a path with a NUL byte, and names the part
        // before it.
        if let Some(end) = name.as_bytes().iter().position(|byte| *byte == 0) {
            let name = String::from_utf8_lossy(&name.as_bytes()[..end]).into_owned();
            return self.failed_include(destination, &name, kind, None);
        }
        if self.include_state.stream_wrappers
            && Box::pin(self.include_stream(destination, &name, kind, once)).await?
        {
            return Ok(());
        }
        let unit = match self.load_include(name.as_bytes()).await? {
            Ok(unit) => unit,
            Err(reason) => {
                return self.failed_include(
                    destination,
                    &name.to_string_lossy(),
                    kind,
                    Some(&reason),
                );
            }
        };
        self.enter_include(destination, unit, kind)
    }

    #[cold]
    async fn include_stream(
        &mut self,
        destination: Reg,
        name: &phera_value::PhpString,
        kind: IncludeKind,
        once: bool,
    ) -> Result<bool, NativeError> {
        let Some(loader) = self.include_state.loader() else {
            return Ok(false);
        };
        if !loader.wraps_include(self, name.as_bytes()) {
            return Ok(false);
        }
        match loader
            .load_stream(self, name.as_bytes(), include_name(kind), once)
            .await?
        {
            StreamInclude::LocalFile => return Ok(false),
            StreamInclude::AlreadyIncluded => self.set(destination, Value::Bool(true)),
            StreamInclude::Unavailable => {
                self.failed_include(destination, &name.to_string_lossy(), kind, None)?
            }
            StreamInclude::Compiled(Ok(unit)) => self.enter_include(destination, unit, kind)?,
            StreamInclude::Compiled(Err(error)) => {
                return Err(self.dynamic_compile_failure(error).await);
            }
        }
        Ok(true)
    }

    fn enter_include(
        &mut self,
        destination: Reg,
        unit: std::sync::Arc<phera_bytecode::CompiledUnit>,
        kind: IncludeKind,
    ) -> Result<(), NativeError> {
        let is_new = self.include_state.record(&unit);
        if loads_once(kind) && !is_new {
            self.set(destination, Value::Bool(true));
            return Ok(());
        }
        self.enter_scoped_unit(unit, Some(destination))
    }
}

impl Vm {
    /// PHP emits one stream warning, then either the inclusion warning or an uncaught Error.
    fn failed_include(
        &mut self,
        destination: Reg,
        name: &str,
        kind: IncludeKind,
        reason: Option<&str>,
    ) -> Result<(), NativeError> {
        let construct = include_name(kind);
        if let Some(reason) = reason {
            let display_name = Path::new(name)
                .canonicalize()
                .ok()
                .filter(|path| path.is_dir() || reason == "Permission denied")
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|| name.to_owned());
            self.warn(format!(
                "{construct}({display_name}): Failed to open stream: {reason}"
            ));
        }
        if matches!(kind, IncludeKind::Require | IncludeKind::RequireOnce) {
            return Err(NativeError::error(format!(
                "Failed opening required '{name}' (include_path='{}')",
                self.include_path().to_string_lossy()
            )));
        }
        self.warn(format!(
            "{construct}(): Failed opening '{name}' for inclusion (include_path='{}')",
            self.include_path().to_string_lossy()
        ));
        self.set(destination, Value::Bool(false));
        Ok(())
    }

    /// Resolve relative includes against the caller only after the first load fails.
    /// Parse errors terminate the request before any fallback lookup.
    pub(crate) async fn load_include(
        &mut self,
        name: &[u8],
    ) -> Result<Result<std::sync::Arc<phera_bytecode::CompiledUnit>, String>, NativeError> {
        let loader = self
            .include_state
            .loader()
            .ok_or_else(|| NativeError::error("Includes need a runtime code loader"))?;
        let spelling = path_spelling(name);
        let lookup = if Path::new(&spelling).is_absolute() {
            IncludeLookup::Absolute(&spelling)
        } else {
            let cwd = match self.state.get::<WorkingDirectory>() {
                Some(cwd) => cwd.path().map_or(IncludeDirectory::Missing, |cwd| {
                    IncludeDirectory::Known(cwd.to_path_buf())
                }),
                None => IncludeDirectory::Process,
            };
            let (caller, include_path) = if name.starts_with(b"./") || name.starts_with(b"../") {
                (None, None)
            } else {
                let file = self.location().file;
                let include_path = self.include_path();
                (
                    Path::new(&file).parent().map(Path::to_path_buf),
                    Some(path_spelling(include_path.as_bytes()).into_owned()),
                )
            };
            IncludeLookup::Relative(RelativeInclude {
                name: spelling.into_owned(),
                cwd,
                caller,
                include_path,
            })
        };
        let policy = self.include_state.policy;
        match loader.load_include(lookup, policy).finish().await {
            Ok(unit) => Ok(Ok(unit)),
            Err(CodeLoadError::Compile(error)) => Err(self.dynamic_compile_failure(error).await),
            Err(CodeLoadError::Unavailable(error)) => {
                Ok(Err(if error.contains("Permission denied") {
                    "Permission denied".into()
                } else {
                    "No such file or directory".into()
                }))
            }
        }
    }

    /// Included declarations reject names that already exist in this request.
    pub(crate) fn declare_included_functions(
        &mut self,
        unit: &std::sync::Arc<phera_bytecode::CompiledUnit>,
    ) -> Result<(), NativeError> {
        for id in &unit.hoisted {
            if let Some(function) = unit.functions.get(id.index()) {
                if let Some(previous) = self.code.names.get(function.name.as_bytes()) {
                    let previous_line = self.code.function(previous).definition_line;
                    let previous_file = &self.code.unit(previous).file;
                    let message = format!(
                        "Cannot redeclare function {}() (previously declared in {previous_file}:{previous_line})",
                        function.name,
                    );
                    return Err(self.fatal_error(
                        64,
                        message,
                        SourceLocation {
                            file: unit.file.clone(),
                            line: function.definition_line as usize,
                        },
                    ));
                }
                let main = self.code.load(unit);
                let index = self.code.declared(main, id.index());
                self.code.names.insert(&function.name, index);
            }
        }
        self.functions_declared();
        Ok(())
    }
}

fn loads_once(kind: IncludeKind) -> bool {
    matches!(kind, IncludeKind::IncludeOnce | IncludeKind::RequireOnce)
}

fn include_name(kind: IncludeKind) -> &'static str {
    match kind {
        IncludeKind::Include => "include",
        IncludeKind::IncludeOnce => "include_once",
        IncludeKind::Require => "require",
        IncludeKind::RequireOnce => "require_once",
    }
}
