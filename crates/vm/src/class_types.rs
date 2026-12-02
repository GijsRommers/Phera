//! Class declarations use the same ancestry test as instanceof, including intersections.

use phera_bytecode::Type;
use phera_value::Value;

use crate::Vm;
use crate::classes::ClassTable;
use crate::code_table::{CodeTable, FunctionIndex};

const RESOLVED_MULTI: u32 = u32::MAX;
const RESOLVED_SELF: u32 = u32::MAX - 1;
const RESOLVED_STATIC: u32 = u32::MAX - 2;
const RESOLVED_SLOW: u32 = u32::MAX - 3;

/// Direct check for absolute class, union (`A|B`), intersection (`A&B`), and
/// `self`/`static` declarations using a flat per-`TypeId` resolved-`ClassIndex`
/// cache and precomputed flat `Class::ancestor_indices`. DNF declarations
/// (`(A&B)|C`), `parent`, and class aliases return `false` so callers can fall
/// back to [`Vm::matches_class_type`].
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
    class: &crate::classes::Class,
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
                RESOLVED_SELF => code
                    .facts(function)
                    .class()
                    .is_some_and(|scope| class.derives_from_index(scope)),
                RESOLVED_STATIC => called.is_some_and(|target| class.derives_from_index(target)),
                RESOLVED_MULTI => {
                    fast_class_type_matches_multi(code, classes, function, idx, class)
                }
                _ => false,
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
    class: &crate::classes::Class,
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
            _ => RESOLVED_SLOW,
        };
        if let Some(cell) = cells.get(idx) {
            cell.set(tag);
        }
        return match tag {
            RESOLVED_SELF => code
                .facts(function)
                .class()
                .is_some_and(|scope| class.derives_from_index(scope)),
            RESOLVED_STATIC => called.is_some_and(|target| class.derives_from_index(target)),
            _ => false,
        };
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
        if let Some(cell) = cells.get(idx)
            && target.index.number() < RESOLVED_SLOW - 1
        {
            cell.set(target.index.number() + 1);
        }
        return class.derives_from_index(target.index);
    }
    if let Some(cell) = cells.get(idx) {
        cell.set(RESOLVED_MULTI);
    }
    fast_class_type_matches_multi(code, classes, function, idx, class)
}

#[inline(never)]
fn fast_class_type_matches_multi(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    idx: usize,
    class: &crate::classes::Class,
) -> bool {
    let unit = code.unit(function);
    let Some(ty) = unit.types.get(idx) else {
        return false;
    };
    let check = |name: &phera_bytecode::NameId| {
        classes
            .by_key(code.unit_name_key(function, *name))
            .is_some_and(|target| class.derives_from_index(target.index))
    };
    if ty.intersection {
        ty.classes.iter().all(check)
    } else {
        ty.classes.iter().any(check)
    }
}

impl Vm {
    /// Checks an object against a compiled declaration directly via `NameKey`
    /// and `Class::derives_from`, falling back to [`Self::matches_class_type`]
    /// for relative keywords, DNF types, class aliases, and deep hierarchies.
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
        let Some(class) = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
        else {
            return false;
        };
        let context = self.current().and_then(|frame| frame.method());
        let context = context.as_ref();
        let matches = |name: &str| {
            let resolved = match name.trim_matches(['(', ')']) {
                "self" => context.map(|context| context.scope.name.as_str()),
                "static" => context.map(|context| context.called.name.as_str()),
                "parent" => context
                    .and_then(|context| context.scope.parent.as_ref())
                    .map(|parent| parent.name.as_str()),
                name => Some(name),
            };
            resolved.is_some_and(|name| {
                class.matches_declaration(name) || self.alias_matches(class, name)
            })
        };
        let names = declaration.display.trim_start_matches('?').split('|');
        names
            .into_iter()
            .any(|alternative| alternative.split('&').all(matches))
    }
}
