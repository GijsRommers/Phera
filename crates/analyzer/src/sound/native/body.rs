use super::super::control::branch_target;
use super::*;
use phera_bytecode::Instruction as I;

pub(super) fn body_code(f: &Function) -> Result<&[I], Rejection> {
    if f.returns_reference || f.parameters.iter().any(|p| p.by_reference) {
        return Err(Rejection::Reference);
    }
    if f.observes_arguments
        || f.argument_layout != ArgumentLayout::Fixed
        || f.parameters.iter().any(|p| p.variadic)
    {
        return Err(Rejection::Arguments);
    }
    if f.dynamic_scope
        || f.is_generator
        || f.captures != 0
        || !f.statics.is_empty()
        || !f.handlers.is_empty()
    {
        return Err(Rejection::Frame);
    }
    let code = &*f.instructions;
    if code.len() > MAX_BODY + 1 {
        return Err(Rejection::TooLarge);
    }
    // A branch to the last PC makes the implicit return observable, even
    // when the immediately preceding instruction is an explicit return.
    let code = match code {
        [
            ..,
            I::Return { .. } | I::ReturnChecked { .. } | I::ReturnNull,
            I::ReturnNull,
        ] if !code
            .iter()
            .any(|i| branch_target(i).is_some_and(|t| t.index() == code.len() - 1))
            && !f
                .method_sites
                .iter()
                .any(|s| s.after.index() == code.len() - 1) =>
        {
            &code[..code.len() - 1]
        }
        _ => code,
    };
    if code.len() > MAX_BODY {
        return Err(Rejection::TooLarge);
    }
    if !matches!(
        code.last(),
        Some(I::Return { .. } | I::ReturnNull | I::ReturnChecked { .. })
    ) {
        return Err(Rejection::ControlFlow);
    }
    Ok(code)
}

impl Context<'_> {
    pub(super) fn body(
        &self,
        at: FunctionRef,
        owner: Option<Owner>,
        slots: &mut Vec<(u32, FixedSlot)>,
    ) -> Candidate {
        let u = &self.units[at.unit.0 as usize].unit;
        let f = &u.functions[at.function as usize - 1];
        let code = body_code(f)?;
        let mut summary = Summary {
            shape: Shape::StraightLine,
            instructions: code.len() as u8,
            needs: if owner.is_some() {
                SEALED
            } else {
                Assumptions::NONE
            },
        };
        let this = owner.filter(|o| !o.is_static).map(|o| o.class);
        if matches!(
            code[0],
            I::CallMethod { .. } | I::CallDirect { .. } | I::InitCall { .. }
        ) {
            if !self.program.audit.holds.contains(SEALED) {
                return Err(Rejection::OpenWorld);
            }
            let target = self
                .forward(u, f, at.unit, this, code)
                .ok_or(Rejection::Callee)?;
            summary.shape = Shape::Forward(target);
            // Discovery is not execution. A cross-file helper can still
            // be undefined when PHP first reaches the forwarding site.
            summary.needs = if target.unit == at.unit {
                SEALED
            } else {
                SEALED.union(Assumptions::UNIT_LOADED)
            };
            return Ok(summary);
        }
        for (pc, &i) in code.iter().enumerate() {
            match i {
                I::Nop
                | I::LoadBool { .. }
                | I::LoadNull { .. }
                | I::LoadInt { .. }
                | I::LoadConst { .. }
                | I::Move { .. }
                | I::Assign { .. }
                | I::AssignConst { .. }
                | I::AssignTake { .. }
                | I::Clear { .. }
                | I::ClearSet { .. }
                | I::IssetLocal { .. }
                | I::Unary { .. }
                | I::Binary { .. }
                | I::BinaryInt { .. }
                | I::BuiltinUnary {
                    op: BuiltinUnary::TypeCheck(_),
                    ..
                }
                | I::Return { .. }
                | I::ReturnNull
                | I::ReturnChecked { .. } => {}
                I::FetchThis { .. } if this.is_some() => {}
                I::BinaryBranch { .. }
                | I::BinaryBranchIf { .. }
                | I::BinaryIntBranch { .. }
                | I::BinaryIntBranchIf { .. }
                | I::Jump { .. }
                | I::JumpIf { .. }
                | I::JumpIfNot { .. }
                | I::JumpIfNull { .. }
                | I::JumpIfNotNull { .. }
                | I::ReceiveDefault { .. } => {
                    let target = branch_target(&i).ok_or(Rejection::ControlFlow)?.index();
                    if target <= pc || target >= code.len() {
                        return Err(Rejection::ControlFlow);
                    }
                    summary.shape = Shape::Branching;
                }
                I::FetchProp {
                    path,
                    is_this: true,
                    ..
                }
                | I::AssignProp {
                    path,
                    is_this: true,
                    ..
                }
                | I::Fetch { path, .. } => {
                    let path = f.paths.get(path.index()).ok_or(Rejection::Layout)?;
                    match (path.base, path.steps.as_slice()) {
                        (PathBase::This { .. }, [Step::Property(id), rest @ ..])
                            if rest.is_empty()
                                || (matches!(i, I::Fetch { .. })
                                    && matches!(rest, [Step::Index(_)])) =>
                        {
                            let name = u.names.get(id.index()).ok_or(Rejection::Layout)?;
                            let slot = self
                                .property(this.ok_or(Rejection::Layout)?, name, false)?
                                .ok_or(Rejection::Layout)?;
                            slots.push((
                                at.function,
                                FixedSlot {
                                    at: pc as u8,
                                    slot,
                                    write: matches!(i, I::AssignProp { .. }),
                                },
                            ));
                        }
                        (PathBase::NamedStaticProperty { class, name, .. }, [])
                            if matches!(
                                i,
                                I::Fetch {
                                    mode: FetchMode::Read,
                                    ..
                                }
                            ) =>
                        {
                            let scope = owner.ok_or(Rejection::Layout)?.class;
                            let symbol = u.symbols.get(class.index()).ok_or(Rejection::Layout)?;
                            let lexical = &self.program.classes[scope.0 as usize].name;
                            if symbol.fallback.is_some()
                                || !(symbol.name.eq_ignore_ascii_case("self")
                                    || symbol.name.eq_ignore_ascii_case(lexical))
                            {
                                return Err(Rejection::Layout);
                            }
                            self.property(
                                scope,
                                u.names.get(name.index()).ok_or(Rejection::Layout)?,
                                true,
                            )?;
                        }
                        _ => return Err(Rejection::Layout),
                    }
                }
                I::BuiltinFrame { .. } => return Err(Rejection::Frame),
                I::BindReference { .. } | I::MakeReference { .. } | I::ReturnReference { .. } => {
                    return Err(Rejection::Reference);
                }
                _ => return Err(Rejection::Unsupported),
            }
        }
        Ok(summary)
    }

    /// The compiler puts the ordinary method call immediately after the
    /// quick one. Verify both name the same operation before treating them
    /// as one edge. No argument evaluation, spread, named or nested calls.
    fn forward(
        &self,
        u: &CompiledUnit,
        f: &Function,
        unit: UnitRef,
        this: Option<ClassRef>,
        code: &[I],
    ) -> Option<FunctionRef> {
        let (&I::Return { src }, call) = code.split_last()? else {
            return None;
        };
        let (target, count) = match *call.first()? {
            I::CallDirect {
                function,
                dst,
                count,
                result: CallResult::Used,
                ..
            } if call.len() == 1 && dst == src && u.hoisted.contains(&function) => (
                FunctionRef {
                    unit,
                    function: function.0 + 1,
                },
                count as usize,
            ),
            I::InitCall { function } => {
                let symbol = u.symbols.get(function.index())?;
                if symbol.fallback.is_some() {
                    return None;
                }
                let name = symbol.name.to_ascii_lowercase();
                let table = &self.program.functions;
                let index = table
                    .binary_search_by(|(n, ..)| n.as_ref().cmp(&name))
                    .ok()?;
                let (_, DeclUniqueness::Unique { hoisted: true, .. }, target) = table[index] else {
                    return None;
                };
                let [
                    _,
                    sends @ ..,
                    I::Call {
                        dst,
                        result: CallResult::Used,
                    },
                ] = call
                else {
                    return None;
                };
                if *dst != src || !sends.iter().all(|i| matches!(i, I::SendLocal { .. })) {
                    return None;
                }
                (target, sends.len())
            }
            I::CallMethod {
                site,
                dst,
                result: CallResult::Used,
            } if dst == src => {
                let site = f.method_sites.get(site.index())?;
                if site.after.index() != call.len() || site.receiver_taken {
                    return None;
                }
                let mut slow = &call[1..];
                let class = if site.this {
                    let [I::FetchThis { dst }, rest @ ..] = slow else {
                        return None;
                    };
                    if *dst != site.receiver {
                        return None;
                    }
                    slow = rest;
                    this?
                } else {
                    let p = f.parameters.get(site.receiver.index())?;
                    if p.has_default {
                        return None;
                    }
                    let ty = u.types.get(p.ty?.index())?;
                    let [id] = ty.classes.as_slice() else {
                        return None;
                    };
                    if ty.intersection || ty.mask.0 != 0 {
                        return None;
                    }
                    super::super::type_facts::named(self.program, u.names.get(id.index())?)?
                };
                let [
                    I::InitMethodCall { receiver, method },
                    sends @ ..,
                    I::Call {
                        dst,
                        result: CallResult::Used,
                    },
                ] = slow
                else {
                    return None;
                };
                if *receiver != site.receiver || *method != site.method || *dst != src {
                    return None;
                }
                let sends = match sends {
                    [sends @ .., I::Clear { reg }] if site.this && *reg == site.receiver => sends,
                    _ => sends,
                };
                let args = f.site_arguments.get(site.argument_range())?;
                let same_send = |(i, a): (&I, &SiteArgument)| matches!((i, a), (I::SendLocal { local }, SiteArgument::Local(r)) if local == r);
                if sends.len() != args.len() || !sends.iter().zip(args).all(same_send) {
                    return None;
                }
                (
                    super::super::hierarchy::instance_method(
                        self.program,
                        class,
                        &u.names.get(method.index())?.to_ascii_lowercase(),
                    )?,
                    args.len(),
                )
            }
            _ => return None,
        };
        let callee = self
            .units
            .get(target.unit.0 as usize)?
            .unit
            .functions
            .get(target.function.checked_sub(1)? as usize)?;
        (count == callee.parameters.len()).then_some(target)
    }
}
