//! Open-world candidates. None of these declarations proves what PHP loaded.
//! Guard before consuming a receiver or argument. On a miss continue at
//! the original instruction, preserving effects and normal diagnostics.
use super::{AnalyzedWorld, declarations::ClassSite};
use phera_bytecode::{facts::*, *};

#[derive(Debug, Clone)]
pub(super) struct GuardedFacts {
    pub sites: Box<[Option<ClassSite>]>,
    // Empty in sealed builds, which already own the same slots.
    pub layouts: Vec<Option<Box<[AotPropSlot]>>>,
}

/// Validate the exact loaded class and its linked root-first storage
/// (including all ancestor declarations, keys, flags and slot indices).
/// A name or leaf test alone is insufficient. Retain normal checks for
/// scope, magic, lazy/unset/uninitialized slots, references and writes.
#[derive(Debug, Clone, Copy)]
pub struct GuardedLayout<'a> {
    pub exact_class: ClassRef,
    pub slots: &'a [AotPropSlot],
}

/// Observations about unique declarations in the image. Even a final
/// declaration needs an identity check when names are open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassCandidates {
    pub declared_final: bool,
    pub discovered_leaf: bool,
    pub single_concrete: Option<ClassRef>,
}

/// Native declaration after successful verification/coercion. Applies
/// only to the indicated loaded declaration and the value at that point.
/// For an object arm, verify the live named bound before relying on its
/// image identity. A subclass is allowed. No PHPDoc is consulted here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclaredType {
    pub mask: SoundMask,
    pub bound: Option<ClassRef>,
}

impl AnalyzedWorld {
    fn declaration(&self, class: ClassRef) -> Option<(&CompiledUnit, &ClassDeclaration)> {
        let site = self.guarded.sites.get(class.0 as usize)?.as_ref()?;
        let u = &self.units[site.unit as usize].unit;
        Some((u, &u.classes[site.class.index()]))
    }

    fn function_at(&self, id: FunctionRef) -> Option<(&CompiledUnit, &Function)> {
        let u = &self.units.get(id.unit.0 as usize)?.unit;
        Some((
            u,
            if id.function == 0 {
                &u.main
            } else {
                u.functions.get(id.function as usize - 1)?
            },
        ))
    }

    pub fn guarded_layout(&self, class: ClassRef) -> Option<GuardedLayout<'_>> {
        let i = class.0 as usize;
        let layout = self.program_facts.classes.get(i)?;
        let slots = if layout.flags.contains(ClassFlags::LAYOUT_EXACT) {
            &layout.slots
        } else {
            self.guarded.layouts.get(i)?.as_ref()?
        };
        Some(GuardedLayout {
            exact_class: class,
            slots,
        })
    }

    fn concrete(&self, base: ClassRef) -> impl Iterator<Item = ClassRef> + '_ {
        std::iter::once(base)
            .chain(self.program_facts.descendants_of(base).iter().copied())
            .filter(|id| {
                let c = &self.program_facts.classes[id.0 as usize];
                c.kind != ClassKind::Interface && !c.flags.contains(ClassFlags::ABSTRACT)
            })
    }

    pub fn class_candidates(&self, base: ClassRef) -> Option<ClassCandidates> {
        let c = self.program_facts.classes.get(base.0 as usize)?;
        if !matches!(c.decl, DeclUniqueness::Unique { .. }) || c.kind == ClassKind::Trait {
            return None;
        }
        let mut concrete = self.concrete(base);
        let single_concrete = concrete
            .next()
            .filter(|id| concrete.next().is_none() && self.declaration(*id).is_some());
        Some(ClassCandidates {
            declared_final: c.flags.contains(ClassFlags::FINAL),
            discovered_leaf: c.descendants == 0,
            single_concrete,
        })
    }

    fn native_type(&self, u: &CompiledUnit, id: TypeId) -> Option<DeclaredType> {
        let ty = u.types.get(id.index())?;
        if ty.intersection || !TypeMask::MIXED.contains(ty.mask) || ty.mask == TypeMask::MIXED {
            return None;
        }
        let mut mask = SoundMask(ty.mask.0);
        let bound = match ty.classes.as_slice() {
            [] => None,
            [name] => {
                let name = u.names.get(name.index())?;
                if matches!(name.as_str(), "self" | "parent" | "static") {
                    return None;
                }
                mask = mask.union(SoundMask::OBJECT);
                Some(super::type_facts::unique_named(&self.program_facts, name)?)
            }
            _ => return None,
        };
        (mask != SoundMask::NONE).then_some(DeclaredType { mask, bound })
    }

    /// Type checked for one supplied argument, before variadic collection.
    pub fn parameter_type(&self, id: FunctionRef, index: usize) -> Option<DeclaredType> {
        let (u, f) = self.function_at(id)?;
        self.native_type(u, f.parameters.get(index)?.ty?)
    }

    /// Type of initialized backing storage under the exact layout guard.
    pub fn slot_type(&self, class: ClassRef, slot: u16) -> Option<DeclaredType> {
        let prop = self.guarded_layout(class)?.slots.get(usize::from(slot))?;
        let (u, d) = self.declaration(prop.declaring)?;
        let name = prop.key.rsplit(|&b| b == 0).next()?;
        let p = d.properties.iter().find(|p| {
            !p.is_static
                && u.names
                    .get(p.name.index())
                    .is_some_and(|s| s.as_bytes() == name)
        })?;
        self.native_type(u, p.ty?)
    }
}
