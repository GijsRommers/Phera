//! What the host supplies: built-in functions, constants and classes.
//!
//! This crate knows no extension. The runtime hands in a [`WordHost`], and
//! linking a program resolves each name in it once, to a [`HostFunction`].
//!
//! A built-in that only computes a value also has a *kernel*, a
//! [`FramelessFn`]: the interpreter loop calls it through a flat table with
//! the argument words themselves. No frame, no argument list, no lookup and
//! no per-call check that the name still means the built-in is involved. A
//! kernel that meets something it does not handle (an argument to convert, a
//! warning or an exception to raise) declines before it has any effect, and
//! the same call is made the general way.

use super::inheritance::HostSignature;
use super::val::WordVal;
use super::{Res, WordVm};

/// The result of a kernel: a value the caller now owns, or the one word that
/// says there is none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct WordExit(pub u64);

impl WordExit {
    /// Nothing happened; make the call the general way.
    pub const DECLINED: Self = Self(WordVal::TAG_SPECIAL | 5);

    #[inline(always)]
    pub const fn value(value: WordVal) -> Self {
        Self(value.0)
    }

    #[inline(always)]
    pub const fn is_value(self) -> bool {
        self.0 != Self::DECLINED.0
    }

    #[inline(always)]
    pub const fn val(self) -> WordVal {
        WordVal(self.0)
    }
}

/// A built-in called with its arguments in registers. An argument that was
/// not passed is `UNDEF`. The caller keeps the arguments.
pub type FramelessFn = fn(&mut WordVm<'_>, WordVal, WordVal, WordVal) -> WordExit;

/// A built-in function of the host.
#[derive(Clone, Copy)]
pub struct HostFunction {
    /// What the host calls it; passed back to [`WordHost::call`].
    pub id: u32,
    pub name: &'static str,
    pub kernel: Option<FramelessFn>,
    /// How many arguments it takes at most; `u32::MAX` for any number.
    pub parameters: u32,
    /// Which parameters take a reference. The last bit stands for every
    /// later argument as well.
    pub by_reference: u64,
}

impl HostFunction {
    pub fn takes_reference(self, argument: usize) -> bool {
        self.by_reference >> argument.min(63) & 1 != 0
    }
}

/// A method written against this VM. `this` is `UNDEF` for a static one.
pub type HostMethod = fn(&mut WordVm<'_>, this: WordVal, args: &[WordVal]) -> Res<WordVal>;

/// How a built-in method runs.
#[derive(Clone, Copy)]
pub enum HostCall {
    Method(HostMethod),
    /// [`WordHost::call_method`] with this number, for the methods that an
    /// extension describes in its own table.
    Numbered(u32),
}

/// A class the host supplies.
pub struct HostClass {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub interfaces: &'static [&'static str],
    pub is_interface: bool,
    /// Public properties, unset until the host fills them.
    pub properties: &'static [&'static str],
    pub constants: &'static [(&'static str, phera_extension_api::ConstantValue)],
    pub methods: Vec<HostMethodEntry>,
}

#[derive(Clone, Copy)]
pub struct HostMethodEntry {
    pub name: &'static str,
    pub call: HostCall,
    /// Tried before `call`, with the receiver and at most two arguments.
    pub kernel: Option<FramelessFn>,
    pub is_static: bool,
}

pub trait WordHost {
    /// A built-in by its lowercase name.
    fn function(&self, name: &str) -> Option<HostFunction>;
    /// Calls a built-in with any arguments, converting and checking them as
    /// PHP does. The caller keeps the arguments.
    fn call(&self, vm: &mut WordVm<'_>, id: u32, args: &[WordVal]) -> Res<WordVal>;
    /// Calls method `id` of one of `classes`. `class` is the class it was
    /// called on.
    fn call_method(
        &self,
        vm: &mut WordVm<'_>,
        id: u32,
        this: WordVal,
        class: u32,
        args: &[WordVal],
    ) -> Res<WordVal>;
    /// The name of a parameter of function `id`, for messages.
    fn parameter_name(&self, id: u32, position: usize) -> Option<&str>;
    fn constant(&self, name: &str) -> Option<phera_value::Value>;
    fn classes(&self) -> Vec<HostClass>;
    /// The declaration of a method of a built-in class, against which a
    /// method that overrides it is checked.
    fn signature(&self, class: &str, method: &str) -> Option<HostSignature>;
    /// Whether PHP has a built-in class of this lowercase name that
    /// [`Self::classes`] leaves out. A program that reaches for one is
    /// refused: to say "not found" would be a wrong answer.
    fn lacks_class(&self, name: &str) -> bool;
    /// The host's own state for one run, kept in `WordVm::host_state`.
    fn state(&self) -> Box<dyn std::any::Any>;
}

/// A host without any built-in.
pub struct NoHost;

impl WordHost for NoHost {
    fn function(&self, _: &str) -> Option<HostFunction> {
        None
    }
    fn call(&self, _: &mut WordVm<'_>, _: u32, _: &[WordVal]) -> Res<WordVal> {
        Ok(WordVal::NULL)
    }
    fn call_method(
        &self,
        _: &mut WordVm<'_>,
        _: u32,
        _: WordVal,
        _: u32,
        _: &[WordVal],
    ) -> Res<WordVal> {
        Ok(WordVal::NULL)
    }
    fn parameter_name(&self, _: u32, _: usize) -> Option<&str> {
        None
    }
    fn constant(&self, _: &str) -> Option<phera_value::Value> {
        None
    }
    fn classes(&self) -> Vec<HostClass> {
        Vec::new()
    }
    fn signature(&self, _: &str, _: &str) -> Option<HostSignature> {
        None
    }
    fn lacks_class(&self, _: &str) -> bool {
        false
    }
    fn state(&self) -> Box<dyn std::any::Any> {
        Box::new(())
    }
}
