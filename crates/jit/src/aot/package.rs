//! Linux package layout, in file order: running executable, PHB, region
//! index, position-independent text, fixed footer. Checksums diagnose
//! corruption. The trust boundary is executing the file itself.
use super::{
    Application, CURRENT, Entry, Inlining, Program, Stats, Text, body, compile, key, plan,
    scalar_leaves,
};
use phera_aot::{AotImage, ImageInput, blake2b_128};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::Arc;

const SELF: &str = "/proc/self/exe";
const MAGIC: &[u8; 8] = b"PHERA-AO";
const VERSION: u32 = 2;
const ARCH: u32 = if cfg!(target_arch = "x86_64") { 1 } else { 2 };
const FOOTER: usize = 56;
const ROW: usize = 24 + 2 * super::INPUTS;

fn footer(image: &[u8], index: &[u8], text: &[u8]) -> [u8; FOOTER] {
    let mut footer = [0; FOOTER];
    footer[..8].copy_from_slice(MAGIC);
    footer[8..12].copy_from_slice(&VERSION.to_le_bytes());
    footer[12..16].copy_from_slice(&ARCH.to_le_bytes());
    let mut checks = [0; 48];
    for (i, part) in [image, index, text].into_iter().enumerate() {
        let at = 16 + i * 8;
        footer[at..at + 8].copy_from_slice(&(part.len() as u64).to_le_bytes());
        checks[i * 16..i * 16 + 16].copy_from_slice(&blake2b_128(part));
    }
    footer[40..].copy_from_slice(&blake2b_128(&checks));
    footer
}

fn read_footer(file: &mut File) -> io::Result<Option<[u8; FOOTER]>> {
    file.seek(SeekFrom::End(-(FOOTER as i64)))?;
    let mut bytes = [0; FOOTER];
    file.read_exact(&mut bytes)?;
    Ok(bytes.starts_with(MAGIC).then_some(bytes))
}

/// Write a complete executable to a temporary file opened by the CLI.
pub fn write(
    dst: &mut File,
    input: &ImageInput,
    projection: &super::Projection,
    image: &[u8],
    order: impl Fn([u8; 16], u32) -> u64,
    explain: bool,
) -> Result<Stats, String> {
    let output = compile(
        &super::codegen::Cranelift::new()?,
        input,
        projection,
        order,
        explain,
    )?;
    let mut install = || -> io::Result<()> {
        let mut file = File::open(SELF)?;
        if read_footer(&mut file)?.is_some() {
            return Err(io::Error::other(
                "build packages with the original phera executable",
            ));
        }
        file.rewind()?;
        io::copy(&mut file, dst)?;
        dst.write_all(image)?;
        dst.write_all(&output.index)?;
        dst.write_all(&output.text)?;
        dst.write_all(&footer(image, &output.index, &output.text))?;
        Ok(())
    };
    install().map_err(|e| format!("writing native package: {e}"))?;
    Ok(output.stats)
}

fn lengths(bytes: &[u8; FOOTER], file_size: u64) -> Result<[usize; 3], String> {
    let mut len = [0usize; 3];
    let mut remaining = file_size
        .checked_sub(FOOTER as u64)
        .ok_or("short native package")?;
    for (n, raw) in len.iter_mut().zip(bytes[16..40].as_chunks::<8>().0) {
        let size = u64::from_le_bytes(*raw);
        remaining = remaining
            .checked_sub(size)
            .ok_or("invalid native package size")?;
        *n = size as usize;
    }
    if remaining == 0 || len[0] == 0 || len[1] % ROW != 0 || (len[1] == 0) != (len[2] == 0) {
        return Err("invalid native section lengths".into());
    }
    Ok(len)
}

/// Only the operating system's handle to the running executable is
/// authoritative. Neither argv[0], the working directory nor a .phb path
/// can supply executable code.
pub fn open_current(abi: impl FnOnce() -> [u8; 16]) -> Result<Option<Application>, String> {
    let mut file = match File::open(SELF) {
        Ok(f) => f,
        Err(_) => return Ok(None), // ordinary CLI on systems without procfs
    };
    let Some(header) = read_footer(&mut file).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let total = file.metadata().map_err(|e| e.to_string())?.len();
    let [phb, rows, code] = lengths(&header, total)?;
    let mut data = vec![0; phb + rows + code];
    file.seek(SeekFrom::Start(total - FOOTER as u64 - data.len() as u64))
        .and_then(|_| file.read_exact(&mut data))
        .map_err(|e| e.to_string())?;
    let (image, tail) = data.split_at(phb);
    let (index, text) = tail.split_at(rows);
    if footer(image, index, text) != header {
        return Err("native package version, architecture or checksum mismatch".into());
    }
    let image = AotImage::from_bytes(Arc::from(image), Some(abi())).map_err(|e| e.to_string())?;
    // The checks above also hold when the code stays unused.
    let (index, text) = match crate::asked_for() {
        Some(false) => Default::default(),
        _ => (index, text),
    };
    let entries = bind(&image, index, text.len())?;
    let trace = std::env::var_os("PHERA_AOT_TRACE").is_some();
    let text = if text.is_empty() {
        None
    } else {
        Some(Text::publish(text).map_err(|e| e.to_string())?)
    };
    let program = Arc::new(Program {
        text,
        entries,
        trace,
    });
    // Without an entry there is nothing to look for when a function is called.
    if !program.entries.is_empty() {
        CURRENT
            .set(Arc::downgrade(&program))
            .map_err(|_| "native application already installed")?;
    }
    Ok(Some(Application {
        image,
        _program: program,
    }))
}

fn bind(
    image: &AotImage,
    index: &[u8],
    length: usize,
) -> Result<super::HashMap<(usize, usize), Entry>, String> {
    let mut entries = super::HashMap::with_capacity(index.len() / ROW);
    let mut previous = None;
    let mut leaves = super::HashMap::new();
    // A native transition for a single literal load after class declarations
    // costs more than leaving it with the VM. Keep the emitted image identical
    // for the control and validate every row, including duplicate keys.
    let filter = image.mode() == phera_bytecode::facts::BuildMode::Strict
        && std::env::var_os("PHERA_AOT_DECLARATIONS").is_none();
    let mut skipped = Vec::new();
    for row in index.as_chunks::<ROW>().0 {
        let number = |at: usize| u32::from_le_bytes(row[at..at + 4].try_into().unwrap());
        let (id, ordinal, ip, offset) = (
            number(0),
            number(4) as usize,
            number(8) as usize,
            number(12) as usize,
        );
        if offset >= length || offset % 16 != 0 || previous.map_or(offset != 0, |p| p >= offset) {
            return Err("invalid native entry offset".into());
        }
        previous = Some(offset);
        let unit = image.load_unit(id).map_err(|e| e.to_string())?;
        let f = body(&unit, ordinal).ok_or("invalid native function ordinal")?;
        let targets = leaves.entry(id).or_insert_with(|| scalar_leaves(&unit));
        let method = super::specialize(image.files(), &unit, id, ordinal, |target| {
            image.load_unit(target).ok()
        });
        let target = if number(20) != 0 {
            let other = image.load_unit(number(16)).map_err(|e| e.to_string())?;
            Some((other, number(20) as usize))
        } else {
            None
        };
        let callee = target
            .as_ref()
            .map(|(u, n)| body(u, *n).ok_or("invalid forwarding target"))
            .transpose()?;
        let rewritten = callee.and_then(|t| super::strict::inline(f, t));
        let plan = plan(&unit, f, ip, targets, method.as_ref(), rewritten.as_ref())
            .map_err(|(_, reason)| format!("invalid native plan: {reason}"))?;
        let slots = std::array::from_fn(|i| u16::from_le_bytes([row[24 + 2 * i], row[25 + 2 * i]]));
        let method_guard = method
            .as_ref()
            .filter(|m| plan.layout.method.is_some_and(|(id, _)| id == m.site))
            .map(|m| m.target.clone());
        let code = f.instructions.clone();
        let entry = Entry {
            _code: code,
            offset,
            layout: plan.layout,
            slots,
            target: callee.map(|f| f.instructions.clone()).or(method_guard),
            inlining: match rewritten.as_ref().zip(target.as_ref()) {
                Some((code, (callee, n)))
                    if super::guarded::checked_ints(&unit, f, code, callee, *n) =>
                {
                    Inlining::ProvenInts
                }
                Some(_) => Inlining::CheckSignature,
                None => Inlining::None,
            },
        };
        let key = key(&f.instructions, ip);
        if entries.insert(key, entry).is_some() {
            return Err("duplicate native entry".into());
        }
        if filter && ordinal == 0 && ip != 0 && super::literal_return(f, ip).is_some() {
            skipped.push(key);
        }
    }
    for key in skipped {
        entries.remove(&key);
    }
    Ok(entries)
}
