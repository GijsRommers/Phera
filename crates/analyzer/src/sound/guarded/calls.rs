//! Scan only requested callers. Receiver predictions always need dispatch
//! guards. Argument proofs are separate and die at joins and reentry.
use super::*;
use phera_bytecode::Instruction as I;

/// Guard the live caller and callee declarations (including the identity
/// of any named parameter bounds), then apply the method guard if present.
/// Only skip the indicated *type* checks on the supplied values
/// after ordinary argument binding. Keep arity, default, reference and
/// return semantics. Reentry between sampling and binding invalidates the
/// plan. Bits 0..63 cover the first 64 positional arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedCall {
    pub at: u32,
    pub target: FunctionRef,
    pub method: Option<MethodGuard>,
    pub exact_arguments: u64,
}

impl AnalyzedWorld {
    fn exact_arguments(
        &self,
        target: FunctionRef,
        args: impl Iterator<Item = Reg>,
        values: &[Option<DeclaredType>],
    ) -> u64 {
        let Some((u, f)) = self.function_at(target) else {
            return 0;
        };
        let mut bits = 0;
        for (i, (p, arg)) in f.parameters.iter().zip(args).take(64).enumerate() {
            if p.by_reference || p.variadic {
                // Earlier reference binding can affect later arguments.
                break;
            }
            let Some(expected) = p.ty.and_then(|id| self.native_type(u, id)) else {
                continue;
            };
            let Some(Some(actual)) = values.get(arg.index()) else {
                continue;
            };
            // Strict callers still convert int to float. Weak callers also
            // need no conversion for a genuine subset of accepted tags.
            if expected.mask.contains(actual.mask)
                && (!actual.mask.intersects(SoundMask::OBJECT)
                    || expected.bound.is_none()
                    || expected.bound == actual.bound)
            {
                bits |= 1 << i;
            }
        }
        bits
    }

    /// CallDirect sites with elidable checks and monomorphic method
    /// candidates, in instruction order. A quick CallMethod and its slow
    /// fallback count as a single site.
    pub fn guarded_calls(&self, caller: FunctionRef) -> Vec<GuardedCall> {
        let mut calls = Vec::new();
        let Some((u, f)) = self.function_at(caller) else {
            return calls;
        };
        let mut has_call = false;
        let mut reenters = false;
        for i in f.instructions.iter() {
            has_call |= matches!(
                i,
                I::CallMethod { .. } | I::InitMethodCall { .. } | I::CallDirect { .. }
            );
            reenters |= super::super::control::branch_target(i) == Some(Target(0));
        }
        if !has_call {
            return calls;
        }
        let unit = &self.unit_facts[caller.unit.0 as usize];
        let facts = &unit.functions[caller.function as usize];
        let owner = u.classes.iter().zip(&unit.classes).find_map(|(d, &id)| {
            (d.kind == ClassKind::Class
                && d.methods
                    .iter()
                    .any(|m| !m.is_static && m.function.0 + 1 == caller.function))
            .then_some(id)
        });
        let mut values = vec![None; usize::from(f.registers)];
        let mut receivers = vec![None; values.len()];
        for (i, p) in f.parameters.iter().take(values.len()).enumerate() {
            if p.by_reference || p.variadic || p.has_default || f.dynamic_scope {
                continue;
            }
            let ty = self.parameter_type(caller, i);
            receivers[i] = ty.and_then(|t| t.bound);
            // A loop may jump to instruction zero without passing through
            // the parameter verifier again.
            if !reenters {
                values[i] = ty;
            }
        }
        let mut starts = facts.block_starts.iter().copied().skip(1).peekable();
        let mut fallback_end = 0;
        let mut constructor = None;
        for (pc, &instruction) in f.instructions.iter().enumerate() {
            let at = pc as u32;
            if starts.next_if_eq(&at).is_some() {
                values.fill(None);
                receivers.fill(None);
                constructor = None;
            }
            let get = |r: Reg| receivers.get(r.index()).copied().flatten();
            let value = |r: Reg| values.get(r.index()).copied().flatten();
            let scalar = |mask| Some(DeclaredType { mask, bound: None });
            let write = match instruction {
                I::LoadInt { dst, .. } => Some((dst, scalar(SoundMask::INT), None)),
                I::LoadBool { dst, .. } => Some((dst, scalar(SoundMask::BOOL), None)),
                I::LoadNull { dst } => Some((dst, scalar(SoundMask::NULL), None)),
                I::LoadConst { dst, constant } => {
                    let ty = u
                        .constants
                        .get(constant.index())
                        .and_then(|v| scalar(super::super::type_facts::literal(v).mask));
                    Some((dst, ty, None))
                }
                I::FetchThis { dst } => Some((dst, None, owner)),
                I::Move { dst, src } => Some((dst, value(src), get(src))),
                I::Assign { local, src } | I::AssignTake { local, src } => {
                    let receiver = get(src);
                    values.fill(None);
                    if matches!(instruction, I::AssignTake { .. }) {
                        receivers[src.index()] = None;
                    }
                    Some((local, None, receiver))
                }
                I::Clear { reg } => {
                    values.fill(None);
                    Some((reg, None, None))
                }
                I::FetchProp {
                    dst,
                    object,
                    path,
                    is_this,
                    mode: FetchMode::Read,
                } => {
                    // A hook, reference or magic read may return something
                    // else. Use this only to select a guarded receiver.
                    let predicted = (|| {
                        let base = if is_this { owner } else { get(object) }?;
                        let [Step::Property(id)] = f.paths.get(path.index())?.steps.as_slice()
                        else {
                            return None;
                        };
                        let name = u.names.get(id.index())?.as_bytes();
                        let index = self
                            .guarded_layout(base)?
                            .slots
                            .iter()
                            .position(|p| p.key.rsplit(|&b| b == 0).next() == Some(name))?;
                        self.slot_type(base, u16::try_from(index).ok()?)?.bound
                    })();
                    values.fill(None);
                    Some((dst, None, predicted))
                }
                I::New { class } => {
                    constructor = u.symbols.get(class.index()).and_then(|s| {
                        super::super::type_facts::unique_named(&self.program_facts, &s.name)
                    });
                    values.fill(None);
                    None
                }
                I::Call {
                    dst,
                    result: CallResult::Used,
                } => {
                    values.fill(None);
                    Some((dst, None, constructor.take()))
                }
                I::CallDirect {
                    dst,
                    function,
                    args,
                    count,
                    result,
                    ..
                } => {
                    let target = FunctionRef {
                        unit: caller.unit,
                        function: function.0 + 1,
                    };
                    let args = (0..count).map_while(|i| args.0.checked_add(i).map(Reg));
                    let exact_arguments = self.exact_arguments(target, args, &values);
                    if exact_arguments != 0 {
                        calls.push(GuardedCall {
                            at,
                            target,
                            method: None,
                            exact_arguments,
                        });
                    }
                    values.fill(None);
                    let ty = self
                        .return_type(target)
                        .filter(|_| result == CallResult::Used);
                    Some((dst, ty, ty.and_then(|ty| ty.bound)))
                }
                I::CallMethod { .. } | I::InitMethodCall { .. } => {
                    let (base, name, args) = match instruction {
                        I::CallMethod { site, .. } => {
                            let site = &f.method_sites[site.index()];
                            fallback_end = site.after.0;
                            let args = &f.site_arguments[site.argument_range()];
                            (
                                if site.this { owner } else { get(site.receiver) },
                                site.method,
                                args,
                            )
                        }
                        I::InitMethodCall { receiver, method } => (get(receiver), method, &[][..]),
                        _ => unreachable!(),
                    };
                    if (at >= fallback_end || matches!(instruction, I::CallMethod { .. }))
                        && let Some(base) = base
                        && let Some(name) = u.names.get(name.index())
                        && let Some(m) = self.guarded_method(base, name)
                    {
                        let args = args.iter().map(|a| a.register());
                        calls.push(GuardedCall {
                            at,
                            target: m.target,
                            method: Some(m.guard),
                            exact_arguments: self.exact_arguments(m.target, args, &values),
                        });
                    }
                    values.fill(None);
                    constructor = None;
                    None
                }
                I::Nop => None,
                I::SendLocal { .. } | I::SendValue { .. } | I::SendConst { .. } => {
                    values.fill(None);
                    None
                }
                _ => {
                    values.fill(None);
                    receivers.fill(None);
                    constructor = None;
                    None
                }
            };
            if let Some((dst, ty, receiver)) = write {
                receivers[dst.index()] = receiver;
                values[dst.index()] = ty.filter(|_| {
                    facts
                        .locals
                        .get(dst.index())
                        .is_none_or(|l| l.is_proven_non_ref())
                });
            }
        }
        calls
    }
}
