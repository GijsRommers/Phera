//! 8-byte `Copy` NaN-boxed PHP register value (`VmVal`).
//!
//! Eliminates `Drop`, unwind landing pads, and 16-byte `Option<Value>` spills
//! across the VM register stack and Native AOT generated bodies in 100% safe Rust.

use phera_value::InternId;
use phera_value::InternedStr;

/// 8-byte `Copy` NaN-boxed PHP value for VM registers and direct AOT locals.
///
/// Bit layout (100% safe Rust via `f64::to_bits` / `f64::from_bits`):
/// - `0x0000_0000_0000_0000 ..= 0xFFF7_FFFF_FFFF_FFFF`: IEEE-754 `f64`
///   (any quiet/indefinite NaN `>= 0xFFF8_0000_0000_0000` is canonicalized to
///   `0x7FF8_0000_0000_0000`; `-0.0`, `±INF`, and sNaN preserve exact bits).
/// - `0xFFF8_0000_0000_0000`: `UNDEF` (uninitialized register, replaces `None`)
/// - `0xFFF8_0000_0000_0001`: `NULL`
/// - `0xFFF8_0000_0000_0002`: `FALSE`
/// - `0xFFF8_0000_0000_0003`: `TRUE`
/// - `0xFFF8_0000_0000_0004`: `EMPTY_ARR` (shared pristine `[]`, zero RC)
/// - `0xFFF9_xxxx_xxxx_xxxx`: signed 48-bit inline `i64` (`INT48`)
/// - `0xFFFA_0000_xxxx_xxxx`: immortal `InternId(u32)` (`INTERNED`)
/// - `0xFFFB_0lll_xxxx_xxxx`: inline 0..=5-byte dynamic string (`SMALLSTR`)
/// - Refcounted handles (`bits >= 0xFFFC_0000_0000_0000`, single `>=` test!):
///   - `0xFFFC_0000_xxxx_xxxx`: handle on a string (`STR`)
///   - `0xFFFD_0000_xxxx_xxxx`: handle on an array (`ARR`)
///   - `0xFFFE_d000_xxxx_xxxx`: handle on an object (`OBJ`, bit 47 = `HAS_DTOR`)
///   - `0xFFFF_tttt_xxxx_xxxx`: other handles (`SUB_REF`, `SUB_RES`, `SUB_BOXED_INT`)
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VmVal(u64);

const _: () = assert!(std::mem::size_of::<VmVal>() == 8);
const _: () = assert!(!std::mem::needs_drop::<VmVal>());

impl Default for VmVal {
    #[inline(always)]
    fn default() -> Self {
        Self::UNDEF
    }
}

impl VmVal {
    /// Lower bound of all non-float tagged values.
    pub(crate) const TAG_BASE: u64 = 0xFFF8_0000_0000_0000;
    pub(crate) const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
    pub(crate) const PAYLOAD_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

    // Canonical positive quiet NaN (fits below TAG_BASE).
    const CANONICAL_NAN: u64 = 0x7FF8_0000_0000_0000;

    // Non-refcounted singletons (bits < RC_BASE -> zero RC, zero drop).
    pub const UNDEF: Self = Self(0xFFF8_0000_0000_0000);
    pub const NULL: Self = Self(0xFFF8_0000_0000_0001);
    pub const FALSE: Self = Self(0xFFF8_0000_0000_0002);
    pub const TRUE: Self = Self(0xFFF8_0000_0000_0003);
    pub const EMPTY_ARR: Self = Self(0xFFF8_0000_0000_0004);

    // Non-refcounted payload tags.
    pub(crate) const TAG_INT48: u64 = 0xFFF9_0000_0000_0000;
    pub(crate) const TAG_INTERNED: u64 = 0xFFFA_0000_0000_0000;
    pub(crate) const TAG_SMALLSTR: u64 = 0xFFFB_0000_0000_0000;

    // Refcounted tags (bits >= RC_BASE -> single `self.0 >= RC_BASE` test!).
    pub(crate) const RC_BASE: u64 = 0xFFFC_0000_0000_0000;
    pub(crate) const TAG_STR: u64 = 0xFFFC_0000_0000_0000;
    pub(crate) const TAG_ARR: u64 = 0xFFFD_0000_0000_0000;
    pub(crate) const TAG_OBJ: u64 = 0xFFFE_0000_0000_0000;
    pub(crate) const TAG_SPECIAL: u64 = 0xFFFF_0000_0000_0000;

    /// Bit 47 of `TAG_OBJ`: set when the object's class declares `__destruct`.
    pub(crate) const OBJ_HAS_DTOR: u64 = 1 << 47;

    /// Sub-tags inside `TAG_SPECIAL` (bits 44..47).
    pub(crate) const SUB_MASK: u64 = 0xFFFF_F000_0000_0000;
    pub(crate) const SUB_REF: u64 = 0 << 44;
    pub(crate) const SUB_RES: u64 = 1 << 44;
    pub(crate) const SUB_BOXED_INT: u64 = 2 << 44;

    pub(crate) const TAG_REF: u64 = Self::TAG_SPECIAL | Self::SUB_REF;
    pub(crate) const TAG_RES: u64 = Self::TAG_SPECIAL | Self::SUB_RES;
    pub(crate) const TAG_BOXED_INT: u64 = Self::TAG_SPECIAL | Self::SUB_BOXED_INT;

    const SMALLSTR_LEN_SHIFT: u32 = 40;
    const SMALLSTR_LEN_MASK: u64 = 0x7;
    const SMALLSTR_ZERO: u64 =
        Self::TAG_SMALLSTR | (1u64 << Self::SMALLSTR_LEN_SHIFT) | (b'0' as u64);

    /// Raw 64-bit representation.
    #[inline(always)]
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Construct from raw bits (for internal/AOT constants).
    #[inline(always)]
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Whether this value owns a reference-counted handle in `VmHeap`.
    #[inline(always)]
    pub const fn is_rc(self) -> bool {
        self.0 >= Self::RC_BASE
    }

    /// Whether releasing this value could possibly queue a PHP destructor or
    /// resource release callback (`ARR`, `OBJ`, `REF`, `RES` — excludes `STR`
    /// and `BOXED_INT`).
    #[inline(always)]
    pub const fn may_queue_destructor(self) -> bool {
        self.0 >= Self::TAG_ARR && self.0 < Self::TAG_BOXED_INT
    }

    /// The same kind of refcounted value under another handle.
    #[inline(always)]
    pub(crate) const fn with_handle(self, handle: u32) -> Self {
        Self((self.0 & !0xFFFF_FFFF) | handle as u64)
    }

    /// Whether this slot is uninitialized (`None` in the old `Option<Value>`).
    #[inline(always)]
    pub const fn is_undef(self) -> bool {
        self.0 == Self::UNDEF.0
    }

    /// Whether this slot holds a defined PHP value (`Some(...)`).
    #[inline(always)]
    pub const fn is_defined(self) -> bool {
        self.0 != Self::UNDEF.0
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == Self::NULL.0
    }

    #[inline(always)]
    pub const fn is_bool(self) -> bool {
        self.0 == Self::FALSE.0 || self.0 == Self::TRUE.0
    }

    #[inline(always)]
    pub const fn from_bool(b: bool) -> Self {
        Self(Self::FALSE.0 + (b as u64))
    }

    #[inline(always)]
    pub const fn as_bool(self) -> Option<bool> {
        if self.0 == Self::FALSE.0 {
            Some(false)
        } else if self.0 == Self::TRUE.0 {
            Some(true)
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn is_empty_arr(self) -> bool {
        self.0 == Self::EMPTY_ARR.0
    }

    #[inline(always)]
    pub const fn is_float(self) -> bool {
        self.0 < Self::TAG_BASE
    }

    #[inline(always)]
    pub fn from_f64(f: f64) -> Self {
        let bits = f.to_bits();
        if bits >= Self::TAG_BASE {
            Self(Self::CANONICAL_NAN)
        } else {
            Self(bits)
        }
    }

    #[inline(always)]
    pub fn as_f64(self) -> Option<f64> {
        if self.is_float() {
            Some(f64::from_bits(self.0))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn f64_unchecked(self) -> f64 {
        debug_assert!(self.is_float());
        f64::from_bits(self.0)
    }

    /// Encodes a signed 64-bit integer inline if it fits in 48 signed bits
    /// (`-2^47 ..= 2^47 - 1`).
    #[inline(always)]
    pub const fn from_i48(v: i64) -> Option<Self> {
        let shifted = (v << 16) >> 16;
        if shifted == v {
            Some(Self(Self::TAG_INT48 | ((v as u64) & Self::PAYLOAD_MASK)))
        } else {
            None
        }
    }

    /// Alias for [`Self::from_i48`].
    #[inline(always)]
    pub const fn try_from_i48(v: i64) -> Option<Self> {
        Self::from_i48(v)
    }

    /// Encodes a value already known to fit in signed 48 bits (`-2^47 ..= 2^47 - 1`).
    #[inline(always)]
    pub const fn from_i48_unchecked(v: i64) -> Self {
        Self(Self::TAG_INT48 | ((v as u64) & Self::PAYLOAD_MASK))
    }

    /// Encodes an `i32` directly as an inline `INT48` (always fits!).
    #[inline(always)]
    pub const fn from_i32(v: i32) -> Self {
        Self(Self::TAG_INT48 | ((v as i64 as u64) & Self::PAYLOAD_MASK))
    }

    #[inline(always)]
    pub const fn is_i48(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_INT48
    }

    #[inline(always)]
    pub const fn as_i48(self) -> Option<i64> {
        if (self.0 & Self::TAG_MASK) == Self::TAG_INT48 {
            Some(((self.0 as i64) << 16) >> 16)
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn from_intern_id(id: InternId) -> Self {
        Self(Self::TAG_INTERNED | (id.raw() as u64))
    }

    #[inline(always)]
    pub fn from_interned(s: &'static InternedStr) -> Self {
        Self::from_intern_id(s.id())
    }

    #[inline(always)]
    pub const fn is_interned(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_INTERNED
    }

    #[inline(always)]
    pub const fn intern_id(self) -> InternId {
        InternId(self.0 as u32)
    }

    #[inline(always)]
    pub fn as_interned(self) -> Option<&'static InternedStr> {
        if self.is_interned() {
            Some(self.intern_id().resolve())
        } else {
            None
        }
    }

    /// Encodes a dynamic string of `0..=5` bytes inline (non-RC).
    #[inline(always)]
    pub fn from_small_str(bytes: &[u8]) -> Option<Self> {
        let len = bytes.len();
        if len > 5 {
            return None;
        }
        let mut payload: u64 = 0;
        for (i, &b) in bytes.iter().enumerate() {
            payload |= (b as u64) << (i * 8);
        }
        Some(Self(
            Self::TAG_SMALLSTR | ((len as u64) << Self::SMALLSTR_LEN_SHIFT) | payload,
        ))
    }

    #[inline(always)]
    pub const fn is_small_str(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_SMALLSTR
    }

    #[inline(always)]
    pub const fn small_str_len(self) -> usize {
        ((self.0 >> Self::SMALLSTR_LEN_SHIFT) & Self::SMALLSTR_LEN_MASK) as usize
    }

    #[inline(always)]
    pub const fn small_str_bytes(self) -> ([u8; 5], usize) {
        let len = self.small_str_len();
        let bytes = [
            self.0 as u8,
            (self.0 >> 8) as u8,
            (self.0 >> 16) as u8,
            (self.0 >> 24) as u8,
            (self.0 >> 32) as u8,
        ];
        (bytes, len)
    }

    #[inline(always)]
    pub const fn small_str_is_truthy(self) -> bool {
        self.0 != Self::TAG_SMALLSTR && self.0 != Self::SMALLSTR_ZERO
    }

    #[inline(always)]
    pub const fn handle(self) -> u32 {
        self.0 as u32
    }

    #[inline(always)]
    pub const fn str_handle(handle: u32) -> Self {
        Self(Self::TAG_STR | (handle as u64))
    }

    #[inline(always)]
    pub const fn arr_handle(handle: u32) -> Self {
        Self(Self::TAG_ARR | (handle as u64))
    }

    #[inline(always)]
    pub const fn obj_handle(handle: u32, has_dtor: bool) -> Self {
        let dtor = if has_dtor { Self::OBJ_HAS_DTOR } else { 0 };
        Self(Self::TAG_OBJ | dtor | (handle as u64))
    }

    #[inline(always)]
    pub const fn ref_handle(handle: u32) -> Self {
        Self(Self::TAG_REF | (handle as u64))
    }

    #[inline(always)]
    pub const fn res_handle(handle: u32) -> Self {
        Self(Self::TAG_RES | (handle as u64))
    }

    #[inline(always)]
    pub const fn boxed_int_handle(handle: u32) -> Self {
        Self(Self::TAG_BOXED_INT | (handle as u64))
    }

    #[inline(always)]
    pub const fn is_str_handle(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_STR
    }

    #[inline(always)]
    pub const fn is_arr_handle(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_ARR
    }

    #[inline(always)]
    pub const fn is_any_array(self) -> bool {
        self.is_arr_handle() || self.is_empty_arr()
    }

    #[inline(always)]
    pub const fn is_any_string(self) -> bool {
        let tag = self.0 & Self::TAG_MASK;
        tag == Self::TAG_INTERNED || tag == Self::TAG_SMALLSTR || tag == Self::TAG_STR
    }

    #[inline(always)]
    pub const fn is_string(self) -> bool {
        self.is_any_string()
    }

    #[inline(always)]
    pub const fn is_obj_handle(self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_OBJ
    }

    #[inline(always)]
    pub const fn obj_has_dtor(self) -> bool {
        self.is_obj_handle() && (self.0 & Self::OBJ_HAS_DTOR) != 0
    }

    #[inline(always)]
    pub const fn is_ref_handle(self) -> bool {
        (self.0 & Self::SUB_MASK) == Self::TAG_REF
    }

    #[inline(always)]
    pub const fn is_res_handle(self) -> bool {
        (self.0 & Self::SUB_MASK) == Self::TAG_RES
    }

    #[inline(always)]
    pub const fn is_boxed_int_handle(self) -> bool {
        (self.0 & Self::SUB_MASK) == Self::TAG_BOXED_INT
    }

    #[inline(always)]
    pub const fn is_any_int(self) -> bool {
        self.is_i48() || self.is_boxed_int_handle()
    }

    /// True for `NULL`, `BOOL`, `INT48`, `FLOAT` (plain scalars that need no
    /// heap lookup and cannot be references).
    #[inline(always)]
    pub const fn is_plain_scalar(self) -> bool {
        self.is_float() || self.is_i48() || self.is_bool() || self.is_null()
    }

    /// Fast PHP identity (`===`) when at least one side is a non-boxed scalar
    /// (`NULL`, `BOOL`, `INT48`, `FLOAT`) and neither side is a reference or
    /// `UNDEF`. Returns `None` if a heap lookup is required (e.g. `REF`,
    /// `BOXED_INT`, two non-scalar values).
    #[inline(always)]
    pub fn fast_scalar_identical(self, other: Self) -> Option<bool> {
        if self.is_undef()
            || other.is_undef()
            || self.is_ref_handle()
            || other.is_ref_handle()
            || self.is_boxed_int_handle()
            || other.is_boxed_int_handle()
        {
            return None;
        }
        if !self.is_plain_scalar() && !other.is_plain_scalar() {
            return None;
        }
        if self.is_float() && other.is_float() {
            return Some(self.f64_unchecked() == other.f64_unchecked());
        }
        // For NULL, BOOL, INT48 (disjoint bit encodings, and no boxed int):
        // bit equality is exact PHP identity!
        Some(self.0 == other.0)
    }
}

impl std::fmt::Debug for VmVal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_undef() {
            write!(f, "VmVal::UNDEF")
        } else if self.is_null() {
            write!(f, "VmVal::NULL")
        } else if let Some(b) = self.as_bool() {
            write!(f, "VmVal::Bool({b})")
        } else if self.is_empty_arr() {
            write!(f, "VmVal::EMPTY_ARR")
        } else if let Some(i) = self.as_i48() {
            write!(f, "VmVal::Int48({i})")
        } else if let Some(fl) = self.as_f64() {
            write!(f, "VmVal::Float({fl:?})")
        } else if let Some(s) = self.as_interned() {
            write!(f, "VmVal::Interned({s:?})")
        } else if self.is_small_str() {
            let (buf, len) = self.small_str_bytes();
            write!(
                f,
                "VmVal::SmallStr({:?})",
                String::from_utf8_lossy(&buf[..len])
            )
        } else if self.is_str_handle() {
            write!(f, "VmVal::Str(#{})", self.handle())
        } else if self.is_arr_handle() {
            write!(f, "VmVal::Arr(#{})", self.handle())
        } else if self.is_obj_handle() {
            write!(
                f,
                "VmVal::Obj(#{}, dtor={})",
                self.handle(),
                self.obj_has_dtor()
            )
        } else if self.is_ref_handle() {
            write!(f, "VmVal::Ref(#{})", self.handle())
        } else if self.is_res_handle() {
            write!(f, "VmVal::Res(#{})", self.handle())
        } else if self.is_boxed_int_handle() {
            write!(f, "VmVal::BoxedInt(#{})", self.handle())
        } else {
            write!(f, "VmVal(0x{:016x})", self.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VmVal;
    use phera_value::InternedStr;

    #[test]
    fn i48_boundaries_are_exact() {
        let min_i48 = -(1i64 << 47);
        let max_i48 = (1i64 << 47) - 1;
        for &v in &[
            0i64,
            1,
            -1,
            42,
            -42,
            i32::MIN as i64,
            i32::MAX as i64,
            min_i48,
            max_i48,
        ] {
            let enc = VmVal::from_i48(v).expect("fits in i48");
            assert!(!enc.is_rc());
            assert!(!enc.is_float());
            assert_eq!(enc.as_i48(), Some(v));
        }
        for &v in &[
            min_i48 - 1,
            max_i48 + 1,
            i64::MIN,
            i64::MAX,
            1i64 << 50,
            -(1i64 << 50),
        ] {
            assert_eq!(VmVal::from_i48(v), None);
        }
    }

    #[test]
    fn float_ieee754_boundaries_are_exact() {
        let neg_zero = VmVal::from_f64(-0.0);
        assert!(neg_zero.is_float());
        assert!(!neg_zero.is_rc());
        assert_eq!(neg_zero.as_f64().unwrap().to_bits(), (-0.0f64).to_bits());
        assert_eq!(
            neg_zero.fast_scalar_identical(VmVal::from_f64(0.0)),
            Some(true)
        );

        let pos_inf = VmVal::from_f64(f64::INFINITY);
        let neg_inf = VmVal::from_f64(f64::NEG_INFINITY);
        assert_eq!(pos_inf.as_f64(), Some(f64::INFINITY));
        assert_eq!(neg_inf.as_f64(), Some(f64::NEG_INFINITY));

        let nan = VmVal::from_f64(f64::NAN);
        let neg_nan = VmVal::from_f64(-f64::NAN);
        let ind_nan = VmVal::from_f64(f64::from_bits(0xFFF8_0000_0000_0000));
        let snan = VmVal::from_f64(f64::from_bits(0xFFF0_0000_0000_0001));
        for n in [nan, neg_nan, ind_nan, snan] {
            assert!(n.is_float());
            assert!(n.as_f64().unwrap().is_nan());
            assert_eq!(n.fast_scalar_identical(n), Some(false));
        }
    }

    #[test]
    fn small_str_and_interned_round_trip() {
        for bytes in [b"".as_slice(), b"0", b"a", b"ab", b"hello"] {
            let v = VmVal::from_small_str(bytes).unwrap();
            assert!(!v.is_rc());
            assert!(v.is_small_str());
            let (buf, len) = v.small_str_bytes();
            assert_eq!(&buf[..len], bytes);
            assert_eq!(
                v.small_str_is_truthy(),
                !(bytes.is_empty() || bytes == b"0")
            );
        }
        assert_eq!(VmVal::from_small_str(b"123456"), None);

        let interned = InternedStr::try_intern(b"vm_val_interned_test").unwrap();
        let v = VmVal::from_interned(interned);
        assert!(!v.is_rc());
        assert_eq!(v.as_interned(), Some(interned));
    }

    #[test]
    fn rc_and_destructor_ranges() {
        assert!(!VmVal::UNDEF.is_rc());
        assert!(!VmVal::NULL.is_rc());
        assert!(!VmVal::FALSE.is_rc());
        assert!(!VmVal::TRUE.is_rc());
        assert!(!VmVal::EMPTY_ARR.is_rc());
        assert!(!VmVal::from_i32(7).is_rc());
        assert!(!VmVal::from_f64(2.5).is_rc());

        assert!(VmVal::str_handle(0).is_rc());
        assert!(!VmVal::str_handle(0).may_queue_destructor());

        assert!(VmVal::arr_handle(0).is_rc());
        assert!(VmVal::arr_handle(0).may_queue_destructor());

        assert!(VmVal::obj_handle(0, false).is_rc());
        assert!(VmVal::obj_handle(0, true).obj_has_dtor());
        assert!(VmVal::obj_handle(0, true).may_queue_destructor());

        assert!(VmVal::ref_handle(0).is_rc());
        assert!(VmVal::ref_handle(0).may_queue_destructor());

        assert!(VmVal::res_handle(0).is_rc());
        assert!(VmVal::res_handle(0).may_queue_destructor());

        assert!(VmVal::boxed_int_handle(0).is_rc());
        assert!(!VmVal::boxed_int_handle(0).may_queue_destructor());
    }
}
