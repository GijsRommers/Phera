//! Lexical closures use identity; callable wrappers compare targets.
//! For example, `strlen(...) == strlen(...)` is true.

use phera_value::Shared;
use std::rc::Rc;

use crate::closures::ClosureState;

/// PHP compares fake closure metadata without comparing captures or mutable static variables.
pub(crate) fn same_callable(left: &phera_value::Object, right: &phera_value::Object) -> bool {
    let left = left.native.borrow();
    let right = right.native.borrow();
    let left = left
        .as_ref()
        .and_then(|value| value.downcast_ref::<crate::closures::ClosureState>());
    let right = right
        .as_ref()
        .and_then(|value| value.downcast_ref::<crate::closures::ClosureState>());
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    if left.origin != crate::closures::ClosureOrigin::Callable
        || right.origin != crate::closures::ClosureOrigin::Callable
        || !same_function(left, right)
    {
        return false;
    }
    match (&left.context, &right.context) {
        (None, None) => true,
        (Some(left), Some(right)) => {
            let same_receiver = match (&left.receiver, &right.receiver) {
                (None, None) => true,
                (Some(left), Some(right)) => Shared::ptr_eq(left, right),
                _ => false,
            };
            same_receiver
                && Rc::ptr_eq(&left.scope, &right.scope)
                && Rc::ptr_eq(&left.called, &right.called)
        }
        _ => false,
    }
}

/// Whether two closures are of one function: by its name, as PHP compares
/// them.
fn same_function(left: &ClosureState, right: &ClosureState) -> bool {
    match (&left.described, &right.described) {
        (Some(left), Some(right)) => {
            left.name.eq_ignore_ascii_case(&right.name)
                && implementation(&left.target) == implementation(&right.target)
        }
        _ => left.user_function().is_some() && left.user_function() == right.user_function(),
    }
}

/// A user function and an internal function cannot compare as the same implementation.
#[derive(PartialEq, Eq)]
enum Implementation {
    Php,
    Internal,
}

fn implementation(target: &crate::calls::call_state::CallTarget) -> Option<Implementation> {
    use crate::calls::call_state::CallTarget;
    match target {
        CallTarget::User { .. } => Some(Implementation::Php),
        CallTarget::Native(_) | CallTarget::Intrinsic(_) => Some(Implementation::Internal),
        CallTarget::Method { method, .. } => match method.body {
            crate::classes::MethodBody::User(_) => Some(Implementation::Php),
            crate::classes::MethodBody::Native(_)
            | crate::classes::MethodBody::Closure(_)
            | crate::classes::MethodBody::Enum(_) => Some(Implementation::Internal),
        },
        CallTarget::Closure(_) => None,
        CallTarget::Magic(_) => Some(Implementation::Php),
    }
}
