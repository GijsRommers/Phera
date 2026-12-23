//! Compiles PHP files as a sealed program and generates AOT 2.0 code for it.

use std::path::Path;

use phera_analyzer::sound::{AnalyzedWorld, BuildConfig, close_and_analyze, discover_initial};
use phera_aot::{ImageTarget, blake2b_128};
use phera_bytecode::facts::{BuildMode, SoundMask};
use phera_bytecode::word_op::WordUnit;
use phera_bytecode::{CompiledUnit, SymbolId};
use phera_compiler::lower_word_unit;
use phera_native_gen::aot2::{Aot2Config, Aot2Module, Aot2Program, Aot2Unit, Native, generate};
use phera_runtime::image::{compile_bytes_for_target, native_inventory};

/// The closed world of one PHP file.
pub struct Program {
    pub world: AnalyzedWorld,
    pub natives: Vec<Native>,
    inventory: Vec<String>,
}

/// The natives the tests' runtime offers, in the order of its table.
pub fn natives() -> Vec<Native> {
    let native = |name: &str, returns: SoundMask| Native {
        name: name.to_owned(),
        frameless: true,
        references: 0,
        returns,
        accepts: [SoundMask::UNKNOWN; 3],
    };
    let int_or_false = SoundMask(SoundMask::INT.0 | SoundMask::FALSE.0);
    vec![
        native("strlen", SoundMask::INT),
        native("count", SoundMask::INT),
        native("abs", SoundMask(SoundMask::INT.0 | SoundMask::FLOAT.0)),
        native("str_repeat", SoundMask::STRING),
        native("strtoupper", SoundMask::STRING),
        native("str_starts_with", SoundMask::BOOL),
        native("implode", SoundMask::STRING),
        // A call of `max()` that is written with two arguments.
        native("max\0two", SoundMask::NONE),
        Native {
            references: 0b100,
            frameless: false,
            ..native("preg_match", int_or_false)
        },
    ]
}

impl Program {
    pub fn new(source: &str) -> Self {
        let directory = tempfile::tempdir().expect("temporary directory");
        std::fs::write(directory.path().join("index.php"), source).expect("write script");
        // Only a strict build seals names and classes.
        Self::load(directory.path(), BuildMode::Strict)
    }

    pub fn load(root: &Path, mode: BuildMode) -> Self {
        let inventory = native_inventory(ImageTarget::Cli);
        let names = inventory.functions.iter().cloned().collect();
        let config = BuildConfig {
            project_root: root.to_path_buf(),
            mode,
            entries: vec!["index.php".into()],
            // `compile` hides where a file is, and so what it includes.
            include_globs: vec!["*/*.php".to_owned()],
            exclude_globs: Vec::new(),
            include_dev: false,
            allow: Vec::new(),
            native_functions: inventory.functions,
            native_classes: inventory.classes,
            native_supertypes: inventory.supertypes,
        };
        let world = discover_initial(&config).expect("discover");
        let compile = |_: &Path, bytes: &[u8]| {
            compile_bytes_for_target(bytes, "index.php", ImageTarget::Cli)
                .map_err(|error| error.message)
        };
        Self {
            world: close_and_analyze(&config, world, compile, blake2b_128).expect("analyze"),
            natives: natives(),
            inventory: names,
        }
    }

    pub fn unit(&self) -> &CompiledUnit {
        &self.world.units[0].unit
    }

    fn words(&self) -> WordUnit<'_> {
        let unit = self.unit();
        let symbols = |wanted: &dyn Fn(&str) -> bool| -> Vec<SymbolId> {
            (0..unit.symbols.len() as u32)
                .map(SymbolId)
                .filter(|id| {
                    let symbol = &unit.symbols[id.index()];
                    let name = symbol.fallback.as_ref().unwrap_or(&symbol.name);
                    wanted(&name.to_ascii_lowercase())
                })
                .collect()
        };
        let frameless = symbols(&|name| {
            self.natives
                .iter()
                .any(|native| native.frameless && native.name == name)
        });
        let builtins = symbols(&|name| self.inventory.iter().any(|native| native == name));
        lower_word_unit(unit, 0, &frameless, &builtins)
    }

    pub fn generate(&self, adjust: impl FnOnce(&mut Aot2Config)) -> Aot2Module {
        let words = self.words();
        let program = Aot2Program {
            units: vec![Aot2Unit {
                unit: self.unit(),
                words: &words,
                facts: &self.world.unit_facts[0],
            }],
            facts: &self.world.program_facts,
        };
        let mut config = Aot2Config {
            natives: self.natives.clone(),
            abi_path: "phera_native_gen::aot2::abi".to_owned(),
            everything: true,
            ..Aot2Config::default()
        };
        adjust(&mut config);
        generate(&program, &config)
    }
}
