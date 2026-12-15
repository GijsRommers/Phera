//! One PHP value in one `Copy` machine word.
//!
//! The primary tags match AOT 2.0 (`Aot2Val` in
//! `crates/native-gen/src/aot2/abi.rs`). A handle is only meaningful in
//! the heap that allocated it.
//!
//! ```text
//! 0x0000..=0xFFF8  double (a NaN with another payload is canonicalized)
//! 0xFFF9           undef, null, false, true, the empty array
//! 0xFFFA           integer of 48 bits
//! 0xFFFB           string without a count: interned (bit 47 clear) or
//!                  up to five bytes inline (bit 47 set)
//! 0xFFFC           object; bit 47: its class has a destructor
//! 0xFFFD           array
//! 0xFFFE           string
//! 0xFFFF           other: wide integer, reference, resource, iterator
//! ```
//!
//! Everything from `0xFFFC` up is reference counted, so "does this value own
//! something" is one comparison ([`WordVal::is_rc`]).

use phera_bytecode::TypeMask;
use phera_value::val8::Val;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct WordVal(pub u64);

const _: () = assert!(size_of::<WordVal>() == 8 && !std::mem::needs_drop::<WordVal>());

const PAYLOAD: u64 = (1 << 48) - 1;

/// How many bytes a string may have to be stored in the word itself.
pub const INLINE_STRING: usize = Val::SMALL_STR_MAX;

impl WordVal {
    pub const TAG_SPECIAL: u64 = Val::TAG_SPECIAL;
    pub const TAG_INT48: u64 = Val::TAG_INT48;
    pub const TAG_INTERNED: u64 = Val::TAG_INTERNED;
    pub const TAG_SMALLSTR: u64 = Val::TAG_SMALLSTR;
    /// Every counted value is at or above this.
    pub const RC_BASE: u64 = Val::RC_BASE;
    pub const TAG_OBJECT: u64 = Val::TAG_OBJECT;
    pub const TAG_ARRAY: u64 = Val::TAG_ARRAY;
    pub const TAG_STRING: u64 = Val::TAG_STRING;
    pub const TAG_OTHER: u64 = Val::TAG_OTHER;
    /// On an object: its class, or a parent, declares `__destruct`.
    pub const OBJ_HAS_DTOR: u64 = Val::OBJ_HAS_DTOR;

    // The top two payload bits distinguish wide integers, references,
    // resources and internal values. Bit 45 separates iterators from the
    // value heap's wrapped legacy values.
    pub const OTHER_REF: u64 = Val::TAG_REF;
    pub const OTHER_RESOURCE: u64 = Val::TAG_RESOURCE;
    pub const OTHER_ITER: u64 = Self::TAG_OTHER | 0b110 << 45;

    pub const UNDEF: Self = Self(Self::TAG_SPECIAL);
    pub const NULL: Self = Self(Self::TAG_SPECIAL | 1);
    pub const FALSE: Self = Self(Self::TAG_SPECIAL | 2);
    pub const TRUE: Self = Self(Self::TAG_SPECIAL | 3);
    pub const EMPTY_ARR: Self = Self(Self::TAG_SPECIAL | 4);
    /// `""`, the inline string of no bytes.
    pub const EMPTY_STR: Self = Self(Self::TAG_SMALLSTR);

    #[inline(always)]
    pub const fn bool(value: bool) -> Self {
        Self(Self::FALSE.0 + value as u64)
    }

    /// `value` as a 48-bit integer, or `None` when it needs a counted box.
    #[inline(always)]
    pub const fn int48(value: i64) -> Option<Self> {
        if (value << 16) >> 16 == value {
            Some(Self(Self::TAG_INT48 | (value as u64 & PAYLOAD)))
        } else {
            None
        }
    }

    /// An integer of at most 32 bits, which always fits.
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

    pub const fn object(handle: u32, has_dtor: bool) -> Self {
        let dtor = if has_dtor { Self::OBJ_HAS_DTOR } else { 0 };
        Self(Self::TAG_OBJECT | dtor | handle as u64)
    }

    /// `bytes` in the word itself, when there are at most five.
    #[inline]
    pub const fn inline_str(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > INLINE_STRING {
            return None;
        }
        let mut payload = (bytes.len() as u64) << 40;
        let mut at = 0;
        while at < bytes.len() {
            payload |= (bytes[at] as u64) << (8 * at);
            at += 1;
        }
        Some(Self(Self::TAG_SMALLSTR | payload))
    }

    #[inline(always)]
    pub const fn interned(id: u32) -> Self {
        Self(Self::TAG_INTERNED | id as u64)
    }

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
    /// Null, or a local that was never assigned: what `??` and `isset` test.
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
    pub fn is_nan(self) -> bool {
        self.is_float() && self.as_float().is_nan()
    }

    #[inline(always)]
    pub const fn is_float(self) -> bool {
        self.0 < Self::TAG_SPECIAL
    }
    #[inline(always)]
    pub const fn is_string(self) -> bool {
        matches!(self.0 >> 48, 0xFFFB | 0xFFFE)
    }
    /// A string that lives in the heap, with a count.
    #[inline(always)]
    pub const fn is_heap_string(self) -> bool {
        self.0 >> 48 == Self::TAG_STRING >> 48
    }
    #[inline(always)]
    pub const fn is_inline_string(self) -> bool {
        self.0 >> 47 == Self::TAG_SMALLSTR >> 47
    }
    #[inline(always)]
    pub const fn is_array(self) -> bool {
        self.0 == Self::EMPTY_ARR.0 || self.is_heap_array()
    }
    #[inline(always)]
    pub const fn is_heap_array(self) -> bool {
        self.0 >> 48 == Self::TAG_ARRAY >> 48
    }
    #[inline(always)]
    pub const fn is_object(self) -> bool {
        self.0 >> 48 == Self::TAG_OBJECT >> 48
    }
    /// An object whose release can run PHP code.
    #[inline(always)]
    pub const fn has_destructor(self) -> bool {
        self.0 >> 47 == (Self::TAG_OBJECT | Self::OBJ_HAS_DTOR) >> 47
    }
    #[inline(always)]
    pub const fn is_wide_int(self) -> bool {
        self.0 >> 46 == Self::TAG_OTHER >> 46
    }
    #[inline(always)]
    pub const fn is_int(self) -> bool {
        self.is_int48() || self.is_wide_int()
    }
    /// A PHP `&` reference cell. Only registers, array elements, properties
    /// and captures hold one; operators see through it.
    #[inline(always)]
    pub const fn is_ref(self) -> bool {
        self.0 >> 46 == Self::OTHER_REF >> 46
    }
    #[inline(always)]
    pub const fn is_resource(self) -> bool {
        self.0 >> 46 == Self::OTHER_RESOURCE >> 46
    }

    #[inline(always)]
    pub(super) const fn is_iterator(self) -> bool {
        self.0 >> 45 == Self::OTHER_ITER >> 45
    }

    /// The payload of a 48-bit integer, sign-extended.
    #[inline(always)]
    pub const fn small_int(self) -> i64 {
        ((self.0 << 16) as i64) >> 16
    }
    #[inline(always)]
    pub const fn as_float(self) -> f64 {
        f64::from_bits(self.0)
    }
    /// The slab index of a counted value, or an interned string's number.
    #[inline(always)]
    pub const fn handle(self) -> u32 {
        self.0 as u32
    }
    /// Which of the four slabs holds a counted value: 0 objects, 1 arrays,
    /// 2 strings, 3 others.
    #[inline(always)]
    pub(super) const fn kind(self) -> usize {
        (self.0 >> 48) as usize & 3
    }
    /// An unassigned local reads as null where PHP does not warn about it.
    #[inline(always)]
    pub const fn or_null(self) -> Self {
        if self.is_undef() { Self::NULL } else { self }
    }

    /// Both words are 48-bit integers.
    #[inline(always)]
    pub(super) const fn both_int48(self, other: Self) -> bool {
        (self.0 ^ Self::TAG_INT48) | (other.0 ^ Self::TAG_INT48) <= PAYLOAD
    }

    /// The bytes of an inline string and how many there are.
    #[inline(always)]
    pub(super) const fn inline_bytes(self) -> ([u8; 8], usize) {
        (self.0.to_le_bytes(), (self.0 >> 40) as usize & 7)
    }

    /// The bit of the built-in type the value has itself. A reference and a
    /// resource have none, which sends every type test to its slow path.
    #[inline(always)]
    pub const fn type_bit(self) -> TypeMask {
        if self.is_float() {
            return TypeMask::FLOAT;
        }
        // The low three bits of the tag and the two kind bits of an `other`
        // value. The rows of `0xFFF9`, 4 to 7, hold its constants instead,
        // together with rows 0 to 3, which no tag has.
        let row = if self.0 < Self::TAG_INT48 {
            self.0 & 7
        } else {
            self.0 >> 46 & 31
        };
        TYPE_BITS[row as usize & 31]
    }
}

/// See [`WordVal::type_bit`].
const TYPE_BITS: [TypeMask; 32] = {
    let mut bits = [TypeMask(0); 32];
    let constants = [
        TypeMask::NULL,
        TypeMask::NULL,
        TypeMask::FALSE,
        TypeMask::TRUE,
        TypeMask::ARRAY,
    ];
    let mut row = 0;
    while row < constants.len() {
        bits[row] = constants[row];
        row += 1;
    }
    // Four rows for each tag from `0xFFFA` on.
    let tags = [
        TypeMask::INT,
        TypeMask::STRING,
        TypeMask::OBJECT,
        TypeMask::ARRAY,
        TypeMask::STRING,
    ];
    while row < 8 + 4 * tags.len() {
        if row >= 8 {
            bits[row] = tags[(row - 8) / 4];
        }
        row += 1;
    }
    // Of the others only a wide integer has a type.
    bits[28] = TypeMask::INT;
    bits
};

impl std::fmt::Debug for WordVal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::UNDEF => f.write_str("undef"),
            Self::NULL => f.write_str("null"),
            Self::FALSE => f.write_str("false"),
            Self::TRUE => f.write_str("true"),
            Self::EMPTY_ARR => f.write_str("[]"),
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
    use super::*;

    #[test]
    fn counted_words_agree_with_val8_and_keep_private_kinds_distinct() {
        for handle in [0, 1, u32::MAX] {
            for tag in [
                Val::TAG_WIDE_INT,
                Val::TAG_REF,
                Val::TAG_RESOURCE,
                Val::TAG_LEGACY,
                WordVal::OTHER_ITER,
            ] {
                let value = Val::other(tag, handle);
                let word = WordVal(value.0);
                assert_eq!(word.handle(), handle);
                assert_eq!(word.is_wide_int(), value.is_wide_int());
                assert_eq!(word.is_ref(), value.is_ref());
                assert_eq!(word.is_resource(), value.is_resource());
                assert_eq!(word.is_iterator(), tag == WordVal::OTHER_ITER);
                assert_eq!(value.is_legacy(), tag == Val::TAG_LEGACY);
                assert_eq!(word.type_bit() == TypeMask::INT, value.is_wide_int());
            }
        }
    }

    #[test]
    fn integers_round_trip_up_to_48_bits() {
        let limit = 1i64 << 47;
        for value in [0, 1, -1, 42, i64::from(i32::MIN), limit - 1, -limit] {
            let word = WordVal::int48(value).expect("fits");
            assert!(word.is_int48() && word.is_int() && !word.is_rc());
            assert_eq!(word.small_int(), value);
        }
        for value in [limit, -limit - 1, i64::MIN, i64::MAX] {
            assert_eq!(WordVal::int48(value), None);
        }
    }

    #[test]
    fn floats_keep_every_bit_except_a_nan_payload() {
        for value in [0.0, -0.0, 1.5, f64::MAX, f64::MIN_POSITIVE, f64::INFINITY] {
            let word = WordVal::float(value);
            assert!(word.is_float());
            assert_eq!(word.as_float().to_bits(), value.to_bits());
            assert_eq!(
                WordVal::float(-value).as_float().to_bits(),
                (-value).to_bits()
            );
        }
        for bits in [u64::MAX, f64::NAN.to_bits(), 0xFFFA << 48] {
            let word = WordVal::float(f64::from_bits(bits));
            assert!(word.is_float() && word.as_float().is_nan());
        }
    }

    #[test]
    fn short_strings_live_in_the_word() {
        for text in ["", "a", "ab\0c", "12345"] {
            let word = WordVal::inline_str(text.as_bytes()).expect("short");
            let (bytes, length) = word.inline_bytes();
            assert_eq!(&bytes[..length], text.as_bytes());
            assert!(word.is_string() && word.is_inline_string() && !word.is_rc());
            assert!(!word.is_heap_string());
        }
        assert_eq!(WordVal::inline_str(b"123456"), None);
        assert!(!WordVal::interned(3).is_inline_string());
    }

    #[test]
    fn both_int48_needs_both() {
        let int = WordVal::small(-3);
        assert!(int.both_int48(WordVal::small(7)));
        for other in [WordVal::NULL, WordVal::float(1.0), WordVal::EMPTY_STR] {
            assert!(!int.both_int48(other) && !other.both_int48(int));
        }
    }
}
