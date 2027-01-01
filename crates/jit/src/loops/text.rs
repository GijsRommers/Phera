//! Strings in native loops.
//!
//! ```php
//! for ($i = 0; $i < $n; $i++) {
//!     $length += strlen($i % 2 === 0 ? 'cache' : $name);
//! }
//! ```
//!
//! Native code makes no strings. It passes on the ones that were there when
//! the loop was entered, each as the address of a [`Value`] that [`Texts`]
//! holds until the loop is left. So it counts no references: the entry takes
//! one handle on each string, and the VM gets a handle for each place that
//! holds a string where the loop stops. That is the whole of it, at every exit.

use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, Value as Word, types::I64};
use cranelift_frontend::FunctionBuilder;
use phera_value::{NoDiagnostics, Value, smart_strcmp, to_bool, to_int};

use super::WORDS;

/// How many different constant strings a loop uses.
pub(super) const TEXTS: usize = 32;

/// The strings that native code can see.
#[derive(Default)]
pub(super) struct Texts {
    /// Which word of native code each one goes to.
    places: Vec<u16>,
    values: Vec<Value>,
}

impl Texts {
    pub fn hold(&mut self, place: usize, text: &Value) {
        self.places.push(place as u16);
        self.values.push(text.duplicate());
    }

    /// Writes down where the strings are. They stay there as long as `self`
    /// is not changed. Native code gives these addresses to the functions
    /// below as plain numbers, and they make references of them again. So the
    /// addresses are exposed: the compiler has to assume that the values are
    /// read there.
    pub fn place(&self, words: &mut [u64; WORDS]) {
        for (&place, text) in self.places.iter().zip(&self.values) {
            words[usize::from(place)] = std::ptr::from_ref(text).expose_provenance() as u64;
        }
    }

    /// Another handle on the string at an address that native code gives back.
    pub fn at(&self, word: u64) -> Value {
        let first = self.values.as_ptr().addr() as u64;
        let index = word.wrapping_sub(first) / size_of::<Value>() as u64;
        match self.values.get(index as usize) {
            Some(text) => text.duplicate(),
            None => unreachable!("native code has no strings but these"),
        }
    }
}

/// What native code asks about strings. None of it runs PHP or gives a
/// warning.
#[derive(Clone, Copy)]
pub(super) enum Ask {
    Length,
    /// `(bool) $a`, as 0 or 1.
    Truth,
    /// `(int) $a`
    Integer,
    /// `$a === $b`, as 0 or 1.
    Same,
    /// `$a <=> $b`, which takes two numeric strings as numbers.
    Order,
}

impl Ask {
    fn address(self) -> *const () {
        match self {
            Self::Length => length as *const (),
            Self::Truth => truth as *const (),
            Self::Integer => integer as *const (),
            Self::Same => same as *const (),
            Self::Order => order as *const (),
        }
    }

    /// Emits the call. Every word in `texts` is an address from [`Texts`].
    pub fn emit<const N: usize>(self, b: &mut FunctionBuilder<'_>, texts: [Word; N]) -> Word {
        let mut signature = Signature::new(b.func.signature.call_conv);
        signature.params.extend([AbiParam::new(I64); N]);
        signature.returns.push(AbiParam::new(I64));
        let signature = b.import_signature(signature);
        let address = b
            .ins()
            .iconst(I64, self.address().expose_provenance() as i64);
        let call = b.ins().call_indirect(signature, address, &texts);
        b.inst_results(call)[0]
    }
}

fn bytes(text: &Value) -> &[u8] {
    text.as_str_bytes().unwrap_or_default()
}

extern "C" fn length(text: &Value) -> i64 {
    bytes(text).len() as i64
}

extern "C" fn truth(text: &Value) -> i64 {
    to_bool(text).into()
}

extern "C" fn integer(text: &Value) -> i64 {
    // A string always has an integer value, and nothing to report.
    to_int(text, &mut NoDiagnostics).unwrap_or_default()
}

extern "C" fn same(a: &Value, b: &Value) -> i64 {
    let same = match (a, b) {
        (Value::InternedStr(a), Value::InternedStr(b)) => std::ptr::eq(*a, *b),
        _ => bytes(a) == bytes(b),
    };
    same.into()
}

extern "C" fn order(a: &Value, b: &Value) -> i64 {
    smart_strcmp(bytes(a), bytes(b)).into()
}
