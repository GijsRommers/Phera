//! The value word.

/// A PHP value in one word: a double, or a 16-bit tag and a 48-bit payload.
///
/// ```text
/// 0x0000..=0xFFF8  double (a NaN with a larger pattern becomes 0xFFF8 << 48)
/// 0xFFF9           undef, null, false, true, the empty array, a decline
/// 0xFFFA           integer of 48 bits
/// 0xFFFB           string without a count: interned (bits 46 and 47 clear),
///                  pinned in the host (bit 46 set, id in bits 0..32),
///                  or up to five bytes inline (bit 47 set, the
///                  length in bits 40..43, byte `i` in bits 8i..8i+8)
/// 0xFFFC           object: handle in bits 0..32, bit 47 = has `__destruct`
/// 0xFFFD           array
/// 0xFFFE           string on the heap
/// 0xFFFF           other: wide integer, reference, resource, iterator or legacy value,
///                  told apart by bits 45..47
/// ```
///
/// Everything at or above `0xFFFC << 48` is counted, so [`Val::is_rc`] is one
/// comparison, and the low two bits of a counted tag number its reference
/// count table.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Val(pub u64);

const _: () = assert!(size_of::<Val>() == 8 && !std::mem::needs_drop::<Val>());

const PAYLOAD: u64 = (1 << 48) - 1;

impl Default for Val {
    #[inline(always)]
    fn default() -> Self {
        Self::UNDEF
    }
}

impl Val {
    pub const TAG_SPECIAL: u64 = 0xFFF9 << 48;
    pub const TAG_INT48: u64 = 0xFFFA << 48;
    pub const TAG_INTERNED: u64 = 0xFFFB << 48;
    pub const TAG_SMALLSTR: u64 = Self::TAG_INTERNED | 1 << 47;
    /// A request-local constant that could not be interned. Its handle is
    /// valid for this heap only. Inline strings use a different bit.
    pub const TAG_PINNED_STR: u64 = Self::TAG_INTERNED | 1 << 46;
    /// Every counted value is at or above this.
    pub const RC_BASE: u64 = 0xFFFC << 48;
    pub const TAG_OBJECT: u64 = Self::RC_BASE;
    pub const TAG_ARRAY: u64 = 0xFFFD << 48;
    pub const TAG_STRING: u64 = 0xFFFE << 48;
    pub const TAG_OTHER: u64 = 0xFFFF << 48;
    /// On an object: its class, or a parent, declares `__destruct`.
    pub const OBJ_HAS_DTOR: u64 = 1 << 47;

    /// An integer outside 48 bits. Zero, as the AOT runtime tags it.
    pub const TAG_WIDE_INT: u64 = Self::TAG_OTHER;
    /// A PHP `&` reference: a counted cell with one value.
    pub const TAG_REF: u64 = Self::TAG_OTHER | 1 << 46;
    pub const TAG_RESOURCE: u64 = Self::TAG_OTHER | 2 << 46;
    /// A [`Value`](crate::Value) that has no form of its own here, such as
    /// an object with native state.
    pub const TAG_LEGACY: u64 = Self::TAG_OTHER | 0b111 << 45;
    const OTHER_KIND: u64 = !((1 << 45) - 1);

    pub const UNDEF: Self = Self(Self::TAG_SPECIAL);
    pub const NULL: Self = Self(Self::TAG_SPECIAL | 1);
    pub const FALSE: Self = Self(Self::TAG_SPECIAL | 2);
    pub const TRUE: Self = Self(Self::TAG_SPECIAL | 3);
    pub const EMPTY_ARR: Self = Self(Self::TAG_SPECIAL | 4);
    /// What an operation answers that refused before it did anything.
    pub const DECLINED: Self = Self(Self::TAG_SPECIAL | 5);

    /// The longest string that fits in the word.
    pub const SMALL_STR_MAX: usize = 5;

    pub const OTHER_ITER: u64 = Self::TAG_OTHER | 0b110 << 45;
    pub const OTHER_REF: u64 = Self::TAG_REF;
    pub const OTHER_RESOURCE: u64 = Self::TAG_RESOURCE;
    pub const EMPTY_STR: Self = Self(Self::TAG_SMALLSTR);

    // ----- Making one -----------------------------------------------------

    #[inline(always)]
    pub const fn bool(value: bool) -> Self {
        Self(Self::FALSE.0 + value as u64)
    }

    /// `value` as a 48-bit integer, or `None` when it needs a counted box
    /// ([`ValHeap::int`](super::ValHeap::int) makes one).
    #[inline(always)]
    pub const fn int48(value: i64) -> Option<Self> {
        if (value << 16) >> 16 == value {
            Some(Self(Self::TAG_INT48 | (value as u64 & PAYLOAD)))
        } else {
            None
        }
    }

    /// An integer constant of at most 32 bits, which always fits.
    #[inline(always)]
    pub const fn small(value: i32) -> Self {
        Self(Self::TAG_INT48 | (value as i64 as u64 & PAYLOAD))
    }

    #[inline(always)]
    pub const fn float(value: f64) -> Self {
        let bits = value.to_bits();
        if bits < Self::TAG_SPECIAL {
            Self(bits)
        } else {
            Self(0xFFF8 << 48)
        }
    }

    /// A string of at most five bytes, inside the word.
    #[inline]
    pub const fn small_str(bytes: &[u8]) -> Option<Self> {
        // Spelled out per length: a loop over the bytes costs a branch each.
        let payload = match *bytes {
            [] => 0,
            [a] => a as u64,
            [a, b] => u16::from_le_bytes([a, b]) as u64,
            [a, b, c] => u32::from_le_bytes([a, b, c, 0]) as u64,
            [a, b, c, d] => u32::from_le_bytes([a, b, c, d]) as u64,
            [a, b, c, d, e] => u64::from_le_bytes([a, b, c, d, e, 0, 0, 0]),
            _ => return None,
        };
        Some(Self(
            Self::TAG_SMALLSTR | (bytes.len() as u64) << 40 | payload,
        ))
    }

    /// A string by its number in the [`InternTable`](super::InternTable).
    #[inline(always)]
    pub const fn interned_str(id: u32) -> Self {
        Self(Self::TAG_INTERNED | id as u64)
    }

    #[inline(always)]
    pub const fn object(handle: u32, has_dtor: bool) -> Self {
        let dtor = if has_dtor { Self::OBJ_HAS_DTOR } else { 0 };
        Self(Self::TAG_OBJECT | dtor | handle as u64)
    }
    #[inline(always)]
    pub const fn array(handle: u32) -> Self {
        Self(Self::TAG_ARRAY | handle as u64)
    }
    #[inline(always)]
    pub const fn string(handle: u32) -> Self {
        Self(Self::TAG_STRING | handle as u64)
    }
    /// A counted `other` value; `tag` is one of `TAG_WIDE_INT`, `TAG_REF`,
    /// `TAG_RESOURCE` and `TAG_LEGACY`.
    #[inline(always)]
    pub const fn other(tag: u64, handle: u32) -> Self {
        Self(tag | handle as u64)
    }

    // Spelling used by compact instructions and generated code.
    #[inline(always)]
    pub const fn inline_str(bytes: &[u8]) -> Option<Self> {
        Self::small_str(bytes)
    }
    #[inline(always)]
    pub const fn interned(id: u32) -> Self {
        Self::interned_str(id)
    }
    #[inline(always)]
    pub const fn interned_id(self) -> Option<u32> {
        if self.is_interned_str() {
            Some(self.handle())
        } else {
            None
        }
    }
    #[inline(always)]
    pub const fn is_pinned_str(self) -> bool {
        self.0 >> 46 == Self::TAG_PINNED_STR >> 46
    }
    #[inline(always)]
    pub const fn is_heap_string(self) -> bool {
        self.is_heap_str()
    }
    #[inline(always)]
    pub const fn is_inline_string(self) -> bool {
        self.is_small_str()
    }
    #[inline(always)]
    pub const fn is_int(self) -> bool {
        self.is_int48() || self.is_wide_int()
    }
    #[inline(always)]
    pub fn is_nan(self) -> bool {
        self.is_float() && self.as_float().is_nan()
    }
    #[inline(always)]
    pub const fn is_iterator(self) -> bool {
        self.0 & Self::OTHER_KIND == Self::OTHER_ITER
    }
    #[inline(always)]
    pub const fn has_destructor(self) -> bool {
        self.is_object() && self.has_dtor()
    }
    #[inline(always)]
    pub const fn kind(self) -> usize {
        self.lane()
    }

    // ----- Asking what it is ----------------------------------------------

    #[inline(always)]
    pub const fn is_rc(self) -> bool {
        self.0 >= Self::RC_BASE
    }
    #[inline(always)]
    pub const fn is_undef(self) -> bool {
        self.0 == Self::UNDEF.0
    }
    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == Self::NULL.0
    }
    /// Null, or never assigned: what `??` and `isset` test.
    #[inline(always)]
    pub const fn is_unset(self) -> bool {
        self.0.wrapping_sub(Self::UNDEF.0) <= 1
    }
    #[inline(always)]
    pub const fn is_true(self) -> bool {
        self.0 == Self::TRUE.0
    }
    #[inline(always)]
    pub const fn is_bool(self) -> bool {
        self.0 | 1 == Self::TRUE.0
    }
    #[inline(always)]
    pub const fn is_int48(self) -> bool {
        self.0 >> 48 == Self::TAG_INT48 >> 48
    }
    #[inline(always)]
    pub const fn is_wide_int(self) -> bool {
        self.0 & Self::OTHER_KIND == Self::TAG_WIDE_INT
    }
    #[inline(always)]
    pub const fn is_float(self) -> bool {
        self.0 < Self::TAG_SPECIAL
    }
    #[inline(always)]
    pub const fn is_string(self) -> bool {
        matches!(self.0 >> 48, 0xFFFB | 0xFFFE)
    }
    #[inline(always)]
    pub const fn is_small_str(self) -> bool {
        self.0 >> 47 == Self::TAG_SMALLSTR >> 47
    }
    #[inline(always)]
    pub const fn is_interned_str(self) -> bool {
        self.0 >> 46 == Self::TAG_INTERNED >> 46
    }
    #[inline(always)]
    pub const fn is_heap_str(self) -> bool {
        self.0 >> 48 == Self::TAG_STRING >> 48
    }
    #[inline(always)]
    pub const fn is_array(self) -> bool {
        self.0 == Self::EMPTY_ARR.0 || self.is_heap_array()
    }
    /// An array with a handle: any but [`Val::EMPTY_ARR`].
    #[inline(always)]
    pub const fn is_heap_array(self) -> bool {
        self.0 >> 48 == Self::TAG_ARRAY >> 48
    }
    #[inline(always)]
    pub const fn is_object(self) -> bool {
        self.0 >> 48 == Self::TAG_OBJECT >> 48
    }
    #[inline(always)]
    pub const fn is_ref(self) -> bool {
        self.0 & Self::OTHER_KIND == Self::TAG_REF
    }
    #[inline(always)]
    pub const fn is_resource(self) -> bool {
        self.0 & Self::OTHER_KIND == Self::TAG_RESOURCE
    }
    #[inline(always)]
    pub const fn is_legacy(self) -> bool {
        self.0 & Self::OTHER_KIND == Self::TAG_LEGACY
    }

    // ----- Taking it apart ------------------------------------------------

    /// The payload of a 48-bit integer, sign-extended.
    #[inline(always)]
    pub const fn small_int(self) -> i64 {
        ((self.0 << 16) as i64) >> 16
    }
    #[inline(always)]
    pub const fn as_float(self) -> f64 {
        f64::from_bits(self.0)
    }
    /// The slab index of a counted value, or the id of an interned string.
    #[inline(always)]
    pub const fn handle(self) -> u32 {
        self.0 as u32
    }
    /// For an object: whether its class declares `__destruct`.
    #[inline(always)]
    pub const fn has_dtor(self) -> bool {
        self.0 & Self::OBJ_HAS_DTOR != 0
    }
    /// The bytes of an inline string, and how many of them count.
    #[inline(always)]
    pub const fn small_str_bytes(self) -> ([u8; Self::SMALL_STR_MAX], usize) {
        let [a, b, c, d, e, len, _, _] = self.0.to_le_bytes();
        ([a, b, c, d, e], (len & 7) as usize)
    }
    /// An unassigned local reads as null where PHP does not warn about it.
    #[inline(always)]
    pub const fn or_null(self) -> Self {
        if self.is_undef() { Self::NULL } else { self }
    }

    /// Both words are 48-bit integers.
    #[inline(always)]
    pub const fn both_int48(self, other: Self) -> bool {
        (self.0 ^ Self::TAG_INT48) | (other.0 ^ Self::TAG_INT48) <= PAYLOAD
    }

    /// The bytes of an inline string and how many there are.
    #[inline(always)]
    pub const fn inline_bytes(self) -> ([u8; 8], usize) {
        (self.0.to_le_bytes(), (self.0 >> 40) as usize & 7)
    }

    // A register whose type is proven holds the bare machine value. These
    // only rename the bits; `RepSet` says which registers they apply to.
    #[inline(always)]
    pub const fn raw_int(value: i64) -> Self {
        Self(value as u64)
    }
    #[inline(always)]
    pub const fn raw_bool(value: bool) -> Self {
        Self(value as u64)
    }
    #[inline(always)]
    pub const fn raw_float(value: f64) -> Self {
        Self(value.to_bits())
    }
    #[inline(always)]
    pub const fn to_raw_int(self) -> i64 {
        self.0 as i64
    }
    #[inline(always)]
    pub const fn to_raw_bool(self) -> bool {
        self.0 != 0
    }
    #[inline(always)]
    pub const fn to_raw_float(self) -> f64 {
        f64::from_bits(self.0)
    }

    /// Which reference count table a counted value is in: 0 objects, 1
    /// arrays, 2 strings, 3 others.
    #[inline(always)]
    pub(super) const fn lane(self) -> usize {
        (self.0 >> 48) as usize & 3
    }
}

impl std::fmt::Debug for Val {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::UNDEF => f.write_str("undef"),
            Self::NULL => f.write_str("null"),
            Self::FALSE => f.write_str("false"),
            Self::TRUE => f.write_str("true"),
            Self::EMPTY_ARR => f.write_str("[]"),
            Self::DECLINED => f.write_str("declined"),
            value if value.is_float() => write!(f, "{:?}", value.as_float()),
            value if value.is_int48() => write!(f, "{}", value.small_int()),
            value if value.is_inline_string() => {
                let (bytes, length) = value.inline_bytes();
                write!(f, "{:?}", String::from_utf8_lossy(&bytes[..length]))
            }
            value if value.is_string() && !value.is_rc() => {
                write!(f, "interned#{}", value.handle())
            }
            value if value.is_object() => write!(f, "object#{}", value.handle()),
            value if value.is_array() => write!(f, "array#{}", value.handle()),
            value if value.is_string() => write!(f, "string#{}", value.handle()),
            value => write!(f, "other#{:x}", value.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Val;

    #[test]
    fn integers_keep_their_sign_up_to_48_bits() {
        for value in [0, 1, -1, 42, (1 << 47) - 1, -(1 << 47)] {
            let val = Val::int48(value).expect("48 bits");
            assert!(val.is_int48() && !val.is_rc() && !val.is_float());
            assert_eq!(val.small_int(), value);
        }
        for value in [1 << 47, -(1 << 47) - 1, i64::MAX, i64::MIN] {
            assert_eq!(Val::int48(value), None);
        }
    }

    #[test]
    fn every_double_stays_below_the_tags() {
        for value in [0.0, -0.0, 1.5, f64::MAX, f64::INFINITY, f64::NEG_INFINITY] {
            let val = Val::float(value);
            assert!(val.is_float());
            assert_eq!(val.as_float().to_bits(), value.to_bits());
        }
        // The largest NaN pattern would read as a counted value.
        let nan = Val::float(f64::from_bits(u64::MAX));
        assert!(nan.is_float() && nan.as_float().is_nan());
        assert_eq!(nan.0, 0xFFF8 << 48);
    }

    #[test]
    fn strings_up_to_five_bytes_fit_in_the_word() {
        for text in ["", "0", "ab", "abc", "\0\u{7f}xy", "hello"] {
            let val = Val::small_str(text.as_bytes()).expect("short");
            assert!(val.is_small_str() && val.is_string() && !val.is_rc());
            assert!(!val.is_interned_str());
            let (bytes, len) = val.small_str_bytes();
            assert_eq!(&bytes[..len], text.as_bytes());
        }
        assert_eq!(Val::small_str(b"sixsix"), None);
        // A trailing NUL is part of the string.
        assert_ne!(Val::small_str(b"a"), Val::small_str(b"a\0"));
    }

    #[test]
    fn counted_kinds_do_not_overlap() {
        let object = Val::object(7, true);
        assert!(object.is_object() && object.has_dtor() && object.is_rc());
        assert!(!Val::object(7, false).has_dtor());
        for (tag, test) in [
            (Val::TAG_WIDE_INT, Val::is_wide_int as fn(Val) -> bool),
            (Val::TAG_REF, Val::is_ref),
            (Val::TAG_RESOURCE, Val::is_resource),
            (Val::TAG_LEGACY, Val::is_legacy),
        ] {
            let val = Val::other(tag, u32::MAX);
            assert!(val.is_rc() && test(val) && val.handle() == u32::MAX);
            let kinds = [
                val.is_wide_int(),
                val.is_ref(),
                val.is_resource(),
                val.is_legacy(),
            ];
            assert_eq!(kinds.iter().filter(|kind| **kind).count(), 1);
        }
        assert!(!object.is_wide_int() && !Val::array(0).is_ref());
    }
}
