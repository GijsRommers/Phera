//! A function's instructions, shared by the compiled file and by every
//! request that runs them.
//!
//! ```php
//! function add($a, $b) { return $a + $b; }
//! echo add(1, 2);
//! ```
//!
//! The compiler builds `add`'s instructions like a `Vec`. Once the file is
//! compiled they never change. Each request that loads the file keeps a
//! handle on them beside what it knows about `add` (the VM's
//! `FunctionFacts`), so that entering `add`, or returning to the code that
//! called it, finds the instructions in two steps rather than through the
//! file, its function table and the function. The handle is a reference
//! count, so loading a file copies no instructions.
//!
//! With the `word-vm` feature the same shared handle also publishes the
//! instructions packed one word per source instruction (see [`Code::words`]),
//! once for every clone of the handle.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use crate::Instruction;

/// A function's instructions; reads as a slice.
///
/// The single reference count keeps the size of a pointer: cloning a `Code`
/// shares the instructions (and, with `word-vm`, the packed words) instead
/// of copying them. Comparison looks at the instructions only, never at a
/// packed form cached beside them.
#[derive(Clone, Default)]
pub struct Code(Arc<CodeInner>);

// The reference count's target: the instructions plus, with `word-vm`, the
// words packed from them on first use. Both live behind the same reference
// count, so a clone shares them and a copy-on-write leaves the original's.
#[derive(Default)]
struct CodeInner {
    instructions: Vec<Instruction>,
    #[cfg(feature = "word-vm")]
    words: std::sync::OnceLock<Box<[crate::WordOp]>>,
}

// A `Code` stays one reference count, whatever features are enabled.
const _: () = assert!(size_of::<Code>() == size_of::<Arc<()>>());

impl CodeInner {
    fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            instructions,
            #[cfg(feature = "word-vm")]
            words: std::sync::OnceLock::new(),
        }
    }
}

impl Clone for CodeInner {
    fn clone(&self) -> Self {
        // A copy-on-write target starts without packed words: this copy's
        // instructions are about to diverge, while the original keeps
        // whatever it already published.
        Self::new(self.instructions.clone())
    }
}

impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Code").field(&self.0.instructions).finish()
    }
}

impl PartialEq for Code {
    fn eq(&self, other: &Self) -> bool {
        self.0.instructions == other.0.instructions
    }
}

impl Code {
    /// Appends an instruction. Only the compiler does this, while the
    /// function has no other owner, so nothing is copied.
    pub fn push(&mut self, instruction: Instruction) {
        let inner = Arc::make_mut(&mut self.0);
        // The packed words no longer describe these instructions.
        #[cfg(feature = "word-vm")]
        inner.words.take();
        inner.instructions.push(instruction);
    }

    /// The instructions packed one word per source instruction, so that
    /// `words()[pc]` is the word form of `self[pc]`.
    ///
    /// The words are packed on the first call and published for every clone
    /// of this shared code; a `push` or a mutable dereference invalidates
    /// them, copying on write when another owner still holds the old ones.
    /// An instruction that fits a word is compacted; one that does not
    /// becomes `Wide` carrying its source PC as the immediate, pointing
    /// back at the original instruction at that PC, so no auxiliary copy
    /// of it is made.
    #[cfg(feature = "word-vm")]
    pub fn words(&self) -> &[crate::WordOp] {
        self.0
            .words
            .get_or_init(|| pack_words(&self.0.instructions))
    }
}

/// Packs each instruction into one word, keeping the 1:1 source mapping.
#[cfg(feature = "word-vm")]
fn pack_words(instructions: &[Instruction]) -> Box<[crate::WordOp]> {
    instructions
        .iter()
        .enumerate()
        .map(|(pc, &instruction)| {
            crate::WordOp::compact(instruction)
                .unwrap_or_else(|| crate::WordOp::new(crate::WordOpcode::Wide, 0, 0, 0, pc as i32))
        })
        .collect()
}

impl Deref for Code {
    type Target = [Instruction];

    fn deref(&self) -> &[Instruction] {
        &self.0.instructions
    }
}

/// The compiler's passes rewrite instructions in place, before the file is
/// shared; a write after that would copy the instructions first.
impl DerefMut for Code {
    fn deref_mut(&mut self) -> &mut [Instruction] {
        let inner = Arc::make_mut(&mut self.0);
        #[cfg(feature = "word-vm")]
        inner.words.take();
        inner.instructions.as_mut_slice()
    }
}

impl From<Vec<Instruction>> for Code {
    fn from(instructions: Vec<Instruction>) -> Self {
        Self(Arc::new(CodeInner::new(instructions)))
    }
}

impl<'a> IntoIterator for &'a Code {
    type Item = &'a Instruction;
    type IntoIter = std::slice::Iter<'a, Instruction>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Code {
    type Item = &'a mut Instruction;
    type IntoIter = std::slice::IterMut<'a, Instruction>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reg;

    fn sample() -> Code {
        Code::from(vec![
            Instruction::Nop,
            Instruction::LoadInt {
                dst: Reg(1),
                value: 42,
            },
            Instruction::ReturnNull,
        ])
    }

    #[test]
    fn equality_compares_the_instructions() {
        let a = sample();
        let b = a.clone();
        assert_eq!(a, b);
        assert_eq!(Code::default(), Code::from(Vec::new()));
        let mut c = a.clone();
        c.push(Instruction::Nop);
        assert_ne!(a, c);
    }

    #[cfg(feature = "word-vm")]
    mod words {
        use super::*;
        use crate::{Target, WordOpcode};

        #[test]
        fn words_map_one_to_one_and_decode_back() {
            let code = Code::from(vec![
                Instruction::Nop,
                Instruction::LoadInt {
                    dst: Reg(1),
                    value: -7,
                },
                Instruction::LoadBool {
                    dst: Reg(2),
                    value: true,
                },
                Instruction::Jump { target: Target(3) },
                // A register beyond the 8-bit word field cannot be packed.
                Instruction::LoadInt {
                    dst: Reg(1000),
                    value: 5,
                },
                Instruction::ReturnNull,
            ]);
            let words = code.words();
            assert_eq!(words.len(), code.len());
            for (pc, &word) in words.iter().enumerate() {
                assert_eq!(word.decode(&code), Some(code[pc]), "pc {pc}");
            }
        }

        #[test]
        fn uncompactable_instructions_become_wide_at_their_own_pc() {
            let code = Code::from(vec![
                Instruction::Nop,
                Instruction::LoadInt {
                    dst: Reg(300),
                    value: 9,
                },
                Instruction::ReturnNull,
            ]);
            let words = code.words();
            let wide = words[1];
            assert_eq!(wide.op, WordOpcode::Wide as u8);
            assert_eq!((wide.a, wide.b, wide.c), (0, 0, 0));
            assert_eq!(wide.imm, 1);
            // No auxiliary copy: the word points at the original instruction.
            assert_eq!(wide.decode(&code), Some(code[1]));
            // The compact neighbours stay compact.
            assert_eq!(words[0].op, WordOpcode::Nop as u8);
            assert_eq!(words[2].op, WordOpcode::ReturnNull as u8);
        }

        #[test]
        fn words_are_published_once_and_shared_by_clones() {
            let code = sample();
            let first = code.words();
            let again = code.words();
            assert!(std::ptr::eq(first.as_ptr(), again.as_ptr()));
            let clone = code.clone();
            assert!(std::ptr::eq(first.as_ptr(), clone.words().as_ptr()));
        }

        #[test]
        fn push_invalidates_the_published_words() {
            let mut code = sample();
            let before = code.words().len();
            code.push(Instruction::LoadInt {
                dst: Reg(3),
                value: 1,
            });
            let words = code.words();
            assert_eq!(words.len(), before + 1);
            assert_eq!(words[before].decode(&code), Some(code[before]));
        }

        #[test]
        fn deref_mut_invalidates_the_published_words() {
            let mut code = sample();
            let before = code.words().to_vec();
            code[0] = Instruction::LoadNull { dst: Reg(7) };
            let words = code.words();
            assert_eq!(words.len(), before.len());
            assert_ne!(words, before.as_slice());
            assert_eq!(words[0].decode(&code), Some(code[0]));
        }

        #[test]
        fn copy_on_write_keeps_the_original_words() {
            let original = sample();
            let published = original.words().as_ptr();
            let mut copy = original.clone();
            copy.push(Instruction::Nop);
            // The mutating handle packed fresh words...
            assert_eq!(copy.words().len(), original.len() + 1);
            // ...while the untouched original kept its published ones.
            assert!(std::ptr::eq(published, original.words().as_ptr()));
            assert_eq!(original.words().len(), sample().len());
        }

        #[test]
        fn equality_ignores_the_packed_words() {
            let a = sample();
            let b = a.clone();
            let _ = a.words();
            assert_eq!(a, b);
            let mut c = a.clone();
            c[0] = Instruction::LoadNull { dst: Reg(9) };
            assert_ne!(a, c);
        }
    }
}
