//! What a session has to know about SQL text before it runs, such as whether
//! `INSERT INTO t VALUES (?)` can leave something behind in the session.

/// The answers for one text, from a single pass over it.
#[derive(Clone, Copy, Debug)]
pub struct TextFacts {
    /// A single `SELECT`, `INSERT`, `UPDATE`, `DELETE` or `REPLACE` that
    /// cannot change the state of the session. This is strict: a comment, a
    /// variable or a function that locks makes it false, and the connection
    /// is then reset with `COM_RESET_CONNECTION` before it is used again.
    pub clean: bool,
    /// The word `USE` is in it, so it may select another database.
    pub uses_database: bool,
    /// The session reads the same SQL in the same way after it: `USE` and
    /// `SET` change its database, SQL mode or character set.
    pub keeps_reading: bool,
    /// There is a `;` in it.
    pub separated: bool,
}

/// Statements after which the session [keeps reading](TextFacts::keeps_reading)
/// SQL in the same way. The first five are clean by themselves.
const KNOWN: [&[u8]; 13] = [
    b"SELECT",
    b"INSERT",
    b"UPDATE",
    b"DELETE",
    b"REPLACE",
    b"WITH",
    b"BEGIN",
    b"START",
    b"COMMIT",
    b"ROLLBACK",
    b"SAVEPOINT",
    b"RELEASE",
    b"SHOW",
];
const CLEAN: usize = 5;

const WORD: u8 = 1;
const SEPARATOR: u8 = 2;
/// A variable or the start of a comment.
const UNCLEAN: u8 = 4;
/// Two of these start a comment, or one and a `*`.
const COMMENT: u8 = 8;

const CLASSES: [u8; 256] = {
    let mut classes = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        classes[byte] = match byte as u8 {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'$' => WORD,
            b';' => SEPARATOR,
            b'@' | b'#' => UNCLEAN,
            b'/' | b'-' => COMMENT,
            _ => 0,
        };
        byte += 1;
    }
    classes
};

impl TextFacts {
    pub fn of(sql: &[u8]) -> Self {
        let text = sql.trim_ascii_start();
        let length = text.iter().take_while(|b| b.is_ascii_alphabetic()).count();
        let first = &text[..length];
        let known = KNOWN
            .iter()
            .position(|known| first.eq_ignore_ascii_case(known));
        let spaced = text.get(length).is_some_and(u8::is_ascii_whitespace);
        let mut facts = Self {
            clean: spaced && known.is_some_and(|known| known < CLEAN),
            uses_database: false,
            keeps_reading: known.is_some(),
            separated: false,
        };
        let mut at = 0;
        while let Some(&byte) = text.get(at) {
            let class = CLASSES[usize::from(byte)];
            if class == WORD {
                let start = at;
                while text
                    .get(at)
                    .is_some_and(|&byte| CLASSES[usize::from(byte)] == WORD)
                {
                    at += 1;
                }
                facts.word(&text[start..at]);
                continue;
            }
            at += 1;
            match class {
                0 => {}
                SEPARATOR => {
                    facts.separated = true;
                    facts.clean = false;
                }
                COMMENT => {
                    let second = if byte == b'/' { b'*' } else { b'-' };
                    facts.clean &= text.get(at) != Some(&second);
                }
                _ => facts.clean = false,
            }
        }
        facts
    }

    /// Clauses and functions that change the session. The length tells most
    /// words apart from all of them.
    #[inline]
    fn word(&mut self, word: &[u8]) {
        let unclean: &[&[u8]] = match word.len() {
            3 => {
                self.uses_database |= word.eq_ignore_ascii_case(b"USE");
                return;
            }
            4 => &[b"LOCK"],
            6 => &[b"UNLOCK"],
            7 => &[b"OUTFILE", b"PREPARE"],
            8 => &[b"DUMPFILE", b"GET_LOCK"],
            9 => &[b"ROW_COUNT", b"TEMPORARY"],
            10 => &[b"DEALLOCATE", b"FOUND_ROWS"],
            12 => &[b"RELEASE_LOCK"],
            14 => &[b"LAST_INSERT_ID"],
            17 => &[b"RELEASE_ALL_LOCKS"],
            19 => &[b"SQL_CALC_FOUND_ROWS"],
            _ => return,
        };
        if unclean.iter().any(|other| word.eq_ignore_ascii_case(other)) {
            self.clean = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TextFacts;

    fn clean(sql: &[u8]) -> bool {
        TextFacts::of(sql).clean
    }

    #[test]
    fn allows_plain_single_statement_dml() {
        assert!(clean(b"SELECT id, randomNumber FROM World WHERE id = ?"));
        assert!(clean(b"  select id, message from Fortune"));
        assert!(clean(b"UPDATE World SET randomNumber = ? WHERE id = ?"));
        assert!(clean(b"DELETE FROM sessions WHERE expires_at < ?"));
        assert!(clean(b"INSERT INTO logs (msg) VALUES (?)"));
        assert!(clean(b"REPLACE INTO cache (k, v) VALUES (?, ?)"));
    }

    #[test]
    fn rejects_session_mutating_and_ambiguous_sql() {
        assert!(!clean(b"SET @x = 1"));
        assert!(!clean(b"SET NAMES utf8mb4"));
        assert!(!clean(b"USE other_db"));
        assert!(!clean(b"BEGIN"));
        assert!(!clean(b"START TRANSACTION"));
        assert!(!clean(b"CREATE TEMPORARY TABLE t (id INT)"));
        assert!(!clean(b"SELECT 1; SET @x = 2"));
        assert!(!clean(b"SELECT @x := 1"));
        assert!(!clean(b"SELECT @@session.sql_mode"));
        assert!(!clean(b"SELECT GET_LOCK('k', 1)"));
        assert!(!clean(b"SELECT SQL_CALC_FOUND_ROWS id FROM t"));
        assert!(!clean(b"SELECT LAST_INSERT_ID()"));
        assert!(!clean(b"SELECT * FROM t INTO OUTFILE '/tmp/x'"));
        assert!(!clean(b"SELECT 1 /* comment */"));
        assert!(!clean(b"SELECT 1 -- comment"));
        assert!(!clean(b"SELECT 1 # comment"));
        assert!(!clean(b"SELECT 1 FROM t LOCK IN SHARE MODE"));
    }

    #[test]
    fn use_is_found_as_a_word() {
        for (sql, uses) in [
            ("USE other", true),
            ("SELECT 1; use `other`", true),
            ("SELECT * FROM t USE INDEX (a)", true),
            ("SELECT used, house, use_it FROM users", false),
            ("SELECT 1", false),
        ] {
            assert_eq!(TextFacts::of(sql.as_bytes()).uses_database, uses, "{sql}");
        }
    }

    #[test]
    fn a_separator_is_found_anywhere() {
        assert!(TextFacts::of(b"SELECT ';'").separated);
        assert!(!TextFacts::of(b"SELECT ','").separated);
    }

    #[test]
    fn only_known_statements_keep_the_session_as_it_is() {
        for sql in ["select 1", "\n INSERT INTO t VALUES (?)", "COMMIT", "begin"] {
            assert!(TextFacts::of(sql.as_bytes()).keeps_reading, "{sql}");
        }
        for sql in [
            "USE other",
            "SET sql_mode=''",
            "set names latin1",
            "/* a */ USE other",
            "CALL change()",
            "SELECTED",
            "",
        ] {
            assert!(!TextFacts::of(sql.as_bytes()).keeps_reading, "{sql}");
        }
    }
}
