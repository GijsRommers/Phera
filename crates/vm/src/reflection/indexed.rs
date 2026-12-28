//! Read a single reflector from a temporary list, e.g. `getAttributes(Tag::class)[0]`.
//! The objects themselves must all be allocated, in order, even though only one
//! escapes. Their IDs and the order in which the other IDs return are visible.

use std::rc::Rc;

use phera_bytecode::{FetchMode, Instruction as I, MethodSite, Reg, SiteArgument};
use phera_extension_api::reflection::{ClassInfo, FunctionInfo, MemberInfo, ReflectorKind};
use phera_value::{Object, Value};

use super::ReflectionCache;
use super::literals::bound_reflector;
use crate::calls::execution_loop::Machine;
use crate::classes::ClassIndex;
use crate::fast::holds_plain;

const INLINE: usize = 4;

#[derive(Clone, Copy)]
enum ListKind {
    Attributes,
    Properties,
}

/// Fits in the spare bytes of a quiet method site. Both the resolved native
/// method and the following instructions are invariant at that site.
#[derive(Clone, Copy)]
pub(crate) struct Indexed {
    key: Reg,
    dst: Reg,
    offset: u8,
    kind: ListKind,
}

impl Indexed {
    pub(crate) fn resolve(
        declaring: &str,
        name: &str,
        site: &MethodSite,
        array: Reg,
        code: &[I],
    ) -> Option<Self> {
        // The temporary receiver would otherwise be released before its
        // result array, changing the order in which object IDs return.
        if site.receiver_taken || site.arguments > 1 {
            return None;
        }
        let kind = match (declaring, name) {
            (
                "ReflectionClass"
                | "ReflectionProperty"
                | "ReflectionClassConstant"
                | "ReflectionFunctionAbstract"
                | "ReflectionMethod"
                | "ReflectionFunction",
                "getAttributes",
            ) => ListKind::Attributes,
            ("ReflectionClass", "getProperties") => ListKind::Properties,
            _ => return None,
        };
        let [
            I::LoadInt { dst: key, value },
            I::FetchIndex {
                dst,
                base: source,
                index,
                mode: FetchMode::Read | FetchMode::Quiet,
                ..
            },
            I::Clear { reg },
            ..,
        ] = *code.get(site.after.index()..)?
        else {
            return None;
        };
        if source != array
            || reg != array
            || index != key
            || array == key
            || dst == array
            || dst == key
        {
            return None;
        }
        let offset = u8::try_from(value).ok()?;
        (usize::from(offset) < INLINE).then_some(Self {
            key,
            dst,
            offset,
            kind,
        })
    }
}

impl Machine<'_> {
    /// On any miss the call and its index read still run, including warnings.
    #[inline(never)]
    pub(crate) fn indexed_reflector(
        &mut self,
        Indexed {
            key,
            dst,
            offset,
            kind,
        }: Indexed,
        sent: &[SiteArgument],
        receiver: &Object,
        array: Reg,
        cache: &ReflectionCache,
        base: usize,
    ) -> Option<()> {
        if self.ids.has_due() || self.ids.holds_released() {
            return None;
        }
        // These registers are overwritten at different points in the
        // original sequence. Never move a release that might call PHP.
        for register in [array, key, dst] {
            let old = self.registers.stored_at(base + register.index())?;
            if !holds_plain(old) && !matches!(old, Some(Value::String(_))) {
                return None;
            }
        }
        let filter = match sent {
            [] => &Value::Null,
            [arg] => self
                .registers
                .stored_at(base + arg.register().index())?
                .as_ref()?,
            _ => return None,
        };
        let state = receiver.native.try_borrow().ok()?;
        let state = state.as_ref()?;
        let selected = match kind {
            ListKind::Attributes => {
                let filter = match filter {
                    Value::Null => None,
                    value => Some(value.as_str_bytes()?),
                };
                let attributes = if let Some(class) = state.downcast_ref::<Rc<ClassInfo>>() {
                    // Core classes may supply synthetic attributes.
                    if class.extension.is_some() || class.name == "stdClass" {
                        return None;
                    }
                    &class.attributes
                } else if let Some(function) = state.downcast_ref::<Rc<FunctionInfo>>() {
                    &function.attributes
                } else {
                    &state.downcast_ref::<Rc<MemberInfo>>()?.attributes
                };
                let matches = attributes
                    .iter()
                    .filter(|a| filter.is_none_or(|f| f.eq_ignore_ascii_case(a.name.as_bytes())));
                select(matches.map(Some), offset, |info| {
                    bound_reflector(
                        self.classes,
                        ReflectorKind::Attribute,
                        std::slice::from_ref(&info.name_value),
                        info.clone(),
                    )
                })?
            }
            ListKind::Properties => {
                let filter = match filter {
                    Value::Null => None,
                    Value::Int(mask) => Some(*mask),
                    _ => return None,
                };
                let class = state.downcast_ref::<Rc<ClassInfo>>()?;
                let properties = cache.properties_ref(ClassIndex::from_number(class.id))?;
                let matches = properties
                    .iter()
                    .filter(|p| filter.is_none_or(|mask| p.modifiers & mask != 0));
                let named = matches.map(|p| Some((p, p.property_names.as_ref()?)));
                select(named, offset, |(property, names)| {
                    bound_reflector(
                        self.classes,
                        ReflectorKind::Property,
                        names,
                        property.clone(),
                    )
                })?
            }
        };
        drop(self.registers.take_defined(base + array.index()));
        self.registers
            .put(base + key.index(), Value::Int(i64::from(offset)));
        self.registers.put(base + dst.index(), selected);
        Some(())
    }
}

/// A short list fits on the stack. Establish the hit and bound first, so
/// neither a missing key nor a large result consumes any object IDs.
/// All entries have the same verified layout. Check for missing names
/// before allocating any of them, so a decline cannot perturb ID reuse.
#[inline]
fn select<T: Copy>(
    mut matches: impl Iterator<Item = Option<T>>,
    offset: u8,
    mut make: impl FnMut(T) -> Option<Value>,
) -> Option<Value> {
    let first = matches.next()??;
    let Some(second) = matches.next() else {
        return if offset == 0 { make(first) } else { None };
    };
    let mut items = [first; INLINE];
    items[1] = second?;
    let mut count = 2;
    for item in matches {
        *items.get_mut(count)? = item?;
        count += 1;
    }
    let offset = usize::from(offset);
    if offset >= count {
        return None;
    }
    let mut objects = [const { None }; INLINE];
    for (slot, &item) in objects.iter_mut().zip(&items[..count]) {
        *slot = Some(make(item)?);
    }
    objects[offset].take()
}
