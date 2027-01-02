//! The only module that can invoke or release machine code. A JIT module
//! owns one entry on one worker. A package owns one immutable mapping across
//! workers. Neither callable addresses nor raw mappings are handed to PHP.
#![allow(unsafe_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

use cranelift_codegen::ir::{AbiParam, Function, Signature, types::I64};
use cranelift_codegen::isa::{CallConv, TargetFrontendConfig};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use phera_value::Value;

use super::{Plan, Window, lower};
pub(super) mod leaf;

static MODULES: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

/// Exact live module count and emitted code bytes, excluding page rounding.
pub fn live_code() -> (usize, usize) {
    (
        MODULES.load(Ordering::Relaxed),
        BYTES.load(Ordering::Relaxed),
    )
}

struct Owner {
    module: Option<JITModule>,
    bytes: usize,
}

impl Drop for Owner {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            // invoke borrows this owner for the entire synchronous call. No
            // pointer is cached, published, or returned, and the sole helper
            // has returned before this exclusive drop can begin.
            // SAFETY: No executable address escapes or can be in use at exclusive owner destruction.
            unsafe { module.free_memory() };
            BYTES.fetch_sub(self.bytes, Ordering::Relaxed);
            MODULES.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Native code for a loop that calls functions ([`super::loops`]). It is
/// called in another way than a [`Native`], so it has a type of its own.
pub(super) struct LoopCode {
    owner: Owner,
    entry: FuncId,
}

impl LoopCode {
    pub fn bytes(&self) -> usize {
        self.owner.bytes
    }

    /// It takes its cells and the work limit.
    pub fn signature(convention: CallConv) -> Signature {
        let mut signature = Signature::new(convention);
        signature.params.extend([AbiParam::new(I64); 2]);
        signature.returns.push(AbiParam::new(I64));
        signature
    }

    /// Compiles what `emit` puts in a function with that signature.
    pub fn compile(
        emit: impl FnOnce(&mut Function, TargetFrontendConfig) -> Option<()>,
    ) -> Option<Self> {
        let builder = JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names());
        let mut owner = Owner {
            module: Some(JITModule::new(builder.ok()?)),
            bytes: 0,
        };
        MODULES.fetch_add(1, Ordering::Relaxed);
        let module = owner.module.as_mut()?;
        let signature = Self::signature(module.target_config().default_call_conv);
        let entry = module.declare_anonymous_function(&signature).ok()?;
        let mut ctx = module.make_context();
        ctx.func.signature = signature;
        emit(&mut ctx.func, module.target_config())?;
        module.define_function(entry, &mut ctx).ok()?;
        owner.bytes = ctx.compiled_code()?.code_buffer().len();
        BYTES.fetch_add(owner.bytes, Ordering::Relaxed);
        module.finalize_definitions().ok()?;
        Some(Self { owner, entry })
    }

    pub fn invoke(&self, words: &mut [u64; super::loops::WORDS], budget: u64) -> u64 {
        type Entry = extern "C" fn(*mut u64, u64) -> u64;
        let module = self.owner.module.as_ref().unwrap();
        let address = module.get_finalized_function(self.entry);
        // Every LoopCode comes from compile, which gives it this signature.
        // `emit` addresses nothing but `words`, at offsets below WORDS. The
        // words for strings are addresses of values that the caller holds and
        // does not change during this call (`Texts::place` exposes shared
        // provenance). The words for arrays and staged element slots are
        // addresses of caller-owned `Shared<PhpArray>` and `Value` slots
        // (`Arrays::place` exposes mutable provenance), disjoint from `words`
        // and from each other, accessed sequentially only by the safe helpers
        // of `loops::text` and `loops::array`, which retain no pointers.
        // SAFETY: signature is Entry's exact ABI, the borrowed owner keeps the code mapped and no address is kept.
        let entry = unsafe { std::mem::transmute::<*const u8, Entry>(address) };
        entry(words.as_mut_ptr(), budget)
    }
}

pub(super) struct Native {
    owner: Owner,
    entry: FuncId,
}

impl Native {
    pub fn bytes(&self) -> usize {
        self.owner.bytes
    }

    pub fn compile(plan: &Plan<'_>, window: &Window) -> Option<Self> {
        // Cranelift 0.139's x64 return_call epilogue requires frame
        // pointers, even for a forwarder with no stack arguments.
        let frames = if plan.layout.calls.is_empty() && !plan.needs_method_leaf() {
            "false"
        } else {
            "true"
        };
        let mut builder = JITBuilder::with_flags(
            &[("opt_level", "speed"), ("preserve_frame_pointers", frames)],
            default_libcall_names(),
        )
        .ok()?;
        builder.symbol("phera_read_int", read_int as *const u8);
        let mut owner = Owner {
            module: Some(JITModule::new(builder)),
            bytes: 0,
        };
        MODULES.fetch_add(1, Ordering::Relaxed);
        let module = owner.module.as_mut()?;
        let mut sig = module.make_signature();
        sig.params.extend([AbiParam::new(I64); 3]);
        sig.returns.push(AbiParam::new(I64));
        let entry = module.declare_anonymous_function(&sig).ok()?;
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let helper = module
            .declare_function("phera_read_int", Linkage::Import, &sig)
            .ok()?;
        let helper = module.declare_func_in_func(helper, &mut ctx.func);
        let mut calls = Vec::with_capacity(plan.layout.calls.len());
        let mut bytes = 0;
        for &(_, target) in &plan.layout.calls {
            let id = leaf::define(module, target, &mut bytes)?;
            calls.push(module.declare_func_in_func(id, &mut ctx.func));
        }
        if plan.needs_method_leaf() {
            let mut method = module.make_context();
            method.func.signature = leaf::method_signature();
            let id = module
                .declare_anonymous_function(&method.func.signature)
                .ok()?;
            leaf::method_body(&mut method.func, module.target_config());
            module.define_function(id, &mut method).ok()?;
            bytes += method.compiled_code()?.code_buffer().len();
            calls.push(module.declare_func_in_func(id, &mut ctx.func));
        }
        lower::emit(
            &mut ctx.func,
            module.target_config(),
            plan,
            window,
            Some(helper),
            &calls,
            &mut 0,
        )?;
        module.define_function(entry, &mut ctx).ok()?;
        owner.bytes = bytes + ctx.compiled_code()?.code_buffer().len();
        BYTES.fetch_add(owner.bytes, Ordering::Relaxed);
        module.finalize_definitions().ok()?;
        Some(Self { owner, entry })
    }

    pub fn invoke(&self, window: &mut Window, budget: u64, slots: &[Option<Value>]) -> u64 {
        let address = self
            .owner
            .module
            .as_ref()
            .unwrap()
            .get_finalized_function(self.entry);
        Self::invoke_entry(address, window, budget, slots)
    }

    fn invoke_entry(
        address: *const u8,
        window: &mut Window,
        budget: u64,
        slots: &[Option<Value>],
    ) -> u64 {
        type Entry = extern "C" fn(*mut Window, u64, *const &[Option<Value>]) -> u64;
        // The module produces a host-aligned entry with the target C ABI,
        // three 64-bit arguments and one 64-bit result. Only the two initialized u64
        // arrays are addressed. The retained owner follows them and is
        // never read or written by IR. Offsets are bounded by lower::slot and
        // the input table limit. The only other pointer is a disjoint shared
        // borrow used synchronously by read_int, which contains all panics.
        // Both the finalized JITModule and the immutable RX Text mapping
        // stay borrowed through the call. For Text, bind checks the aligned
        // offsets and bounds of the running executable's linked entries.
        // SAFETY: Both private entry sources have Entry's exact ABI and remain mapped for the call.
        let entry = unsafe { std::mem::transmute::<*const u8, Entry>(address) };
        entry(window, budget, &slots)
    }
}

// A missing key, reference, other type or actual MIN takes the same side
// exit. The VM runs the original read, including any diagnostics.
extern "C" fn read_int(slots: *const &[Option<Value>], base: u64, key: i64) -> i64 {
    // Value contains cells, but this operation only inspects the direct
    // array and integer variants. It never follows references or mutates
    // request state, so unwinding cannot leave a partial update.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Only lower::emit calls this symbol, with the third argument of
        // Entry unchanged. It points at invoke's aligned local shared slice,
        // which outlives this call and does not overlap the mutable Window.
        // SAFETY: Synchronous, immutable borrow of the exact slice supplied by invoke, never retained.
        let slots = unsafe { *slots };
        let Value::Array(array) = slots.get(base as usize)?.as_ref()? else {
            return None;
        };
        let Value::Int(value) = array.get_int(key)? else {
            return None;
        };
        Some(*value)
    }))
    .ok()
    .flatten()
    .unwrap_or(i64::MIN)
}

/// Immutable text of the currently executing package. The only caller of
/// publish reads the checked trailer of the running executable.
#[cfg(target_os = "linux")]
pub(super) struct Text(memmap2::Mmap);

#[cfg(target_os = "linux")]
impl Text {
    pub(super) fn publish(bytes: &[u8]) -> std::io::Result<Self> {
        let mut map = memmap2::MmapMut::map_anon(bytes.len())?;
        map.copy_from_slice(bytes);
        #[cfg(target_arch = "aarch64")]
        dynasmrt::cache_control::synchronize_icache(&map);
        let map = map.make_exec()?;
        MODULES.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(map.len(), Ordering::Relaxed);
        Ok(Self(map))
    }

    pub(super) fn invoke(
        &self,
        offset: usize,
        window: &mut Window,
        budget: u64,
        slots: &[Option<Value>],
    ) -> u64 {
        // Every entry is the first instruction of a separately linked group.
        #[cfg(target_arch = "aarch64")]
        dynasmrt::cache_control::prepare_for_execution(&self.0);
        Native::invoke_entry(self.0[offset..].as_ptr(), window, budget, slots)
    }
}

#[cfg(target_os = "linux")]
impl Drop for Text {
    fn drop(&mut self) {
        BYTES.fetch_sub(self.0.len(), Ordering::Relaxed);
        MODULES.fetch_sub(1, Ordering::Relaxed);
    }
}
