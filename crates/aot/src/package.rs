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
// The package carries an independent copy of the exact builder's ABI
// next to its size. The CLI and web registries are compiled into the
// executable copied by the builder. Keep their host-dependent inputs too.
static MARKER: [AtomicU64; 4] = [
    AtomicU64::new(CLI),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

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
    let address = std::ptr::from_ref(&MARKER).addr() as u64;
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
pub fn stamp(file: &File, abi: [u8; 16], platform: u64) -> io::Result<()> {
    let size = file.metadata()?.len();
    check_footer(file, size)?;
    let offset = marker_offset()?;
    let mut marker = [0; 32];
    file.read_exact_at(&mut marker, offset)?;
    if marker[..8] != CLI.to_ne_bytes() || marker[8..] != [0; 24] {
        return Err(io::Error::other("unexpected native package marker"));
    }
    marker[..8].copy_from_slice(&size.to_ne_bytes());
    marker[8..16].copy_from_slice(&platform.to_ne_bytes());
    marker[16..].copy_from_slice(&abi);
    file.write_all_at(&marker, offset)
}

/// Only the embedded image can use this shortcut. On another host where
/// extension constants differ the caller must fingerprint the live registries.
pub fn embedded_abi(platform: u64) -> Option<[u8; 16]> {
    read_abi(std::hint::black_box(&MARKER), platform)
}

fn read_abi(marker: &[AtomicU64; 4], platform: u64) -> Option<[u8; 16]> {
    if marker[0].load(Ordering::Relaxed) == CLI || marker[1].load(Ordering::Relaxed) != platform {
        return None;
    }
    let mut abi = [0; 16];
    abi[..8].copy_from_slice(&marker[2].load(Ordering::Relaxed).to_ne_bytes());
    abi[8..].copy_from_slice(&marker[3].load(Ordering::Relaxed).to_ne_bytes());
    Some(abi)
}

/// Check a packaged runtime before CLI argument handling can select a source
/// file. The ordinary CLI does no I/O here and still works without procfs.
pub fn check_current() -> io::Result<()> {
    let expected = std::hint::black_box(&MARKER)[0].load(Ordering::Relaxed);
    if expected == CLI {
        return Ok(());
    }
    let file = File::open("/proc/self/exe")?;
    if file.metadata()?.len() != expected {
        return Err(io::Error::other("native package size mismatch"));
    }
    check_footer(&file, expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_stamped_executable_supplies_the_abi() {
        let file = tempfile::tempfile().unwrap();
        let offset = marker_offset().unwrap();
        let end = offset + 32;
        file.set_len(end + FOOTER_LEN).unwrap();
        file.write_all_at(MAGIC, end).unwrap();
        file.write_all_at(&CLI.to_ne_bytes(), offset).unwrap();
        let abi = *b"0123456789abcdef";
        assert_eq!(embedded_abi(0), None);
        stamp(&file, abi, 42).unwrap();
        let mut bytes = [0; 32];
        file.read_exact_at(&mut bytes, offset).unwrap();
        let marker = std::array::from_fn(|i| {
            AtomicU64::new(u64::from_ne_bytes(
                bytes[i * 8..i * 8 + 8].try_into().unwrap(),
            ))
        });
        assert_eq!(marker[0].load(Ordering::Relaxed), end + FOOTER_LEN);
        assert_eq!(read_abi(&marker, 42), Some(abi));
        assert_eq!(read_abi(&marker, 43), None);
        assert!(stamp(&file, abi, 42).is_err());
    }
}
