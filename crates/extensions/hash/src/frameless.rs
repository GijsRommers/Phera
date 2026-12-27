//! Prepared byte arguments. Output borrows caller scratch. Unsupported HMAC
//! algorithms fall back before signing. Options with diagnostics stay in the adapter.
use crate::{
    algorithms::Algorithm,
    options::{self, Options},
};
use digest::Digest;
use phera_extension_api::NativeError;
use subtle::ConstantTimeEq;

/// Shared byte IDs follow standard (0–49), date (50–59), SPL (60–65),
/// reflection (66–79), ctype (80–90) and hash (91–93).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FramelessId {
    /// [hash] with default options
    Hash = 91,
    /// [hash_hmac] for MD5, SHA-1, SHA-256 and SHA-512
    HashHmac,
    /// [hash_equals] after strict string checks
    HashEquals,
}

pub type Buffer = [u8; 128];

pub fn hash<'a>(
    name: &[u8],
    data: &[u8],
    binary: bool,
    out: &'a mut Buffer,
) -> Result<&'a [u8], NativeError> {
    let algorithm = options::algorithm(name, "hash")?;
    let digest = algorithm.digest_once(&Options::default(), data);
    Ok(encode(digest.as_ref(), binary, out))
}

pub fn hash_equals(known: &[u8], supplied: &[u8]) -> bool {
    known.ct_eq(supplied).into()
}

pub fn hash_hmac<'a>(
    name: &[u8],
    data: &[u8],
    key: &[u8],
    binary: bool,
    out: &'a mut Buffer,
) -> Result<Option<&'a [u8]>, NativeError> {
    let algorithm = options::cryptographic_algorithm(name, "hash_hmac")?;
    Ok(sign(algorithm, data, key, binary, out))
}

pub(crate) fn sign<'a>(
    algorithm: Algorithm,
    data: &[u8],
    key: &[u8],
    binary: bool,
    out: &'a mut Buffer,
) -> Option<&'a [u8]> {
    Some(match algorithm {
        Algorithm::Md5 => hmac::<md5::Md5, 64>(data, key, binary, out),
        Algorithm::Sha1 => hmac::<sha1::Sha1, 64>(data, key, binary, out),
        Algorithm::Sha256 => hmac::<sha2::Sha256, 64>(data, key, binary, out),
        Algorithm::Sha512 => hmac::<sha2::Sha512, 128>(data, key, binary, out),
        _ => return None,
    })
}

// RFC 2104. Reuse the inner block for the outer pass and feed data directly.
fn hmac<'a, D: Digest, const N: usize>(
    data: &[u8],
    key: &[u8],
    binary: bool,
    out: &'a mut Buffer,
) -> &'a [u8] {
    let hashed;
    let key = if key.len() > N {
        hashed = D::digest(key);
        &hashed[..]
    } else {
        key
    };
    let mut pad = [0x36; N];
    for (byte, k) in pad.iter_mut().zip(key) {
        *byte ^= k;
    }
    let inner = D::new()
        .chain_update(&pad[..])
        .chain_update(data)
        .finalize();
    for byte in &mut pad {
        *byte ^= 0x36 ^ 0x5c;
    }
    let digest = D::new()
        .chain_update(&pad[..])
        .chain_update(inner)
        .finalize();
    encode(&digest, binary, out)
}

pub(crate) fn encode<'a>(bytes: &[u8], binary: bool, out: &'a mut Buffer) -> &'a [u8] {
    if binary {
        out[..bytes.len()].copy_from_slice(bytes);
        &out[..bytes.len()]
    } else {
        let text = &mut out[..2 * bytes.len()];
        hex_into(bytes, text);
        text
    }
}

pub(crate) fn hex_into(bytes: &[u8], text: &mut [u8]) {
    // Arithmetic on the two nibbles lets LLVM encode several bytes at once.
    for (pair, &byte) in text.as_chunks_mut::<2>().0.iter_mut().zip(bytes) {
        let digit = |n: u8| b'0' + n + u8::from(n > 9) * (b'a' - b'0' - 10);
        *pair = [digit(byte >> 4), digit(byte & 15)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lowercase_hex_for_every_byte() {
        let input: Vec<_> = (0u8..=255).collect();
        let mut output = [0; 512];
        hex_into(&input, &mut output);
        for (&byte, pair) in input.iter().zip(output.as_chunks::<2>().0) {
            assert_eq!(pair, format!("{byte:02x}").as_bytes());
        }
    }

    #[test]
    fn long_key_binary_data_and_fallback() {
        let mut out = [0; 128];
        let key = [b'k'; 150];
        let mac = hash_hmac(b"SHA256", b"a\0b", &key, false, &mut out)
            .unwrap()
            .unwrap();
        assert!(hash_equals(
            mac,
            b"5221b0b970d2bb549c4d499b3be65b9852e4ea75c40abc5d79feb14e7fa0fbc9"
        ));
        assert!(!hash_equals(mac, &mac[..63]));
        assert!(
            hash_hmac(b"sha3-256", b"", b"", true, &mut out)
                .unwrap()
                .is_none()
        );
        assert!(hash_hmac(b"xxh3", b"", b"", true, &mut out).is_err());
        assert_eq!(
            hash(b"crc32b", b"abc", true, &mut out).unwrap(),
            &[0x35, 0x24, 0x41, 0xc2]
        );
    }
}
