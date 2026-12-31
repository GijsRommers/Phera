//! Complete a guarded read without materializing the property array in the
//! PHP frame. Keep the two Return PCs distinct, including on a null hit.
use super::{FetchMode, Function, I, Layout, Plan, Reg, Value, Window, bit, duplicate_for_return};
use phera_bytecode::{PathBase, PathId, Step};
use phera_value::KeyRef;

#[derive(Clone, Copy)]
pub(super) enum Lookup {
    Default {
        key: Reg,
        path: PathId,
        dst: Reg,
        fallback: Reg,
    },
    EmptyLoop {
        local: Reg,
    },
}

pub(super) fn plan(code: &[I]) -> Option<Plan<'_>> {
    let code = code.strip_suffix(&[I::ReturnNull]).unwrap_or(code);
    let (end, writes, lookup, inputs) = match code {
        [
            I::ReceiveDefault { param, passed },
            I::LoadNull { dst: default },
            prop @ I::FetchProp {
                dst: array,
                is_this: true,
                mode: FetchMode::Read,
                ..
            },
            I::ArrayKeyExists {
                dst: test,
                key,
                array: base,
            },
            I::Clear { reg },
            I::JumpIfNot { condition, target },
            I::Fetch {
                dst,
                path,
                mode: FetchMode::Read,
            },
            I::Return { src },
            I::Return { src: fallback },
        ] if passed.index() == 2
            && target.index() == 8
            && param == default
            && default == fallback
            && array == base
            && reg == array
            && test == condition
            && src == dst
            && key != fallback =>
        {
            (
                7,
                bit(*dst)? | bit(*fallback)?,
                Lookup::Default {
                    key: *key,
                    path: *path,
                    dst: *dst,
                    fallback: *fallback,
                },
                vec![(2, *prop), (1, code[1])],
            )
        }
        // A pre-tested loop with an empty local accumulator. Only the
        // zero-trip edge is pure. A hit restarts before the initializer.
        [
            load @ I::LoadConst { dst, .. },
            I::Assign { local, src },
            I::Jump { target },
            ..,
        ] if dst == src && target.index() > 2 && code.len() <= 64 => {
            let at = target.index();
            let [
                fetch @ (I::Fetch {
                    dst: tmp,
                    mode: FetchMode::Isset,
                    ..
                }
                | I::FetchIndex {
                    dst: tmp,
                    mode: FetchMode::Isset,
                    ..
                }),
                I::JumpIfNotNull {
                    value, target: yes, ..
                },
                I::Clear { reg },
                I::Jump { target: no },
                I::Clear { reg: taken },
                I::Jump { target: body },
                I::Return { .. },
            ] = code.get(at..)?
            else {
                return None;
            };
            if value != tmp
                || reg != tmp
                || taken != tmp
                || yes.index() != at + 4
                || no.index() != at + 6
                || body.index() != 3
            {
                return None;
            }
            (
                at + 6,
                bit(*local)?,
                Lookup::EmptyLoop { local: *local },
                vec![(at, *fetch), (0, *load)],
            )
        }
        _ => return None,
    };
    Some(Plan {
        start: 0,
        ops: &code[..end],
        skipped: (1 << end) - 2,
        input_mask: 1,
        loops: false,
        layout: Layout {
            lookup: Some(lookup),
            writes,
            inputs,
            ..Layout::default()
        },
    })
}

impl Lookup {
    pub(super) fn prepare(
        self,
        w: &mut Window,
        f: &Function,
        inputs: &[(usize, I)],
        slots: &[Option<Value>],
        constants: &[Value],
        mut property: impl FnMut(usize, I) -> Option<Value>,
    ) -> Option<()> {
        if f.dynamic_scope || f.returns_reference || f.captures != 0 || !f.handlers.is_empty() {
            return None;
        }
        let param = |r: Reg| r.index() < f.parameters.len();
        let scratch =
            |r: Reg| r.index() >= f.locals.len() && matches!(slots.get(r.index()), Some(None));
        let read = |r: Reg| slots.get(r.index())?.as_ref();
        match self {
            Self::Default {
                key,
                path,
                dst,
                fallback,
            } => {
                let I::FetchProp {
                    path: base,
                    dst: array,
                    ..
                } = inputs[0].1
                else {
                    return None;
                };
                let I::ArrayKeyExists { dst: test, .. } = *f.instructions.get(3)? else {
                    return None;
                };
                if !param(key)
                    || !param(fallback)
                    || !scratch(dst)
                    || !scratch(array)
                    || !scratch(test)
                    || array == test
                {
                    return None;
                }
                let base = f.paths.get(base.index())?;
                let item = f.paths.get(path.index())?;
                if !matches!(
                    (base.base, item.base),
                    (PathBase::This { .. }, PathBase::This { .. })
                ) || !matches!((base.steps.as_slice(),item.steps.as_slice()),
                        ([Step::Property(a)], [Step::Property(b), Step::Index(k)]) if a==b && *k==key)
                {
                    return None;
                }
                let key = KeyRef::of(read(key)?)?;
                let Value::Array(array) = property(0, inputs[0].1)? else {
                    return None;
                };
                // UNDEF denotes a miss. A stored null is a successful lookup.
                if let Some(value) = key.get(&array) {
                    w.stage(0, duplicate_for_return(value)?)?;
                }
                w.stage(
                    1,
                    match slots.get(fallback.index())? {
                        Some(v) => duplicate_for_return(v)?,
                        None => Value::Null,
                    },
                )?;
            }
            Self::EmptyLoop { local } => {
                let I::LoadConst { dst, constant } = inputs[1].1 else {
                    return None;
                };
                let I::Return { src } = *f.instructions.get(inputs[0].0 + 6)? else {
                    return None;
                };
                if !param(src)
                    || read(src)?.is_reference()
                    || !scratch(dst)
                    || param(local)
                    || local.index() >= f.locals.len()
                    || slots.get(local.index())?.is_some()
                {
                    return None;
                }
                let empty = constants.get(constant.index())?;
                if !matches!(empty,Value::Array(a) if a.is_empty()) {
                    return None;
                }
                let test = match inputs[0].1 {
                    op @ I::Fetch { dst, path, .. } if scratch(dst) => {
                        let path = f.paths.get(path.index())?;
                        if !matches!((path.base,path.steps.as_slice()),
                            (PathBase::This{..},[Step::Property(_),Step::Index(r)]) if param(*r))
                        {
                            return None;
                        }
                        property(0, op)?
                    }
                    I::FetchIndex {
                        dst, base, index, ..
                    } if scratch(dst) && param(base) && param(index) => {
                        let Value::Array(a) = read(base)? else {
                            return None;
                        };
                        match KeyRef::of(read(index)?)?.get(a) {
                            None | Some(Value::Null) => Value::Null,
                            Some(v) if !v.is_reference() => Value::Bool(true),
                            _ => return None,
                        }
                    }
                    _ => return None,
                };
                w.stage(0, test)?;
                w.stage(1, duplicate_for_return(empty)?)?;
            }
        }
        Some(())
    }
}
