//! Class declarations use the same ancestry test as instanceof, including intersections.

use phera_bytecode::Type;
use phera_value::Value;

use crate::Vm;
use crate::classes::{Class, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};

const RESOLVED_MULTI: u32 = u32::MAX;
const RESOLVED_SELF: u32 = u32::MAX - 1;
const RESOLVED_STATIC: u32 = u32::MAX - 2;
const RESOLVED_PARENT: u32 = u32::MAX - 3;
const RESOLVED_SLOW: u32 = u32::MAX - 4;

/// Direct check for absolute class, union (`A|B`), intersection (`A&B`), and
/// `self`/`static` declarations using a flat per-`TypeId` resolved-`ClassIndex`
/// cache and precomputed ancestry. DNF declarations (`(A&B)|C`) and unions
/// with relative members use [`Vm::matches_class_type`].
#[inline]
pub(crate) fn fast_class_type_matches(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    declaration: phera_bytecode::TypeId,
    value: &Value,
) -> bool {
    fast_class_type_matches_in(code, classes, function, declaration, value, None)
}

/// Same as [`fast_class_type_matches`], supplying the running frame's called
/// class (`static::`) so `: static` return checks stay in-loop too.
#[inline]
pub(crate) fn fast_class_type_matches_in(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    declaration: phera_bytecode::TypeId,
    value: &Value,
    called: Option<crate::classes::ClassIndex>,
) -> bool {
    let Value::Object(object) = value else {
        return false;
    };
    let class_num = object.class.class_index();
    if class_num == u32::MAX {
        return false;
    }
    let class = classes.class(crate::classes::ClassIndex::from_number(class_num));
    fast_class_type_matches_class(code, classes, function, declaration, class, called)
}

/// Same as [`fast_class_type_matches_in`] when the object's [`Class`] is already resolved.
#[inline]
pub(crate) fn fast_class_type_matches_class(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    declaration: phera_bytecode::TypeId,
    class: &Class,
    called: Option<crate::classes::ClassIndex>,
) -> bool {
    let cache = code.cache(function);
    let idx = declaration.index();
    if let Some(cells) = cache.resolved_type_classes.get()
        && let Some(cell) = cells.get(idx)
    {
        let cached = cell.get();
        if cached != 0 {
            if cached < RESOLVED_SLOW {
                return class
                    .derives_from_index(crate::classes::ClassIndex::from_number(cached - 1));
            }
            return match cached {
                RESOLVED_MULTI => {
                    fast_class_type_matches_multi(code, classes, function, idx, class)
                }
                _ => matches_relative(code, classes, function, class, called, cached),
            };
        }
    }
    fast_class_type_matches_cold(code, classes, function, idx, class, called)
}

#[cold]
#[inline(never)]
fn fast_class_type_matches_cold(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    idx: usize,
    class: &Class,
    called: Option<crate::classes::ClassIndex>,
) -> bool {
    let cache = code.cache(function);
    let unit = code.unit(function);
    let Some(ty) = unit.types.get(idx) else {
        return false;
    };
    let cells = cache.resolved_type_classes.get_or_init(|| {
        (0..unit.types.len())
            .map(|_| std::cell::Cell::new(0))
            .collect()
    });
    if cache.type_scopes.get(idx) != Some(&crate::types::DeclarationScope::Absolute) {
        let bare = ty.display.trim_start_matches('?');
        let tag = match bare {
            "self" => RESOLVED_SELF,
            "static" => RESOLVED_STATIC,
            "parent" => RESOLVED_PARENT,
            _ => RESOLVED_SLOW,
        };
        if let Some(cell) = cells.get(idx) {
            cell.set(tag);
        }
        return matches_relative(code, classes, function, class, called, tag);
    }
    if ty.classes.is_empty() || ty.display.contains('(') {
        if let Some(cell) = cells.get(idx) {
            cell.set(RESOLVED_SLOW);
        }
        return false;
    }
    if ty.classes.len() == 1 {
        let Some(target) = classes.by_key(code.unit_name_key(function, ty.classes[0])) else {
            return false;
        };
        let target = target.index;
        if let Some(cell) = cells.get(idx)
            && target.number() < RESOLVED_SLOW - 1
        {
            cell.set(target.number() + 1);
            cache.note_classes(classes, [target]);
        }
        return class.derives_from_index(target);
    }
    if let Some(cell) = cells.get(idx) {
        cell.set(RESOLVED_MULTI);
    }
    fast_class_type_matches_multi(code, classes, function, idx, class)
}

#[inline]
fn matches_relative(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    class: &Class,
    called: Option<crate::classes::ClassIndex>,
    tag: u32,
) -> bool {
    let target = match tag {
        RESOLVED_SELF => code.facts(function).class(),
        RESOLVED_STATIC => called,
        RESOLVED_PARENT => code
            .facts(function)
            .class()
            .and_then(|scope| classes.class(scope).parent.as_ref())
            .map(|parent| parent.index),
        _ => None,
    };
    target.is_some_and(|target| class.derives_from_index(target))
}

#[inline(never)]
fn fast_class_type_matches_multi(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    idx: usize,
    class: &Class,
) -> bool {
    let unit = code.unit(function);
    let Some(ty) = unit.types.get(idx) else {
        return false;
    };
    let check = |name: &phera_bytecode::NameId| {
        code.unit_type_class_index(function, *name, classes)
            .is_some_and(|target| class.derives_from_index(target))
    };
    if ty.intersection {
        ty.classes.iter().all(check)
    } else {
        ty.classes.iter().any(check)
    }
}

impl Vm {
    /// Checks an object against the compiled type's linked class indices.
    /// General declaration shapes use [`Self::matches_class_type`].
    #[inline]
    pub(crate) fn matches_declared_class_type(
        &self,
        function: FunctionIndex,
        declaration: phera_bytecode::TypeId,
        value: &Value,
    ) -> bool {
        if fast_class_type_matches(&self.code, &self.classes, function, declaration, value) {
            return true;
        }
        self.code
            .unit(function)
            .types
            .get(declaration.index())
            .is_some_and(|ty| self.matches_class_type(value, ty))
    }

    /// Resolve declaration keywords in lexical scope and static against the called class.
    pub(crate) fn matches_class_type(&self, value: &Value, declaration: &Type) -> bool {
        let Value::Object(object) = &*value.deref() else {
            return false;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let context = self.current().and_then(|frame| frame.method());
        self.matches_class_declaration(
            class,
            declaration,
            context.as_ref().map(|context| context.scope.as_ref()),
            context.as_ref().map(|context| context.called.as_ref()),
        )
    }

    /// Class alternatives in a declaration that has no compiled type link
    /// (for example a property's type), including relative and DNF types.
    pub(crate) fn matches_class_declaration(
        &self,
        class: &Class,
        declaration: &Type,
        scope: Option<&Class>,
        called: Option<&Class>,
    ) -> bool {
        let matches = |name: &str| {
            let resolved = match name.trim_matches(['(', ')']) {
                "self" => scope,
                "static" => called,
                "parent" => scope.and_then(|scope| scope.parent.as_deref()),
                name => self.classes.get_ref(name).map(std::rc::Rc::as_ref),
            };
            resolved.is_some_and(|target| class.derives_from_index(target.index))
        };
        let names = declaration.display.trim_start_matches('?').split('|');
        names
            .into_iter()
            .any(|alternative| alternative.split('&').all(matches))
    }
}
