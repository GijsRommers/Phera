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

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use crate::Instruction;

/// A function's instructions; reads as a slice.
///
/// The single reference count keeps the size of a pointer: cloning a `Code`
/// shares the instructions instead of copying them. Comparison looks at
/// the instructions only.
#[derive(Clone, Default)]
pub struct Code(Arc<CodeInner>);

// The reference count's target: the instructions plus, with
// `compiled-sequences`, the compiled plan derived from them on first use.
// Both live behind the same reference count, so a clone shares them and a
// copy-on-write leaves the original's.
#[derive(Default)]
struct CodeInner {
    instructions: Vec<Instruction>,
    #[cfg(feature = "compiled-sequences")]
    sequences: std::sync::OnceLock<crate::sequences::Program>,
}

// A `Code` stays one reference count, whatever features are enabled.
const _: () = assert!(size_of::<Code>() == size_of::<Arc<()>>());

impl CodeInner {
    fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            instructions,
            #[cfg(feature = "compiled-sequences")]
            sequences: std::sync::OnceLock::new(),
        }
    }
}

impl Clone for CodeInner {
    fn clone(&self) -> Self {
        // A copy-on-write target starts without a compiled plan: this
        // copy's instructions are about to diverge, while the original
        // keeps whatever it already published.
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
    /// Lower forward native-call regions once for all workers. The resulting
    /// default program contains no request data or resolved names. A snapshot
    /// may install its own linked plan on a private copy.
    #[cfg(feature = "compiled-sequences")]
    pub fn sequences(&self) -> &crate::sequences::Program {
        self.0
            .sequences
            .get_or_init(|| crate::sequences::Program::compile(self))
    }

    #[cfg(feature = "compiled-sequences")]
    pub(crate) fn set_sequences(&mut self, plan: crate::sequences::Program) {
        Arc::make_mut(&mut self.0).sequences = plan.into();
    }

    /// Appends an instruction. Only the compiler does this, while the
    /// function has no other owner, so nothing is copied.
    pub fn push(&mut self, instruction: Instruction) {
        let inner = Arc::make_mut(&mut self.0);
        // The compiled plan no longer describes these instructions.
        #[cfg(feature = "compiled-sequences")]
        inner.sequences.take();
        inner.instructions.push(instruction);
    }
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
        #[cfg(feature = "compiled-sequences")]
        inner.sequences.take();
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
}
