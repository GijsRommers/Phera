//! A layout describes storage. It does not by itself prove dispatch,
//! visibility, initialization, or even that this declaration was loaded.
use super::super::hierarchy::declared_method;
use super::*;

impl Context<'_> {
    fn declaration(&self, id: ClassRef) -> Result<(&CompiledUnit, &ClassDeclaration), Rejection> {
        let site = self.sites[id.0 as usize].ok_or(Rejection::Declaration)?;
        let unit = &self.units[site.unit as usize].unit;
        Ok((unit, &unit.classes[site.class.index()]))
    }

    fn class(&self, id: ClassRef) -> Result<(), Rejection> {
        let layout = &self.program.classes[id.0 as usize];
        let (_, d) = self.declaration(id)?;
        if !d.traits.is_empty() || d.kind == ClassKind::Trait {
            return Err(Rejection::Trait);
        }
        if !matches!(layout.decl, DeclUniqueness::Unique { hoisted: true, .. }) {
            return Err(Rejection::Declaration);
        }
        if !layout.flags.contains(ClassFlags::LAYOUT_EXACT) {
            return Err(Rejection::Layout);
        }
        if d.is_readonly {
            return Err(Rejection::Readonly);
        }
        let magic = ClassFlags::MAGIC_CALL
            .union(ClassFlags::MAGIC_CALL_STATIC)
            .union(ClassFlags::MAGIC_GET)
            .union(ClassFlags::MAGIC_SET)
            .union(ClassFlags::DYNAMIC_PROPS);
        if layout.flags.0 & magic.0 != 0 {
            return Err(Rejection::Magic);
        }
        Ok(())
    }

    pub(super) fn family(&self, class: ClassRef) -> Result<(), Rejection> {
        if !self.program.audit.holds.contains(SEALED) {
            return Err(Rejection::OpenWorld);
        }
        let mut current = Some(class);
        while let Some(id) = current {
            self.class(id)?;
            current = self.program.classes[id.0 as usize].parent;
        }
        for &child in self.program.descendants_of(class) {
            self.class(child)?;
        }
        Ok(())
    }

    pub(super) fn method(
        &self,
        class: ClassRef,
        u: &CompiledUnit,
        m: &MethodDeclaration,
    ) -> Result<(), Rejection> {
        if m.visibility != Visibility::Public || m.is_abstract {
            return Err(Rejection::Visibility);
        }
        let name = u
            .names
            .get(m.name.index())
            .ok_or(Rejection::Declaration)?
            .to_ascii_lowercase();
        if name.starts_with("__") {
            return Err(Rejection::Magic);
        }
        let layout = &self.program.classes[class.0 as usize];
        // An ancestor's private method can win in its lexical scope even
        // when this declaration is public.
        let mut parent = layout.parent;
        while let Some(id) = parent {
            let ancestor = &self.program.classes[id.0 as usize];
            if declared_method(ancestor, &name)
                .is_some_and(|m| m.flags.contains(MethodFlags::PRIVATE))
            {
                return Err(Rejection::Visibility);
            }
            parent = ancestor.parent;
        }
        for child in self.program.descendants_of(class) {
            if declared_method(&self.program.classes[child.0 as usize], &name).is_some() {
                return Err(Rejection::Override);
            }
        }
        Ok(())
    }

    /// The family check excludes trait composition, hooks and redeclarations
    /// throughout the hierarchy. Every descendant thus has the same prefix.
    pub(super) fn property(
        &self,
        scope: ClassRef,
        name: &str,
        is_static: bool,
    ) -> Result<Option<u16>, Rejection> {
        let layout = &self.program.classes[scope.0 as usize];
        let (declaring, slot) = if is_static {
            (scope, None)
        } else {
            let (i, prop) = layout
                .slots
                .iter()
                .enumerate()
                .find(|(_, p)| p.key.rsplit(|&b| b == 0).next() == Some(name.as_bytes()))
                .ok_or(Rejection::Layout)?;
            (
                prop.declaring,
                Some(u16::try_from(i).map_err(|_| Rejection::Layout)?),
            )
        };
        let (u, decl) = self.declaration(declaring)?;
        let p = decl
            .properties
            .iter()
            .find(|p| {
                p.is_static == is_static && u.names.get(p.name.index()).is_some_and(|n| n == name)
            })
            .ok_or(Rejection::Layout)?;
        if p.hooks.is_some() {
            return Err(Rejection::Layout);
        }
        if p.is_readonly {
            return Err(Rejection::Readonly);
        }
        if p.set_visibility.is_some() || (p.visibility == Visibility::Private && declaring != scope)
        {
            return Err(Rejection::Visibility);
        }
        if p.ty.is_some() && p.default.is_none() {
            return Err(Rejection::Uninitialized);
        }
        Ok(slot)
    }
}
