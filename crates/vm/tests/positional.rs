//! PHP binds namespace fallbacks per instruction and unpacks writable paths
//! by reference only for the parameters that require it.

use std::{path::PathBuf, process::Command, sync::Arc};

use phera_bytecode::CompiledUnit;
use phera_extension_api::{Extension, LocalFuture, Registry};
use phera_vm::{CodeLoadError, CodeLoader, Vm};

struct Late;

impl CodeLoader for Late {
    fn load(&self, path: PathBuf) -> LocalFuture<'_, Result<Arc<CompiledUnit>, CodeLoadError>> {
        Box::pin(async move {
            assert!(path.ends_with("late.php"));
            let unit = phera_compiler::compile(
                include_str!("positional/late.php"),
                path.to_str().unwrap(),
            )
            .unwrap();
            Ok(Arc::new(unit))
        })
    }
}

#[tokio::test(flavor = "current_thread")]
async fn namespace_guards_static_calls_and_unpacking_match_php() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/positional/main.php");
    let unit = phera_compiler::compile(include_str!("positional/main.php"), path).unwrap();
    let mut registry = Registry::new();
    phera_ext_core::Core.register(&mut registry);
    let mut vm = Vm::new(Arc::new(registry));
    vm.set_loader(Arc::new(Late));
    let status = vm.run(Arc::new(unit)).await;
    assert_eq!(status, 0, "{}", String::from_utf8_lossy(&vm.output));
    let expected = include_str!("positional/expected.txt");
    assert_eq!(String::from_utf8_lossy(&vm.output), expected);
    if let Some(php) = std::env::var_os("PHERA_PHP") {
        let oracle = Command::new(php).arg(path).output().unwrap();
        assert!(
            oracle.status.success(),
            "{}",
            String::from_utf8_lossy(&oracle.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&oracle.stdout), expected);
    }
}
