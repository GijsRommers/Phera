use super::*;
use crate::sound::{BuildConfig, close_and_analyze, discover_initial, test_support::*};
use phera_bytecode::Instruction as I;

fn build(units: &[CompiledUnit], allow: &[DynamicKind]) -> AnalyzedWorld {
    let dir = tempfile::tempdir().unwrap();
    let entries: Vec<_> = (0..units.len())
        .map(|i| {
            let file = format!("{i}.php");
            std::fs::write(dir.path().join(&file), i.to_string()).unwrap();
            file.into()
        })
        .collect();
    let cfg = BuildConfig {
        project_root: dir.path().into(),
        mode: BuildMode::Strict,
        entries,
        include_globs: vec![],
        exclude_globs: vec![],
        include_dev: false,
        allow: allow.into(),
        native_functions: Default::default(),
        native_classes: Default::default(),
        native_supertypes: Default::default(),
    };
    close_and_analyze(
        &cfg,
        discover_initial(&cfg).unwrap(),
        |_, bytes| {
            let n: usize = std::str::from_utf8(bytes).unwrap().parse().unwrap();
            Ok(units[n].clone())
        },
        |_| [0; 16],
    )
    .unwrap()
}

fn at(unit: u32, function: u32) -> FunctionRef {
    FunctionRef {
        unit: UnitRef(unit),
        function,
    }
}

fn globals(functions: Vec<Function>) -> CompiledUnit {
    let mut u = unit_of(vec![I::ReturnNull]);
    for (i, f) in functions.into_iter().enumerate() {
        u.functions.push(named(&format!("f{i}"), f));
        u.hoisted.push(FunctionId(i as u32));
    }
    u
}

const RET: I = I::Return { src: Reg(1) };

#[test]
fn explicit_and_reachable_implicit_returns_have_different_lengths() {
    let mut body = vec![I::Nop; MAX_BODY - 2];
    body.extend([
        I::BinaryInt {
            dst: Reg(1),
            op: BinaryOp::Add,
            lhs: Reg(0),
            rhs: 1,
        },
        RET,
        I::ReturnNull,
    ]);
    let small = function(body.clone());
    body.insert(0, I::Nop);
    let branch = I::BinaryIntBranch {
        op: BinaryOp::Less,
        lhs: Reg(0),
        rhs: 400,
        target: Target(2),
    };
    let w = build(
        &[globals(vec![
            small,
            function(body),
            function(vec![branch, RET, I::ReturnNull]),
            function(vec![I::Jump { target: Target(0) }, RET]),
            function(vec![I::Jump { target: Target(2) }, RET]),
            function(vec![I::ReturnMissing]),
            function(vec![
                I::Binary {
                    dst: Reg(1),
                    op: BinaryOp::Multiply,
                    lhs: Reg(0),
                    rhs: Reg(0),
                },
                RET,
                I::ReturnNull,
            ]),
        ])],
        &[],
    );
    let summary = |n| w.native.summary(at(0, n));
    assert_eq!(summary(0), Err(Rejection::NotNamed));
    let s = summary(1).unwrap();
    assert_eq!(s.instructions as usize, MAX_BODY);
    assert!(!s.inlineable() && s.frameless());
    assert_eq!(summary(2), Err(Rejection::TooLarge));
    assert_eq!(summary(3).unwrap().shape, Shape::Branching);
    assert_eq!(summary(3).unwrap().instructions, 3);
    for n in 4..=6 {
        assert_eq!(summary(n), Err(Rejection::ControlFlow));
    }
    assert_eq!(summary(7).unwrap().instructions, 2);
    let flags = &w.unit_facts[0].functions;
    assert!(flags[7].flags.contains(FunctionFlags::INLINE_LEAF));
    assert!(flags[3].flags.contains(FunctionFlags::FAST_CANDIDATE));
    assert!(!flags[3].flags.contains(FunctionFlags::INLINE_LEAF));
}

fn prop(id: u32) -> PropertyDeclaration {
    PropertyDeclaration {
        name: NameId(id),
        visibility: Visibility::Private,
        set_visibility: None,
        is_final: false,
        is_readonly: false,
        is_static: false,
        promoted: false,
        metadata: Default::default(),
        hooks: None,
        ty: None,
        default: None,
    }
}

fn path_function(code: Vec<I>) -> Function {
    let mut f = function(code);
    f.paths.push(Path {
        base: PathBase::This { scratch: Reg(2) },
        steps: vec![Step::Property(NameId(0))],
    });
    f
}

fn model(name: &str) -> CompiledUnit {
    let mut u = unit_of(vec![I::ReturnNull]);
    u.names = ["attributes", "getAttributes", "setAttributes", "key"]
        .map(String::from)
        .into();
    let mut d = class(name, None);
    d.properties.push(prop(0));
    d.methods = vec![method(1, 0), method(2, 1)];
    u.classes.push(d);
    u.hoisted_classes.push(ClassId(0));
    u.functions.push(path_function(vec![
        I::FetchProp {
            object: Reg(2),
            dst: Reg(1),
            path: PathId(0),
            is_this: true,
            mode: FetchMode::Read,
        },
        RET,
        I::ReturnNull,
    ]));
    u.functions.push(path_function(vec![
        I::AssignProp {
            object: Reg(2),
            src: Reg(0),
            path: PathId(0),
            is_this: true,
        },
        I::Clear { reg: Reg(2) },
        I::ReturnNull,
    ]));
    u
}

#[test]
fn inherited_storage_is_parent_first_and_static_storage_is_separate() {
    let mut base = model("Response");
    base.names[0] = "headers".into();
    let mut child = model("JsonResponse");
    child.names[0] = "status".into();
    child.names[1] = "getStatusCode".into();
    child.names[2] = "setStatusCode".into();
    child.classes[0].parent = Some(SymbolId(0));
    child.symbols = vec![symbol("Response", None), symbol("self", None)];
    child
        .names
        .extend(["formats".into(), "formatsForRequest".into()]);
    let mut formats = prop(4);
    formats.is_static = true;
    child.classes[0].properties.insert(0, formats);
    let mut read = method(5, 2);
    read.is_static = true;
    child.classes[0].methods.push(read);
    let mut f = function(vec![
        I::Fetch {
            dst: Reg(1),
            path: PathId(0),
            mode: FetchMode::Read,
        },
        RET,
        I::ReturnNull,
    ]);
    f.paths.push(Path {
        base: PathBase::NamedStaticProperty {
            class: SymbolId(1),
            name: NameId(4),
            scratch: Reg(0),
        },
        steps: vec![],
    });
    child.functions.push(f);
    let w = build(&[child.clone(), base.clone()], &[]);
    let id = w.unit_facts[0].classes[0];
    assert_eq!(w.sealed_method(id, "GETstatuscode"), Some(at(0, 1)));
    assert_eq!(w.sealed_method(id, "getAttributes"), Some(at(1, 1)));
    assert_eq!(w.sealed_method(id, "formatsForRequest"), None);
    assert_eq!(w.native.slots(at(1, 1)).next().unwrap().slot, 0);
    for n in 1..=3 {
        let s = w.native.summary(at(0, n)).unwrap();
        assert_eq!(s.needs, SEALED);
        assert!(s.inlineable() && s.frameless());
        assert_eq!(
            w.unit_facts[0].functions[n as usize].flags.type_needs(),
            SEALED
        );
    }
    for n in 1..=2 {
        assert_eq!(
            w.native.slots(at(0, n)).collect::<Vec<_>>(),
            [FixedSlot {
                at: 0,
                slot: 1,
                write: n == 2
            }]
        );
    }
    assert_eq!(w.native.slots(at(0, 3)).count(), 0);
    child.symbols[1] = symbol("static", None);
    assert_eq!(
        build(&[child, base], &[]).native.summary(at(0, 3)),
        Err(Rejection::Layout)
    );
}

#[test]
fn dynamic_or_ambiguous_receivers_never_get_a_sealed_target() {
    let base = model("Model");
    let mut child = model("Record");
    child.classes[0].parent = Some(SymbolId(0));
    child.symbols.push(symbol("Model", None));
    child.names[0] = "other".into();
    child.names[1] = "GETATTRIBUTES".into();
    let w = build(&[base.clone(), child.clone()], &[]);
    assert_eq!(w.native.summary(at(0, 1)), Err(Rejection::Override));
    assert_eq!(
        w.sealed_method(w.unit_facts[0].classes[0], "getAttributes"),
        None
    );
    child.classes[0].traits.push(TraitUse {
        names: vec!["Attributes".into()],
        adaptations: vec![],
    });
    assert_eq!(
        build(&[base.clone(), child], &[]).native.summary(at(0, 1)),
        Err(Rejection::Trait)
    );
    for kind in [DynamicKind::Eval, DynamicKind::ClassAlias] {
        assert_eq!(
            build(std::slice::from_ref(&base), &[kind])
                .native
                .summary(at(0, 1)),
            Err(Rejection::OpenWorld)
        );
    }
    let mut conditional = model("model");
    conditional.hoisted_classes.clear();
    conditional.main = function(vec![I::DeclareClass { class: ClassId(0) }, I::ReturnNull]);
    for units in [vec![conditional.clone()], vec![base, conditional]] {
        assert_eq!(
            build(&units, &[]).native.summary(at(0, 1)),
            Err(Rejection::Declaration)
        );
    }
}

#[test]
fn magic_hooks_restricted_and_uninitialized_properties_are_excluded() {
    let reject = |u: CompiledUnit, reason| {
        let w = build(&[u], &[]);
        for n in 1..=2 {
            assert_eq!(w.native.summary(at(0, n)), Err(reason));
            assert_eq!(w.native.slots(at(0, n)).count(), 0);
            let flags = w.unit_facts[0].functions[n as usize].flags;
            assert!(!flags.contains(FunctionFlags::FAST_CANDIDATE));
            assert!(!flags.contains(FunctionFlags::INLINE_LEAF));
        }
    };
    for name in [
        "__call",
        "__CALLSTATIC",
        "__get",
        "__set",
        "__isset",
        "__unset",
    ] {
        let mut u = model("Model");
        u.names.push(name.into());
        u.classes[0].methods.push(method(4, 2));
        u.functions.push(function(vec![I::ReturnNull]));
        reject(u, Rejection::Magic);
    }
    let mut u = model("Model");
    u.classes[0].allows_dynamic_properties = true;
    reject(u, Rejection::Magic);
    let mut u = model("Model");
    u.classes[0].properties[0].hooks = Some(Box::new(PropertyHooks {
        get: None,
        set: None,
        is_virtual: true,
    }));
    reject(u, Rejection::Layout);
    let mut u = model("Model");
    u.classes[0].properties[0].ty = Some(TypeId(0));
    reject(u, Rejection::Uninitialized);
    let mut u = model("Model");
    u.classes[0].properties[0].is_readonly = true;
    reject(u, Rejection::Readonly);
    let mut u = model("Model");
    u.classes[0].properties[0].set_visibility = Some(Visibility::Private);
    reject(u, Rejection::Visibility);
    let mut u = model("Model");
    u.classes[0].properties.clear();
    reject(u, Rejection::Layout);
}

fn parameter() -> Parameter {
    Parameter {
        name: NameId(3),
        ty: None,
        by_reference: false,
        variadic: false,
        has_default: false,
        line: 1,
        default_display: None,
    }
}

#[test]
fn parameter_bag_and_container_methods_preserve_the_slow_call_boundary() {
    let mut u = model("ParameterBag");
    u.names[1] = "resolve".into();
    u.names[2] = "has".into();
    u.names.push("get".into());
    u.classes[0].methods.push(method(4, 2));
    let fetch = |mode| I::Fetch {
        dst: Reg(1),
        path: PathId(0),
        mode,
    };
    let mut resolve = path_function(vec![fetch(FetchMode::Read), RET, I::ReturnNull]);
    resolve.paths[0].steps.push(Step::Index(Reg(0)));
    let mut has = function(vec![
        fetch(FetchMode::Isset),
        I::JumpIfNull {
            value: Reg(1),
            target: Target(3),
            quiet: false,
        },
        RET,
        I::ReturnNull,
    ]);
    has.paths.clone_from(&resolve.paths);
    let mut get = function(vec![
        I::CallMethod {
            site: MethodSiteId(0),
            dst: Reg(1),
            result: CallResult::Used,
        },
        I::FetchThis { dst: Reg(2) },
        I::InitMethodCall {
            receiver: Reg(2),
            method: NameId(1),
        },
        I::SendLocal { local: Reg(0) },
        I::Clear { reg: Reg(2) },
        I::Call {
            dst: Reg(1),
            result: CallResult::Used,
        },
        RET,
        I::ReturnNull,
    ]);
    get.method_sites.push(MethodSite {
        receiver: Reg(2),
        method: NameId(1),
        first_argument: 0,
        arguments: 1,
        after: Target(6),
        receiver_taken: false,
        this: true,
    });
    get.site_arguments.push(SiteArgument::Local(Reg(0)));
    u.functions = vec![resolve, has, get];
    for f in &mut u.functions {
        f.parameters.push(parameter());
        f.locals.push(NameId(3));
    }
    let inspect = |u: &CompiledUnit| build(std::slice::from_ref(u), &[]);
    let w = inspect(&u);
    let s = w.native.summary(at(0, 3)).unwrap();
    assert_eq!(s.shape, Shape::Forward(at(0, 1)));
    assert!(s.inlineable() && !s.frameless());
    assert_eq!(w.native.summary(at(0, 2)).unwrap().shape, Shape::Branching);
    assert_eq!(w.native.slots(at(0, 2)).next().unwrap().slot, 0);
    u.functions[0].parameters[0].by_reference = true;
    assert_eq!(inspect(&u).native.summary(at(0, 3)), Err(Rejection::Callee));
    u.functions[0].parameters[0].by_reference = false;
    u.functions[2].method_sites[0].after = Target(5);
    assert_eq!(inspect(&u).native.summary(at(0, 3)), Err(Rejection::Callee));
}

#[test]
fn cross_file_forwarding_needs_one_real_leaf() {
    let mut caller = globals(vec![function(vec![
        I::InitCall {
            function: SymbolId(0),
        },
        I::Call {
            dst: Reg(1),
            result: CallResult::Used,
        },
        RET,
        I::ReturnNull,
    ])]);
    caller.symbols.push(symbol("helper", None));
    let mut helper = globals(vec![function(vec![I::ReturnNull])]);
    helper.functions[0].name = "Helper".into();
    let w = build(&[caller.clone(), helper.clone()], &[]);
    assert_eq!(
        w.native.summary(at(0, 1)).unwrap().shape,
        Shape::Forward(at(1, 1))
    );
    assert!(
        w.native
            .summary(at(0, 1))
            .unwrap()
            .needs
            .contains(Assumptions::UNIT_LOADED)
    );
    assert!(
        w.unit_facts[0].functions[1]
            .flags
            .type_needs()
            .contains(Assumptions::UNIT_LOADED)
    );
    helper.functions[0].observes_arguments = true;
    assert_eq!(
        build(&[caller.clone(), helper], &[])
            .native
            .summary(at(0, 1)),
        Err(Rejection::Callee)
    );
    let direct = |n| {
        function(vec![
            I::CallDirect {
                function: FunctionId(n),
                count: 0,
                args: Reg(0),
                dst: Reg(1),
                result: CallResult::Used,
                by_copy: false,
            },
            RET,
            I::ReturnNull,
        ])
    };
    let w = build(
        &[globals(vec![
            direct(1),
            direct(0),
            direct(3),
            function(vec![I::ReturnNull]),
        ])],
        &[],
    );
    assert_eq!(w.native.summary(at(0, 1)), Err(Rejection::Callee));
    assert_eq!(w.native.summary(at(0, 2)), Err(Rejection::Callee));
    assert_eq!(
        w.native.summary(at(0, 3)).unwrap().shape,
        Shape::Forward(at(0, 4))
    );
    for name in [
        "func_get_args",
        "func_num_args",
        "debug_backtrace",
        "debug_print_backtrace",
    ] {
        caller.symbols[0] = symbol(name, None);
        assert!(
            build(std::slice::from_ref(&caller), &[])
                .native
                .summary(at(0, 1))
                .is_err()
        );
    }
}

#[test]
fn signature_and_frame_observers_block_native_entry() {
    let mut fs = vec![function(vec![RET, I::ReturnNull]); 6];
    fs[0].returns_reference = true;
    fs[1].parameters.push(Parameter {
        by_reference: true,
        ..parameter()
    });
    fs[2].parameters.push(Parameter {
        variadic: true,
        ..parameter()
    });
    fs[3].observes_arguments = true;
    fs[4].dynamic_scope = true;
    fs[5].is_generator = true;
    let w = build(&[globals(fs)], &[]);
    use Rejection::*;
    for (i, reason) in [Reference, Reference, Arguments, Arguments, Frame, Frame]
        .into_iter()
        .enumerate()
    {
        assert_eq!(w.native.summary(at(0, i as u32 + 1)), Err(reason));
    }
}

#[test]
fn an_unreachable_duplicate_cannot_change_a_live_layout() {
    let real = model("Request");
    let mut ghost = model("REQUEST");
    ghost.hoisted_classes.clear();
    ghost.classes[0].properties.insert(0, prop(3));
    ghost.main = function(vec![
        I::LoadBool {
            dst: Reg(0),
            value: false,
        },
        I::JumpIfNot {
            condition: Reg(0),
            target: Target(3),
        },
        I::DeclareClass { class: ClassId(0) },
        I::ReturnNull,
    ]);
    let w = build(&[real, ghost], &[]);
    assert_eq!(w.program_facts.classes[0].slots.len(), 1);
    assert_eq!(w.native.slots(at(0, 1)).next().unwrap().slot, 0);
    assert_eq!(w.native.summary(at(1, 1)), Err(Rejection::NotNamed));
}

#[test]
fn a_typed_receiver_needs_a_single_non_nullable_class_and_no_private_collision() {
    let mut caller = globals(vec![function(vec![
        I::CallMethod {
            site: MethodSiteId(0),
            dst: Reg(1),
            result: CallResult::Used,
        },
        I::InitMethodCall {
            receiver: Reg(0),
            method: NameId(1),
        },
        I::Call {
            dst: Reg(1),
            result: CallResult::Used,
        },
        RET,
        I::ReturnNull,
    ])]);
    caller.names = ["Request", "getAttributes", "other", "key"]
        .map(String::from)
        .into();
    caller.types.push(Type {
        mask: TypeMask::default(),
        classes: vec![NameId(0)],
        intersection: false,
        display: "Request".into(),
    });
    let f = &mut caller.functions[0];
    f.parameters.push(Parameter {
        ty: Some(TypeId(0)),
        ..parameter()
    });
    f.locals.push(NameId(3));
    f.method_sites.push(MethodSite {
        receiver: Reg(0),
        method: NameId(1),
        first_argument: 0,
        arguments: 0,
        after: Target(3),
        receiver_taken: false,
        this: false,
    });
    let mut request = model("Request");
    let w = build(&[caller.clone(), request.clone()], &[]);
    assert_eq!(
        w.native.summary(at(0, 1)).unwrap().shape,
        Shape::Forward(at(1, 1))
    );
    caller.types[0].mask = TypeMask::NULL;
    assert_eq!(
        build(&[caller, request.clone()], &[])
            .native
            .summary(at(0, 1)),
        Err(Rejection::Callee)
    );

    let mut parent = model("ParentRequest");
    parent.classes[0].methods[0].visibility = Visibility::Private;
    parent.names[0] = "headers".into();
    request.classes[0].parent = Some(SymbolId(0));
    request.symbols.push(symbol("ParentRequest", None));
    let w = build(&[request, parent], &[]);
    assert_eq!(w.native.summary(at(0, 1)), Err(Rejection::Visibility));
    assert_eq!(
        w.sealed_method(w.unit_facts[0].classes[0], "getAttributes"),
        None
    );
}

#[test]
fn scalar_regions_share_the_epilogue_and_frame_checks() {
    let mut leaf = function(vec![
        I::BinaryInt {
            dst: Reg(1),
            op: BinaryOp::Add,
            lhs: Reg(0),
            rhs: 1,
        },
        RET,
        I::ReturnNull,
    ]);
    leaf.parameters.push(parameter());
    let mut observer = leaf.clone();
    observer.observes_arguments = true;
    let mut wrapper = function(vec![
        I::CallDirect {
            function: FunctionId(0),
            args: Reg(0),
            count: 1,
            dst: Reg(1),
            result: CallResult::Used,
            by_copy: true,
        },
        RET,
        I::ReturnNull,
    ]);
    wrapper.parameters.push(parameter());
    let u = globals(vec![leaf, observer, wrapper]);
    let leaves = scalar_leaves(&u);
    assert_eq!(leaves[0].unwrap().depth, 1);
    assert_eq!(leaves[1], None);
    assert_eq!(leaves[2].unwrap().depth, 2);
}
