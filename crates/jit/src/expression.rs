//! Side-effect-free return expressions. The only published register is the
//! result. All guards precede that write, so a miss restarts at entry.
use super::{
    BinaryOp, CallResult, FetchMode, I, Layout, Method, MethodKind, MethodSiteId, Plan, Reg, Value,
    Window, bit, duplicate_for_return,
};

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Isset { any: bool },
    Coalesce,
    Concat,
}

#[derive(Clone, Copy)]
pub(super) struct Expression {
    pub dst: Reg,
    pub kind: Kind,
}

fn literal(op: I) -> Option<Reg> {
    match op {
        I::LoadConst { dst, .. }
        | I::LoadNull { dst }
        | I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. } => Some(dst),
        _ => None,
    }
}

/// A left-associated string expression can write one final buffer. Keep
/// source order. Once a temporary is assigned, never read its stale entry
/// slot as an operand of a later concatenation.
fn concat_inputs(layout: &mut Layout, mut head: &[I], dst: Reg, mut ip: usize) -> Option<()> {
    let mut written = 0u32;
    while !head.is_empty() {
        let load = match head {
            [op @ I::LoadConst { dst: reg, .. }, tail @ ..]
            | [
                op @ I::FetchProp {
                    dst: reg,
                    mode: FetchMode::Read,
                    ..
                },
                tail @ ..,
            ] if matches!(op, I::LoadConst { .. }) || written == 0 => {
                if written != 0 && *reg == dst {
                    return None;
                }
                head = tail;
                ip += 1;
                Some((*reg, *op))
            }
            _ => None,
        };
        let [
            I::Binary {
                op: BinaryOp::Concat,
                dst: out,
                lhs,
                rhs,
            },
            tail @ ..,
        ] = head
        else {
            return None;
        };
        let first = written == 0;
        if *out != dst
            || !first && (*lhs != dst || *rhs == dst)
            || load.is_some_and(|(r, _)| r != *rhs && (!first || r != *lhs))
        {
            return None;
        }
        let mut push = |src| {
            let input = match load {
                Some((r, op)) if src == r => (ip - 1, op),
                _ if written & bit(src)? == 0 => (ip, I::Move { dst, src }),
                _ => return None,
            };
            layout.inputs.push(input);
            Some(())
        };
        if first {
            push(*lhs)?;
        }
        push(*rhs)?;
        if let Some((r, _)) = load {
            written |= bit(r)?;
        }
        written |= bit(dst)?;
        head = tail;
        ip += 1;
    }
    (written != 0).then_some(())
}

impl Expression {
    pub fn plan<'a>(
        code: &'a [I],
        method: &dyn Fn(MethodSiteId) -> Option<Method>,
    ) -> Option<Plan<'a>> {
        let [ops @ .., I::Return { src: dst }] =
            code.strip_suffix(&[I::ReturnNull]).unwrap_or(code)
        else {
            return None;
        };
        let (default, body) = match ops {
            [I::ReceiveDefault { param, passed }, load, tail @ ..]
                if passed.index() == 2 && literal(*load) == Some(*param) =>
            {
                (Some(*load), tail)
            }
            _ => (None, ops),
        };
        let start = ops.len() - body.len();
        let mut layout = Layout {
            writes: bit(*dst)?,
            literal_input: default,
            ..Layout::default()
        };
        let kind = match body {
            [
                I::LoadBool { dst: a, value: any },
                tests @ ..,
                I::LoadBool {
                    dst: b,
                    value: last,
                },
            ] if start == 0
                && a == dst
                && b == dst
                && any != last
                && !tests.is_empty()
                && tests.len().is_multiple_of(2) =>
            {
                // In an OR chain a present element skips the final false.
                // For AND (including a single isset) null skips true.
                for (n, &[fetch, jump]) in tests.as_chunks::<2>().0.iter().enumerate() {
                    let I::Fetch {
                        dst: tmp,
                        mode: FetchMode::Isset,
                        ..
                    } = fetch
                    else {
                        return None;
                    };
                    let (value, target) = match jump {
                        I::JumpIfNotNull { value, target, .. } if *any => (value, target),
                        I::JumpIfNull { value, target, .. } if !*any => (value, target),
                        _ => return None,
                    };
                    if value != tmp || tmp == *dst || target.index() != ops.len() {
                        return None;
                    }
                    layout.inputs.push((1 + 2 * n, fetch));
                }
                Kind::Isset { any: *any }
            }
            [
                fetch @ I::Fetch {
                    dst: f,
                    mode: FetchMode::Quiet,
                    ..
                },
                I::JumpIfNotNull { value, target, .. },
                fallback,
            ] if f == dst
                && value == dst
                && target.index() == ops.len()
                && (literal(*fallback) == Some(*dst)
                    || matches!(fallback, I::Move { dst: d, src } if d == dst && src != dst)) =>
            {
                layout
                    .inputs
                    .extend([(start, *fetch), (start + 2, *fallback)]);
                Kind::Coalesce
            }
            _ => {
                // Non-string defaults always need PHP conversion when omitted.
                if default.is_some_and(|op| !matches!(op, I::LoadConst { .. })) {
                    return None;
                }
                let (head, getter) = match body {
                    [
                        head @ ..,
                        call @ I::CallMethod {
                            site,
                            dst: r,
                            result: CallResult::Used,
                        },
                        I::FetchThis { dst: obj },
                        I::InitMethodCall { receiver, .. },
                        I::Clear { reg },
                        I::Call {
                            dst: v,
                            result: CallResult::Used,
                        },
                        I::Binary {
                            op: BinaryOp::Concat,
                            dst: d,
                            lhs,
                            rhs,
                        },
                    ] if d == dst
                        && lhs == dst
                        && r == rhs
                        && v == r
                        && r != dst
                        && obj == receiver
                        && reg == obj
                        && obj != dst =>
                    {
                        let shape = method(*site)?;
                        if shape.receiver.is_some()
                            || shape.kind != MethodKind::Getter
                            || shape.after != ops.len() - 1
                        {
                            return None;
                        }
                        layout.method = Some((*site, shape));
                        (head, Some(*call))
                    }
                    _ => (body, None),
                };
                concat_inputs(&mut layout, head, *dst, start)?;
                if let Some(call) = getter {
                    layout.inputs.push((start + head.len(), call))
                }
                if layout.inputs.len() > super::INPUTS {
                    return None;
                }
                Kind::Concat
            }
        };
        layout.expression = Some(Self { kind, dst: *dst });
        Some(Plan {
            start: 0,
            ops,
            skipped: (1 << ops.len()) - 2,
            input_mask: 1,
            loops: false,
            layout,
        })
    }

    // A hit on the left of ?? or a decisive isset operand makes the
    // remaining inputs irrelevant. Their zeroed words cannot affect the
    // native select/AND/OR, and the VM need not probe skipped keys.
    #[inline]
    pub fn decided(self, tag: u64) -> bool {
        match self.kind {
            Kind::Coalesce => tag != super::NULL,
            Kind::Isset { any } => (tag != super::NULL) == any,
            Kind::Concat => false,
        }
    }

    pub fn missing(load: I, src: Reg, constants: &[Value]) -> Option<Value> {
        if literal(load)? != src {
            return None;
        }
        match load {
            I::LoadConst { constant, .. } => duplicate_for_return(constants.get(constant.index())?),
            I::LoadInt { value, .. } => Some(Value::Int(value.into())),
            I::LoadNull { .. } => Some(Value::Null),
            I::LoadBool { value, .. } => Some(Value::Bool(value)),
            _ => None,
        }
    }

    /// The native side verified all tags and computed the byte count.
    /// Borrow the inputs until the new string owns every byte, including NULs.
    pub fn join(self, window: &mut Window, count: usize) -> Option<()> {
        let dst = self.dst.index();
        let len = usize::try_from(window.bits[dst]).ok()?;
        let mut bytes = phera_value::StringBuilder::for_length(len)?;
        for part in &window.retained[..count] {
            bytes.push(part.as_ref()?.as_str_bytes()?);
        }
        let result = Value::String(bytes.finish());
        window.set(dst, Some(&result));
        window.retained[0] = Some(result);
        Some(())
    }
}

/// Cached full expressions need just one result. Keep the staging area
/// beside the invocation instead of moving a register window through each
/// dispatch layer. The ordinary entry owns heating, compilation and eviction.
#[inline]
pub fn cached_return(
    (dispatch, code): (super::Dispatch, &phera_bytecode::Code),
    slots: &[Option<Value>],
    constants: &[Value],
    budget: usize,
    name: &str,
    property: impl Fn(I) -> Option<Value>,
    method: impl Fn(MethodSiteId) -> Option<(Method, Option<Value>)>,
) -> Option<(usize, Reg, Value, usize)> {
    #[cfg(target_os = "linux")]
    if super::aot::installed() {
        return None;
    }
    super::CACHE
        .try_with(|cache| {
            let mut worker = cache.try_borrow_mut().ok()?;
            let cache = worker.as_mut()?;
            let index = cache.index(dispatch, code, 0)?;
            let result = (|| {
                let body = cache.get(index, code, 0)?;
                let layout = &body.layout;
                let expr = layout.expression?;
                let dst = expr.dst.index();
                if slots.get(dst)?.is_some() || budget == 0 || budget > u32::MAX as usize {
                    return None;
                }
                let mut window = Window {
                    bits: [0; super::REGS + super::INPUTS],
                    tags: [0; super::REGS + super::INPUTS],
                    retained: [const { None }; super::INPUTS],
                };
                for (i, &(_, input)) in layout.inputs.iter().enumerate() {
                    let value = match input {
                        I::Fetch { .. } | I::FetchProp { .. } => property(input)?,
                        I::CallMethod { site, .. } => {
                            let (shape, value) = method(site)?;
                            if Some((site, shape)) != layout.method {
                                return None;
                            }
                            value?
                        }
                        _ => layout.literal_or_move(input, slots, constants)?,
                    };
                    window.stage(i, value)?;
                    if expr.decided(window.tags[super::REGS + i]) {
                        break;
                    }
                }
                let super::Made::Region(native) = &body.made else {
                    return None;
                };
                let result = native.invoke(&mut window, budget as u64, slots);
                let ip = result as u32 as usize;
                if ip == 0 {
                    return None;
                }
                if matches!(expr.kind, Kind::Concat) {
                    expr.join(&mut window, layout.inputs.len())?;
                }
                let work = budget - (result >> 32) as usize;
                if cache.trace {
                    eprintln!("jit exit {name} @0 -> {ip} work={work}");
                }
                Some((ip, expr.dst, window.take(dst)?, work))
            })();
            if result.is_some() {
                cache.hit(index);
            } else {
                cache.miss(index);
            }
            result
        })
        .ok()?
}
