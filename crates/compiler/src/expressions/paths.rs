//! Mixed array and property paths preserve evaluation order and shared object identity.

use super::operand_order::is_superglobal;
use crate::ir::PathStep as Step;
use crate::ir::{Constant, Instruction, Place, PlaceScope};
use crate::{CompileError, Compiler};
use phera_ast as ast;
use phera_bytecode::{FetchMode, Reg};

enum Access<'a> {
    Place,
    Read,
    Assignment(&'a mut Vec<DeferredIndex>),
}

pub(super) struct DeferredIndex {
    pub(super) source: Place,
    pub(super) destination: Reg,
    pub(super) line: usize,
}

impl Compiler<'_> {
    /// Lower every postfix access into one path, including object roots produced by calls.
    pub(crate) fn place(&mut self, expression: &ast::Expression) -> Result<Place, CompileError> {
        self.writable_place(expression, Access::Place)
    }

    pub(super) fn assignment_place(
        &mut self,
        expression: &ast::Expression,
        indexes: &mut Vec<DeferredIndex>,
    ) -> Result<Place, CompileError> {
        self.writable_place(expression, Access::Assignment(indexes))
    }

    fn writable_place(
        &mut self,
        expression: &ast::Expression,
        access: Access<'_>,
    ) -> Result<Place, CompileError> {
        if crate::expressions::nullsafe::contains_nullsafe(expression) {
            return Err(self.error(
                "Can't use nullsafe operator in write context",
                self.lines.line(expression.span.start),
            ));
        }
        if matches!(&expression.kind, ast::ExpressionKind::Variable(ast::Variable::Named(name))
            if name == "this")
        {
            return Err(self.error(
                "Cannot re-assign $this",
                self.lines.line(expression.span.start),
            ));
        }
        match expression.kind {
            ast::ExpressionKind::Call { .. } => {
                return Err(self.error(
                    "Can't use function return value in write context",
                    self.lines.line(expression.span.start),
                ));
            }
            ast::ExpressionKind::MethodCall { .. } | ast::ExpressionKind::StaticCall { .. } => {
                return Err(self.error(
                    "Can't use method return value in write context",
                    self.lines.line(expression.span.start),
                ));
            }
            _ => {}
        }
        self.refuse_temporary(expression)?;
        self.access_path(expression, access).map(|(place, _)| place)
    }

    /// `(new A)["k"] = 1` would write to something nobody can read.
    pub(crate) fn refuse_temporary(
        &self,
        expression: &ast::Expression,
    ) -> Result<(), CompileError> {
        let mut root = expression;
        while let ast::ExpressionKind::Index { target, .. }
        | ast::ExpressionKind::Property { target, .. } = &root.kind
        {
            root = target;
        }
        let message = match root.kind {
            ast::ExpressionKind::Variable(_)
            | ast::ExpressionKind::StaticProperty { .. }
            | ast::ExpressionKind::Call { .. }
            | ast::ExpressionKind::MethodCall { .. }
            | ast::ExpressionKind::StaticCall { .. }
            | ast::ExpressionKind::Exit(_) => None,
            ast::ExpressionKind::Clone { .. } => {
                Some("Cannot use result of built-in function in write context")
            }
            _ => Some("Cannot use temporary expression in write context"),
        };
        if let Some(message) = message {
            return Err(self.error(message, self.lines.line(expression.span.start)));
        }
        Ok(())
    }

    /// `return` and `yield` of a function that returns by reference refuse
    /// a place that has no variable to refer to.
    pub(crate) fn check_returned_place(
        &self,
        expression: &ast::Expression,
    ) -> Result<(), CompileError> {
        if super::places::is_variable_or_call(expression)
            && super::nullsafe::contains_nullsafe(expression)
        {
            return Err(self.error(
                "Cannot take reference of a nullsafe chain",
                self.lines.line(expression.span.start),
            ));
        }
        if matches!(
            expression.kind,
            ast::ExpressionKind::Index { .. } | ast::ExpressionKind::Property { .. }
        ) {
            self.refuse_temporary(expression)?;
        }
        Ok(())
    }

    /// The place a reference is taken from: `[&$x]`, `$a = &$x`.
    ///
    /// `$this` cannot be rebound, so PHP takes the reference from a copy of
    /// it: `[&$this]` holds a reference to the object, and assigning through
    /// that reference leaves `$this` alone.
    pub(crate) fn reference_source(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<Place, CompileError> {
        if !crate::helpers::is_this(expression) {
            return self.place(expression);
        }
        let copy = self.allocate_register()?;
        self.emit(Instruction::This { destination: copy }, line);
        Ok(Place {
            base: copy,
            scope: PlaceScope::Local,
            path: Vec::new(),
        })
    }

    /// Evaluate the root first and each dynamic key once in source order.
    pub(crate) fn readable_place(
        &mut self,
        expression: &ast::Expression,
    ) -> Result<Place, CompileError> {
        self.access_path(expression, Access::Place)
            .map(|(place, _)| place)
    }

    /// Keep one fetch for same-line paths and give each multiline segment its own line.
    pub(crate) fn compile_read(
        &mut self,
        expression: &ast::Expression,
    ) -> Result<Reg, CompileError> {
        let (place, line) = self.access_path(expression, Access::Read)?;
        self.emit_path_read(place, line)
    }

    fn emit_path_read(&mut self, place: Place, line: usize) -> Result<Reg, CompileError> {
        if place.path.iter().any(|step| matches!(step, Step::Append)) {
            return Err(self.error("Cannot use [] for reading", line));
        }
        self.emit_property_reads(place, FetchMode::Read, line)
    }

    /// Reads `place` with one read per property of a property chain, as
    /// PHP fetches them: `$m->author->name` reads `$m->author` into a
    /// temporary and then `->name` of that. A `__get` that answers
    /// `author` is then entered like that of any one-property read (see
    /// the VM's `fast_magic`), and the next read starts from its result.
    ///
    /// Each read before the last is an ordinary read for an ordinary read,
    /// and a quiet one for `isset()`, `empty()` and `??` (PHP's
    /// `FETCH_OBJ_IS`, which asks `__isset` before `__get`). Every key of
    /// the path was evaluated before (PHP delays the fetches the same way).
    /// The temporaries are cleared right after the read that used them, as
    /// PHP frees them, so that an object only they held is destroyed before
    /// the result is used. Steps other than two named properties in a row
    /// stay in one path (`$this->items[$key]`, `$rows[$i]->name`).
    pub(super) fn emit_property_reads(
        &mut self,
        mut place: Place,
        mode: FetchMode,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let mut temporaries = Vec::new();
        while let Some(split) = place
            .path
            .windows(2)
            .position(|pair| matches!(pair, [Step::Property(_), Step::Property(_)]))
        {
            let rest = place.path.split_off(split + 1);
            let destination = self.allocate_register()?;
            let mode = match mode {
                FetchMode::Read => FetchMode::Read,
                _ => FetchMode::Quiet,
            };
            self.emit(
                Instruction::Read {
                    destination,
                    place,
                    mode,
                },
                line,
            );
            temporaries.push(destination);
            place = Place {
                base: destination,
                scope: PlaceScope::Local,
                path: rest,
            };
        }
        let destination = self.allocate_register()?;
        self.emit(
            Instruction::Read {
                destination,
                place,
                mode,
            },
            line,
        );
        for register in temporaries {
            self.release(register, line);
        }
        Ok(destination)
    }

    pub(super) fn access_line(&self, access: &ast::Expression) -> usize {
        match &access.kind {
            ast::ExpressionKind::Property { name, .. } => self.member_line(name),
            ast::ExpressionKind::StaticProperty { name_start, .. } => self.lines.line(*name_start),
            ast::ExpressionKind::Index {
                index: Some(index), ..
            } => self.lines.line(index.span.end.saturating_sub(1)),
            _ => self.lines.line(access.span.start),
        }
    }

    fn access_path(
        &mut self,
        expression: &ast::Expression,
        mut usage: Access<'_>,
    ) -> Result<(Place, usize), CompileError> {
        let line = self.lines.line(expression.span.start);
        let mut node = expression;
        let mut postfix = Vec::new();
        // PHP evaluates every key before it fetches the first level, and a
        // variable is read by its fetch: `$a[$i][$i = 2]` is `$a[2][2]`.
        let mut variables = Vec::new();
        while let ast::ExpressionKind::Index { target, .. }
        | ast::ExpressionKind::Property { target, .. } = &node.kind
        {
            // The rest of a long chain is compiled already (see `chains`).
            if self.is_compiled_operand(node) {
                break;
            }
            self.note_hook_backing(node);
            postfix.push(node);
            node = target;
        }
        let mut fetch_line = self.access_line(node);
        let (base, scope) = match &node.kind {
            ast::ExpressionKind::Variable(ast::Variable::Named(name)) if name == "this" => {
                (self.allocate_register()?, PlaceScope::This)
            }

            ast::ExpressionKind::StaticProperty {
                class,
                name: ast::Variable::Named(name),
                ..
            } if matches!(class.kind, ast::ExpressionKind::Name(_)) => {
                // `Post::$count`, and `self::`, `static::` and `parent::`,
                // which the VM resolves from the running frame.
                let class = self.object_class_name(class, line)?;
                let scratch = self.allocate_register()?;
                (
                    scratch,
                    PlaceScope::NamedStaticProperty {
                        class,
                        name: name.clone(),
                        scratch,
                    },
                )
            }
            ast::ExpressionKind::StaticProperty { class, name, .. } => {
                let class = if matches!(class.kind, ast::ExpressionKind::Name(_)) {
                    let class = self.object_class_name(class, line)?;
                    let destination = self.allocate_register()?;
                    self.emit(
                        crate::ir::Instruction::ClassName { destination, class },
                        line,
                    );
                    destination
                } else {
                    self.compile_expression(class)?
                };
                let name = match name {
                    ast::Variable::Named(name) => {
                        self.literal(Constant::Bytes(name.as_bytes().to_vec()), line)?
                    }
                    ast::Variable::Dynamic(name) => self.compile_expression(name)?,
                };
                (
                    class,
                    PlaceScope::StaticProperty {
                        name,
                        scratch: self.allocate_register()?,
                    },
                )
            }

            ast::ExpressionKind::Variable(ast::Variable::Named(name)) if name == "GLOBALS" => {
                (self.allocate_register()?, PlaceScope::Globals)
            }
            ast::ExpressionKind::Variable(ast::Variable::Named(name)) if is_superglobal(name) => (
                self.literal(Constant::Bytes(name.as_bytes().to_vec()), line)?,
                PlaceScope::Global(self.allocate_register()?),
            ),
            ast::ExpressionKind::Variable(ast::Variable::Named(name)) if name != "this" => {
                (self.local(name)?, PlaceScope::Local)
            }
            ast::ExpressionKind::Variable(ast::Variable::Dynamic(name)) => {
                self.function.dynamic_scope = true;
                (self.compile_expression(name)?, PlaceScope::Dynamic)
            }
            _ => (self.compile_subject(node)?, PlaceScope::Local),
        };
        let mut place = Place {
            base,
            scope,
            path: Vec::new(),
        };
        for access in postfix.into_iter().rev() {
            if matches!(usage, Access::Read) {
                let access_line = self.access_line(access);
                if fetch_line != access_line
                    && (!place.path.is_empty()
                        || matches!(
                            place.scope,
                            PlaceScope::StaticProperty { .. }
                                | PlaceScope::NamedStaticProperty { .. }
                        ))
                {
                    self.read_deferred_indexes(&std::mem::take(&mut variables));
                    let base = self.emit_path_read(place, fetch_line)?;
                    place = Place {
                        base,
                        scope: PlaceScope::Local,
                        path: Vec::new(),
                    };
                }
                fetch_line = access_line;
            }
            let (key, step): (_, fn(Reg) -> Step) = match &access.kind {
                ast::ExpressionKind::Index {
                    index: Some(index), ..
                } => (Some(&**index), Step::Index),
                ast::ExpressionKind::Property {
                    name: ast::MemberName::Expression(name),
                    ..
                } => (Some(&**name), Step::DynamicProperty),
                _ => (None, Step::Index),
            };
            let step = match (key, &access.kind) {
                (Some(key), _) => {
                    let deferred = match &mut usage {
                        Access::Assignment(indexes) => &mut **indexes,
                        Access::Place | Access::Read => &mut variables,
                    };
                    if self.compiled_variable(key)?.is_some() && place.scope != PlaceScope::Globals
                    {
                        let source = self.readable_place(key)?;
                        let destination = self.allocate_register()?;
                        deferred.push(DeferredIndex {
                            source,
                            destination,
                            line: self.lines.line(key.span.start),
                        });
                        step(destination)
                    } else {
                        step(self.compile_expression(key)?)
                    }
                }
                (None, ast::ExpressionKind::Index { .. }) => Step::Append,
                (
                    None,
                    ast::ExpressionKind::Property {
                        name: ast::MemberName::Identifier(name),
                        ..
                    },
                ) => Step::Property(name.name.clone()),
                _ => return Err(self.error("Invalid access path", line)),
            };
            if place.scope == PlaceScope::Globals && place.path.is_empty() {
                let Step::Index(name) = step else {
                    return Err(self.error("Cannot use [] for reading", line));
                };
                place.scope = PlaceScope::Global(place.base);
                place.base = name;
            } else {
                place.path.push(step);
            }
        }
        self.read_deferred_indexes(&variables);
        Ok((place, fetch_line))
    }
}
