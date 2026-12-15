//! Reflection on classes, methods and parameters, and the SPL kernels.
//!
//! The word VM describes its declarations with the types of
//! `phera_extension_api::reflection`; the answers come from the reflection
//! extension's `frameless` functions. A class of the program that is asked
//! something else than the methods here ends the run as unsupported.

use std::rc::Rc;

use phera_ext_reflection::frameless as reflect;
use phera_extension_api::reflection::{ClassInfo, FunctionInfo};
use phera_vm::word_vm::{HostCall, HostClass, HostMethodEntry, Res, WordArray, WordVal, WordVm};

use super::strings::text;

/// What a reflection object is about.
enum Reflected {
    Class(Box<ClassInfo>),
    Method(Rc<FunctionInfo>),
    Parameter {
        function: Rc<FunctionInfo>,
        position: usize,
    },
}

/// The classes of the reflection extension, with the methods they have here.
pub(super) fn classes() -> Vec<HostClass> {
    let class = |name, properties, methods| HostClass {
        name,
        parent: None,
        interfaces: &[],
        is_interface: false,
        properties,
        constants: &[],
        methods,
    };
    let own = |name, call| HostMethodEntry {
        name,
        call: HostCall::Method(call),
        kernel: None,
        is_static: false,
    };
    let quick = |name: &'static str| {
        let (_, method) = name.split_once("::").expect("a method's name");
        HostMethodEntry {
            name: method,
            call: HostCall::Method(|vm, _, _| vm.refuse("this call of a reflection method")),
            kernel: super::kernel(name),
            is_static: false,
        }
    };
    vec![
        HostClass {
            parent: Some("Exception"),
            ..class("ReflectionException", &[], Vec::new())
        },
        class(
            "ReflectionClass",
            &["name"],
            vec![
                own("__construct", construct_class),
                own("getMethod", get_method),
                own("hasMethod", has_method),
                own("getShortName", short_name),
                quick("ReflectionClass::getName"),
                quick("ReflectionClass::isInstantiable"),
                quick("ReflectionClass::isAbstract"),
                quick("ReflectionClass::isInterface"),
                quick("ReflectionClass::getConstructor"),
            ],
        ),
        class(
            "ReflectionMethod",
            &["name", "class"],
            vec![
                own("__construct", construct_method),
                quick("ReflectionMethod::getName"),
                quick("ReflectionMethod::isPublic"),
                quick("ReflectionMethod::isAbstract"),
                quick("ReflectionMethod::getParameters"),
            ],
        ),
        class(
            "ReflectionParameter",
            &["name"],
            vec![
                quick("ReflectionParameter::getName"),
                quick("ReflectionParameter::hasType"),
                quick("ReflectionParameter::isOptional"),
                quick("ReflectionParameter::isDefaultValueAvailable"),
                quick("ReflectionParameter::allowsNull"),
            ],
        ),
    ]
}

/// The class an object or a class name stands for.
fn class_of(vm: &mut WordVm<'_>, subject: WordVal) -> Res<u32> {
    let subject = vm.heap.deref(subject);
    if subject.is_object() {
        return Ok(vm.class_of(subject));
    }
    let Some(name) = text(vm, subject).map(|name| name.to_vec()) else {
        return vm.refuse("reflecting this argument");
    };
    let name = String::from_utf8_lossy(&name).into_owned();
    if let Some(class) = vm.class_number(&name) {
        return Ok(class);
    }
    vm.refuse_lacking(&name)?;
    let message = format!("Class \"{name}\" does not exist");
    fail(vm, &message, -1)
}

fn fail<T>(vm: &mut WordVm<'_>, message: &str, code: i32) -> Res<T> {
    match vm.throw_named(
        "ReflectionException",
        message.as_bytes(),
        WordVal::small(code),
    ) {
        Some(error) => error,
        None => vm.refuse("ReflectionException"),
    }
}

fn set_name(vm: &mut WordVm<'_>, object: WordVal, at: usize, name: &str) {
    let name = vm.heap.strings.create(name.as_bytes());
    vm.set_host_property(object, at, name);
}

fn construct_class(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let &[subject] = arguments else {
        return vm.refuse("new ReflectionClass with these arguments");
    };
    let class = class_of(vm, subject)?;
    let info = vm.describe_class(class);
    set_name(vm, this, 0, &info.name);
    vm.set_host_state(this, Rc::new(Reflected::Class(Box::new(info))));
    Ok(WordVal::NULL)
}

fn construct_method(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let &[subject, name] = arguments else {
        return vm.refuse("new ReflectionMethod with these arguments");
    };
    let class = class_of(vm, subject)?;
    let function = method_info(vm, class, name)?;
    become_method(vm, this, function);
    Ok(WordVal::NULL)
}

fn method_info(vm: &mut WordVm<'_>, class: u32, name: WordVal) -> Res<Rc<FunctionInfo>> {
    let Some(name) = text(vm, name).map(|name| String::from_utf8_lossy(&name).into_owned()) else {
        return vm.refuse("a method name that is not a string");
    };
    match vm.describe_method(class, &name) {
        Some(Ok(function)) => Ok(Rc::new(function)),
        Some(Err(())) => vm.refuse("reflection on a built-in method"),
        None => {
            let message = format!("Method {}::{name}() does not exist", vm.class_name(class));
            fail(vm, &message, 0)
        }
    }
}

fn become_method(vm: &mut WordVm<'_>, object: WordVal, function: Rc<FunctionInfo>) {
    set_name(vm, object, 0, &function.name);
    let declaring = function.member.as_ref().map_or("", |member| &member.class);
    set_name(vm, object, 1, declaring);
    vm.set_host_state(object, Rc::new(Reflected::Method(function)));
}

fn new_object(vm: &mut WordVm<'_>, class: &str, state: Reflected) -> Res<WordVal> {
    let Some(class) = vm.host_class(class) else {
        return vm.refuse("this reflection class");
    };
    vm.host_object(class, Rc::new(state))
}

fn new_method(vm: &mut WordVm<'_>, function: Rc<FunctionInfo>) -> Res<WordVal> {
    let object = new_object(vm, "ReflectionMethod", Reflected::Method(function.clone()))?;
    become_method(vm, object, function);
    Ok(object)
}

/// The class a `ReflectionClass` is about.
fn with_class<T>(vm: &WordVm<'_>, this: WordVal, read: impl FnOnce(&ClassInfo) -> T) -> Option<T> {
    match &*vm.host_state_of::<Reflected>(this)? {
        Reflected::Class(info) => Some(read(info)),
        _ => None,
    }
}

fn get_method(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let (Some(class), &[name]) = (with_class(vm, this, |info| info.id), arguments) else {
        return vm.refuse("getMethod() with these arguments");
    };
    let function = method_info(vm, class, name)?;
    new_method(vm, function)
}

fn has_method(vm: &mut WordVm<'_>, this: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
    let (Some(class), &[name]) = (with_class(vm, this, |info| info.id), arguments) else {
        return vm.refuse("hasMethod() with these arguments");
    };
    let Some(name) = text(vm, name).map(|name| String::from_utf8_lossy(&name).into_owned()) else {
        return vm.refuse("a method name that is not a string");
    };
    Ok(WordVal::bool(vm.describe_method(class, &name).is_some()))
}

fn short_name(vm: &mut WordVm<'_>, this: WordVal, _: &[WordVal]) -> Res<WordVal> {
    let short = with_class(vm, this, |info| {
        info.name.rsplit('\\').next().unwrap_or_default().to_owned()
    });
    let short = short.unwrap_or_default();
    Ok(vm.heap.strings.create(short.as_bytes()))
}

macro_rules! of_class {
    ($($name:ident => $read:expr,)*) => {$(
        pub(super) fn $name(vm: &mut WordVm<'_>, this: WordVal, extra: WordVal, _: WordVal) -> Option<WordVal> {
            if !extra.is_undef() {
                return None;
            }
            with_class(vm, this, |info| WordVal::bool($read(info)))
        }
    )*};
}
of_class! {
    is_instantiable => reflect::is_instantiable,
    class_is_abstract => reflect::class_is_abstract,
    is_interface => reflect::is_interface,
}

pub(super) fn class_name(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let name = with_class(vm, this, |info| reflect::class_name(info).clone())?;
    Some(vm.heap.strings.create(name.as_str_bytes()?))
}

pub(super) fn get_constructor(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let Some(class) = with_class(vm, this, reflect::get_constructor)? else {
        return Some(WordVal::NULL);
    };
    let function = vm.describe_method(class, "__construct")?.ok()?;
    new_method(vm, Rc::new(function)).ok()
}

/// The method a `ReflectionMethod` is about.
fn method_of(vm: &WordVm<'_>, this: WordVal) -> Option<Rc<FunctionInfo>> {
    match &*vm.host_state_of::<Reflected>(this)? {
        Reflected::Method(function) => Some(function.clone()),
        _ => None,
    }
}

pub(super) fn method_name(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let function = method_of(vm, this)?;
    Some(
        vm.heap
            .strings
            .create(reflect::method_name(&function).as_bytes()),
    )
}

pub(super) fn is_public(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    Some(WordVal::bool(reflect::is_public(
        method_of(vm, this)?.member.as_ref()?,
    )))
}

pub(super) fn method_is_abstract(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    Some(WordVal::bool(reflect::method_is_abstract(
        method_of(vm, this)?.member.as_ref()?,
    )))
}

pub(super) fn get_parameters(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let function = method_of(vm, this)?;
    let mut list = Vec::new();
    for (position, parameter) in reflect::get_parameters(&function).iter().enumerate() {
        let state = Reflected::Parameter {
            function: function.clone(),
            position,
        };
        let object = new_object(vm, "ReflectionParameter", state).ok()?;
        set_name(vm, object, 0, reflect::parameter_name(parameter));
        list.push(object);
    }
    Some(vm.heap.array(WordArray::list(list)))
}

macro_rules! of_parameter {
    ($($name:ident => $read:expr,)*) => {$(
        pub(super) fn $name(vm: &mut WordVm<'_>, this: WordVal, _: WordVal, _: WordVal) -> Option<WordVal> {
            let state = vm.host_state_of::<Reflected>(this)?;
            let Reflected::Parameter { function, position } = &*state else {
                return None;
            };
            Some(WordVal::bool($read(&function.parameters[*position])))
        }
    )*};
}
of_parameter! {
    has_type => reflect::has_type,
    is_optional => reflect::is_optional,
    is_default_value_available => reflect::is_default_value_available,
    allows_null => reflect::allows_null,
}

pub(super) fn parameter_name(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let state = vm.host_state_of::<Reflected>(this)?;
    let Reflected::Parameter { function, position } = &*state else {
        return None;
    };
    let name = reflect::parameter_name(&function.parameters[*position]);
    Some(vm.heap.strings.create(name.as_bytes()))
}

pub(super) fn spl_object_id(
    vm: &mut WordVm<'_>,
    object: WordVal,
    extra: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    own_answer(vm, "spl_object_id", object, extra)
}

pub(super) fn spl_object_hash(
    vm: &mut WordVm<'_>,
    object: WordVal,
    extra: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    own_answer(vm, "spl_object_hash", object, extra)
}

pub(super) fn class_parents(
    vm: &mut WordVm<'_>,
    object: WordVal,
    extra: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    own_answer(vm, "class_parents", object, extra)
}

pub(super) fn class_implements(
    vm: &mut WordVm<'_>,
    object: WordVal,
    extra: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    own_answer(vm, "class_implements", object, extra)
}

pub(super) fn class_uses(
    vm: &mut WordVm<'_>,
    object: WordVal,
    extra: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    own_answer(vm, "class_uses", object, extra)
}

/// Objects and their classes are the VM's, so it answers itself. For an
/// object that cannot fail.
fn own_answer(
    vm: &mut WordVm<'_>,
    function: &str,
    object: WordVal,
    extra: WordVal,
) -> Option<WordVal> {
    let object = vm.heap.deref(object);
    if !object.is_object() || !extra.is_undef() {
        return None;
    }
    vm.call_own(function, &[object])?.ok()
}
