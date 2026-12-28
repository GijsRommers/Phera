//! The general method lookup: what the interpreter loop's fast paths do not
//! take (protected methods, `__invoke` of closures, names not interned).
//!
//! ```php
//! class A { private function f() {} public function g() { $this->f(); } }
//! class B extends A { public function f() {} }
//! (new B)->g();   // calls A::f: a private method of the calling class wins
//! ```

use super::{Class, Invocation, Method};
use crate::Vm;
use phera_bytecode::{ClassKind, Visibility};
use phera_extension_api::NativeError;
use std::rc::Rc;

/// A method and the class that declares it, which becomes the call's scope.
pub(crate) struct ResolvedMethod {
    pub(crate) method: Rc<Method>,
    pub(crate) scope: Rc<Class>,
}

/// An instance call prefers a private method that its lexical class declares
/// while the receiver derives from that class. One that the lexical class only
/// inherits belongs to code of its parent.
pub(crate) fn instance_method<'a>(
    class: &'a Class,
    lower: &str,
    scope: Option<&'a Class>,
) -> Option<&'a Rc<Method>> {
    scope
        .filter(|scope| !std::ptr::eq(*scope, class) && class.derives_from_index(scope.index))
        .and_then(|scope| {
            let method = scope.methods.get(lower)?;
            (method.visibility == Visibility::Private && method.declaring == scope.name)
                .then_some(method)
        })
        .or_else(|| class.methods.get(lower))
}

impl Vm {
    /// Find `name` in `class` as a call from the running frame sees it, and
    /// check that the running frame may call it.
    pub(crate) fn find_method(
        &mut self,
        class: &Rc<Class>,
        name: &str,
        invocation: Invocation,
    ) -> Result<Option<ResolvedMethod>, NativeError> {
        let lower = match name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            true => std::borrow::Cow::Owned(name.to_ascii_lowercase()),
            false => std::borrow::Cow::Borrowed(name),
        };
        self.find_method_lowercase(class, &lower, invocation)
    }

    /// [`Vm::find_method`] for a name that is lowercase already.
    pub(crate) fn find_method_lowercase(
        &mut self,
        class: &Rc<Class>,
        lower: &str,
        invocation: Invocation,
    ) -> Result<Option<ResolvedMethod>, NativeError> {
        let caller = self.current().and_then(|frame| frame.scope().cloned());
        self.find_method_with_visibility(class, lower, invocation, caller.as_ref(), |vm, method| {
            vm.check_invocation_visibility(method, invocation)
        })
    }

    /// [`Vm::find_method_lowercase`] for a call written `Class::method()`,
    /// `self::`, `parent::` or `static::`: the class's own method, even
    /// where the calling class has a private method of the name (an
    /// instance call `$object->method()` would call that one). PHP raises
    /// the error of a method the caller may not call:
    ///
    /// ```php
    /// class Base { private static function f() {} static function g() { static::f(); } }
    /// class Other extends Base { private static function f() {} }
    /// Other::g();   // Error: Call to private method Other::f() from scope Base
    /// ```
    pub(crate) fn find_static_method_lowercase(
        &mut self,
        class: &Rc<Class>,
        lower: &str,
    ) -> Result<Option<ResolvedMethod>, NativeError> {
        let invocation = Invocation::Method;
        self.find_method_with_visibility(class, lower, invocation, None, |vm, method| {
            vm.check_invocation_visibility(method, invocation)
        })
    }

    pub(super) fn find_method_in_scope(
        &mut self,
        class: &Rc<Class>,
        name: &str,
        scope: Option<&Rc<Class>>,
    ) -> Result<Option<ResolvedMethod>, NativeError> {
        self.find_method_with_visibility(
            class,
            &name.to_ascii_lowercase(),
            Invocation::Method,
            scope,
            |vm, method| vm.check_visibility_in_scope(method, Invocation::Method, scope),
        )
    }

    fn find_method_with_visibility(
        &mut self,
        class: &Rc<Class>,
        lower: &str,
        invocation: Invocation,
        caller: Option<&Rc<Class>>,
        check: impl FnOnce(&Self, &Method) -> Result<(), NativeError>,
    ) -> Result<Option<ResolvedMethod>, NativeError> {
        let caller = caller
            .filter(|_| invocation == Invocation::Method)
            .map(Rc::as_ref);
        let Some(method) = instance_method(class, lower, caller).cloned() else {
            return Ok(None);
        };
        check(self, &method)?;
        if class.kind == ClassKind::Trait && method.is_static {
            self.deprecate_static_trait_method(class, &method.name);
        }
        let scope = declaring_class(class, &method)
            .or_else(|| self.classes.get(&method.declaring))
            .ok_or_else(|| internal_error!("method scope"))?;
        Ok(Some(ResolvedMethod { method, scope }))
    }
    /// Direct static access through a trait also warns when PHP uses
    /// __callStatic. A callback that names the method itself does not:
    /// `array_map('T::m', $list)`.
    pub(super) fn deprecate_static_trait_method(&mut self, class: &Class, name: &str) {
        if self.resolving_callback {
            return;
        }
        self.diagnostic(
            "Deprecated",
            format!(
                "Calling static trait method {}::{name} is deprecated, it should only be called on a class using the trait",
                class.display_name(),
            ),
        );
    }
}

/// The class among `class` and its ancestors that declares `method`.
pub(crate) fn declaring_class(class: &Rc<Class>, method: &Method) -> Option<Rc<Class>> {
    let mut candidate = Some(class);
    while let Some(class) = candidate {
        if class.name == method.declaring {
            return Some(class.clone());
        }
        candidate = class.parent.as_ref();
    }
    None
}
