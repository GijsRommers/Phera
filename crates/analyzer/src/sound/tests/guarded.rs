use super::{config, hash, project};
use crate::sound::{test_support::*, *};
use phera_bytecode::{Instruction as I, facts::*, *};
use phera_source::Span;

fn build(
    unit: &CompiledUnit,
    source: &str,
    mode: BuildMode,
    allow: &[DynamicKind],
) -> AnalyzedWorld {
    let (_dir, root) = project(&[("index.php", source)]);
    let mut cfg = config(&root, mode);
    cfg.allow = allow.into();
    close_and_analyze(
        &cfg,
        discover_initial(&cfg).unwrap(),
        |_, _| Ok(unit.clone()),
        hash,
    )
    .unwrap()
}

fn at(function: u32) -> FunctionRef {
    FunctionRef {
        unit: UnitRef(0),
        function,
    }
}

fn param(ty: Option<u32>) -> Parameter {
    Parameter {
        name: NameId(0),
        ty: ty.map(TypeId),
        by_reference: false,
        variadic: false,
        has_default: false,
        default_display: None,
        line: 1,
    }
}

fn fixture() -> CompiledUnit {
    let mut u = unit_of(vec![
        I::Include {
            kind: IncludeKind::Include,
            dst: Reg(1),
            path: Reg(0),
        },
        I::Eval {
            dst: Reg(1),
            source: Reg(0),
        },
        I::InitCall {
            function: SymbolId(1),
        },
        I::Call {
            dst: Reg(0),
            result: CallResult::Discarded,
        },
    ]);
    u.names = ["x", "Handler", "handle", "payload"]
        .map(String::from)
        .into();
    u.symbols = vec![symbol("Handler", None), symbol("class_alias", None)];
    let mut base = class("Handler", None);
    base.is_abstract = true;
    base.methods.push(method(2, 0));
    base.properties.push(PropertyDeclaration {
        metadata: Default::default(),
        name: NameId(3),
        ty: Some(TypeId(0)),
        default: None,
        visibility: Visibility::Private,
        set_visibility: None,
        is_final: false,
        promoted: false,
        is_static: false,
        is_readonly: false,
        hooks: None,
    });
    let child = class("Concrete", Some(SymbolId(0)));
    u.classes = vec![base, child];
    u.hoisted_classes = vec![ClassId(0), ClassId(1)];
    u.types.push(Type {
        mask: TypeMask::default(),
        classes: vec![NameId(1)],
        intersection: false,
        display: "Handler".into(),
    });
    for (name, mask) in [
        ("int", TypeMask::INT),
        ("float", TypeMask::FLOAT),
        ("string", TypeMask::STRING),
        ("bool", TypeMask::BOOL),
        ("array", TypeMask::ARRAY),
    ] {
        u.types.push(Type {
            mask,
            classes: vec![],
            intersection: false,
            display: name.into(),
        });
    }
    let mut handler = function(vec![I::ReturnNull]);
    handler.parameters.push(param(Some(1)));
    handler.locals.push(NameId(0));
    let mut caller = function(vec![
        I::LoadInt {
            dst: Reg(1),
            value: 42,
        },
        I::CallMethod {
            site: MethodSiteId(0),
            dst: Reg(2),
            result: CallResult::Used,
        },
        I::InitMethodCall {
            receiver: Reg(0),
            method: NameId(2),
        },
        I::SendValue {
            src: Reg(1),
            of_call: false,
        },
        I::Call {
            dst: Reg(2),
            result: CallResult::Used,
        },
        I::Return { src: Reg(2) },
    ]);
    caller.parameters.push(param(Some(0)));
    caller.return_type = Some(TypeId(0));
    caller.locals.push(NameId(0));
    caller.method_sites.push(MethodSite {
        receiver: Reg(0),
        method: NameId(2),
        first_argument: 0,
        arguments: 1,
        after: Target(5),
        receiver_taken: false,
        this: false,
    });
    caller.site_arguments.push(SiteArgument::Value(Reg(1)));
    u.functions = vec![handler, caller];
    u
}

#[test]
fn open_names_require_live_identity_even_for_a_single_concrete_leaf() {
    let u = fixture();
    for (mode, allow, holds) in [
        (BuildMode::Hybrid, &[][..], Assumptions::NONE),
        (
            BuildMode::Strict,
            &[DynamicKind::ClassAlias][..],
            Assumptions::SEALED_HIERARCHY,
        ),
        (
            BuildMode::Strict,
            &[DynamicKind::Eval][..],
            Assumptions::NONE,
        ),
    ] {
        let w = build(&u, "", mode, allow);
        let [base, child] = *w.unit_facts[0].classes else {
            panic!()
        };
        assert_eq!(w.program_facts.audit.holds, holds);
        for c in &w.program_facts.classes {
            assert!(c.slots.is_empty() && !c.flags.contains(ClassFlags::LAYOUT_EXACT));
        }
        let body = &w.unit_facts[0].functions[2];
        assert!(body.calls.is_empty() && body.returns.is_unknown());
        assert!(body.block_types.is_empty());
        assert_eq!(
            w.class_candidates(base).unwrap().single_concrete,
            Some(child)
        );
        assert!(w.class_candidates(child).unwrap().discovered_leaf);
        assert_eq!(
            &*w.guarded_layout(child).unwrap().slots[0].key,
            b"\0Handler\0payload"
        );
        assert_eq!(w.slot_type(child, 0).unwrap().bound, Some(base));
        assert_eq!(w.parameter_type(at(2), 0).unwrap().bound, Some(base));
    }
}

#[test]
fn ambiguous_receivers_and_unknown_storage_are_rejected() {
    let mut u = fixture();
    u.classes[0].is_abstract = false;
    let world = |u: &CompiledUnit| build(u, "", BuildMode::Hybrid, &[]);
    let w = world(&u);
    let [base, child] = *w.unit_facts[0].classes else {
        panic!()
    };
    assert_eq!(w.class_candidates(base).unwrap().single_concrete, None);
    u.classes[1].properties = u.classes[0].properties.clone();
    assert!(world(&u).guarded_layout(child).is_none());
    u.classes[1].properties.clear();
    u.classes.push(u.classes[0].clone());
    let duplicate = world(&u);
    assert!(duplicate.class_candidates(base).is_none());
    assert!(duplicate.guarded_layout(child).is_none());
}

fn span(source: &str, text: &str) -> Span {
    let start = source.find(text).unwrap();
    Span::new(start, start + text.len())
}

#[test]
fn lying_docs_are_predictions_only_and_phpstan_imports_resolve() {
    let comment = "/** @param string $x\n * @phpstan-param H|null $x\n * @return list<int> */";
    let source = format!(
        "<?php namespace App; use Handler as H;\n{comment}\nfunction run(int $x): int {{ return $x; }}\nclass Bag {{ /** @var string */ public $payload; }}"
    );
    let mut u = fixture();
    u.reflection_source = Some(source.as_bytes().into());
    u.function_metadata.resize(2, Default::default());
    u.function_metadata[1].declaration.doc_comment = span(&source, comment);
    u.classes[0].properties[0].metadata.doc_comment = span(&source, "/** @var string */");
    u.functions[1].parameters[0].ty = Some(TypeId(1));
    u.functions[1].return_type = Some(TypeId(1));
    let w = build(&u, &source, BuildMode::Hybrid, &[]);
    let [base, child] = *w.unit_facts[0].classes else {
        panic!()
    };
    let hints = w.speculative_hints();
    let hint = hints.parameter(at(2), 0).unwrap();
    assert_eq!(hint.mask, SoundMask::OBJECT.union(SoundMask::NULL));
    assert_eq!(hint.exact_class, Some(child));
    assert!(hint.single_tag().is_none());
    assert_eq!(
        hints.returns(at(2)).unwrap().single_tag(),
        Some(SoundMask::ARRAY)
    );
    assert_eq!(hints.property(base, 0).unwrap().mask, SoundMask::STRING);
    assert_eq!(w.unit_facts[0].functions[2].returns, SoundType::INT);
    u.reflection_source = None;
    u.function_metadata.clear();
    let clean = build(&u, "", BuildMode::Hybrid, &[]);
    assert_eq!(w.unit_facts, clean.unit_facts);
    assert_eq!(w.program_facts, clean.program_facts);
}

#[test]
fn inline_only_docs_do_not_require_reflection_source_or_leak_between_functions() {
    let body = "function f($x) { /** @var string $x */ return $x; }";
    let source = format!("<?php {body} function g($x) {{ return '/** @var float $x */'; }}");
    let mut u = unit_of(vec![]);
    u.names.push("x".into());
    let mut f = function(vec![I::Return { src: Reg(0) }]);
    f.parameters.push(param(None));
    f.locals.push(NameId(0));
    u.functions = vec![f.clone(), f];
    u.function_metadata.resize(2, Default::default());
    u.function_metadata[0].declaration.span = span(&source, body);
    let w = build(&u, &source, BuildMode::Hybrid, &[]);
    let hints = w.speculative_hints();
    assert_eq!(hints.local(at(1), Reg(0)).unwrap().mask, SoundMask::STRING);
    assert!(hints.local(at(2), Reg(0)).is_none());
    assert!(hints.parameter(at(1), 0).is_none());
    assert!(w.unit_facts[0].functions[1].returns.is_unknown());
}
