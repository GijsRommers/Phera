//! `chdir('/tmp')` changes path resolution for the current request.

use phera_extension_api::value::{Shared, WeakValue};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use phera_extension_api::{Context, RequestState, Value, WorkingDirectory, value::Resource};

use crate::input::RequestInput;

pub struct Files {
    pub(crate) entry_resolved: bool,
    pub(crate) realpaths: Option<crate::RealpathCache>,
    pub mask: u32,
    pub directory: Option<Shared<Resource>>,
    pub input: RequestInput,
    pub stream_contexts: HashMap<i64, Shared<Resource>>,
    pub(crate) wrappers: Option<crate::user_wrappers::Wrappers>,
    resources: Vec<WeakValue<Resource>>,
    next_id: i64,
    pub(crate) default_context_id: Option<i64>,
    pub(crate) default_context: Option<Value>,
}

impl Default for Files {
    fn default() -> Self {
        Self {
            entry_resolved: false,
            realpaths: None,
            mask: 0o022,
            directory: None,
            input: RequestInput::default(),
            stream_contexts: HashMap::new(),
            wrappers: None,
            resources: Vec::new(),
            next_id: 4,
            default_context_id: None,
            default_context: None,
        }
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        // Script values can retain resources in cycles. Close those that outlive
        // ordinary reference counting before the next request runs.
        for resource in self.resources.iter().filter_map(WeakValue::upgrade) {
            if let Ok(mut data) = resource.data.try_borrow_mut() {
                data.take();
            }
        }
    }
}

pub fn files(context: &mut dyn Context) -> &mut Files {
    context.state().get_or_default()
}

pub fn creation_mask(context: &mut dyn Context) -> u32 {
    files(context).mask
}

pub fn set_request(state: &mut RequestState, cwd: Option<PathBuf>, input: Arc<[u8]>) {
    if let Some(cwd) = cwd {
        state.get_or_default::<WorkingDirectory>().set(cwd);
    }
    state.get_or_default::<Files>().input = RequestInput::new(input);
}

pub fn request_input(state: &RequestState) -> Option<&RequestInput> {
    state.get::<Files>().map(|files| &files.input)
}

pub fn new_resource(
    state: &mut RequestState,
    label: &'static str,
    data: impl std::any::Any,
) -> Value {
    let files = state.get_or_default::<Files>();
    let id = files.claim_id();
    let value = resource(id, label, data);
    files.track(&value);
    value
}

pub fn track_standard(state: &mut RequestState, value: &Value) {
    state.get_or_default::<Files>().track(value);
}

impl Files {
    pub(crate) fn claim_id(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// The default stream context occupies a resource ID on its first use.
    pub(crate) fn use_default_context(&mut self, explicit: &Value) {
        if explicit.is_null() && self.default_context_id.is_none() {
            self.default_context_id = Some(self.claim_id());
        }
    }

    pub(crate) fn track(&mut self, value: &Value) {
        if self.resources.len() >= 256 && self.next_id % 256 == 0 {
            self.resources
                .retain(|resource| resource.strong_count() > 0);
        }
        if let Value::Resource(resource) = value {
            self.resources.push(Shared::downgrade(resource));
        }
    }
}

pub fn resource(id: i64, label: &'static str, data: impl std::any::Any) -> Value {
    Value::Resource(Shared::new(Resource::new(id, label, Some(Box::new(data)))))
}

pub fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

pub fn bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

pub fn directory(context: &mut dyn Context) -> &mut WorkingDirectory {
    context.state().get_or_default()
}

pub fn search(
    context: &mut dyn Context,
    filename: &[u8],
    include: &phera_extension_api::PhpString,
    script: Option<&Path>,
) -> Option<PathBuf> {
    let name = path(filename);
    if filename.is_empty() {
        return None;
    }
    if name.is_absolute() || filename.starts_with(b"./") || filename.starts_with(b"../") {
        let absolute = directory(context).resolve(name).ok()?;
        return crate::realpath::expand(context, &absolute);
    }
    let components = include.as_bytes().split(|byte| *byte == b':');
    for component in components.filter(|component| !component.is_empty()) {
        let candidate = directory(context)
            .resolve(&path(component).join(name))
            .ok()?;
        if let Some(found) = crate::realpath::expand(context, &candidate) {
            return Some(found);
        }
    }
    let candidate = directory(context)
        .resolve(&script?.parent()?.join(name))
        .ok()?;
    crate::realpath::expand(context, &candidate)
}

/// On some platforms realpath accepts a trailing slash on a regular file.
pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    if bytes(path).ends_with(b"/") {
        std::fs::metadata(path)?;
    }
    path.canonicalize()
}

/// A fork keeps the wrapper table, default context, umask and resource numbering.
/// Attached options follow their stream's resource id into the fork.
pub(crate) fn fork_files(
    state: &dyn std::any::Any,
    fork: &mut phera_extension_api::value::Fork<'_>,
) -> Option<Box<dyn std::any::Any>> {
    let files = state.downcast_ref::<Files>()?;
    if files
        .directory
        .as_ref()
        .is_some_and(|directory| !directory.is_closed())
    {
        fork.refuse_state(
            "streams",
            "a directory handle opened before the call belongs to one request",
        );
    }
    let mut copy = Files::default();
    copy.realpaths = files.realpaths.clone();
    copy.mask = files.mask;
    copy.next_id = files.next_id;
    copy.wrappers = files.wrappers.clone();
    copy.default_context_id = files.default_context_id;
    copy.default_context = files
        .default_context
        .as_ref()
        .map(|context| fork.value(context));
    for (&id, context) in &files.stream_contexts {
        if let Value::Resource(context) = fork.value(&Value::Resource(context.clone())) {
            copy.stream_contexts.insert(id, context);
        }
    }
    Some(Box::new(copy))
}
