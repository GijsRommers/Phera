//! Reads back what the compiler made of generated code: symbol sizes for the
//! budget's next run, and the proof that no body drops a value.

use std::collections::BTreeMap;

/// One symbol of an object file or executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    /// As `nm` prints it, mangled or not.
    pub name: String,
    pub bytes: u32,
}

/// The code symbols in the output of `nm -n` (a symbol ends where the next
/// one begins) or `nm -S` (sizes in a column of their own).
pub fn code_symbols(nm: &str) -> Vec<Symbol> {
    let mut rows: Vec<(u64, Option<u64>, bool, &str)> = nm
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let address = u64::from_str_radix(words.next()?, 16).ok()?;
            let word = words.next()?;
            let (size, kind) = if word.len() > 1 {
                (u64::from_str_radix(word, 16).ok(), words.next()?)
            } else {
                (None, word)
            };
            let code = matches!(kind, "t" | "T" | "w" | "W");
            Some((address, size, code, words.next()?))
        })
        .collect();
    rows.sort_by_key(|row| row.0);
    let mut symbols = Vec::new();
    for (index, &(address, size, code, name)) in rows.iter().enumerate() {
        // Labels inside a function and Mach-O section markers are not code
        // of their own.
        let skip = |name: &str| name.starts_with('L') || name.starts_with("ltmp");
        if !code || skip(name) {
            continue;
        }
        let end = rows[index + 1..]
            .iter()
            .find(|row| row.0 > address && !skip(row.3))
            .map(|row| row.0);
        let bytes = size.or_else(|| end.map(|end| end - address)).unwrap_or(0);
        symbols.push(Symbol {
            name: name.to_owned(),
            bytes: bytes as u32,
        });
    }
    symbols
}

/// The unit and function a compiled body's symbol belongs to.
pub fn body_of(symbol: &str) -> Option<(u32, u32)> {
    let start = symbol.find("aot2_u")?;
    // A mangled name has its length in front, two digits for a body. What
    // follows the name may begin with a digit as well.
    let length = start
        .checked_sub(2)
        .and_then(|digits| symbol.get(digits..start)?.parse().ok());
    let name = &symbol[start..];
    let name = length.and_then(|length| name.get(..length)).unwrap_or(name);
    let (unit, rest) = name.strip_prefix("aot2_u")?.split_once("_f")?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    Some((unit.parse().ok()?, rest[..end].parse().ok()?))
}

/// What each function's code takes, its two entries together.
pub fn body_sizes(symbols: &[Symbol]) -> BTreeMap<(u32, u32), u32> {
    let mut sizes = BTreeMap::new();
    for symbol in symbols {
        if let Some(body) = body_of(&symbol.name) {
            *sizes.entry(body).or_default() += symbol.bytes;
        }
    }
    sizes
}

/// The size of the shared helper `name`, whichever way symbols are mangled:
/// both of Rust's schemes write an identifier as its length and its text.
pub fn helper_size(symbols: &[Symbol], name: &str) -> Option<u32> {
    let mangled = format!("{}{name}", name.len());
    let is_helper = |symbol: &&Symbol| {
        symbol.name == name
            || symbol
                .name
                .match_indices(&mangled)
                // Not the end of a longer number.
                .any(|(at, _)| !symbol.name[..at].ends_with(|c: char| c.is_ascii_digit()))
    };
    let found: Vec<u32> = symbols
        .iter()
        .filter(is_helper)
        .map(|symbol| symbol.bytes)
        .collect();
    (!found.is_empty()).then(|| found.iter().sum())
}

/// Calls of compiler-generated destructors in assembly text.
pub fn drop_calls(assembly: &str) -> usize {
    assembly
        .lines()
        .map(str::trim_start)
        .filter(|line| {
            ["bl", "b", "call", "callq", "jmp"]
                .iter()
                .any(|op| line.split_whitespace().next() == Some(op))
        })
        .filter(|line| line.contains("drop_in_place") || line.contains("drop_glue"))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_come_from_addresses_or_from_their_column() {
        let sorted = "0000000000000000 T __ZN1a10aot2_u0_f317h0E\n\
                      0000000000000000 t ltmp0\n\
                      0000000000000040 t LBB0_1\n\
                      0000000000000100 T __ZN1a13aot2_u0_f3_a117h0E\n\
                      0000000000000180 T __ZN3abi5leave17h1E\n\
                      0000000000000200 s _table\n\
                      \u{20}                U _memcpy\n";
        let symbols = code_symbols(sorted);
        assert_eq!(body_sizes(&symbols), BTreeMap::from([((0, 3), 0x180)]));
        assert_eq!(helper_size(&symbols, "leave"), Some(0x80));
        assert_eq!(helper_size(&symbols, "eave"), None);

        let sized = "0000000000001000 0000000000000030 T leave\n";
        assert_eq!(helper_size(&code_symbols(sized), "leave"), Some(0x30));
    }

    #[test]
    fn bodies_are_found_whichever_way_names_are_mangled() {
        for symbol in [
            "__ZN4aot210aot2_u0_f317h0123456789abcdefE",
            "__RINvNtCs1_4main4aot210aot2_u0_f3NtB2_2VmEB2_",
            "__RINvNtCs1_4main4aot213aot2_u0_f3_a1NtB2_2VmEB2_",
            "main::aot2::aot2_u0_f3",
            "aot2_u0_f3_a1",
        ] {
            assert_eq!(body_of(symbol), Some((0, 3)), "{symbol}");
        }
        assert_eq!(body_of("__ZN3abi5leave17h0E"), None);
    }

    #[test]
    fn only_calls_of_drop_glue_count() {
        let assembly = "\tbl\t__ZN4core3ptr18drop_in_place17hE\n\
                        __ZN4core3ptr18drop_in_place17hE:\n\
                        \tbl\t_leave\n";
        assert_eq!(drop_calls(assembly), 1);
    }
}
