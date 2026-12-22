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
