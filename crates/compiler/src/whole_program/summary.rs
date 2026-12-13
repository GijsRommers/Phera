use super::{
    cha::Body,
    post_opt::{Value, fold},
};
use phera_bytecode::{CompiledUnit, Constant, Reg, TypeMask};

pub(super) struct Summary {
    pub guard: Option<(Reg, TypeMask)>,
    pub value: Value,
    pub folded: usize,
}

/// Only admit exact types. Coercion, missing arguments, reference binding,
/// and attribute diagnostics must run with a real frame.
pub(super) fn specialize(
    units: &[CompiledUnit],
    body: Body,
    arg: Option<Value>,
) -> Option<Summary> {
    let unit = &units[body.unit];
    let f = &unit.functions[body.function.index()];
    if f.dynamic_scope
        || f.is_generator
        || f.observes_arguments
        || f.returns_reference
        || f.captures != 0
        || !f.handlers.is_empty()
        || f.parameters.len() < usize::from(arg.is_some())
        || f.parameters
            .iter()
            .skip(usize::from(arg.is_some()))
            .any(|p| !p.has_default || p.ty.is_some() || p.by_reference || p.variadic)
        || unit
            .function_metadata
            .get(body.function.index())
            .is_some_and(|m| !m.declaration.attributes.is_empty())
    {
        return None;
    }
    let mask = |id: phera_bytecode::TypeId| unit.types[id.index()].mask;
    let mut guard = None;
    let mut arg = arg;
    if arg.is_some()
        && let Some(p) = f.parameters.first()
    {
        if p.by_reference || p.has_default || p.variadic {
            return None;
        }
        let accepted = p.ty.map_or(TypeMask::MIXED, mask);
        match arg.as_mut()? {
            Value::Argument(reg, ty) => {
                ty.0 &= accepted.0;
                if ty.0 == 0 {
                    return None;
                }
                guard = Some((*reg, *ty));
            }
            Value::Literal(Constant::Array(_)) => return None,
            literal if !accepted.contains(literal.mask()) => return None,
            _ => {}
        }
    }
    let (value, folded) = fold(unit, f, arg.clone()).or_else(|| {
        // The non-null arm of a coalescing expression often returns the
        // parameter unchanged. Keep null on the original call path.
        let Value::Argument(reg, mut ty) = arg? else {
            return None;
        };
        ty.0 &= !TypeMask::NULL.0;
        if ty.0 == 0 {
            return None;
        }
        guard = Some((reg, ty));
        fold(unit, f, Some(Value::Argument(reg, ty)))
    })?;
    if let Some(ret) = f.return_type {
        let accepted = mask(ret);
        if !accepted.contains(value.mask()) {
            if let (Value::Argument(..), Some((_, ty))) = (&value, &mut guard) {
                ty.0 &= accepted.0;
                if ty.0 == 0 {
                    return None;
                }
            } else {
                return None;
            }
        }
    }
    Some(Summary {
        guard,
        value,
        folded,
    })
}
