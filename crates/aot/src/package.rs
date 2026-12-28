//! Distinguish the CLI from a native package even if the whole trailer is
//! lost. The loader checks the PHB, index and machine code once it recognizes
//! the footer. This independent marker protects that initial recognition.
#![forbid(unsafe_code)]

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicU64, Ordering};

// The nonzero initializer puts the marker in file-backed data. Use a single
// addressable object and read its actual contents even in optimized builds.
// Only the builder changes it, in the *copy* of this executable on disk.
const CLI: u64 = u64::from_ne_bytes(*b"PHERAcli");
static PACKAGE_SIZE: AtomicU64 = AtomicU64::new(CLI);

// v1 package layout, shared with the native loader's footer probe.
const FOOTER_LEN: u64 = 56;
const MAGIC: &[u8; 8] = b"PHERA-AO";

fn check_footer(file: &File, size: u64) -> io::Result<()> {
    let offset = size
        .checked_sub(FOOTER_LEN)
        .ok_or_else(|| io::Error::other("missing footer"))?;
    let mut tag = [0; 8];
    file.read_exact_at(&mut tag, offset)?;
    if &tag != MAGIC {
        return Err(io::Error::other("missing native footer"));
    }
    Ok(())
}

/// Map the marker's address to its file offset in the running CLI. This
/// works for stripped PIE executables without depending on ELF symbols,
/// fixed addresses or a search for a byte pattern elsewhere in the file.
fn marker_offset() -> io::Result<u64> {
    let address = std::ptr::from_ref(&PACKAGE_SIZE).addr() as u64;
    let maps = fs::read("/proc/self/maps")?;
    // Pathnames may be non-UTF-8. Only the leading ASCII fields matter.
    for line in String::from_utf8_lossy(&maps).lines() {
        let mut fields = line.split_ascii_whitespace();
        let Some((lo, hi)) = fields.next().and_then(|range| range.split_once('-')) else {
            continue;
        };
        let parse = |s| u64::from_str_radix(s, 16).map_err(io::Error::other);
        let start = parse(lo)?;
        if (start..parse(hi)?).contains(&address) {
            let offset = fields
                .nth(1)
                .ok_or_else(|| io::Error::other("missing executable mapping offset"))?;
            return Ok(parse(offset)? + (address - start));
        }
    }
    Err(io::Error::other("cannot locate the native package marker"))
}

/// Stamp the complete temporary executable before its atomic installation.
pub fn stamp(file: &File) -> io::Result<()> {
    let size = file.metadata()?.len();
    check_footer(file, size)?;
    let offset = marker_offset()?;
    let mut original = [0; 8];
    file.read_exact_at(&mut original, offset)?;
    if original != CLI.to_ne_bytes() {
        return Err(io::Error::other("unexpected native package marker"));
    }
    file.write_all_at(&size.to_ne_bytes(), offset)
}

/// Check a packaged runtime before CLI argument handling can select a source
/// file. The ordinary CLI does no I/O here and still works without procfs.
pub fn check_current() -> io::Result<()> {
    let expected = std::hint::black_box(&PACKAGE_SIZE).load(Ordering::Relaxed);
    if expected == CLI {
        return Ok(());
    }
    let file = File::open("/proc/self/exe")?;
    if file.metadata()?.len() != expected {
        return Err(io::Error::other("native package size mismatch"));
    }
    check_footer(&file, expected)
}
