//! `new CurlHandle()` is rejected. `curl_init()` creates the native handle.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::{
    ClassEntry, ClassHooks, ClassKind, Context, MethodEntry, NativeCastKind, NativeClone,
    NativeError, NativeResult, Object, PhpArray, PropertyEntry, PropertyType, Registry, Value,
    Visibility,
};

const HANDLE_CTOR: &[MethodEntry] = &[MethodEntry::public("__construct", &[], construct_handle)];

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        kind: ClassKind::FinalClass,
        methods: HANDLE_CTOR,
        hooks: Some(&ClassHooks {
            cast: Some(object_id),
            clone: Some(NativeClone::Copy(clone_handle)),
            fork: Some(crate::easy::fork_handle),
            forbid_serialization: true,
            ..ClassHooks::EMPTY
        }),
        ..ClassEntry::class("CurlHandle")
    });
    const OPTIONS: &[PropertyEntry] =
        &[PropertyEntry::typed("options", PropertyType::Array, Visibility::Public).readonly()];
    const NON_CLONEABLE: ClassHooks = ClassHooks {
        clone: Some(NativeClone::Copy(reject_clone)),
        fork: Some(fork_multi_or_share),
        forbid_serialization: true,
        ..ClassHooks::EMPTY
    };
    const MULTI_HOOKS: ClassHooks = ClassHooks {
        cast: Some(object_id),
        ..NON_CLONEABLE
    };
    for name in [
        "CurlMultiHandle",
        "CurlShareHandle",
        "CurlSharePersistentHandle",
    ] {
        registry.class(ClassEntry {
            kind: ClassKind::FinalClass,
            methods: HANDLE_CTOR,
            properties: if name == "CurlSharePersistentHandle" {
                OPTIONS
            } else {
                &[]
            },
            hooks: Some(if name == "CurlMultiHandle" {
                &MULTI_HOOKS
            } else {
                &NON_CLONEABLE
            }),
            ..ClassEntry::class(name)
        });
    }
    crate::upload::register(registry);
}

/// The fork hook of `CurlMultiHandle` and the share handles.
fn fork_multi_or_share(
    _object: &Object,
    state: &dyn std::any::Any,
    fork: &mut phera_extension_api::value::Fork<'_>,
) -> Result<Box<dyn std::any::Any>, String> {
    if let Some(multi) = state.downcast_ref::<Rc<std::cell::RefCell<crate::multi::Multi>>>() {
        let copy = multi.borrow().forked(fork)?;
        return Ok(Box::new(Rc::new(std::cell::RefCell::new(copy))));
    }
    if let Some(share) = state.downcast_ref::<crate::share::ShareHandle>() {
        return Ok(Box::new(crate::share::forked(share, fork)));
    }
    Err("its built-in state is not initialized".into())
}

/// `(int) $handle` gives the handle's object ID, as it gave the resource ID before PHP 8.
fn object_id(object: &Object, target: NativeCastKind) -> Option<Value> {
    (target == NativeCastKind::Int).then(|| Value::Int(i64::from(object.id)))
}

fn construct_handle(
    _: &mut dyn Context,
    object: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    let name = object.map_or("CurlHandle", |object| object.class.name());
    let factory = match name {
        "CurlMultiHandle" => "curl_multi_init",
        "CurlShareHandle" => "curl_share_init",
        "CurlSharePersistentHandle" => "curl_share_init_persistent",
        _ => "curl_init",
    };
    Err(NativeError::error(format!(
        "Cannot directly construct {name}, use {factory}() instead"
    )))
}

pub(crate) fn create<T: 'static>(context: &mut dyn Context, class: &str, state: T) -> NativeResult {
    let value = context.create_object(class, PhpArray::new())?;
    let Value::Object(object) = &value else {
        return Err(NativeError::error("cURL factory did not return an object"));
    };
    install(object, state)?;
    Ok(value)
}

pub(crate) fn install<T: 'static>(object: &Object, state: T) -> Result<(), NativeError> {
    *object.native.try_borrow_mut().map_err(|_| unavailable())? = Some(Box::new(state));
    Ok(())
}

pub(crate) fn state<T: Clone + 'static>(object: &Object) -> Result<T, NativeError> {
    object
        .native
        .try_borrow()
        .map_err(|_| unavailable())?
        .as_ref()
        .and_then(|value| value.downcast_ref::<T>())
        .cloned()
        .ok_or_else(unavailable)
}

fn unavailable() -> NativeError {
    NativeError::error("cURL handle is unavailable")
}

fn clone_handle(original: &Shared<Object>, copy: &Object) -> Result<(), NativeError> {
    install(copy, crate::easy::copy(original)?)
}

fn reject_clone(original: &Shared<Object>, _: &Object) -> Result<(), NativeError> {
    Err(NativeError::error(format!(
        "Trying to clone an uncloneable object of class {}",
        original.class.display_name()
    )))
}
