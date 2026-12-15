use std::path::{Path, PathBuf};

use phera_aot::ImageTarget;
use phera_native_gen::{HotFilter, NativeBodies, generate_units_with};
use phera_runtime::image::{compile_bytes_for_target, native_abi};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn with_entries(lowered: &phera_native_gen::LoweredUnit) -> String {
    let mut source = lowered.rust_source.clone();
    source.push_str("\nuse phera_vm::native_aot::CompiledBodyPair;\n\n");
    source.push_str("/// Every compiled body of this unit by ordinal.\n");
    source.push_str("pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[\n");
    for function in &lowered.functions {
        let rust = &function.rust_name;
        let body = match &function.restarts {
            Some(restarts) => format!(
                "CompiledBodyPair::compact_with_guarded({rust}::<false>, {rust}::<true>, &{restarts})"
            ),
            None => {
                format!("CompiledBodyPair::lowered_with_guarded({rust}::<false>, {rust}::<true>)")
            }
        };
        let leaf = if function.leaf { ".leaf()" } else { "" };
        source.push_str(&format!("    ({}, {body}{leaf}),\n", function.ordinal));
    }
    source.push_str("];\n");
    source
}

fn bless(names: &[&str], outs: &[&str], bodies: NativeBodies) {
    let units: Vec<_> = names
        .iter()
        .map(|name| {
            let bytes =
                std::fs::read(fixtures().join(format!("{name}.php"))).expect("read fixture");
            compile_bytes_for_target(&bytes, &format!("{name}.php"), ImageTarget::Cli)
                .expect("compile fixture")
        })
        .collect();
    let refs: Vec<_> = units.iter().collect();
    let generated = generate_units_with(&refs, native_abi(), &HotFilter::All, bodies);
    for (lowered, out) in generated.units.iter().zip(outs) {
        std::fs::write(fixtures().join(out), with_entries(lowered)).expect("write fixture");
    }
}

#[test]
fn bless_all_fixtures() {
    for name in [
        "parity_calls",
        "parity_destructors",
        "parity_dispatch",
        "parity_direct",
        "parity_direct_a8",
        "parity_direct_a9",
    ] {
        bless(&[name], &[&format!("{name}.rs")], NativeBodies::All);
    }
    bless(
        &["parity_direct_a10"],
        &["parity_direct_a10.rs"],
        NativeBodies::Callers,
    );
    bless(
        &["parity_direct_a11"],
        &["parity_direct_a11.rs"],
        NativeBodies::Callers,
    );
    bless(
        &["parity_cross", "parity_cross_lib"],
        &["parity_cross/u0.rs", "parity_cross/u1.rs"],
        NativeBodies::All,
    );
}
