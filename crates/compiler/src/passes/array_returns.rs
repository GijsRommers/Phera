//! Reuse a successful isset read in an immediate by-value return.
//!
//! ```php
//! if (isset($this->entries[$key])) { return $this->entries[$key]; }
//! ```
//!
//! A quiet fetch leaves the element in the tested register on a hit.
//! The miss still jumps to the original cleanup and remaining body.
//! This is only equivalent for a plain array and a key that cannot warn:
//! an ArrayAccess object, a hook or a magic property can observe both reads.

use phera_bytecode::{
    ClassDeclaration, ClassKind, CompiledUnit, FetchMode, Function, Instruction as I, PathBase,
    Step, Type, TypeMask,
};

pub(super) fn rewrite(unit: &mut CompiledUnit) {
    for class in &unit.classes {
        // Check the whole class after lowering. Even an unset declared
        // property can enter magic, including magic supplied by a subclass.
        if class.kind != ClassKind::Class
            || !class.is_final
            || class.parent.is_some()
            || !class.traits.is_empty()
            || class.methods.iter().any(|method| {
                let name = &unit.names[method.name.index()];
                name.eq_ignore_ascii_case("__isset") || name.eq_ignore_ascii_case("__get")
            })
        {
            continue;
        }
        for method in &class.methods {
            if !method.is_static && !method.is_abstract {
                reuse_hit(
                    &mut unit.functions[method.function.index()],
                    class,
                    &unit.types,
                );
            }
        }
    }
}

fn reuse_hit(body: &mut Function, class: &ClassDeclaration, types: &[Type]) {
    // At entry a required value parameter still has its declared type.
    let [
        I::Fetch {
            dst,
            path,
            mode: FetchMode::Isset,
        },
        I::JumpIfNull { value, .. },
        I::Clear { reg },
        I::Fetch {
            dst: read,
            path: second,
            mode: FetchMode::Read,
        },
        I::Return { src },
        ..,
    ] = &*body.instructions
    else {
        return;
    };
    if body.returns_reference
        || body.is_generator
        || body.dynamic_scope
        || !body.handlers.is_empty()
        || body.iterators != 0
        || dst.index() < body.locals.len()
        || dst != value
        || dst != reg
        || dst != read
        || dst != src
    {
        return;
    }
    let tested = &body.paths[path.index()];
    let [Step::Property(name), Step::Index(key)] = tested.steps.as_slice() else {
        return;
    };
    if !matches!(tested.base, PathBase::This { .. }) || tested != &body.paths[second.index()] {
        return;
    }
    let Some(param) = body.parameters.get(key.index()) else {
        return;
    };
    if param.by_reference
        || param.has_default
        || param.variadic
        || !param.ty.is_some_and(|id| {
            let ty = &types[id.index()];
            ty.classes.is_empty()
                && ty.mask.0 != 0
                && TypeMask::STRING.union(TypeMask::INT).contains(ty.mask)
        })
        || !class.properties.iter().any(|p| {
            p.name == *name
                && !p.is_static
                && p.hooks.is_none()
                && p.metadata.attributes.is_empty()
                && p.ty.is_some_and(|id| {
                    let ty = &types[id.index()];
                    ty.classes.is_empty() && ty.mask == TypeMask::ARRAY
                })
        })
    {
        return;
    }
    // A backedge to the test could follow a reassignment of the key.
    let entries = super::optimize::BlockBoundaries::new(body);
    if (0..5).any(|at| entries.contains(at)) {
        return;
    }
    body.instructions[0] = I::Fetch {
        dst: *dst,
        path: *path,
        mode: FetchMode::Quiet,
    };
    body.instructions[2] = I::Nop;
    body.instructions[3] = I::Nop;
    super::optimize::compact_nops(body);
}
