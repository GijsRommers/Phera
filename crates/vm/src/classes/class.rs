//! Linked metadata shares inherited methods and defaults while each object owns its properties.

use std::{any::Any, rc::Rc};

use foldhash::{HashMap, HashSet};

use crate::calls::call_state::ParameterSpec;
use phera_bytecode::{ClassKind, Visibility};
use phera_extension_api::MethodEntry;
use phera_value::{ArrayKey, ClassHandle, Object, Value};

/// A linked class is immutable; its parent keeps inherited metadata alive.
pub(crate) struct Class {
    /// The class's number in the request's class table.
    pub(crate) hooks: Option<std::rc::Rc<phera_extension_api::ClassHooks>>,
    /// Direct property opcodes can check their own hook in one load.
    pub(crate) property_access: Option<&'static phera_extension_api::NativePropertyAccess>,
    pub(crate) operations: super::operations::ClassOperations,
    pub(crate) index: super::ClassIndex,
    /// Only user class scopes may be assigned freely by Closure::bind.
    pub(crate) origin: ClassOrigin,
    /// The owning Rc can be recovered from an object's borrowed ClassHandle without a name lookup.
    pub(crate) identity: std::rc::Weak<Class>,
    pub(crate) name: String,
    /// Class names are immutable PHP strings, shared by self/static/parent::class.
    pub(crate) name_value: Value,
    /// Complete lowercase ancestry is built at linking and stays immutable.
    pub(crate) ancestors: HashSet<String>,
    pub(super) ancestry: ClassAncestry,
    pub(crate) parent: Option<Rc<Class>>,
    pub(crate) interfaces: Vec<Rc<Class>>,
    /// Ordered direct trait names shared with PHP callers through array COW.
    pub(crate) trait_names: Rc<phera_value::PhpArray>,
    pub(crate) traits: Box<[Rc<Class>]>,
    pub(crate) enum_info: Option<super::enums::EnumInfo>,
    pub(crate) kind: ClassKind,
    pub(crate) is_abstract: bool,
    /// Immutable Throwable membership avoids ancestry allocation on every ordinary new.
    pub(crate) is_throwable: bool,
    pub(crate) has_native_layout: bool,
    pub(crate) is_final: bool,
    pub(crate) is_readonly: bool,
    pub(crate) allows_dynamic_properties: bool,
    /// What its property accesses may involve (see `property_facts`), made
    /// once the rest of the class is linked.
    pub(crate) property_facts: std::cell::OnceCell<super::property_facts::PropertyFacts>,
    pub(crate) magic: Option<Box<super::magic::MagicMethods>>,
    /// The `ArrayAccess` methods, for a class that has them.
    pub(crate) offsets: Option<Box<super::offsets::OffsetMethods>>,
    pub(crate) methods: super::methods_in_order::Methods,
    /// The same methods by name key, built on first use by a fast call.
    /// Name keys are numbers of the request's code table; a class shared by
    /// the forks of a snapshot has its table built when the snapshot is
    /// taken, from the numbers every fork shares, and never again (see
    /// `ClassTable::build_method_tables`).
    pub(crate) method_table: std::cell::OnceCell<super::method_table::MethodTable>,
    pub(crate) property_table: std::cell::OnceCell<super::property_table::PropertyTable>,
    pub(crate) constant_table: std::cell::OnceCell<super::property_table::ConstantTable>,
    pub(crate) static_prop_table: std::cell::OnceCell<super::property_table::StaticPropTable>,
    pub(crate) serialized_fields:
        std::cell::OnceCell<Option<Rc<[phera_extension_api::serialization::SerializedProperty]>>>,
    /// Compact descriptor for a plain promoted-property constructor (`public function
    /// __construct(public T $a, public U $b) {}`), computed lazily on first `new`.
    pub(crate) promoted_ctor: std::cell::OnceCell<Option<PromotedCtor>>,
    /// Constructor presence is immutable after linking, including inheritance.
    pub(crate) constructor: Option<Rc<Method>>,
    /// Root-first property keys reproduce the layout used by native testing helpers.
    pub(crate) defaults: Vec<PropertyDefault>,
    pub(crate) property_names: super::property_names::PropertyNames,
    /// Literal defaults are materialized once at linking; objects clone this
    /// (one box of slots).
    pub(crate) property_template: Option<phera_value::Properties>,
    /// For a class with constant expressions among its defaults: where a
    /// request keeps the same, evaluated for its first object. The values
    /// are the request's own (enum cases, what `define()` made).
    pub(crate) evaluated_slot: Option<super::class_state::DefaultsSlot>,
    /// The declared instance properties in PHP's order, which every object
    /// of the class keeps in slots; `None` for a class without any.
    pub(crate) layout: Option<Rc<phera_value::PropertyLayout>>,
    pub(crate) static_properties: Vec<PropertyDefault>,
    pub(crate) constants: HashMap<String, Rc<LinkedConstant>>,
    pub(crate) declaration: Option<(crate::code_table::FunctionIndex, phera_bytecode::ClassId)>,
}

/// Defaults retain their mangled keys so private ancestors do not collide.
#[derive(Clone)]
pub(crate) struct PropertyDefault {
    pub(crate) set_visibility: Option<Visibility>,
    pub(crate) is_final: bool,
    pub(crate) key: ArrayKey,
    pub(crate) value: Value,
    /// Where this request keeps a static property's value (see
    /// [`super::class_state`]); `None` for an instance property.
    pub(crate) static_storage: Option<super::class_state::StaticSlot>,
    pub(crate) name: String,
    pub(crate) declaring: String,
    pub(crate) visibility: Visibility,
    pub(crate) initialized: bool,
    pub(crate) initializer: Option<crate::code_table::FunctionIndex>,
    pub(crate) ty: Option<phera_bytecode::Type>,
    pub(crate) is_readonly: bool,
    pub(crate) hooks: Option<Rc<super::property_hooks::LinkedPropertyHooks>>,
}

/// A method remembers its declaring scope independently of the receiver's class.
pub(crate) struct Method {
    /// Keyed by this immutable linked method; populated on first call. The
    /// method owns the entry for its request lifetime, so invalidation is unnecessary.
    pub(crate) signature: std::cell::OnceCell<MethodSignature>,
    pub(crate) name: String,
    pub(crate) declaring: String,
    pub(crate) visibility: Visibility,
    pub(crate) is_static: bool,
    pub(crate) is_final: bool,
    pub(crate) is_abstract: bool,
    pub(crate) body: MethodBody,
}

/// Native class scopes cannot be assigned to a lexical closure.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClassOrigin {
    User,
    Native,
    Closure,
}

/// Native and user methods share argument sends but execute through different handlers.
#[derive(Clone)]
pub(crate) enum MethodBody {
    Closure(crate::closure_methods::ClosureMethod),
    User(crate::code_table::FunctionIndex),
    Native(MethodEntry),
    Enum(super::enums::EnumMethod),
}

/// Receiver, lexical scope and called class differ under inheritance and static dispatch.
#[derive(Clone)]
pub(crate) struct MethodContext {
    pub(crate) receiver: Option<Rc<Object>>,
    pub(crate) scope: Rc<Class>,
    pub(crate) called: Rc<Class>,
    /// A constructor's return value is discarded in favor of its allocated receiver.
    pub(crate) invocation: Invocation,
}

impl ClassHandle for Class {
    fn trace_native_values(
        &self,
        payload: &dyn std::any::Any,
        visit: &mut dyn FnMut(&Value),
    ) -> bool {
        // Which properties are bound to a reference; it owns no value.
        if crate::reference_holders::is_bookkeeping(payload) {
            return true;
        }
        self.hooks
            .as_ref()
            .and_then(|hooks| hooks.trace_native)
            .is_some_and(|trace| trace(payload, visit))
    }

    fn is_traversable(&self) -> bool {
        self.operations
            .has(super::operations::ClassOperations::TRAVERSABLE)
    }

    fn is_countable(&self) -> bool {
        self.operations
            .has(super::operations::ClassOperations::COUNTABLE)
    }

    fn is_instance_of(&self, name: &str) -> bool {
        self.is_a(name)
    }

    fn name(&self) -> &str {
        &self.name
    }
    fn has_property(&self, name: &str) -> bool {
        self.defaults.iter().any(|property| property.name == name)
    }

    fn has_native_properties(&self) -> bool {
        self.hooks
            .as_ref()
            .is_some_and(|hooks| hooks.properties.is_some())
    }

    #[cold]
    fn cast(&self, object: &phera_value::Object, target: phera_value::ObjectCast) -> Option<Value> {
        self.hooks.as_ref()?.cast?(object, target)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    #[inline]
    fn class_index(&self) -> u32 {
        self.index.number()
    }
    fn order_lazy_properties(&self, properties: phera_value::PhpArray) -> phera_value::PhpArray {
        let mut ordered = phera_value::PhpArray::with_capacity(properties.len());
        for property in &self.defaults {
            if let Some(value) = properties.get(&property.key) {
                ordered.insert(property.key.clone(), value.clone());
            }
        }
        for (key, value) in properties.iter() {
            if !ordered.contains_key(&key) {
                ordered.insert(key, value.clone());
            }
        }
        ordered
    }

    fn is_enum(&self) -> bool {
        self.kind == ClassKind::Enum
    }

    fn property_layout(&self) -> Option<Rc<phera_value::PropertyLayout>> {
        self.layout.clone()
    }

    fn has_property_magic(&self) -> bool {
        self.magic
            .as_ref()
            .is_some_and(|magic| magic.has_properties())
    }
}

impl Class {
    /// The name in messages; see `ClassHandle::display_name`.
    pub(crate) fn display_name(&self) -> &str {
        phera_value::class_display_name(&self.name)
    }

    /// Name-based fallback for class handles that have no request class table.
    pub(crate) fn is_a(&self, name: &str) -> bool {
        if self.name.eq_ignore_ascii_case(name) {
            return true;
        }
        if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            // Compare case-insensitively against the lowercase set instead of
            // allocating a lowercase copy of `name` on every check.
            self.ancestors
                .iter()
                .any(|ancestor| ancestor.len() == name.len() && ancestor.eq_ignore_ascii_case(name))
        } else {
            self.ancestors.contains(name)
        }
    }
}

/// Construction discards a method return; an ordinary call forwards it to its caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Invocation {
    Constructor,
    Method,
}

/// Lazy constants retain declaring scope and detect recursive initializers before borrowing values.
pub(crate) struct LinkedConstant {
    pub(crate) deprecated: Option<String>,
    pub(crate) declaring: String,
    pub(crate) visibility: Visibility,
    pub(crate) is_final: bool,
    pub(crate) initializer: ConstantInitializer,
    pub(crate) ty: Option<phera_bytecode::Type>,
}

/// Native values such as `PDO::FETCH_ASSOC` and literals such as `const LIMIT = 10;` are values
/// from the start: they need neither a compiled initializer nor evaluation state.
pub(crate) enum ConstantInitializer {
    Compiled {
        function: crate::code_table::FunctionIndex,
        /// Where the request keeps the evaluated value.
        slot: super::class_state::ConstantSlot,
    },
    Value(Value),
    EnumCase {
        name: String,
        backing: Option<crate::code_table::FunctionIndex>,
        /// Where the request keeps the case object once it may be read
        /// directly (see `EnumCases`). A native enum's cases have none and
        /// are always fetched through the case lookup.
        slot: Option<super::class_state::ConstantSlot>,
    },
}

/// A failed evaluation restores Uninitialized so later accesses can retry.
#[derive(Clone)]
pub(crate) enum ConstantState {
    Uninitialized,
    Evaluating,
    Ready(Value),
}

/// A literal load records its destination for the return-register check.
struct LiteralLoad {
    destination: phera_bytecode::Reg,
    value: Value,
}

/// Only literal loads followed by return can be folded without changing diagnostics.
pub(crate) fn literal_initializer(
    code: &crate::code_table::CodeTable,
    reference: &crate::code_table::FunctionIndex,
) -> Option<Value> {
    use phera_bytecode::Instruction;
    let instructions = &code.function(*reference).instructions;
    let [load, Instruction::Return { src }] = &instructions[..] else {
        return None;
    };
    let LiteralLoad { destination, value } = match *load {
        Instruction::LoadInt { dst, value } => LiteralLoad {
            destination: dst,
            value: Value::Int(value.into()),
        },
        Instruction::LoadBool { dst, value } => LiteralLoad {
            destination: dst,
            value: Value::Bool(value),
        },
        Instruction::LoadNull { dst } => LiteralLoad {
            destination: dst,
            value: Value::Null,
        },
        Instruction::LoadConst { dst, constant } => LiteralLoad {
            destination: dst,
            // The file's own value, shared: a long constant array is not
            // built a second time.
            value: code
                .cache(*reference)
                .constants
                .get(constant.index())?
                .clone(),
        },
        _ => return None,
    };
    (destination == *src).then_some(value)
}

/// The layout of a class's instance properties: each declared key once, at
/// its first place (a redeclaration keeps the parent's place), parents first.
pub(crate) fn property_layout(
    defaults: &[PropertyDefault],
) -> Option<Rc<phera_value::PropertyLayout>> {
    let mut keys: Vec<ArrayKey> = Vec::with_capacity(defaults.len());
    for property in defaults {
        if !keys.contains(&property.key) {
            keys.push(property.key.clone());
        }
    }
    (!keys.is_empty()).then(|| Rc::new(phera_value::PropertyLayout::new(keys)))
}

/// Templates are valid for the immutable linked class and contain no
/// evaluated expressions: the literal default of each initialized
/// property in its slot (the last one, for a redeclared property).
pub(crate) fn property_template(
    defaults: &[PropertyDefault],
    layout: Option<&Rc<phera_value::PropertyLayout>>,
) -> Option<phera_value::Properties> {
    if defaults
        .iter()
        .any(|property| property.initializer.is_some())
    {
        return None;
    }
    let Some(layout) = layout else {
        return Some(phera_value::Properties::default());
    };
    let mut slots = vec![None; layout.len()].into_boxed_slice();
    for property in defaults.iter().filter(|property| property.initialized) {
        if let Some(slot) = layout
            .slot(&property.key)
            .and_then(|slot| slots.get_mut(slot))
        {
            *slot = Some(property.value.clone());
        }
    }
    Some(phera_value::Properties::with_layout(layout.clone(), slots))
}

/// Argument routing metadata is independent of the receiver and shared by calls.
pub(crate) struct MethodSignature {
    pub(crate) name: Rc<str>,
    pub(crate) parameters: Rc<[crate::calls::call_state::ParameterSpec]>,
}

/// Linked parents/interfaces already carry their transitive ancestry. The set is
/// keyed by lowercase type name, made before publication, and never invalidates:
/// PHP cannot change the ancestry of a linked class during its request lifetime.
pub(crate) fn ancestor_names(
    parent: &Option<Rc<Class>>,
    interfaces: &[Rc<Class>],
) -> HashSet<String> {
    use foldhash::HashSetExt;
    let mut names = HashSet::new();
    for class in parent.iter().chain(interfaces) {
        names.insert(class.name.to_ascii_lowercase());
        names.extend(class.ancestors.iter().cloned());
    }
    names
}

/// One inline bitset for nearby transitive parents and interfaces, with a
/// sorted overflow slice for sparse and reused worker slots. Bit n represents
/// the slot n before this class's own slot.
#[derive(Default)]
pub(super) struct ClassAncestry {
    nearby: u64,
    overflow: Box<[super::ClassIndex]>,
}

impl ClassAncestry {
    pub(super) fn linked(
        index: super::ClassIndex,
        parent: Option<&Class>,
        interfaces: &[Rc<Class>],
    ) -> Self {
        let mut nearby = 0;
        let mut overflow = Vec::new();
        let mut include = |ancestor: super::ClassIndex| {
            let distance = index.number().wrapping_sub(ancestor.number());
            if distance < u64::BITS {
                nearby |= 1 << distance;
            } else {
                overflow.push(ancestor);
            }
        };
        for class in parent.into_iter().chain(interfaces.iter().map(Rc::as_ref)) {
            include(class.index);
            for &ancestor in &class.ancestry.overflow {
                include(ancestor);
            }
            let mut bits = class.ancestry.nearby;
            while bits != 0 {
                let number = class.index.number().wrapping_sub(bits.trailing_zeros());
                include(super::ClassIndex::from_number(number));
                bits &= bits - 1;
            }
        }
        overflow.sort_unstable();
        overflow.dedup();
        Self {
            nearby,
            overflow: overflow.into_boxed_slice(),
        }
    }

    #[inline(never)]
    fn contains_overflow(&self, target: super::ClassIndex) -> bool {
        self.overflow.binary_search(&target).is_ok()
    }
}

impl Class {
    /// The method of this class whose body is `function`.
    pub(crate) fn method_running(
        &self,
        code: &crate::code_table::CodeTable,
        function: crate::code_table::FunctionIndex,
    ) -> Option<&Rc<Method>> {
        let runs = |method: &&Rc<Method>| matches!(method.body, MethodBody::User(body) if body == function);
        let mut buffer = [0; 64];
        crate::class_member_queries::lowercase_method(&code.function(function).name, &mut buffer)
            .and_then(|lower| self.methods.get(lower))
            .filter(runs)
            // A trait's method can have another name here.
            .or_else(|| self.methods.values().find(runs))
    }
}

impl Method {
    /// Build receiver-independent argument metadata once for an immutable linked method.
    pub(crate) fn signature(&self, code: &crate::code_table::CodeTable) -> &MethodSignature {
        let method = self;
        method.signature.get_or_init(|| {
            let parameters: Rc<[ParameterSpec]> = match &method.body {
                MethodBody::User(reference) => code
                    .function(*reference)
                    .parameters
                    .iter()
                    .map(|parameter| ParameterSpec::user(code.unit(*reference), parameter))
                    .collect(),
                MethodBody::Closure(operation) => operation
                    .parameters()
                    .iter()
                    .map(ParameterSpec::native)
                    .collect(),
                MethodBody::Native(entry) => {
                    entry.params.iter().map(ParameterSpec::native).collect()
                }
                MethodBody::Enum(operation) => operation
                    .parameters()
                    .iter()
                    .map(ParameterSpec::native)
                    .collect(),
            };
            MethodSignature {
                name: format!("{}::{}", method.declaring, method.name).into(),
                parameters,
            }
        })
    }
}

/// A default int can widen to float without scalar coercion from strings.
pub(crate) fn widen_property_value(value: Value, ty: Option<&phera_bytecode::Type>) -> Value {
    ty.and_then(|ty| crate::types::widen_int_to_float(&value, ty.mask))
        .unwrap_or(value)
}

/// One property slot initialized directly from a constructor parameter.
#[derive(Clone, Copy)]
pub(crate) struct PromotedField {
    pub(crate) slot: u16,
    pub(crate) param: u8,
    pub(crate) flags: u8,
    pub(crate) param_mask: phera_bytecode::TypeMask,
    pub(crate) prop_mask: phera_bytecode::TypeMask,
}

impl PromotedField {
    pub(crate) const PARAM_UNTYPED: u8 = 1 << 0;
    pub(crate) const PROP_UNTYPED: u8 = 1 << 1;
}

/// Plain constructor whose body only assigns 1..=4 parameters directly into
/// declared non-hook/non-readonly property slots before returning.
#[derive(Clone, Copy)]
pub(crate) struct PromotedCtor {
    pub(crate) param_count: u8,
    pub(crate) field_count: u8,
    /// Non-zero (`1..=4`) when `fields[..field_count]` initializes every
    /// declared slot of an inline layout, allowing direct `Properties::from_inline_slots`
    /// without cloning `class.property_template`.
    pub(crate) covers_inline: u8,
    pub(crate) fields: [PromotedField; 4],
}

impl Class {
    /// Lazily detect whether this class's constructor is a pure promoted-property
    /// / direct-slot initializer (`AssignProp($this->p = $arg)*; ReturnNull`).
    #[inline]
    pub(crate) fn promoted_ctor(
        &self,
        code: &crate::code_table::CodeTable,
        classes: &super::ClassTable,
    ) -> Option<PromotedCtor> {
        *self
            .promoted_ctor
            .get_or_init(|| detect_promoted_ctor(self, code, classes))
    }

    /// What this class's property accesses may involve.
    #[inline]
    pub(crate) fn property_facts(&self) -> super::property_facts::PropertyFacts {
        *self
            .property_facts
            .get_or_init(|| super::property_facts::PropertyFacts::of(self))
    }

    /// Flat data-oriented property lookup table, built once and shared across forks.
    #[inline]
    pub(crate) fn property_table(&self) -> &super::property_table::PropertyTable {
        self.property_table
            .get_or_init(|| super::property_table::PropertyTable::build(self))
    }

    /// Flat data-oriented class constant lookup table, built once and shared across forks.
    #[inline]
    pub(crate) fn constant_table(&self) -> &super::property_table::ConstantTable {
        self.constant_table
            .get_or_init(|| super::property_table::ConstantTable::build(self))
    }

    /// Flat data-oriented static property lookup table, built once and shared across forks.
    #[inline]
    pub(crate) fn static_prop_table(&self) -> &super::property_table::StaticPropTable {
        self.static_prop_table
            .get_or_init(|| super::property_table::StaticPropTable::build(self))
    }

    /// Whether this class is `target`, extends it or implements it.
    #[inline]
    pub(crate) fn derives_from_index(&self, target: super::ClassIndex) -> bool {
        let distance = self.index.number().wrapping_sub(target.number());
        if distance == 0 {
            true
        } else if distance < u64::BITS {
            self.ancestry.nearby & (1 << distance) != 0
        } else {
            !self.ancestry.overflow.is_empty() && self.ancestry.contains_overflow(target)
        }
    }

    /// The two directions needed for protected member visibility.
    pub(crate) fn is_related_to(&self, other: &Self) -> bool {
        self.derives_from_index(other.index) || other.derives_from_index(self.index)
    }
}

#[cold]
#[inline(never)]
fn detect_promoted_ctor(
    class: &Class,
    code: &crate::code_table::CodeTable,
    classes: &super::ClassTable,
) -> Option<PromotedCtor> {
    use phera_bytecode::{Instruction as I, Step as PathStep, TypeMask, Visibility};
    let ctor = class.constructor.as_ref()?;
    if ctor.visibility != Visibility::Public || ctor.is_abstract {
        return None;
    }
    let MethodBody::User(function) = ctor.body else {
        return None;
    };
    let (body, _, facts) = code.function_parts(function);
    if facts.shape != crate::code_table::FunctionShape::Plain
        || !facts.takes_values_only()
        || facts.parameters == 0
        || facts.parameters > 4
        || facts.required != facts.parameters
    {
        return None;
    }
    let insts = match facts.instructions.as_ref() {
        [head @ .., I::ReturnNull] if !head.is_empty() && head.len() <= 4 => head,
        _ => return None,
    };
    let table = class.property_table();
    if table.has_native_props() || !table.fills_missing_directly() {
        return None;
    }
    let empty_field = PromotedField {
        slot: 0,
        param: 0,
        flags: 0,
        param_mask: TypeMask(0),
        prop_mask: TypeMask(0),
    };
    let mut fields = [empty_field; 4];
    let mut field_count = 0usize;
    for &inst in insts {
        let I::AssignProp {
            src,
            path,
            is_this: true,
            ..
        } = inst
        else {
            return None;
        };
        let p = src.index();
        if p >= facts.parameters as usize {
            return None;
        }
        let path_body = body.paths.get(path.index())?;
        let [PathStep::Property(prop_name)] = path_body.steps.as_slice() else {
            return None;
        };
        let key = code.unit_prop_key(function, *prop_name);
        let packed = table.resolve(key, facts.class())?;
        if !packed.visible_to(facts.class(), classes)
            || !packed.is_plain_writable()
            || packed.has_class_type()
            || packed.slot() > u16::MAX as usize
        {
            return None;
        }
        let mut flags = 0u8;
        let param_mask = if !facts.is_typed(p) {
            flags |= PromotedField::PARAM_UNTYPED;
            TypeMask::MIXED
        } else {
            // Skip class-typed constructor parameters so the general path runs.
            let mask = code
                .parameter_masks(function)
                .get(p)
                .copied()
                .unwrap_or(TypeMask(0));
            if mask == TypeMask(0) {
                return None;
            }
            mask
        };
        let prop_mask = if packed.is_untyped() {
            flags |= PromotedField::PROP_UNTYPED;
            TypeMask::MIXED
        } else {
            packed.type_mask()
        };
        fields[field_count] = PromotedField {
            slot: packed.slot() as u16,
            param: p as u8,
            flags,
            param_mask,
            prop_mask,
        };
        field_count += 1;
    }
    let mut covered_mask = 0u8;
    for field in &fields[..field_count] {
        if field.slot < 4 {
            covered_mask |= 1u8 << field.slot;
        }
    }
    let covers_inline = match class.layout.as_ref() {
        Some(layout) if !layout.is_empty() && layout.len() <= 4 => {
            let full = (1u8 << layout.len()) - 1;
            if covered_mask == full {
                layout.len() as u8
            } else {
                0
            }
        }
        _ => 0,
    };
    Some(PromotedCtor {
        param_count: facts.parameters as u8,
        field_count: field_count as u8,
        covers_inline,
        fields,
    })
}
