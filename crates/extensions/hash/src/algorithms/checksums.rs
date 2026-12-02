//! Checksums and simple non-cryptographic hashes. PHP has three CRC32s,
//! and only `crc32b` is the one its `crc32()` function computes:
//!
//! ```php
//! hash('crc32', 'abc');   // "73bb8c64"
//! hash('crc32b', 'abc');  // "352441c2", dechex(crc32('abc'))
//! ```
//!
//! Ported from php-src/ext/hash/hash_{crc32,adler32,fnv,joaat}.c; see LICENSE-PHP.

/// Adler-32's modulus, the largest prime below 2^16.
const ADLER_MODULUS: u32 = 65521;

pub fn adler32(data: &[u8]) -> [u8; 4] {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % ADLER_MODULUS;
        b = (b + a) % ADLER_MODULUS;
    }
    ((b << 16) | a).to_be_bytes()
}

/// Bob Jenkins's one-at-a-time hash.
pub fn joaat(data: &[u8]) -> [u8; 4] {
    let mut h = 0u32;
    for &byte in data {
        h = h.wrapping_add(u32::from(byte));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15).to_be_bytes()
}

const FNV32_OFFSET: u32 = 0x811c9dc5;
const FNV32_PRIME: u32 = 0x01000193;
const FNV64_OFFSET: u64 = 0xcbf29ce484222325;
const FNV64_PRIME: u64 = 0x100000001b3;

/// FNV-1: multiply, then mix in the byte.
pub fn fnv1_32(data: &[u8]) -> [u8; 4] {
    let h = data.iter().fold(FNV32_OFFSET, |h, &byte| {
        h.wrapping_mul(FNV32_PRIME) ^ u32::from(byte)
    });
    h.to_be_bytes()
}

/// FNV-1a: mix in the byte, then multiply.
pub fn fnv1a_32(data: &[u8]) -> [u8; 4] {
    let h = data.iter().fold(FNV32_OFFSET, |h, &byte| {
        (h ^ u32::from(byte)).wrapping_mul(FNV32_PRIME)
    });
    h.to_be_bytes()
}

pub fn fnv1_64(data: &[u8]) -> [u8; 8] {
    let h = data.iter().fold(FNV64_OFFSET, |h, &byte| {
        h.wrapping_mul(FNV64_PRIME) ^ u64::from(byte)
    });
    h.to_be_bytes()
}

pub fn fnv1a_64(data: &[u8]) -> [u8; 8] {
    let h = data.iter().fold(FNV64_OFFSET, |h, &byte| {
        (h ^ u64::from(byte)).wrapping_mul(FNV64_PRIME)
    });
    h.to_be_bytes()
}

/// PHP's `crc32`: the bzip2 CRC, most significant bit first. PHP writes the
/// result in little-endian order, unlike every other algorithm here.
pub fn crc32_bzip2(data: &[u8]) -> [u8; 4] {
    static TABLE: [u32; 256] = forward_table(0x04c11db7);
    let h = data.iter().fold(u32::MAX, |h, &byte| {
        (h << 8) ^ TABLE[usize::from((h >> 24) as u8 ^ byte)]
    });
    (!h).to_le_bytes()
}

/// PHP's `crc32b`, the CRC of zlib, PNG and Ethernet.
pub fn crc32b(data: &[u8]) -> [u8; 4] {
    static TABLES: [[u32; 256]; 8] = reflected_tables(0xedb88320);
    reflected_crc32(data, &TABLES)
}

/// PHP's `crc32c`, with Castagnoli's polynomial.
pub fn crc32c(data: &[u8]) -> [u8; 4] {
    static TABLES: [[u32; 256]; 8] = reflected_tables(0x82f63b78);
    reflected_crc32(data, &TABLES)
}

/// A CRC that takes the least significant bit first, eight bytes at a
/// time ("slicing by eight"): table `k` holds what a byte does to the CRC
/// when `k` more bytes follow it.
fn reflected_crc32(data: &[u8], tables: &[[u32; 256]; 8]) -> [u8; 4] {
    let entry = |table: usize, index: u32| tables[table][(index & 0xff) as usize];
    let mut h = u32::MAX;
    let (words, rest) = data.as_chunks::<8>();
    for word in words {
        let low = h ^ u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
        let high = u32::from_le_bytes([word[4], word[5], word[6], word[7]]);
        h = entry(7, low)
            ^ entry(6, low >> 8)
            ^ entry(5, low >> 16)
            ^ entry(4, low >> 24)
            ^ entry(3, high)
            ^ entry(2, high >> 8)
            ^ entry(1, high >> 16)
            ^ entry(0, high >> 24);
    }
    for &byte in rest {
        h = (h >> 8) ^ entry(0, h ^ u32::from(byte));
    }
    (!h).to_be_bytes()
}

/// The eight tables of a least-significant-bit-first CRC; `polynomial` is
/// written in that order too.
const fn reflected_tables(polynomial: u32) -> [[u32; 256]; 8] {
    let mut tables = [[0; 256]; 8];
    let mut byte = 0;
    while byte < 256 {
        let mut h = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            // Subtract the polynomial when the low bit is set, without a branch.
            h = (h >> 1) ^ (polynomial & 0u32.wrapping_sub(h & 1));
            bit += 1;
        }
        tables[0][byte] = h;
        byte += 1;
    }
    let mut table = 1;
    while table < 8 {
        let mut byte = 0;
        while byte < 256 {
            let previous = tables[table - 1][byte];
            tables[table][byte] = (previous >> 8) ^ tables[0][(previous & 0xff) as usize];
            byte += 1;
        }
        table += 1;
    }
    tables
}

/// The table of a most-significant-bit-first CRC.
const fn forward_table(polynomial: u32) -> [u32; 256] {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut h = (byte as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            h = (h << 1) ^ (polynomial & 0u32.wrapping_sub(h >> 31));
            bit += 1;
        }
        table[byte] = h;
        byte += 1;
    }
    table
}
