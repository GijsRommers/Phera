//! One tag test for interpreted and generated arguments.
use phera_bytecode::TypeMask;
use phera_value::val8::Val;

pub trait WordType {
    fn type_bit(self) -> TypeMask;
}

impl WordType for Val {
    /// The bit of the built-in type the value has itself. A reference and a
    /// resource have none, which sends every type test to its slow path.
    #[inline(always)]
    fn type_bit(self) -> TypeMask {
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

/// See [`WordType::type_bit`].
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
