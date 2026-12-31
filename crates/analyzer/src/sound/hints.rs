//! PHPDoc is a source of guard predictions only. This module has no path
//! to ProgramFacts, native summaries or argument-check proofs as a writer.
use super::{AnalyzedWorld, type_facts::unique_named};
use crate::{
    names::Names,
    phpdoc::{self, Annotation, Templates},
    types::{CollectionKind, ShapeKind, ValueType as T},
};
use phera_ast::StatementKind;
use phera_bytecode::{CompiledUnit, Reg, facts::*};
use phera_lexer::{Lexer, TokenKind};
use phera_source::Span;

/// Compare the live dereferenced value against the mask. For an object
/// arm with a prediction, also compare its exact loaded class identity.
/// A miss resumes PHP at the guard, never a TypeError. A successful guard
/// proves only the tested tag/class, not generics, array shape or ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeculativeHint {
    pub mask: SoundMask,
    pub exact_class: Option<ClassRef>,
}

impl SpeculativeHint {
    /// A single tag comparison suffices for this prediction. PHP bool
    /// spans both true and false bits.
    pub fn single_tag(self) -> Option<SoundMask> {
        (self.exact_class.is_none()
            && (self.mask.0.is_power_of_two() || self.mask == SoundMask::BOOL))
            .then_some(self.mask)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Site {
    Parameter(FunctionRef, u32),
    Return(FunctionRef),
    Local(FunctionRef, u16),
    Property(ClassRef, u32),
}

/// Sparse predictions for documented declarations and named locals.
/// Contradictory native declarations do not change these predictions,
/// and predictions never discharge a native type check.
#[derive(Debug, Default, Clone)]
pub struct SpeculativeHints {
    entries: Vec<(Site, SpeculativeHint)>,
}

impl SpeculativeHints {
    fn get(&self, site: Site) -> Option<SpeculativeHint> {
        let i = self.entries.binary_search_by_key(&site, |e| e.0).ok()?;
        Some(self.entries[i].1)
    }

    pub fn parameter(&self, f: FunctionRef, index: usize) -> Option<SpeculativeHint> {
        self.get(Site::Parameter(f, u32::try_from(index).ok()?))
    }

    pub fn returns(&self, f: FunctionRef) -> Option<SpeculativeHint> {
        self.get(Site::Return(f))
    }

    /// A prediction for a named register. Check at each use, including
    /// after reassignment. Multiple @var predictions are combined.
    pub fn local(&self, f: FunctionRef, local: Reg) -> Option<SpeculativeHint> {
        self.get(Site::Local(f, local.0))
    }

    /// Index in the declaring class's properties, including statics.
    pub fn property(&self, declaring: ClassRef, index: usize) -> Option<SpeculativeHint> {
        self.get(Site::Property(declaring, u32::try_from(index).ok()?))
    }

    fn record(&mut self, w: &AnalyzedWorld, site: Site, annotation: &Annotation) {
        if let Some(hint) = prediction(w, &annotation.ty) {
            self.entries.push((site, hint));
        }
    }

    fn collect(w: &AnalyzedWorld) -> Self {
        let mut hints = Self::default();
        for (unit, facts) in w.units.iter().zip(&w.unit_facts) {
            let u = &unit.unit;
            let source = u
                .reflection_source
                .as_deref()
                .or_else(|| w.local_sources.get(&facts.unit).map(AsRef::as_ref));
            let Some(source) = source.and_then(|s| std::str::from_utf8(s).ok()) else {
                continue;
            };
            if !source.contains("/**") || !source.contains('@') {
                continue;
            }
            hints.read_unit(w, u, facts, source);
        }
        hints.entries.sort_unstable_by_key(|e| e.0);
        hints.entries.dedup_by(|a, b| {
            if a.0 != b.0 {
                return false;
            }
            b.1 = union(a.1, b.1);
            true
        });
        hints
    }

    fn read_unit(
        &mut self,
        w: &AnalyzedWorld,
        u: &CompiledUnit,
        facts: &UnitBuildFacts,
        source: &str,
    ) {
        // Reuse the checker's namespace and group-use resolution. Drop the
        // syntax tree before processing the next unit.
        let Ok(program) = phera_parser::parse_on_current_stack(source) else {
            return;
        };
        let global = Names::for_block(String::new(), &program.statements);
        let mut scopes = Vec::new();
        for s in &program.statements {
            if let StatementKind::Namespace {
                name, statements, ..
            } = &s.kind
            {
                let namespace = name.as_ref().map(|n| n.text.clone()).unwrap_or_default();
                scopes.push((s.span, Names::for_block(namespace, statements)));
            }
        }
        let read = |span: Span, inherited: &Templates| {
            let names = scopes
                .iter()
                .find(|(s, _)| s.start <= span.start && span.start < s.end)
                .map_or(&global, |(_, names)| names);
            phpdoc::read(source, Some(span), names, inherited)
        };
        let function = |i: usize| FunctionRef {
            unit: facts.unit,
            function: i as u32 + 1,
        };
        let mut templates = Vec::new();
        let mut owners = vec![None; u.functions.len()];
        for (i, (d, &id)) in u.classes.iter().zip(&facts.classes).enumerate() {
            if !w.guarded.sites[id.0 as usize]
                .is_some_and(|s| s.unit == facts.unit.0 && s.class.index() == i)
            {
                continue;
            }
            let doc = read(d.metadata.doc_comment, &Templates::default());
            for (j, p) in d.properties.iter().enumerate() {
                let Some(name) = u.names.get(p.name.index()) else {
                    continue;
                };
                let property = read(p.metadata.doc_comment, &doc.templates);
                if let Some(a) = property
                    .variables
                    .get(&Some(name.clone()))
                    .or_else(|| property.variables.get(&None))
                    .or_else(|| doc.properties.get(name))
                {
                    self.record(w, Site::Property(id, j as u32), a);
                }
            }
            for m in &d.methods {
                if let Some(owner) = owners.get_mut(m.function.index()) {
                    *owner = Some(templates.len());
                }
            }
            templates.push(doc.templates);
        }
        let empty = Templates::default();
        for (i, (f, meta)) in u.functions.iter().zip(&u.function_metadata).enumerate() {
            let span = meta.declaration.doc_comment;
            if span.start == span.end {
                continue;
            }
            let doc = read(span, owners[i].map_or(&empty, |id| &templates[id]));
            for (j, p) in f.parameters.iter().enumerate() {
                if let Some(a) = u.names.get(p.name.index()).and_then(|n| doc.params.get(n)) {
                    self.record(w, Site::Parameter(function(i), j as u32), a);
                }
            }
            if let Some(a) = doc.returns {
                self.record(w, Site::Return(function(i)), &a);
            }
        }
        if !has_var(source) {
            return;
        }
        // A lexer excludes strings and non-PHP text. Pick the innermost
        // function span so nested closures do not annotate their parent.
        let mut lexer = Lexer::new(source).with_doc_comments();
        while let Ok(token) = lexer.next_token() {
            if token.kind == TokenKind::Eof {
                break;
            }
        }
        for (offset, span) in lexer.take_doc_comments() {
            if !source.get(span.start..span.end).is_some_and(has_var) {
                continue;
            }
            let inner = u
                .function_metadata
                .iter()
                .enumerate()
                .filter(|(_, m)| {
                    m.declaration.span.start <= span.start && span.end <= m.declaration.span.end
                })
                .min_by_key(|(_, m)| m.declaration.span.end - m.declaration.span.start);
            let (id, f, inherited) = match inner {
                Some((i, _)) => (
                    function(i),
                    &u.functions[i],
                    owners[i].map_or(&empty, |id| &templates[id]),
                ),
                None if u.classes.iter().any(|d| {
                    d.metadata.span.start <= span.start && span.end <= d.metadata.span.end
                }) =>
                {
                    continue;
                }
                None => (
                    FunctionRef {
                        unit: facts.unit,
                        function: 0,
                    },
                    &u.main,
                    &empty,
                ),
            };
            for (name, a) in read(span, inherited).variables {
                let name = name.as_deref().or_else(|| {
                    source
                        .get(offset..)?
                        .strip_prefix('$')?
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                });
                if let Some(name) = name
                    && let Some(i) = f
                        .locals
                        .iter()
                        .position(|n| u.names.get(n.index()).is_some_and(|s| s == name))
                    && let Ok(i) = u16::try_from(i)
                {
                    self.record(w, Site::Local(id, i), &a);
                }
            }
        }
    }
}

pub(super) fn has_var(source: &str) -> bool {
    source.contains("@var") || source.contains("-var")
}

impl AnalyzedWorld {
    /// Parse documentation only when a consumer requests it. Use the same
    /// stack budget as the checker for parsing and dropping syntax trees.
    pub fn speculative_hints(&self) -> &SpeculativeHints {
        self.hints.get_or_init(|| {
            std::thread::scope(|scope| {
                std::thread::Builder::new()
                    .stack_size(phera_parser::PARSER_STACK_BYTES)
                    .spawn_scoped(scope, || SpeculativeHints::collect(self))
                    .ok()
                    .and_then(|worker| worker.join().ok())
                    .unwrap_or_default()
            })
        })
    }
}

fn union(a: SpeculativeHint, b: SpeculativeHint) -> SpeculativeHint {
    let exact_class = if !a.mask.intersects(SoundMask::OBJECT) {
        b.exact_class
    } else if !b.mask.intersects(SoundMask::OBJECT) || a.exact_class == b.exact_class {
        a.exact_class
    } else {
        None
    };
    SpeculativeHint {
        mask: a.mask.union(b.mask),
        exact_class,
    }
}

fn prediction(w: &AnalyzedWorld, ty: &T) -> Option<SpeculativeHint> {
    let mut exact_class = None;
    let mask = match ty {
        T::Null => SoundMask::NULL,
        T::Bool | T::BoolLiteral(_) => SoundMask::BOOL,
        T::Int | T::IntRange(..) | T::IntLiteral(_) => SoundMask::INT,
        T::Float => SoundMask::FLOAT,
        T::String | T::StringLiteral(_) | T::StringRefinement(_) | T::ClassString(_) => {
            SoundMask::STRING
        }
        T::Resource => SoundMask::RESOURCE,
        T::Shape(s) if s.kind == ShapeKind::Object => SoundMask::OBJECT,
        T::Collection(c) if c.kind == CollectionKind::Iterable => {
            SoundMask::ARRAY.union(SoundMask::OBJECT)
        }
        T::Array | T::Collection(_) | T::Shape(_) => SoundMask::ARRAY,
        T::Iterable => SoundMask::ARRAY.union(SoundMask::OBJECT),
        T::Object | T::This => SoundMask::OBJECT,
        T::Class(_) | T::Generic(_) => {
            let name = match ty {
                T::Class(name) => name,
                T::Generic(g) => &g.base,
                _ => unreachable!(),
            };
            exact_class = unique_named(&w.program_facts, name)
                .and_then(|id| w.class_candidates(id)?.single_concrete);
            SoundMask::OBJECT
        }
        T::Template(t) => return prediction(w, &t.bound),
        T::Union(types) | T::BenevolentUnion(types) => {
            let (first, rest) = types.split_first()?;
            return rest.iter().try_fold(prediction(w, first)?, |a, b| {
                Some(union(a, prediction(w, b)?))
            });
        }
        _ => return None,
    };
    Some(SpeculativeHint { mask, exact_class })
}
