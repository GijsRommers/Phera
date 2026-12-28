use std::io::{self, Write};
use std::path::{Path, PathBuf};

use phera_vm::hot_profile::HotProfileSink;

#[derive(Default)]
pub(crate) struct HotOptions {
    path: Option<PathBuf>,
    coverage: Option<u8>,
}

impl HotOptions {
    pub(crate) fn parse(
        &mut self,
        flag: &str,
        arguments: &mut impl Iterator<Item = String>,
    ) -> Result<(), String> {
        match flag {
            "--record-hot" => {
                let path = arguments
                    .next()
                    .filter(|value| !value.is_empty() && !value.starts_with("--"))
                    .ok_or("--record-hot needs an output path.")?;
                self.path = Some(path.into());
            }
            "--hot-coverage" => {
                let coverage = arguments
                    .next()
                    .and_then(|value| value.parse().ok())
                    .filter(|coverage| (1..=100).contains(coverage))
                    .ok_or("--hot-coverage needs a whole percentage from 1 to 100.")?;
                self.coverage = Some(coverage);
            }
            _ => unreachable!("not a hot profile flag"),
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Option<HotOutput>, String> {
        match self.path {
            Some(path) => Ok(Some(HotOutput {
                path,
                coverage: self.coverage.unwrap_or(100),
                sink: HotProfileSink::default(),
            })),
            None if self.coverage.is_some() => Err("--hot-coverage requires --record-hot.".into()),
            None => Ok(None),
        }
    }

    pub(crate) fn is_set(&self) -> bool {
        self.path.is_some() || self.coverage.is_some()
    }
}

pub(crate) struct HotOutput {
    path: PathBuf,
    coverage: u8,
    pub(crate) sink: HotProfileSink,
}

impl HotOutput {
    pub(crate) fn write(self) -> Result<(), String> {
        let path = self.path.display();
        let write = || -> io::Result<()> {
            let (total_calls, functions) = self.sink.take().into_coverage(self.coverage);
            let functions: Vec<_> = functions
                .into_iter()
                .map(|entry| {
                    let mut row = serde_json::json!({
                        "source_hash": base16ct::lower::encode_string(&entry.source_hash),
                        "ordinal": entry.ordinal,
                        "calls": entry.work.calls,
                        "steps": entry.work.steps,
                        "name": entry.name,
                        "unit": entry.unit,
                    });
                    if !entry.classes.is_empty() {
                        row["classes"] = serde_json::json!(entry.classes);
                    }
                    row
                })
                .collect();
            let parent = self
                .path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            let mut output = tempfile::NamedTempFile::new_in(parent)?;
            serde_json::to_writer(
                &mut output,
                &serde_json::json!({ "total_calls": total_calls, "functions": functions }),
            )?;
            output.write_all(b"\n")?;
            output.persist(&self.path)?;
            Ok(())
        };
        write().map_err(|error| format!("Cannot write hot profile {path}: {error}"))
    }
}

#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
type CallCounts = std::collections::BTreeMap<([u8; 16], u32), u64>;

#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(crate) fn read_order(path: &Path) -> Result<CallCounts, String> {
    let parse = || -> Result<_, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let json: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        let entries = json
            .get("functions")
            .unwrap_or(&json)
            .as_array()
            .ok_or("expected an array of functions")?;
        let mut counts = std::collections::BTreeMap::new();
        for row in entries {
            let hash = row["source_hash"].as_str().ok_or("missing source_hash")?;
            let mut key = [0; 16];
            if hash.len() != 32 || base16ct::lower::decode(hash, &mut key).is_err() {
                return Err("invalid source_hash".into());
            }
            let ordinal = row["ordinal"]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or("invalid ordinal")?;
            let calls = row["calls"].as_u64().ok_or("invalid calls")?;
            counts.insert((key, ordinal), calls);
        }
        Ok(counts)
    };
    parse().map_err(|e| format!("Cannot read hot profile {}: {e}", path.display()))
}
