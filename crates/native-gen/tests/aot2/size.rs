//! Compiles generated code with plain `rustc -O` and reads the machine code
//! back.
//!
//! The runtime is a crate of its own whose methods are not inlined, as the
//! shared helpers of a real host are, so that a body's size is its own code
//! and the calls it makes.

use std::path::Path;
use std::process::Command;

use phera_native_gen::aot2::verify::{Symbol, code_symbols, drop_calls};
use phera_native_gen::aot2::{ABI_SOURCE, Aot2Module};

pub struct Measured {
    pub symbols: Vec<Symbol>,
    pub drop_calls: usize,
}

/// A runtime that has every method and does nothing, written out from the
/// trait itself.
fn stub_runtime() -> String {
    let (_, methods) = ABI_SOURCE
        .split_once("pub trait Aot2Runtime: Aot2Finish {")
        .expect("the trait");
    let (methods, _) = methods.split_once("\n}\n").expect("its end");
    let code: String = methods
        .lines()
        .filter(|line| !line.trim_start().starts_with("//") && !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let mut text = String::from(
        "pub struct Stub { pub flag: bool }\nimpl Aot2Finish for Stub {}\nimpl Aot2Runtime for Stub {\n\
         #[inline(always)]\nfn interrupted(&mut self) -> bool { self.flag }\n",
    );
    for method in code.split("fn ").skip(1) {
        // Methods with a body of their own are the trait's business.
        let Some((signature, _)) = method.split_once(';') else {
            continue;
        };
        if signature.contains('{') && !signature.starts_with("materialize") {
            continue;
        }
        let result = signature
            .rsplit_once("->")
            .map_or("()", |(_, ty)| ty.trim());
        let value = match result {
            "()" => "()",
            "bool" => "true",
            "u32" => "0",
            "i64" => "0",
            "Option<usize>" => "None",
            "Aot2Val" => "Aot2Val::UNDEF",
            "Aot2Res" => "Aot2Res::DECLINED",
            "Aot2Exit" => "Aot2Exit::DECLINED",
            other => panic!("a stub for {other}"),
        };
        text.push_str(&format!(
            "#[inline(never)]\nfn {signature} {{ std::hint::black_box(&mut self.flag); std::hint::black_box({value}) }}\n"
        ));
    }
    text.push_str("}\n");
    text
}

fn rustc(directory: &Path, arguments: &[&str]) {
    let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition", "2024", "-O", "--crate-type", "lib"])
        .args(["-C", "codegen-units=1", "-A", "warnings", "-L", "."])
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("run rustc");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

pub fn measure(module: &Aot2Module) -> Measured {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path();
    let write = |name: &str, text: &str| std::fs::write(path.join(name), text).expect("write");
    write(
        "host.rs",
        &format!("#![forbid(unsafe_code)]\n{ABI_SOURCE}\n{}", stub_runtime()).replacen(
            "#![allow(dead_code)]",
            "",
            1,
        ),
    );
    // The table keeps every body and makes the compiler instantiate it.
    write(
        "bodies.rs",
        &format!(
            "#![forbid(unsafe_code)]\nextern crate host;\n{}\n#[inline(never)]\n\
             pub fn table() -> [(u32, Aot2Entry<host::Stub>); {}] {{ registry() }}\n",
            module.source,
            module.bodies.len()
        ),
    );
    rustc(path, &["--crate-name", "host", "host.rs"]);
    rustc(
        path,
        &["--crate-name", "bodies", "--emit=obj,asm", "bodies.rs"],
    );
    let nm_args: &[&str] = if cfg!(target_os = "macos") {
        &["-n", "bodies.o"]
    } else {
        &["-S", "-n", "bodies.o"]
    };
    let nm = Command::new("nm")
        .args(nm_args)
        .current_dir(path)
        .output()
        .expect("run nm");
    assert!(nm.status.success());
    let assembly = std::fs::read_to_string(path.join("bodies.s")).expect("assembly");
    if let Some(keep) = std::env::var_os("AOT2_KEEP") {
        std::fs::create_dir_all(&keep).expect("directory");
        for name in ["bodies.s", "bodies.rs", "host.rs"] {
            std::fs::copy(path.join(name), Path::new(&keep).join(name)).expect("keep");
        }
    }
    Measured {
        symbols: code_symbols(&String::from_utf8_lossy(&nm.stdout)),
        drop_calls: drop_calls(&assembly),
    }
}
