//! The character sets that PHP knows, as `charset=utf8mb4` names them.
//! The number goes to the server with the login, so that no `SET NAMES` has
//! to follow it.

/// A character set and its collations with a number below 256: the server
/// greets with one byte.
struct CharacterSet {
    name: &'static str,
    number: u8,
    /// All collations here are without the name of the set in front.
    collation: &'static str,
    /// Of the shortest and the longest character.
    bytes: (u8, u8),
    /// Only the default collation, `_bin` and all of `utf32` have it in PHP.
    comment: &'static str,
    others: &'static [(u8, &'static str)],
    /// The number of the first of [`LANGUAGES`].
    languages: Option<u8>,
}

/// The Unicode sets have these collations, with numbers in this order.
const LANGUAGES: [&str; 24] = [
    "unicode_ci",
    "icelandic_ci",
    "latvian_ci",
    "romanian_ci",
    "slovenian_ci",
    "polish_ci",
    "estonian_ci",
    "spanish_ci",
    "swedish_ci",
    "turkish_ci",
    "czech_ci",
    "danish_ci",
    "lithuanian_ci",
    "slovak_ci",
    "spanish2_ci",
    "roman_ci",
    "persian_ci",
    "esperanto_ci",
    "hungarian_ci",
    "sinhala_ci",
    "german2_ci",
    "croatian_ci",
    "unicode_520_ci",
    "vietnamese_ci",
];

const fn set(
    name: &'static str,
    number: u8,
    collation: &'static str,
    bytes: (u8, u8),
    comment: &'static str,
    others: &'static [(u8, &'static str)],
    languages: Option<u8>,
) -> CharacterSet {
    CharacterSet {
        name,
        number,
        collation,
        bytes,
        comment,
        others,
        languages,
    }
}

const UTF8MB4: CharacterSet = set(
    "utf8mb4",
    45,
    "general_ci",
    (1, 4),
    "UTF-8 Unicode",
    &[(46, "bin"), (255, "0900_ai_ci")],
    Some(224),
);

static CHARSETS: &[CharacterSet] = &[
    set("big5", 1, "chinese_ci", (1, 2), "", &[(84, "bin")], None),
    set("dec8", 3, "swedish_ci", (1, 1), "", &[(69, "bin")], None),
    set("cp850", 4, "general_ci", (1, 1), "", &[(80, "bin")], None),
    set("hp8", 6, "english_ci", (1, 1), "", &[(72, "bin")], None),
    set("koi8r", 7, "general_ci", (1, 1), "", &[(74, "bin")], None),
    set(
        "latin1",
        8,
        "swedish_ci",
        (1, 1),
        "",
        &[
            (5, "german1_ci"),
            (15, "danish_ci"),
            (31, "german2_ci"),
            (47, "bin"),
            (48, "general_ci"),
            (49, "general_cs"),
            (94, "spanish_ci"),
        ],
        None,
    ),
    set(
        "latin2",
        9,
        "general_ci",
        (1, 1),
        "",
        &[
            (2, "czech_cs"),
            (21, "hungarian_ci"),
            (27, "croatian_ci"),
            (77, "bin"),
        ],
        None,
    ),
    set("swe7", 10, "swedish_ci", (1, 1), "", &[(82, "bin")], None),
    set("ascii", 11, "general_ci", (1, 1), "", &[(65, "bin")], None),
    set("ujis", 12, "japanese_ci", (1, 3), "", &[(91, "bin")], None),
    set("sjis", 13, "japanese_ci", (1, 2), "", &[(88, "bin")], None),
    set("hebrew", 16, "general_ci", (1, 1), "", &[(71, "bin")], None),
    set("filename", 17, "", (1, 5), "", &[], None),
    set("tis620", 18, "thai_ci", (1, 1), "", &[(89, "bin")], None),
    set("euckr", 19, "korean_ci", (1, 2), "", &[(85, "bin")], None),
    set("koi8u", 22, "general_ci", (1, 1), "", &[(75, "bin")], None),
    set("gb2312", 24, "chinese_ci", (1, 2), "", &[(86, "bin")], None),
    set("greek", 25, "general_ci", (1, 1), "", &[(70, "bin")], None),
    set(
        "cp1250",
        26,
        "general_ci",
        (1, 1),
        "",
        &[
            (34, "czech_cs"),
            (44, "croatian_ci"),
            (66, "bin"),
            (99, "polish_ci"),
        ],
        None,
    ),
    set("gbk", 28, "chinese_ci", (1, 2), "", &[(87, "bin")], None),
    set("latin5", 30, "turkish_ci", (1, 1), "", &[(78, "bin")], None),
    set(
        "armscii8",
        32,
        "general_ci",
        (1, 1),
        "",
        &[(64, "bin")],
        None,
    ),
    set(
        "utf8",
        33,
        "general_ci",
        (1, 3),
        "UTF-8 Unicode",
        &[(83, "bin"), (254, "general_cs")],
        Some(192),
    ),
    set(
        "ucs2",
        35,
        "general_ci",
        (2, 2),
        "UCS-2 Unicode",
        &[(90, "bin")],
        Some(128),
    ),
    set("cp866", 36, "general_ci", (1, 1), "", &[(68, "bin")], None),
    set(
        "keybcs2",
        37,
        "general_ci",
        (1, 1),
        "",
        &[(73, "bin")],
        None,
    ),
    set("macce", 38, "general_ci", (1, 1), "", &[(43, "bin")], None),
    set(
        "macroman",
        39,
        "general_ci",
        (1, 1),
        "",
        &[(53, "bin")],
        None,
    ),
    set("cp852", 40, "general_ci", (1, 1), "", &[(81, "bin")], None),
    set(
        "latin7",
        41,
        "general_ci",
        (1, 1),
        "",
        &[(20, "estonian_cs"), (42, "general_cs"), (79, "bin")],
        None,
    ),
    set("cp1256", 57, "general_ci", (1, 1), "", &[(67, "bin")], None),
    set(
        "cp1257",
        59,
        "general_ci",
        (1, 1),
        "",
        &[(29, "lithuanian_ci"), (58, "bin")],
        None,
    ),
    set("binary", 63, "", (1, 1), "", &[], None),
    set(
        "eucjpms",
        97,
        "japanese_ci",
        (1, 3),
        "",
        &[(98, "bin")],
        None,
    ),
    UTF8MB4,
    set(
        "cp1251",
        51,
        "general_ci",
        (1, 1),
        "",
        &[
            (14, "bulgarian_ci"),
            (23, "ukrainian_ci"),
            (50, "bin"),
            (52, "general_cs"),
        ],
        None,
    ),
    set(
        "utf16",
        54,
        "general_ci",
        (2, 4),
        "UTF-16 Unicode",
        &[(55, "bin")],
        None,
    ),
    set(
        "utf16le",
        56,
        "general_ci",
        (2, 4),
        "UTF-16LE Unicode",
        &[(62, "bin")],
        None,
    ),
    set(
        "utf32",
        60,
        "general_ci",
        (4, 4),
        "UTF-32 Unicode",
        &[(61, "bin")],
        Some(160),
    ),
    set(
        "geostd8",
        92,
        "general_ci",
        (1, 1),
        "",
        &[(93, "bin")],
        None,
    ),
    set("cp932", 95, "japanese_ci", (1, 2), "", &[(96, "bin")], None),
    set(
        "gb18030",
        248,
        "chinese_ci",
        (1, 4),
        "",
        &[(249, "bin")],
        None,
    ),
];

/// What `mysqli::get_charset()` tells.
#[derive(Clone, Copy)]
pub struct Charset {
    pub number: u8,
    set: &'static CharacterSet,
    collation: &'static str,
}

impl Charset {
    /// The set with this name, and its default collation.
    pub fn named(name: &str) -> Option<Self> {
        let mut sets = CHARSETS.iter();
        let set = sets.find(|set| set.name.eq_ignore_ascii_case(name))?;
        Some(set.default())
    }

    /// The collation with this number, such as the one in the greeting. PHP
    /// takes the default when it does not know that one.
    pub(super) fn numbered(number: u8) -> Option<Self> {
        CHARSETS.iter().find_map(|set| set.with(number))
    }

    pub fn name(&self) -> &'static str {
        self.set.name
    }

    pub fn collation(&self) -> String {
        match self.collation {
            "" => self.set.name.to_owned(),
            collation => format!("{}_{collation}", self.set.name),
        }
    }

    /// Of the shortest and the longest character.
    pub fn bytes(&self) -> (u8, u8) {
        self.set.bytes
    }

    pub fn comment(&self) -> &'static str {
        let always = self.set.name == "utf32";
        match always || self.number == self.set.number || self.collation == "bin" {
            true => self.set.comment,
            false => "",
        }
    }

    /// SQL that gives a session what a login with this character set gives it.
    /// MariaDB 11.8 reads `utf8mb4_general_ci` in a login as the collation that
    /// `character_set_collations` has for `utf8mb4`, but not in SQL.
    pub(super) fn set_names(&self, maria: bool) -> String {
        let name = self.set.name;
        match maria && self.number == self.set.number {
            true => format!("SET NAMES {name}"),
            false => format!("SET NAMES {name} COLLATE {}", self.collation()),
        }
    }
}

/// `utf8mb4_general_ci`
impl Default for Charset {
    fn default() -> Self {
        const { &UTF8MB4 }.default()
    }
}

impl CharacterSet {
    fn default(&'static self) -> Charset {
        Charset {
            number: self.number,
            set: self,
            collation: self.collation,
        }
    }

    fn with(&'static self, number: u8) -> Option<Charset> {
        if number == self.number {
            return Some(self.default());
        }
        let language = || {
            let index = number.checked_sub(self.languages?)?;
            LANGUAGES.get(usize::from(index)).copied()
        };
        let mut others = self.others.iter();
        let other = others.find(|(other, _)| *other == number);
        let collation = other.map(|(_, name)| *name).or_else(language)?;
        Some(Charset {
            number,
            set: self,
            collation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_belongs_to_one_character_set() {
        for number in 0..=u8::MAX {
            let having = CHARSETS.iter().filter(|set| set.with(number).is_some());
            assert!(having.count() <= 1, "{number}");
        }
        let collation = |number| Charset::numbered(number).map(|charset| charset.collation());
        assert_eq!(collation(255).as_deref(), Some("utf8mb4_0900_ai_ci"));
        assert_eq!(collation(8).as_deref(), Some("latin1_swedish_ci"));
        assert_eq!(collation(63).as_deref(), Some("binary"));
        assert_eq!(collation(151).as_deref(), Some("ucs2_vietnamese_ci"));
        assert_eq!(collation(192).as_deref(), Some("utf8_unicode_ci"));
        assert_eq!(collation(0), None);
        assert_eq!(collation(152), None);
    }

    #[test]
    fn a_reset_gives_back_what_the_login_gave() {
        let names = |number, maria| Charset::numbered(number).map(|c| c.set_names(maria));
        for (number, maria, sql) in [
            (45, false, "SET NAMES utf8mb4 COLLATE utf8mb4_general_ci"),
            (45, true, "SET NAMES utf8mb4"),
            (46, true, "SET NAMES utf8mb4 COLLATE utf8mb4_bin"),
        ] {
            assert_eq!(names(number, maria).as_deref(), Some(sql));
        }
    }

    #[test]
    fn a_name_has_the_default_collation() {
        let number = |name| Charset::named(name).map(|charset| charset.number);
        assert_eq!(number("UTF8MB4"), Some(45));
        assert_eq!(number("utf8mb3"), None);
        assert_eq!(number(""), None);
    }
}
