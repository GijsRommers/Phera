//! Repeated `new ReflectionClass(User::class)` shares immutable declaration snapshots.

use std::rc::Rc;

use foldhash::HashMap;
use phera_extension_api::NativeError;
use phera_extension_api::reflection::{
    ClassInfo, FunctionInfo, FunctionTarget, MemberKind, Members, MethodHandle, PropertyHandle,
    PropertyHookKind,
};

use crate::{
    Vm,
    classes::{Class, ClassIndex},
};

// Bound the scan just as Methods::short_lookup does for computed calls.
const SHORT_METHODS: usize = 8;

#[derive(Default, Clone)]
pub(crate) struct ReflectionCache {
    /// By the class's number, up to the highest one that was reflected.
    /// Each is shared with the snapshots of a request that reflected it.
    classes: Vec<Option<Rc<ReflectedClass>>>,
    functions: HashMap<FunctionKey, Rc<FunctionInfo>>,
}

#[derive(Default, Clone)]
struct ReflectedClass {
    info: Option<Rc<ClassInfo>>,
    methods: Option<Members>,
    /// The reflected function of each method by linked class position,
    /// made when a `ReflectionMethod` of it is first made
    /// (`FunctionTarget::Member`).
    method_functions: Vec<Option<Rc<FunctionInfo>>>,
    /// Only large classes need a second index for methods asked for by name.
    named_methods: HashMap<Box<str>, Rc<FunctionInfo>>,
    properties: Option<Members>,
    constants: Option<Members>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum FunctionKey {
    Named(String),
    PropertyHook(PropertyHandle, PropertyHookKind),
}

impl ReflectedClass {
    fn members(&self, kind: MemberKind) -> Option<&Members> {
        match kind {
            MemberKind::Method => self.methods.as_ref(),
            MemberKind::Property => self.properties.as_ref(),
            MemberKind::Constant => self.constants.as_ref(),
        }
    }

    fn members_mut(&mut self, kind: MemberKind) -> &mut Option<Members> {
        match kind {
            MemberKind::Method => &mut self.methods,
            MemberKind::Property => &mut self.properties,
            MemberKind::Constant => &mut self.constants,
        }
    }
}

impl ReflectionCache {
    fn class(&self, index: ClassIndex) -> Option<&ReflectedClass> {
        self.classes.get(index.number() as usize)?.as_deref()
    }

    pub(crate) fn info(&self, index: ClassIndex) -> Option<Rc<ClassInfo>> {
        self.info_ref(index).cloned()
    }
    pub(super) fn info_ref(&self, index: ClassIndex) -> Option<&Rc<ClassInfo>> {
        self.class(index)?.info.as_ref()
    }
    pub(crate) fn named_function(&self, name: &str) -> Option<Rc<FunctionInfo>> {
        self.functions
            .get(&FunctionKey::Named(name.to_ascii_lowercase()))
            .cloned()
    }
    /// The method reflected before under this name, in any case.
    pub(crate) fn named_method(&self, class: ClassIndex, name: &str) -> Option<&Rc<FunctionInfo>> {
        self.method_by_bytes(class, name.as_bytes())
    }

    pub(super) fn method_by_bytes(
        &self,
        class: ClassIndex,
        name: &[u8],
    ) -> Option<&Rc<FunctionInfo>> {
        let entry = self.class(class)?;
        let methods = &entry.named_methods;
        if methods.is_empty() && entry.method_functions.len() <= SHORT_METHODS {
            return entry
                .method_functions
                .iter()
                .flatten()
                .find(|f| f.name.as_bytes().eq_ignore_ascii_case(name));
        }
        let name = std::str::from_utf8(name).ok()?;
        if name.bytes().all(|byte| !byte.is_ascii_uppercase()) {
            return methods.get(name);
        }
        let mut buffer = [0; 64];
        if let Some(bytes) = buffer.get_mut(..name.len()) {
            bytes.copy_from_slice(name.as_bytes());
            bytes.make_ascii_lowercase();
            if let Ok(name) = std::str::from_utf8(bytes) {
                return methods.get(name);
            }
        }
        methods.get(name.to_ascii_lowercase().as_str())
    }
    /// Each method in the class's member list with its reflected function,
    /// if that was made.
    pub(super) fn method_functions(
        &self,
        index: ClassIndex,
    ) -> Option<(&Members, &[Option<Rc<FunctionInfo>>])> {
        let class = self.class(index)?;
        Some((class.methods.as_ref()?, &class.method_functions))
    }
    pub(crate) fn properties(&self, index: ClassIndex) -> Option<Members> {
        self.properties_ref(index).cloned()
    }
    pub(super) fn properties_ref(&self, index: ClassIndex) -> Option<&Members> {
        self.class(index)?.properties.as_ref()
    }
}

impl Vm {
    fn reflection_cache_mut(&mut self) -> &mut ReflectionCache {
        Rc::make_mut(self.reflection_cache.get_or_insert_with(Rc::default))
    }

    fn reflected_class_cache_mut(&mut self, index: ClassIndex) -> &mut ReflectedClass {
        let classes = &mut self.reflection_cache_mut().classes;
        let number = index.number() as usize;
        if classes.len() <= number {
            classes.resize(number + 1, None);
        }
        Rc::make_mut(classes[number].get_or_insert_default())
    }

    pub(super) fn cached_class_info(&mut self, class: &Class) -> Rc<ClassInfo> {
        if let Some(info) = self
            .reflection_cache
            .as_deref()
            .and_then(|cache| cache.class(class.index))
            .and_then(|entry| entry.info.as_ref())
        {
            return info.clone();
        }
        let info = Rc::new(self.reflection_class_info(class));
        self.reflected_class_cache_mut(class.index).info = Some(info.clone());
        info
    }

    pub(super) fn cached_members(&mut self, class: &Class, kind: MemberKind) -> Members {
        if let Some(members) = self
            .reflection_cache
            .as_deref()
            .and_then(|cache| cache.class(class.index))
            .and_then(|entry| entry.members(kind))
        {
            return members.clone();
        }
        let members = match kind {
            MemberKind::Method => self.reflection_methods(class),
            MemberKind::Property => self.reflection_properties(class),
            MemberKind::Constant => self.reflection_constants(class),
        };
        let members = Rc::new(members.into_iter().map(Rc::new).collect());
        *self
            .reflected_class_cache_mut(class.index)
            .members_mut(kind) = Some(Rc::clone(&members));
        members
    }

    pub(super) fn cached_function(
        &mut self,
        target: &FunctionTarget,
    ) -> Result<Rc<FunctionInfo>, NativeError> {
        let key = match target {
            FunctionTarget::Named(name) => FunctionKey::Named(name.to_ascii_lowercase()),
            FunctionTarget::Method { class, name } => {
                let class = self
                    .classes
                    .get_ref(class)
                    .ok_or_else(|| super::exception(format!("Class \"{class}\" does not exist")))?
                    .index;
                return self.reflected_method(target, class, name);
            }
            FunctionTarget::LinkedMethod { class, name } => {
                return self.reflected_method(target, ClassIndex::from_number(*class), name);
            }
            FunctionTarget::PropertyHook { property, kind } => {
                FunctionKey::PropertyHook(*property, *kind)
            }
            FunctionTarget::Member(handle) => return self.member_function(*handle),
            FunctionTarget::Closure(_) | FunctionTarget::ClosureInvoke(_) => {
                return self.reflection_function(target).map(Rc::new);
            }
        };
        if let Some(info) = self
            .reflection_cache
            .as_deref()
            .and_then(|cache| cache.functions.get(&key))
        {
            return Ok(info.clone());
        }
        let info = Rc::new(self.reflection_function(target)?);
        self.reflection_cache_mut()
            .functions
            .insert(key, info.clone());
        Ok(info)
    }

    fn reflected_method(
        &mut self,
        target: &FunctionTarget,
        class: ClassIndex,
        name: &str,
    ) -> Result<Rc<FunctionInfo>, NativeError> {
        if let Some(info) = self
            .reflection_cache
            .as_deref()
            .and_then(|cache| cache.named_method(class, name))
        {
            return Ok(info.clone());
        }
        // Resolve short method lists once, sharing getMethods()'s column.
        // Larger lists retain the hash lookup without a linear scan.
        let linked = self
            .classes
            .by_number(class.number())
            .ok_or_else(|| super::exception("Class does not exist"))?;
        if linked.methods.len() <= SHORT_METHODS
            && let Some(index) = linked
                .methods
                .values()
                .position(|m| m.name.eq_ignore_ascii_case(name))
        {
            return self.member_function(MethodHandle {
                class: class.number(),
                index: index as u32,
            });
        }
        let info = Rc::new(self.reflection_function(target)?);
        self.reflected_class_cache_mut(class)
            .named_methods
            .insert(name.to_ascii_lowercase().into(), info.clone());
        Ok(info)
    }

    /// The reflected function of a method of a class's member list, from
    /// the class's column of them (made the first time).
    fn member_function(&mut self, handle: MethodHandle) -> Result<Rc<FunctionInfo>, NativeError> {
        let class = ClassIndex::from_number(handle.class);
        let index = handle.index as usize;
        if let Some(Some(info)) = self
            .reflection_cache
            .as_deref()
            .and_then(|cache| cache.class(class))
            .and_then(|entry| entry.method_functions.get(index))
        {
            return Ok(info.clone());
        }
        let info = Rc::new(self.reflection_function(&FunctionTarget::Member(handle))?);
        let functions = &mut self.reflected_class_cache_mut(class).method_functions;
        if functions.len() <= index {
            functions.resize(index + 1, None);
        }
        if let Some(slot) = functions.get_mut(index) {
            *slot = Some(info.clone());
        }
        Ok(info)
    }
}
