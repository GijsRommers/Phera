//! The character sets that PHP knows, as `charset=utf8mb4` names them.
//! The number goes to the server with the login, so that no `SET NAMES` has
//! to follow it.

struct Charset {
    name: &'static str,
    /// The first and the last number of each range of its other collations.
    others: &'static [(u16, u16)],
    collation: &'static str,
    number: u16,
}

const fn charset(
    name: &'static str,
    collation: &'static str,
    number: u16,
    others: &'static [(u16, u16)],
) -> Charset {
    Charset {
        name,
        others,
        collation,
        number,
    }
}

static CHARSETS: &[Charset] = &[
    charset("big5", "big5_chinese_ci", 1, &[(84, 84)]),
    charset("dec8", "dec8_swedish_ci", 3, &[(69, 69)]),
    charset("cp850", "cp850_general_ci", 4, &[(80, 80)]),
    charset("hp8", "hp8_english_ci", 6, &[(72, 72)]),
    charset("koi8r", "koi8r_general_ci", 7, &[(74, 74)]),
    charset(
        "latin1",
        "latin1_swedish_ci",
        8,
        &[(5, 5), (15, 15), (31, 31), (47, 49), (94, 94)],
    ),
    charset(
        "latin2",
        "latin2_general_ci",
        9,
        &[(2, 2), (21, 21), (27, 27), (77, 77)],
    ),
    charset("swe7", "swe7_swedish_ci", 10, &[(82, 82)]),
    charset("ascii", "ascii_general_ci", 11, &[(65, 65)]),
    charset("ujis", "ujis_japanese_ci", 12, &[(91, 91)]),
    charset("sjis", "sjis_japanese_ci", 13, &[(88, 88)]),
    charset("hebrew", "hebrew_general_ci", 16, &[(71, 71)]),
    charset("filename", "filename", 17, &[]),
    charset("tis620", "tis620_thai_ci", 18, &[(89, 89)]),
    charset("euckr", "euckr_korean_ci", 19, &[(85, 85)]),
    charset("koi8u", "koi8u_general_ci", 22, &[(75, 75)]),
    charset("gb2312", "gb2312_chinese_ci", 24, &[(86, 86)]),
    charset("greek", "greek_general_ci", 25, &[(70, 70)]),
    charset(
        "cp1250",
        "cp1250_general_ci",
        26,
        &[(34, 34), (44, 44), (66, 66), (99, 99)],
    ),
    charset("gbk", "gbk_chinese_ci", 28, &[(87, 87)]),
    charset("latin5", "latin5_turkish_ci", 30, &[(78, 78)]),
    charset("armscii8", "armscii8_general_ci", 32, &[(64, 64)]),
    charset(
        "utf8",
        "utf8_general_ci",
        33,
        &[(83, 83), (192, 215), (254, 254)],
    ),
    charset("ucs2", "ucs2_general_ci", 35, &[(90, 90), (128, 151)]),
    charset("cp866", "cp866_general_ci", 36, &[(68, 68)]),
    charset("keybcs2", "keybcs2_general_ci", 37, &[(73, 73)]),
    charset("macce", "macce_general_ci", 38, &[(43, 43)]),
    charset("macroman", "macroman_general_ci", 39, &[(53, 53)]),
    charset("cp852", "cp852_general_ci", 40, &[(81, 81)]),
    charset(
        "latin7",
        "latin7_general_ci",
        41,
        &[(20, 20), (42, 42), (79, 79)],
    ),
    charset("cp1256", "cp1256_general_ci", 57, &[(67, 67)]),
    charset("cp1257", "cp1257_general_ci", 59, &[(29, 29), (58, 58)]),
    charset("binary", "binary", 63, &[]),
    charset("eucjpms", "eucjpms_japanese_ci", 97, &[(98, 98)]),
    charset(
        "utf8mb4",
        "utf8mb4_general_ci",
        45,
        &[(46, 46), (224, 247), (255, 300), (303, 303)],
    ),
    charset(
        "cp1251",
        "cp1251_general_ci",
        51,
        &[(14, 14), (23, 23), (50, 50), (52, 52)],
    ),
    charset("utf16", "utf16_general_ci", 54, &[(55, 55)]),
    charset("utf16le", "utf16le_general_ci", 56, &[(62, 62)]),
    charset("geostd8", "geostd8_general_ci", 92, &[(93, 93)]),
    charset("cp932", "cp932_japanese_ci", 95, &[(96, 96)]),
    charset("gb18030", "gb18030_chinese_ci", 248, &[(249, 249)]),
];

impl Charset {
    fn has(&self, number: u16) -> bool {
        let mut others = self.others.iter();
        self.number == number || others.any(|&(first, last)| (first..=last).contains(&number))
    }
}

fn find(name: &str) -> Option<&'static Charset> {
    CHARSETS
        .iter()
        .find(|charset| charset.name.eq_ignore_ascii_case(name))
}

/// What the login carries for `charset=utf8mb4`.
pub(super) fn number(name: &str) -> Option<u16> {
    find(name).map(|charset| charset.number)
}

/// The character set of a collation, such as the one in the greeting.
pub(super) fn name(number: u16) -> Option<&'static str> {
    let mut charsets = CHARSETS.iter();
    charsets
        .find(|charset| charset.has(number))
        .map(|charset| charset.name)
}

/// SQL that gives a session what a login with this character set gives it.
pub(super) fn set_names(name: &str) -> Option<String> {
    let Charset {
        name, collation, ..
    } = find(name)?;
    Some(format!("SET NAMES {name} COLLATE {collation}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_belongs_to_one_character_set() {
        for number in 0..=2_000 {
            let having = CHARSETS.iter().filter(|charset| charset.has(number));
            assert!(having.count() <= 1, "{number}");
        }
        assert_eq!(name(255), Some("utf8mb4"));
        assert_eq!(name(8), Some("latin1"));
        assert_eq!(name(0), None);
        assert_eq!(number("UTF8MB4"), Some(45));
        assert_eq!(number("utf8mb3"), None);
        assert_eq!(number(""), None);
    }
}
