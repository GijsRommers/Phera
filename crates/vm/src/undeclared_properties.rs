//! Properties that the class does not declare, through the site of the path
//! that names them.
//!
//! ```php
//! while ($row = $result->fetch_object()) {   // stdClass
//!     $total += $row->price;                 // the same place in every row
//! }
//! ```
//!
//! The site ([`PropSite::undeclared`]) says that the running scope reaches
//! the property without a magic method or a message, and where among an
//! object's undeclared properties it was found last. That place is looked at
//! before the keys are searched, so objects made alike need no search.

use phera_bytecode::{NameId, Step};
use phera_value::{ArrayKey, Object, Value};

use crate::classes::{Class, ClassIndex, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::unit_caches::{PropSite, PropSiteCell, SiteRecord, UnitCache};

/// An undeclared property of the objects that a path's site describes.
#[derive(Clone, Copy)]
pub(crate) struct Undeclared<'a> {
    key: &'a ArrayKey,
    cell: &'a PropSiteCell,
    /// What `cell` holds.
    site: PropSite,
}

impl<'a> Undeclared<'a> {
    /// Property `name` of the file of `cache`, which `site`, in `cell`, says
    /// can be reached.
    #[inline(always)]
    pub(crate) fn new(
        cache: &'a UnitCache,
        name: NameId,
        cell: &'a PropSiteCell,
        site: PropSite,
    ) -> Option<Self> {
        let key = &cache.names.get(name.index())?.key;
        Some(Self { key, cell, site })
    }

    /// Lends the property to `read`, or `None` when the object does not have
    /// it. No answer for a PHP reference.
    #[inline(always)]
    pub(crate) fn read<T>(
        self,
        object: &Object,
        read: impl FnOnce(Option<&Value>) -> T,
    ) -> Option<T> {
        object.with_properties(|properties| {
            match properties.other_near(self.key, self.site.position()) {
                Some((_, Value::Reference(_))) => None,
                Some((position, value)) => {
                    self.site.note_position(self.cell, position);
                    Some(read(Some(value)))
                }
                None => Some(read(None)),
            }
        })?
    }

    /// Writes the property, creating it if need be. `false`, with nothing
    /// changed, for a PHP reference; with `ASKS` also when the release of
    /// what the property holds would run PHP code.
    #[inline(always)]
    pub(crate) fn write<const ASKS: bool>(self, object: &Object, value: Value) -> bool {
        // What the property held goes once the object is no longer lent.
        let old = object.update(|properties| {
            match properties.other_near_mut(self.key, self.site.position()) {
                Some((_, Value::Reference(_))) => return None,
                Some((_, place)) if ASKS && place.release_runs_code() => return None,
                Some((position, place)) => {
                    self.site.note_position(self.cell, position);
                    return Some(std::mem::replace(place, value));
                }
                None => {}
            }
            properties.insert(self.key.clone(), value);
            Some(Value::Null)
        });
        matches!(old, Some(Some(_)))
    }

    /// Changes the property from one integer to the other that `change`
    /// gives, with what the program gets. No answer, with nothing changed,
    /// for a property that holds no integer or when `change` gives none.
    #[inline(always)]
    pub(crate) fn change_integer(
        self,
        object: &Object,
        change: impl FnOnce(i64) -> Option<(i64, i64)>,
    ) -> Option<i64> {
        object.update(|properties| {
            let (position, place) = properties.other_near_mut(self.key, self.site.position())?;
            let Value::Int(integer) = place else {
                return None;
            };
            let (next, result) = change(*integer)?;
            *integer = next;
            self.site.note_position(self.cell, position);
            Some(result)
        })?
    }
}

/// The name of the property that a path ends with, for a path that a site
/// describes: `$row->id`, and `$rows[$i]->id` once the object is found.
#[inline(always)]
pub(crate) fn named_last(steps: &[Step]) -> Option<NameId> {
    match steps {
        [Step::Property(name)] | [Step::Index(_), Step::Property(name)] => Some(*name),
        _ => None,
    }
}

/// Fills `cell` for property `name` of `function`'s file, when `object`'s
/// class does not declare it and `scope` can read or write it without a magic
/// method, a native handler or a message. The object is not a lazy one.
#[cold]
#[inline(never)]
pub(crate) fn fill_undeclared(
    (code, classes): (&CodeTable, &ClassTable),
    function: FunctionIndex,
    object: &Object,
    name: NameId,
    scope: Option<ClassIndex>,
    cell: &PropSiteCell,
) -> Option<PropSite> {
    let accesses = accesses(code, function, object, name, scope)?;
    let class = SiteRecord::address(&object.class);
    let scope_bits = PropSite::scope_bits(scope);
    let last = cell.get();
    // The magic method that this access calls stays known.
    if last.is_magic()
        && last.class == class
        && last.scope_flags & PropSite::SCOPE_MASK == scope_bits
    {
        return None;
    }
    let site = PropSite::undeclared(class, scope_bits, accesses);
    cell.set(site);
    code.cache(function)
        .note_receiver(classes, crate::unit_caches::classes_of(object, scope));
    Some(site)
}

/// How a site can reach the property ([`PropSite::READS`],
/// [`PropSite::WRITES`]).
fn accesses(
    code: &CodeTable,
    function: FunctionIndex,
    object: &Object,
    name: NameId,
    scope: Option<ClassIndex>,
) -> Option<u16> {
    let class = object.class.as_any().downcast_ref::<Class>()?;
    let table = class.property_table();
    // Declared, but not visible here.
    if table
        .resolve(code.unit_prop_key(function, name), scope)
        .is_some()
    {
        return None;
    }
    let text = code.unit(function).names.get(name.index())?;
    if text.starts_with('\0') {
        return None;
    }
    let reads = u16::from(table.allows_dynamic_read()) * PropSite::READS;
    let writes = u16::from(table.allows_dynamic_write()) * PropSite::WRITES;
    (reads | writes != 0).then_some(reads | writes)
}
