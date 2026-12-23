//! Values of the test machine: cells with explicit reference counts, and the
//! operators on them.
//!
//! An operator answers `None` where PHP would warn, throw or call code. The
//! runtime side turns that into a decline, the interpreter into PHP's error.

use std::borrow::Cow;
use std::cmp::Ordering;

use phera_bytecode::{BinaryOp, CastKind, Constant, ConstantKey, TypeMask, UnaryOp};
use phera_native_gen::aot2::abi::Aot2Val;
use phera_value::{float_repr, float_to_string_precision14};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Int(i64),
    Text(Vec<u8>),
}

#[derive(Debug, Clone, Default)]
pub struct Table {
    pub entries: Vec<(Key, Aot2Val)>,
    pub next: i64,
}

impl Table {
    pub fn find(&self, key: &Key) -> Option<usize> {
        self.entries.iter().position(|(at, _)| at == key)
    }

    /// The entry of `key`, or of the next free integer. A new one holds null.
    pub fn entry(&mut self, key: Option<Key>) -> &mut Aot2Val {
        let key = key.unwrap_or(Key::Int(self.next));
        let index = self.find(&key).unwrap_or_else(|| {
            if let Key::Int(number) = key {
                self.next = self.next.max(number + 1);
            }
            self.entries.push((key, Aot2Val::NULL));
            self.entries.len() - 1
        });
        &mut self.entries[index].1
    }
}

#[derive(Debug, Clone)]
pub enum Data {
    Object {
        class: u32,
        slots: Vec<Aot2Val>,
    },
    Array(Table),
    Text(Vec<u8>),
    /// A PHP reference.
    Reference(Aot2Val),
    /// An integer outside 48 bits.
    Int(i64),
    Iterator {
        array: Aot2Val,
        next: usize,
    },
}

impl Data {
    /// The references this cell owns.
    fn children(&self) -> Vec<Aot2Val> {
        match self {
            Self::Object { slots, .. } => slots.clone(),
            Self::Array(table) => table.entries.iter().map(|&(_, value)| value).collect(),
            Self::Iterator { array, .. } => vec![*array],
            Self::Reference(content) => vec![*content],
            Self::Text(_) | Self::Int(_) => Vec::new(),
        }
    }
}

#[derive(Debug)]
struct Cell {
    count: u32,
    data: Data,
    /// The destructor ran, or may not run.
    finished: bool,
}

#[derive(Debug, Default)]
pub struct Heap {
    cells: Vec<Option<Cell>>,
    free: Vec<u32>,
    /// Texts without a count: string constants.
    interned: Vec<Vec<u8>>,
    /// Per class: whether its objects have a destructor.
    destructors: Vec<bool>,
}

impl Heap {
    /// `destructors`: for each class, whether its objects have one.
    pub fn new(destructors: Vec<bool>) -> Self {
        Self {
            destructors,
            ..Self::default()
        }
    }

    pub fn object_word(&self, handle: u32) -> Aot2Val {
        let class = self
            .class(Aot2Val::object(handle, false))
            .expect("an object");
        Aot2Val::object(handle, self.destructors[class as usize])
    }

    pub fn live_count(&self) -> usize {
        self.cells.iter().flatten().count()
    }

    /// What is still alive, for the message of a failed leak check.
    pub fn leaks(&self) -> Vec<String> {
        self.cells
            .iter()
            .flatten()
            .map(|cell| format!("{}x {:?}", cell.count, cell.data))
            .collect()
    }

    fn cell(&self, value: Aot2Val) -> &Cell {
        assert!(value.is_rc(), "not counted: {value:?}");
        let cell = self.cells[value.handle() as usize].as_ref();
        cell.unwrap_or_else(|| panic!("{value:?} was released"))
    }

    fn cell_mut(&mut self, value: Aot2Val) -> &mut Cell {
        assert!(value.is_rc(), "not counted: {value:?}");
        let cell = self.cells[value.handle() as usize].as_mut();
        cell.unwrap_or_else(|| panic!("{value:?} was released"))
    }

    pub fn data(&self, value: Aot2Val) -> &Data {
        &self.cell(value).data
    }

    pub fn count(&self, value: Aot2Val) -> u32 {
        self.cell(value).count
    }

    pub fn finish(&mut self, object: Aot2Val) {
        self.cell_mut(object).finished = true;
    }

    fn allocate(&mut self, tag: u64, data: Data) -> Aot2Val {
        let cell = Some(Cell {
            count: 1,
            data,
            finished: false,
        });
        let handle = match self.free.pop() {
            Some(handle) => {
                self.cells[handle as usize] = cell;
                handle
            }
            None => {
                self.cells.push(cell);
                self.cells.len() as u32 - 1
            }
        };
        Aot2Val(tag | u64::from(handle))
    }

    pub fn object(&mut self, class: u32, slots: Vec<Aot2Val>) -> Aot2Val {
        let dtor = if self.destructors[class as usize] {
            Aot2Val::OBJ_HAS_DTOR
        } else {
            0
        };
        self.allocate(Aot2Val::TAG_OBJECT | dtor, Data::Object { class, slots })
    }

    pub fn array(&mut self, table: Table) -> Aot2Val {
        self.allocate(Aot2Val::TAG_ARRAY, Data::Array(table))
    }

    pub fn list(&mut self, values: Vec<Aot2Val>) -> Aot2Val {
        let mut table = Table::default();
        for value in values {
            *table.entry(None) = value;
        }
        self.array(table)
    }

    pub fn text(&mut self, bytes: &[u8]) -> Aot2Val {
        self.allocate(Aot2Val::TAG_STRING, Data::Text(bytes.to_vec()))
    }

    pub fn intern(&mut self, bytes: &[u8]) -> Aot2Val {
        let known = self.interned.iter().position(|text| text == bytes);
        let index = known.unwrap_or_else(|| {
            self.interned.push(bytes.to_vec());
            self.interned.len() - 1
        });
        Aot2Val(Aot2Val::TAG_INTERNED | index as u64)
    }

    pub fn integer(&mut self, value: i64) -> Aot2Val {
        match Aot2Val::int48(value) {
            Some(small) => small,
            None => self.allocate(Aot2Val::TAG_OTHER, Data::Int(value)),
        }
    }

    pub fn reference(&mut self, content: Aot2Val) -> Aot2Val {
        assert!(!content.is_ref());
        self.allocate(Aot2Val::TAG_REF, Data::Reference(content))
    }

    /// What is in a reference, or the value itself.
    pub fn within(&self, value: Aot2Val) -> Aot2Val {
        match value.is_ref().then(|| self.data(value)) {
            Some(Data::Reference(content)) => *content,
            Some(other) => panic!("a reference tag on {other:?}"),
            None => value,
        }
    }

    /// Replaces it; the old one is the caller's.
    pub fn replace_within(&mut self, reference: Aot2Val, value: Aot2Val) -> Aot2Val {
        assert!(!value.is_ref());
        match &mut self.cell_mut(reference).data {
            Data::Reference(content) => std::mem::replace(content, value),
            other => panic!("a reference tag on {other:?}"),
        }
    }

    pub fn iterator(&mut self, array: Aot2Val) -> Aot2Val {
        self.allocate(Aot2Val::TAG_OTHER, Data::Iterator { array, next: 0 })
    }

    pub fn constant(&mut self, constant: &Constant) -> Aot2Val {
        match constant {
            Constant::Null => Aot2Val::NULL,
            Constant::Bool(value) => Aot2Val::bool(*value),
            Constant::Int(value) => self.integer(*value),
            Constant::Float(value) => Aot2Val::float(*value),
            Constant::String(text) => self.intern(text),
            Constant::Array(entries) if entries.is_empty() => Aot2Val::EMPTY_ARR,
            Constant::Array(entries) => {
                let mut table = Table::default();
                for (key, value) in entries {
                    let key = match key {
                        ConstantKey::Next => None,
                        ConstantKey::Int(key) => Some(Key::Int(*key)),
                        ConstantKey::String(key) => Some(text_key(key)),
                    };
                    let value = self.constant(value);
                    *table.entry(key) = value;
                }
                self.array(table)
            }
        }
    }

    // Reference counts.

    pub fn own(&mut self, value: Aot2Val) -> Aot2Val {
        if value.is_rc() {
            self.cell_mut(value).count += 1;
        }
        value
    }

    /// Gives up a reference that is not the last one.
    pub fn decrement(&mut self, value: Aot2Val) {
        let cell = self.cell_mut(value);
        assert!(cell.count > 1, "the last reference needs `dismantle`");
        cell.count -= 1;
    }

    /// Whether a destructor runs when the last reference goes.
    pub fn destructs(&self, value: Aot2Val) -> bool {
        let cell = self.cell(value);
        matches!(cell.data, Data::Object { class, .. } if self.destructors[class as usize])
            && !cell.finished
    }

    /// Takes a dying cell apart: its children, now the caller's.
    pub fn dismantle(&mut self, value: Aot2Val) -> Vec<Aot2Val> {
        assert_eq!(self.count(value), 1);
        let handle = value.handle();
        let cell = self.cells[handle as usize].take().expect("a live cell");
        self.free.push(handle);
        cell.data.children()
    }

    /// Whether giving up one reference to each value would run a destructor.
    pub fn would_destruct(&self, values: &[Aot2Val]) -> bool {
        let mut taken = std::collections::BTreeMap::<u32, u32>::new();
        let mut open: Vec<Aot2Val> = values.to_vec();
        while let Some(value) = open.pop() {
            if !value.is_rc() {
                continue;
            }
            let cell = self.cell(value);
            let taken = taken.entry(value.handle()).or_default();
            *taken += 1;
            assert!(*taken <= cell.count, "{value:?} released too often");
            if *taken < cell.count {
                continue;
            }
            if self.destructs(value) {
                return true;
            }
            open.extend(cell.data.children());
        }
        false
    }

    // Reading.

    pub fn table(&self, value: Aot2Val) -> Option<&Table> {
        static EMPTY: Table = Table {
            entries: Vec::new(),
            next: 0,
        };
        if value == Aot2Val::EMPTY_ARR {
            return Some(&EMPTY);
        }
        match value.is_array().then(|| self.data(value))? {
            Data::Array(table) => Some(table),
            other => panic!("an array tag on {other:?}"),
        }
    }

    pub fn class(&self, value: Aot2Val) -> Option<u32> {
        match value.is_object().then(|| self.data(value))? {
            Data::Object { class, .. } => Some(*class),
            other => panic!("an object tag on {other:?}"),
        }
    }

    pub fn slots(&self, object: Aot2Val) -> &[Aot2Val] {
        match self.data(object) {
            Data::Object { slots, .. } => slots,
            other => panic!("not an object: {other:?}"),
        }
    }

    pub fn slots_mut(&mut self, object: Aot2Val) -> &mut [Aot2Val] {
        match &mut self.cell_mut(object).data {
            Data::Object { slots, .. } => slots,
            other => panic!("not an object: {other:?}"),
        }
    }

    pub fn bytes(&self, value: Aot2Val) -> Option<Cow<'_, [u8]>> {
        if !value.is_string() {
            return None;
        }
        if value.is_small_str() {
            let (bytes, len) = value.small_str_bytes();
            return Some(Cow::Owned(bytes[..len].to_vec()));
        }
        if !value.is_rc() {
            let text = &self.interned[(value.0 & 0xFFFF_FFFF) as usize];
            return Some(Cow::Borrowed(text));
        }
        match self.data(value) {
            Data::Text(text) => Some(Cow::Borrowed(text)),
            other => panic!("a string tag on {other:?}"),
        }
    }

    pub fn int(&self, value: Aot2Val) -> Option<i64> {
        if value.is_int48() {
            return Some(value.small_int());
        }
        match value.is_rc().then(|| self.data(value))? {
            Data::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn type_mask(&self, value: Aot2Val) -> TypeMask {
        if value.is_null() || value.is_undef() {
            TypeMask::NULL
        } else if value.is_bool() {
            if value.is_true() {
                TypeMask::TRUE
            } else {
                TypeMask::FALSE
            }
        } else if value.is_float() {
            TypeMask::FLOAT
        } else if value.is_string() {
            TypeMask::STRING
        } else if value.is_array() {
            TypeMask::ARRAY
        } else if value.is_object() {
            TypeMask::OBJECT
        } else if self.int(value).is_some() {
            TypeMask::INT
        } else {
            panic!("no PHP value: {value:?}")
        }
    }

    /// The array after `key` in iteration order, and moves on.
    pub fn advance(&mut self, iterator: Aot2Val) -> Option<Aot2Val> {
        let Data::Iterator { array, next } = *self.data(iterator) else {
            panic!("not an iterator: {iterator:?}");
        };
        let value = self.table(array)?.entries.get(next)?.1;
        if let Data::Iterator { next, .. } = &mut self.cell_mut(iterator).data {
            *next += 1;
        }
        Some(self.own(value))
    }

    /// The key of the element [`Self::advance`] answered last.
    pub fn current_key(&mut self, iterator: Aot2Val) -> Aot2Val {
        let Data::Iterator { array, next } = *self.data(iterator) else {
            panic!("not an iterator: {iterator:?}");
        };
        let key = self.table(array).expect("an array").entries[next - 1]
            .0
            .clone();
        self.key_value(&key)
    }

    pub fn key_value(&mut self, key: &Key) -> Aot2Val {
        match key {
            Key::Int(number) => self.integer(*number),
            Key::Text(text) => self.text(text),
        }
    }

    // Writing.

    /// The same array with one reference, so that it can be written.
    pub fn separate(&mut self, array: Aot2Val) -> Aot2Val {
        let table = self.table(array).expect("an array").clone();
        if array.is_rc() && self.count(array) == 1 {
            return array;
        }
        for &(_, value) in &table.entries {
            self.own(value);
        }
        if array.is_rc() {
            self.cell_mut(array).count -= 1;
        }
        self.array(table)
    }

    /// The table of an array [`Self::separate`] answered.
    pub fn table_mut(&mut self, array: Aot2Val) -> &mut Table {
        match &mut self.cell_mut(array).data {
            Data::Array(table) => table,
            other => panic!("not an array: {other:?}"),
        }
    }

    // Conversions and operators.

    pub fn key(&self, value: Aot2Val) -> Option<Key> {
        if let Some(number) = self.int(value) {
            return Some(Key::Int(number));
        }
        self.bytes(value).map(|text| text_key(&text))
    }

    pub fn truthy(&self, value: Aot2Val) -> bool {
        if let Some(text) = self.bytes(value) {
            return !matches!(&*text, b"" | b"0");
        }
        if let Some(table) = self.table(value) {
            return !table.entries.is_empty();
        }
        if value.is_float() {
            return value.as_float() != 0.0;
        }
        if let Some(number) = self.int(value) {
            return number != 0;
        }
        value.is_true() || value.is_object()
    }

    /// The text of a scalar, as `echo` writes it.
    pub fn to_text(&self, value: Aot2Val) -> Option<Vec<u8>> {
        if let Some(text) = self.bytes(value) {
            return Some(text.into_owned());
        }
        if let Some(number) = self.int(value) {
            return Some(number.to_string().into_bytes());
        }
        if value.is_float() {
            return Some(float_to_string_precision14(value.as_float()).into_bytes());
        }
        if value.is_true() {
            return Some(b"1".to_vec());
        }
        (value.is_null() || value.is_bool()).then(Vec::new)
    }

    fn number(&self, value: Aot2Val) -> Option<Number> {
        if value.is_float() {
            return Some(Number::Float(value.as_float()));
        }
        if value.is_null() || value.is_bool() {
            return Some(Number::Int(value.is_true().into()));
        }
        self.int(value).map(Number::Int)
    }

    fn boxed(&mut self, number: Number) -> Aot2Val {
        match number {
            Number::Int(value) => self.integer(value),
            Number::Float(value) => Aot2Val::float(value),
        }
    }

    pub fn binary(&mut self, op: BinaryOp, a: Aot2Val, b: Aot2Val) -> Option<Aot2Val> {
        use BinaryOp as B;
        match op {
            B::Concat => {
                let mut text = self.to_text(a)?;
                text.extend(self.to_text(b)?);
                Some(self.text(&text))
            }
            B::LogicalXor => Some(Aot2Val::bool(self.truthy(a) != self.truthy(b))),
            B::Identical => Some(Aot2Val::bool(self.identical(a, b))),
            B::NotIdentical => Some(Aot2Val::bool(!self.identical(a, b))),
            B::Equal => self.equal(a, b).map(Aot2Val::bool),
            B::NotEqual => self.equal(a, b).map(|equal| Aot2Val::bool(!equal)),
            B::Less | B::LessEqual | B::Greater | B::GreaterEqual => {
                let order = self.order(a, b)?;
                Some(Aot2Val::bool(match op {
                    B::Less => order == Some(Ordering::Less),
                    B::LessEqual => matches!(order, Some(Ordering::Less | Ordering::Equal)),
                    B::Greater => order == Some(Ordering::Greater),
                    _ => matches!(order, Some(Ordering::Greater | Ordering::Equal)),
                }))
            }
            B::Spaceship => {
                let order = self.order(a, b)?.map_or(1, |order| order as i32);
                Some(Aot2Val::small(order))
            }
            B::Coalesce => None,
            _ => {
                let result = arithmetic(op, self.number(a)?, self.number(b)?)?;
                Some(self.boxed(result))
            }
        }
    }

    pub fn unary(&mut self, op: UnaryOp, value: Aot2Val) -> Option<Aot2Val> {
        match op {
            UnaryOp::Not => Some(Aot2Val::bool(!self.truthy(value))),
            UnaryOp::BitwiseNot => {
                let number = self.int(value)?;
                Some(self.integer(!number))
            }
            UnaryOp::Plus | UnaryOp::Negate => {
                let sign = if op == UnaryOp::Plus { 1 } else { -1 };
                let number = self.number(value)?;
                let result = arithmetic(BinaryOp::Multiply, number, Number::Int(sign))?;
                Some(self.boxed(result))
            }
        }
    }

    pub fn cast(&mut self, kind: CastKind, value: Aot2Val) -> Option<Aot2Val> {
        match kind {
            CastKind::Bool => Some(Aot2Val::bool(self.truthy(value))),
            CastKind::Int => match self.number(value)? {
                Number::Int(number) => Some(self.integer(number)),
                Number::Float(number) => Some(self.integer(number as i64)),
            },
            CastKind::Float => match self.number(value)? {
                Number::Int(number) => Some(Aot2Val::float(number as f64)),
                Number::Float(number) => Some(Aot2Val::float(number)),
            },
            CastKind::String if value.is_string() => Some(self.own(value)),
            CastKind::String => {
                let text = self.to_text(value)?;
                Some(self.text(&text))
            }
            CastKind::Array if value.is_array() => Some(self.own(value)),
            _ => None,
        }
    }

    pub fn identical(&self, a: Aot2Val, b: Aot2Val) -> bool {
        if let (Some(a), Some(b)) = (self.bytes(a), self.bytes(b)) {
            return a == b;
        }
        if let (Some(a), Some(b)) = (self.int(a), self.int(b)) {
            return a == b;
        }
        if a.is_float() && b.is_float() {
            return a.as_float() == b.as_float();
        }
        if let (Some(a), Some(b)) = (self.table(a), self.table(b)) {
            return a.entries.len() == b.entries.len()
                && a.entries
                    .iter()
                    .zip(&b.entries)
                    .all(|(a, b)| a.0 == b.0 && self.identical(a.1, b.1));
        }
        a == b
    }

    fn equal(&self, a: Aot2Val, b: Aot2Val) -> Option<bool> {
        if a.is_object() && b.is_object() && a == b {
            return Some(true);
        }
        self.order(a, b).map(|order| order == Some(Ordering::Equal))
    }

    /// `None` when this has to call code; `Some(None)` when neither is less.
    fn order(&self, a: Aot2Val, b: Aot2Val) -> Option<Option<Ordering>> {
        if let (Some(a), Some(b)) = (self.bytes(a), self.bytes(b)) {
            let order = match (numeric(&a), numeric(&b)) {
                (Some(a), Some(b)) => a.compare(b),
                _ => Some(a.cmp(&b)),
            };
            return Some(order);
        }
        let loose = |value: Aot2Val| value.is_null() || value.is_bool();
        if loose(a) || loose(b) {
            let text = self.bytes(a).or(self.bytes(b));
            if let Some(text) = text
                && (a.is_null() || b.is_null())
            {
                let order = b"".as_slice().cmp(&text);
                return Some(Some(if a.is_null() { order } else { order.reverse() }));
            }
            return Some(Some(self.truthy(a).cmp(&self.truthy(b))));
        }
        match (self.bytes(a), self.bytes(b)) {
            (Some(text), None) => self.text_order(&text, b).map(|o| o.map(Ordering::reverse)),
            (None, Some(text)) => self.text_order(&text, a),
            _ => Some(self.number(a)?.compare(self.number(b)?)),
        }
    }

    /// A number against a text: as numbers if the text is one.
    fn text_order(&self, text: &[u8], value: Aot2Val) -> Option<Option<Ordering>> {
        let number = self.number(value)?;
        Some(match numeric(text) {
            Some(other) => number.compare(other),
            None => Some(self.to_text(value)?.as_slice().cmp(text)),
        })
    }

    /// As `var_dump` shows a float, for messages.
    pub fn describe(&self, value: Aot2Val) -> String {
        if value.is_float() {
            return float_repr(value.as_float());
        }
        format!("{value:?}")
    }
}

#[derive(Debug, Clone, Copy)]
enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    fn float(self) -> f64 {
        match self {
            Self::Int(value) => value as f64,
            Self::Float(value) => value,
        }
    }

    fn compare(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => Some(a.cmp(&b)),
            _ => self.float().partial_cmp(&other.float()),
        }
    }
}

fn arithmetic(op: BinaryOp, a: Number, b: Number) -> Option<Number> {
    use BinaryOp as B;
    use Number::{Float, Int};
    if let (Int(x), Int(y)) = (a, b) {
        let exact = match op {
            B::Add => x.checked_add(y),
            B::Subtract => x.checked_sub(y),
            B::Multiply => x.checked_mul(y),
            B::Divide if y == 0 => return None,
            B::Divide => x
                .checked_rem(y)
                .filter(|&rest| rest == 0)
                .and(x.checked_div(y)),
            B::Modulo if y == 0 => return None,
            B::Modulo => Some(x.wrapping_rem(y)),
            B::Power => u32::try_from(y).ok().and_then(|y| x.checked_pow(y)),
            B::BitwiseAnd => Some(x & y),
            B::BitwiseOr => Some(x | y),
            B::BitwiseXor => Some(x ^ y),
            B::ShiftLeft | B::ShiftRight if y < 0 => return None,
            B::ShiftLeft => Some(if y > 63 { 0 } else { x << y }),
            B::ShiftRight => Some(x >> y.min(63)),
            _ => return None,
        };
        if let Some(exact) = exact {
            return Some(Int(exact));
        }
    }
    let (x, y) = (a.float(), b.float());
    Some(Float(match op {
        B::Add => x + y,
        B::Subtract => x - y,
        B::Multiply => x * y,
        B::Divide if y == 0.0 => return None,
        B::Divide => x / y,
        B::Power => x.powf(y),
        _ => return None,
    }))
}

fn numeric(text: &[u8]) -> Option<Number> {
    let text = std::str::from_utf8(text).ok()?.trim();
    if !text.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c)) {
        return None;
    }
    let int = text.parse().ok().map(Number::Int);
    int.or_else(|| text.parse().ok().map(Number::Float))
}

/// `"12"` is the integer key 12; `"012"` and `"-0"` are not.
fn text_key(text: &[u8]) -> Key {
    let number = std::str::from_utf8(text).ok().and_then(|text| {
        let number: i64 = text.parse().ok()?;
        (number.to_string() == text).then_some(number)
    });
    match number {
        Some(number) => Key::Int(number),
        None => Key::Text(text.to_vec()),
    }
}
