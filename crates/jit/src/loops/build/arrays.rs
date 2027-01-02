//! Selecting array helpers and emitting their guards. Samples only choose
//! the specialization. Every lookup checks its result before using it.

use super::super::array::{ELEM_PROPS, STAGED, SampleKind};
use super::*;
use phera_value::{KeyRef, PhpArray};

impl<'h> Walk<'h, '_> {
    fn scratch_ptr(&mut self) -> Word {
        self.b
            .ins()
            .iadd_imm_s(self.words, (scratch_word() * 8) as i64)
    }

    fn load_scratch_i64(&mut self) -> Word {
        self.b.ins().load(
            I64,
            MemFlagsData::new(),
            self.words,
            (scratch_word() * 8) as i32,
        )
    }

    fn load_scratch_f64(&mut self) -> Word {
        self.b.ins().load(
            F64,
            MemFlagsData::new(),
            self.words,
            (scratch_word() * 8) as i32,
        )
    }

    pub(super) fn staged_ptr(&mut self, slot: u8) -> Word {
        self.b.ins().load(
            I64,
            MemFlagsData::new(),
            self.words,
            (staged_word(usize::from(slot)) * 8) as i32,
        )
    }

    fn alloc_staged(&self) -> Answer<u8> {
        let mut used = 0u16;
        let mut mark = |kind: Option<Kind>| {
            if let Some(Kind::Staged(s) | Kind::StagedText(s)) = kind {
                used |= 1u16 << s;
            }
        };
        for &slot in &self.state.kinds {
            mark(slot);
        }
        if let Some(rewind) = &self.state.rewind {
            for &slot in &rewind.kinds {
                mark(slot);
            }
        }
        let free = used.trailing_ones() as usize;
        (free < STAGED).then_some(free as u8).ok_or(Refused::Here)
    }

    pub(super) fn note_copied_array(
        &mut self,
        frame: &Frame<'h>,
        src: Reg,
        kind: Kind,
    ) -> Answer<()> {
        if kind == Kind::Array && frame.depth == 0 && src.index() < REGISTERS {
            let bit = 1u64 << src.index();
            if self.found.mutated_arrays & bit != 0 {
                return Err(Refused::Here);
            }
            self.copied_arrays |= bit;
        }
        Ok(())
    }

    pub(super) fn const_hint(&self, frame: &Frame<'h>, reg: Reg, kind: Kind) -> Option<ConstVal> {
        let cell = frame.base + reg.index();
        if let Some(hint) = self.state.consts[cell] {
            return Some(hint);
        }
        if kind == Kind::Array && cell < CELLS {
            return Some(ConstVal::ArrayCell(cell as u8));
        }
        None
    }

    pub(super) fn array_origin_cell(&self, frame: &Frame<'h>, reg: Reg) -> Option<usize> {
        let cell = frame.base + reg.index();
        if cell < CELLS {
            return Some(cell);
        }
        match self.state.consts[cell] {
            Some(ConstVal::ArrayCell(origin)) => Some(usize::from(origin)),
            _ => None,
        }
    }

    pub(super) fn mutating_array(
        &mut self,
        frame: &Frame<'h>,
        local: Reg,
    ) -> Answer<(usize, Word)> {
        if frame.depth != 0 || self.state.rewind.is_some() || local.index() >= REGISTERS {
            return Err(Refused::Here);
        }
        let cell = local.index();
        let bit = 1u64 << cell;
        if self.copied_arrays & bit != 0 || (self.found.writes & u128::from(bit)) != 0 {
            return Err(Refused::Here);
        }
        let array = self.get(cell)?;
        if array.kind != Kind::Array {
            return Err(Refused::Here);
        }
        self.found.mutated_arrays |= bit;
        Ok((cell, array.word.ok_or(Refused::Here)?))
    }

    fn sample_array_cell<R>(&self, cell: usize, f: impl FnOnce(&PhpArray) -> R) -> Option<R> {
        match cell.checked_sub(REGISTERS) {
            None => match self.host.register(Reg(cell as u16)) {
                Some(Value::Array(array)) => Some(f(array)),
                _ => None,
            },
            Some(field) => {
                let (object, slot) = *self.found.fields.get(field)?;
                self.objects[usize::from(object)]
                    .with_properties(|properties| {
                        let Some(Value::Array(array)) = properties
                            .slot_entry_fast(slot.into())
                            .and_then(Option::as_ref)
                        else {
                            return None;
                        };
                        Some(f(array))
                    })
                    .flatten()
            }
        }
    }

    fn with_sample_key<R>(
        &self,
        frame: &Frame<'h>,
        reg: Reg,
        f: impl FnOnce(Option<KeyRef<'_>>) -> R,
    ) -> R {
        let cell = frame.base + reg.index();
        if let Some(hint) = self.state.consts[cell] {
            match hint {
                ConstVal::Int(n) => return f(Some(KeyRef::Int(n))),
                ConstVal::Bool(b) => return f(Some(KeyRef::Int(i64::from(b)))),
                ConstVal::Const(func, cid) => {
                    return f(self.host.constant(func, cid).and_then(KeyRef::of));
                }
                ConstVal::ArrayCell(_) => {}
            }
        }
        if frame.depth == 0 {
            return f(self.host.register(reg).and_then(KeyRef::of));
        }
        f(None)
    }

    fn sample_1d(
        &self,
        frame: &Frame<'h>,
        array_cell: usize,
        key_reg: Reg,
        mode: FetchMode,
    ) -> Option<SampleKind> {
        let quiet = !mode.warns();
        self.with_sample_key(frame, key_reg, |key_ref| {
            self.sample_array_cell(array_cell, |array| {
                if let Some(key) = key_ref {
                    match key.get(array) {
                        Some(val) => return SampleKind::of(val),
                        None if quiet => return Some(SampleKind::Null),
                        None => {}
                    }
                }
                match array.values().next() {
                    Some(val) => SampleKind::of(val),
                    None if quiet => Some(SampleKind::Null),
                    None => None,
                }
            })
            .flatten()
        })
    }

    fn sample_2d(
        &self,
        frame: &Frame<'h>,
        array_cell: usize,
        k1_reg: Reg,
        k2_reg: Reg,
        mode: FetchMode,
    ) -> Option<SampleKind> {
        let quiet = !mode.warns();
        self.with_sample_key(frame, k1_reg, |k1| {
            self.with_sample_key(frame, k2_reg, |k2| {
                self.sample_array_cell(array_cell, |array| {
                    if let (Some(k1), Some(k2)) = (k1, k2) {
                        match k1.get(array) {
                            Some(Value::Array(inner)) => match k2.get(inner) {
                                Some(val) => return SampleKind::of(val),
                                None if quiet => return Some(SampleKind::Null),
                                None => {}
                            },
                            None | Some(Value::Null) if quiet => return Some(SampleKind::Null),
                            _ => return None,
                        }
                    }
                    for outer in array.values().take(8) {
                        if let Value::Array(inner) = outer
                            && let Some(val) = inner.values().next()
                        {
                            return SampleKind::of(val);
                        }
                    }
                    quiet.then_some(SampleKind::Null)
                })
                .flatten()
            })
        })
    }

    fn key_arg(&mut self, frame: &Frame<'h>, reg: Reg) -> Answer<(Word, bool)> {
        let value = self.read(frame, reg)?;
        match (value.kind, value.word) {
            (Kind::Int, Some(word)) => Ok((word, false)),
            (Kind::Bool, Some(word)) => Ok((self.wide(word), false)),
            (Kind::Text | Kind::StagedText(_), Some(word)) => Ok((word, true)),
            _ => Err(Refused::Here),
        }
    }

    pub(super) fn read_array_1d(
        &mut self,
        frame: &Frame<'h>,
        array_cell: usize,
        arr_word: Word,
        key_reg: Reg,
        mode: FetchMode,
    ) -> Answer<Known> {
        if mode == FetchMode::Destructure {
            return Err(Refused::Here);
        }
        let sample = self
            .sample_1d(frame, array_cell, key_reg, mode)
            .ok_or(Refused::Here)?;
        let (key_word, is_text) = self.key_arg(frame, key_reg)?;
        let op = ArrayOp::Read {
            sample,
            is_text,
            nested: false,
            quiet: !mode.warns(),
        };
        // Both keys have the same ABI. A single lookup ignores the second.
        self.read_element(op, [arr_word, key_word, key_word])
    }

    /// One output convention for a single index, a pair of indices and a
    /// declared property. Numeric values go through the scratch word so that
    /// all 64 bits are available. Counted values have a separate owner.
    fn read_element(&mut self, op: ArrayOp, args: [Word; 3]) -> Answer<Known> {
        let (ArrayOp::Read { sample, .. } | ArrayOp::Property { sample, .. }) = op else {
            return Err(Refused::Loop);
        };
        let [array, key, extra] = args;
        let slot = match sample {
            SampleKind::Text | SampleKind::Staged => Some(self.alloc_staged()?),
            _ => None,
        };
        let out = match slot {
            Some(slot) => self.staged_ptr(slot),
            None => self.scratch_ptr(),
        };
        let ok = op.emit(&mut self.b, [array, key, extra, out]);
        self.guard(ok);
        Ok(match sample {
            SampleKind::Null => Known::bare(Kind::Null),
            SampleKind::Int => Known {
                kind: Kind::Int,
                word: Some(self.load_scratch_i64()),
            },
            SampleKind::Float => Known {
                kind: Kind::Float,
                word: Some(self.load_scratch_f64()),
            },
            SampleKind::Bool => {
                let word = self.load_scratch_i64();
                self.bool(word)
            }
            SampleKind::Text => Known {
                kind: Kind::StagedText(slot.expect("staged output")),
                word: Some(out),
            },
            SampleKind::Staged => Known::bare(Kind::Staged(slot.expect("staged output"))),
        })
    }

    fn read_array_2d(
        &mut self,
        frame: &Frame<'h>,
        array_cell: usize,
        arr_word: Word,
        k1_reg: Reg,
        k2_reg: Reg,
        mode: FetchMode,
    ) -> Answer<Known> {
        if mode == FetchMode::Destructure {
            return Err(Refused::Here);
        }
        let sample = self
            .sample_2d(frame, array_cell, k1_reg, k2_reg, mode)
            .ok_or(Refused::Here)?;
        let (k1_word, k1_text) = self.key_arg(frame, k1_reg)?;
        let (k2_word, k2_text) = self.key_arg(frame, k2_reg)?;
        if k1_text != k2_text {
            return Err(Refused::Here);
        }
        let op = ArrayOp::Read {
            sample,
            is_text: k1_text,
            nested: true,
            quiet: !mode.warns(),
        };
        self.read_element(op, [arr_word, k1_word, k2_word])
    }

    fn read_elem_prop(
        &mut self,
        frame: &Frame<'h>,
        array_cell: usize,
        arr_word: Word,
        key_reg: Reg,
        name: NameId,
        mode: FetchMode,
    ) -> Answer<Known> {
        if mode == FetchMode::Destructure || array_cell >= CELLS {
            return Err(Refused::Here);
        }
        let sample = self
            .sample_array_cell(array_cell, |array| {
                let object = array.values().take(16).find_map(|v| match v {
                    Value::Object(o) => Some(o),
                    _ => None,
                })?;
                if object.class.class_index() == u32::MAX {
                    return None;
                }
                let prop = self
                    .host
                    .property_named(frame.function, name, &object.class)?;
                object
                    .with_properties(|properties| {
                        let val = properties
                            .slot_entry_fast(usize::from(prop.slot))
                            .and_then(Option::as_ref)?;
                        SampleKind::of(val)
                    })
                    .flatten()
            })
            .flatten()
            .ok_or(Refused::Here)?;
        if matches!(sample, SampleKind::Staged) {
            return Err(Refused::Here);
        }
        let (key_word, is_text) = self.key_arg(frame, key_reg)?;
        let same = |proof: &Proof| match *proof {
            Proof::ElementProperty {
                function,
                array_cell: other_cell,
                name: other_name,
            } => Some(
                other_cell == array_cell as u8
                    && other_name == name
                    && self.functions[usize::from(function)] == frame.function,
            ),
            _ => None,
        };
        let mut sites = self.found.proofs.iter().filter_map(same);
        let number = match sites.clone().position(|same| same) {
            Some(number) => number,
            None => {
                let number = sites.by_ref().count();
                if number == ELEM_PROPS {
                    return Err(Refused::Here);
                }
                self.found.proofs.push(Proof::ElementProperty {
                    function: frame.index,
                    array_cell: array_cell as u8,
                    name,
                });
                number
            }
        };
        let spec = self.b.ins().load(
            I64,
            MemFlagsData::new(),
            self.words,
            (elem_prop_word(number) * 8) as i32,
        );
        let op = ArrayOp::Property { sample, is_text };
        self.read_element(op, [arr_word, key_word, spec])
    }

    pub(super) fn fetch_array_path(
        &mut self,
        frame: &Frame<'h>,
        path: PathId,
        mode: FetchMode,
    ) -> Answer<Known> {
        let (cell, array, steps) = self.path_array(frame, path)?;
        let cell = cell.ok_or(Refused::Here)?;
        match *steps {
            [Step::Index(key)] => self.read_array_1d(frame, cell, array, key, mode),
            [Step::Index(a), Step::Index(b)] => self.read_array_2d(frame, cell, array, a, b, mode),
            [Step::Index(key), Step::Property(name)] => {
                self.read_elem_prop(frame, cell, array, key, name, mode)
            }
            _ => Err(Refused::Here),
        }
    }

    /// The array at the start of a path is a register or a declared
    /// property. Only a typed read needs a sample from the original cell.
    fn path_array(
        &mut self,
        frame: &Frame<'h>,
        path: PathId,
    ) -> Answer<(Option<usize>, Word, &'h [Step])> {
        let whole = &frame.body.paths[path.index()];
        let (cell, array, rest) = match (whole.base, whole.steps.as_slice()) {
            (PathBase::This { .. } | PathBase::Register(_), [Step::Property(_), rest @ ..]) => {
                let (Place::Cell(cell), _) = self.property_first(frame, path, None)? else {
                    return Err(Refused::Here);
                };
                (Some(cell), self.get(cell)?, rest)
            }
            (PathBase::Register(base), steps) => (
                self.array_origin_cell(frame, base),
                self.read(frame, base)?,
                steps,
            ),
            _ => return Err(Refused::Here),
        };
        if array.kind != Kind::Array {
            return Err(Refused::Here);
        }
        Ok((cell, array.word.ok_or(Refused::Here)?, rest))
    }

    /// PHP compiles isset as a quiet fetch followed by a null branch.
    /// When neither successor uses the temporary, test presence directly
    /// so mixed arrays need no specialization on the element's type.
    pub(super) fn isset_branch(&mut self, frame: &Frame<'h>, ip: usize) -> Option<Answer<Next>> {
        let body = frame.body;
        let (I::FetchIndex {
            dst,
            path,
            mode: FetchMode::Isset,
            ..
        }
        | I::Fetch {
            dst,
            path,
            mode: FetchMode::Isset,
        }) = body.instructions[ip]
        else {
            return None;
        };
        let (value, target, on_true) = match body.instructions[ip + 1] {
            I::JumpIfNull { value, target, .. } => (value, target, false),
            I::JumpIfNotNull { value, target, .. } => (value, target, true),
            _ => return None,
        };
        if value != dst
            || dst.index() < body.locals.len()
            || !matches!(body.paths[path.index()].steps.last(), Some(Step::Index(_)))
            || read_later(body, dst, ip + 2)
            || read_later(body, dst, target.index())
        {
            return None;
        }
        Some(self.isset_array_path(frame, path).map(|answer| {
            self.clear(frame, dst);
            Next::Branch(
                answer.word.expect("presence test produces a boolean"),
                on_true,
                target,
            )
        }))
    }

    pub(super) fn isset_array_path(&mut self, frame: &Frame<'h>, path: PathId) -> Answer<Known> {
        let (_, array, steps) = self.path_array(frame, path)?;
        let status = match *steps {
            [Step::Index(key)] => {
                let (key, text) = self.key_arg(frame, key)?;
                let op = if text {
                    ArrayOp::IssetKText
                } else {
                    ArrayOp::IssetKInt
                };
                op.emit(&mut self.b, [array, key])
            }
            [Step::Index(a), Step::Index(b)] => {
                let (first, text) = self.key_arg(frame, a)?;
                let (second, other) = self.key_arg(frame, b)?;
                if text != other {
                    return Err(Refused::Here);
                }
                let op = if text {
                    ArrayOp::Isset2KTextText
                } else {
                    ArrayOp::Isset2KIntInt
                };
                op.emit(&mut self.b, [array, first, second])
            }
            _ => return Err(Refused::Here),
        };
        let ok = self.b.ins().icmp_imm_s(IntCC::NotEqual, status, 0);
        self.guard(ok);
        let present = self.b.ins().icmp_imm_s(IntCC::Equal, status, 2);
        Ok(self.bool(present))
    }

    fn can_take_staged(
        &self,
        frame: &Frame<'h>,
        src_reg: Option<Reg>,
        ip: usize,
        slot: u8,
    ) -> bool {
        let Some(reg) = src_reg else {
            return false;
        };
        if frame.depth != 0 || reg.index() < frame.body.locals.len() {
            return false;
        }
        let cell = frame.base + reg.index();
        let aliased = self
            .state
            .kinds
            .iter()
            .enumerate()
            .any(|(i, &k)| i != cell && k == Some(Kind::Staged(slot)));
        !aliased && !read_later(frame.body, reg, ip + 1)
    }

    pub(super) fn append_array(
        &mut self,
        frame: &Frame<'h>,
        ip: usize,
        local: Reg,
        src_val: Known,
        src_reg: Option<Reg>,
    ) -> Answer<()> {
        let (_, arr_word) = self.mutating_array(frame, local)?;
        let ok =
            match src_val.kind {
                Kind::Int => ArrayOp::AppendInt
                    .emit(&mut self.b, [arr_word, src_val.word.ok_or(Refused::Here)?]),
                Kind::Float => {
                    let bits = self.b.ins().bitcast(
                        I64,
                        MemFlagsData::new(),
                        src_val.word.ok_or(Refused::Here)?,
                    );
                    ArrayOp::AppendFloat.emit(&mut self.b, [arr_word, bits])
                }
                Kind::Bool => {
                    let w = self.wide(src_val.word.ok_or(Refused::Here)?);
                    ArrayOp::AppendBool.emit(&mut self.b, [arr_word, w])
                }
                Kind::Null => ArrayOp::AppendNull.emit(&mut self.b, [arr_word]),
                Kind::Text | Kind::StagedText(_) => ArrayOp::AppendVal
                    .emit(&mut self.b, [arr_word, src_val.word.ok_or(Refused::Here)?]),
                Kind::Staged(slot) => {
                    let ptr = self.staged_ptr(slot);
                    if self.can_take_staged(frame, src_reg, ip, slot) {
                        let ok = ArrayOp::AppendTake.emit(&mut self.b, [arr_word, ptr]);
                        self.guard(ok);
                        self.clear(frame, src_reg.expect("last use of a temporary"));
                        return Ok(());
                    }
                    ArrayOp::AppendVal.emit(&mut self.b, [arr_word, ptr])
                }
                _ => return Err(Refused::Here),
            };
        self.guard(ok);
        Ok(())
    }

    pub(super) fn write_array_1d(
        &mut self,
        frame: &Frame<'h>,
        ip: usize,
        local: Reg,
        key_reg: Reg,
        src_val: Known,
        src_reg: Option<Reg>,
    ) -> Answer<()> {
        let (_, arr_word) = self.mutating_array(frame, local)?;
        let (key_word, is_text) = self.key_arg(frame, key_reg)?;
        let ok = match src_val.kind {
            Kind::Int => {
                let op = if is_text {
                    ArrayOp::WriteIntKText
                } else {
                    ArrayOp::WriteIntKInt
                };
                op.emit(
                    &mut self.b,
                    [arr_word, key_word, src_val.word.ok_or(Refused::Here)?],
                )
            }
            Kind::Float => {
                let bits = self.b.ins().bitcast(
                    I64,
                    MemFlagsData::new(),
                    src_val.word.ok_or(Refused::Here)?,
                );
                let op = if is_text {
                    ArrayOp::WriteFloatKText
                } else {
                    ArrayOp::WriteFloatKInt
                };
                op.emit(&mut self.b, [arr_word, key_word, bits])
            }
            Kind::Bool => {
                let w = self.wide(src_val.word.ok_or(Refused::Here)?);
                let op = if is_text {
                    ArrayOp::WriteBoolKText
                } else {
                    ArrayOp::WriteBoolKInt
                };
                op.emit(&mut self.b, [arr_word, key_word, w])
            }
            Kind::Null => {
                let op = if is_text {
                    ArrayOp::WriteNullKText
                } else {
                    ArrayOp::WriteNullKInt
                };
                op.emit(&mut self.b, [arr_word, key_word])
            }
            Kind::Text | Kind::StagedText(_) => {
                let op = if is_text {
                    ArrayOp::WriteValKText
                } else {
                    ArrayOp::WriteValKInt
                };
                op.emit(
                    &mut self.b,
                    [arr_word, key_word, src_val.word.ok_or(Refused::Here)?],
                )
            }
            Kind::Staged(slot) => {
                let ptr = self.staged_ptr(slot);
                if self.can_take_staged(frame, src_reg, ip, slot) {
                    let op = if is_text {
                        ArrayOp::WriteTakeKText
                    } else {
                        ArrayOp::WriteTakeKInt
                    };
                    let ok = op.emit(&mut self.b, [arr_word, key_word, ptr]);
                    self.guard(ok);
                    self.clear(frame, src_reg.expect("last use of a temporary"));
                    return Ok(());
                }
                let op = if is_text {
                    ArrayOp::WriteValKText
                } else {
                    ArrayOp::WriteValKInt
                };
                op.emit(&mut self.b, [arr_word, key_word, ptr])
            }
            _ => return Err(Refused::Here),
        };
        self.guard(ok);
        Ok(())
    }
}
