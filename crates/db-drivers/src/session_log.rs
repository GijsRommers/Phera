//! What a script changed about its MySQL or PostgreSQL session, so that a
//! fork of a snapshot can set up a new session the same way.
//!
//! ```php
//! $pdo = new PDO('mysql:host=db;dbname=shop', 'app', 'secret');
//! $pdo->exec("SET SESSION sql_mode = 'TRADITIONAL'");   // noted, replayed
//! $pdo->query('SELECT 1');                               // not noted
//! Phera\snapshot();
//! ```
//!
//! A connection made before `Phera\snapshot()` cannot be shared by the
//! requests that fork the snapshot: each fork connects again on first use
//! and replays the noted statements, in order. The log also notes what a
//! replay cannot make again (a transaction, table locks, a temporary
//! table, an SQL-level prepared statement, a cursor or a `LISTEN`), and the
//! fork is refused while that state exists.
//!
//! Every call that runs a statement notes it, prepared or not, and each
//! statement of a text with several is judged by itself: of
//! `SET NAMES utf8mb4; INSERT ...` only the `SET` is replayed.
//!
//! Statements are recognised by their first words only. `SELECT ... INTO
//! @variable` or a function with session effects (`set_config()`,
//! `GET_LOCK()`) is not noted.
//!
//! SQLite needs no log: its connection can be asked for its state (see
//! `phera_sqlite::Database::session`).

use crate::placeholders::{Sql, Syntax};

/// The session changes of one connection.
#[derive(Clone, Debug)]
pub struct SessionLog {
    recording: bool,
    syntax: Syntax,
    statements: Vec<Vec<u8>>,
    /// A transaction was started with a statement and not ended yet.
    transaction: bool,
    /// The statements noted before PostgreSQL's open transaction, whose
    /// `ROLLBACK` undoes a `SET`.
    before: Option<Vec<Vec<u8>>>,
    /// Table locks are held (`LOCK TABLES` without `UNLOCK TABLES` yet).
    locked: bool,
    /// Why the session holds state a replay cannot make again.
    lost: Option<&'static str>,
}

/// Records nothing.
impl Default for SessionLog {
    fn default() -> Self {
        Self::new(false, Syntax::MYSQL)
    }
}

impl SessionLog {
    /// `syntax` is the one of the server; its string modes are not looked
    /// at.
    pub fn new(recording: bool, syntax: Syntax) -> Self {
        Self {
            recording,
            syntax,
            statements: Vec::new(),
            transaction: false,
            before: None,
            locked: false,
            lost: None,
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// The frozen log is replayed but the fork never adds to it.
    pub fn forked(&self) -> Self {
        Self {
            recording: false,
            ..self.clone()
        }
    }

    /// The statements to replay, in order.
    pub fn statements(&self) -> &[Vec<u8>] {
        &self.statements
    }

    /// Whether [`SessionLog::ran`] would note something of `sql`, so that a
    /// caller keeps a copy of only these.
    pub fn concerns(&self, sql: &[u8]) -> bool {
        self.recording && self.split(sql).any(|sql| self.effect(sql).is_some())
    }

    /// Notes a text the script ran successfully.
    pub fn ran(&mut self, sql: &[u8]) {
        if !self.recording {
            return;
        }
        let effects: Vec<_> = self
            .split(sql)
            .filter_map(|sql| Some((self.effect(sql)?, sql)))
            .collect();
        if !effects.is_empty() && self.cannot_split(sql) {
            self.lost = Some("it ran several statements at once, with escaped quotes");
            return;
        }
        for (effect, sql) in effects {
            self.apply(effect, sql);
        }
    }

    /// Notes a prepared statement that ran with `values`, which are SQL
    /// literals: `SET NAMES ?` is replayed as `SET NAMES 'utf8mb4'`.
    pub fn ran_with(&mut self, sql: &[u8], values: &[String]) {
        if values.is_empty() || !self.recording {
            return self.ran(sql);
        }
        let parsed = String::from_utf8(sql.to_vec())
            .ok()
            .and_then(|sql| Sql::parse(sql, self.syntax).ok())
            .filter(|sql| sql.parameters.len() == values.len());
        match parsed {
            Some(sql) => self.ran(sql.render(|index| values[index].clone()).as_bytes()),
            None => self.lose("it ran a SET with a value that cannot be repeated"),
        }
    }

    /// Notes a text that failed. One statement then did nothing, but of
    /// several the first ones may have run.
    pub fn failed(&mut self, sql: &[u8]) {
        if self.split(sql).nth(1).is_some() && self.concerns(sql) {
            self.lost = Some("it ran several statements at once, and one failed");
        }
    }

    /// Notes a change that is not replayed, and `reason` for it.
    pub fn lose(&mut self, reason: &'static str) {
        if self.recording {
            self.lost = Some(reason);
        }
    }

    /// Notes a statement that an API call ran for the script, such as the
    /// `SET NAMES` of `mysqli::set_charset()`.
    pub fn record(&mut self, statement: Vec<u8>) {
        if !self.recording {
            return;
        }
        // A statement run again replaces the earlier one, so the list stays
        // as short as the distinct settings.
        self.statements.retain(|earlier| *earlier != statement);
        self.statements.push(statement);
    }

    /// Why a new session with the replayed statements would differ from
    /// this one, if it would.
    pub fn unreplayable(&self) -> Option<&'static str> {
        if self.transaction {
            Some("a transaction is open on it")
        } else if self.locked {
            Some("it holds table locks")
        } else {
            self.lost
        }
    }

    fn is_postgres(&self) -> bool {
        matches!(self.syntax, Syntax::Postgres { .. })
    }

    /// The statements in `sql`, without what is only space or a comment. A
    /// routine is the last one, since what follows can be its body:
    /// `CREATE TRIGGER ... BEGIN SET NEW.a = 1; SET NEW.b = 2; END`.
    fn split<'s>(&self, sql: &'s [u8]) -> impl Iterator<Item = &'s [u8]> + use<'s> {
        let postgres = self.is_postgres();
        let mut in_routine = false;
        self.syntax
            .statements(sql)
            .filter(move |sql| !skip_comments(sql, postgres).is_empty())
            .take_while(move |sql| !std::mem::replace(&mut in_routine, is_routine(sql, postgres)))
    }

    /// Whether a semicolon may be in a string or not, as the server's mode
    /// has it for `'a\'; SET b = '`.
    fn cannot_split(&self, sql: &[u8]) -> bool {
        self.split(sql).nth(1).is_some()
            && std::str::from_utf8(sql).map_or(sql.contains(&b'\\'), Sql::needs_string_mode)
    }

    fn effect(&self, sql: &[u8]) -> Option<Effect> {
        let postgres = self.is_postgres();
        let mut words = keywords(sql, postgres);
        let mut next = || words.next().unwrap_or_default();
        Some(match next().as_str() {
            "SET" | "USE" => Effect::Setting,
            "RESET" if postgres => Effect::Setting,
            "DISCARD" if postgres && next() == "ALL" => Effect::Nothing,
            "LOCK" if postgres => return None,
            "LOCK" => Effect::Locked(true),
            "UNLOCK" => Effect::Locked(false),
            "CREATE" => loop {
                match next().as_str() {
                    "OR" | "REPLACE" | "GLOBAL" | "LOCAL" => {}
                    "TEMPORARY" | "TEMP" => {
                        break Effect::Lost("it created a temporary table");
                    }
                    _ => return None,
                }
            },
            "PREPARE" if postgres && next() == "TRANSACTION" => Effect::End,
            "PREPARE" => Effect::Lost("it prepared an SQL statement with PREPARE"),
            "DECLARE" => Effect::Lost("it declared a cursor"),
            "LISTEN" => Effect::Lost("it listens for notifications"),
            "BEGIN" => Effect::Begin,
            "START" if next() == "TRANSACTION" => Effect::Begin,
            "COMMIT" | "END" => Effect::End,
            "ROLLBACK" | "ABORT" => match next().as_str() {
                "TO" => Effect::RolledBackPart,
                "PREPARED" => return None,
                "WORK" | "TRANSACTION" if next() == "TO" => Effect::RolledBackPart,
                _ => Effect::RolledBack,
            },
            _ => return None,
        })
    }

    fn apply(&mut self, effect: Effect, sql: &[u8]) {
        match effect {
            Effect::Setting => self.record(sql.to_vec()),
            Effect::Nothing => {
                self.statements.clear();
                self.lost = None;
            }
            Effect::Locked(locked) => self.locked = locked,
            Effect::Lost(reason) => self.lost = Some(reason),
            Effect::Begin => {
                self.transaction = true;
                if self.is_postgres() && self.before.is_none() {
                    self.before = Some(self.statements.clone());
                }
            }
            Effect::End => {
                self.transaction = false;
                self.before = None;
            }
            Effect::RolledBack => {
                self.transaction = false;
                if let Some(before) = self.before.take() {
                    self.statements = before;
                }
            }
            Effect::RolledBackPart => {
                if self
                    .before
                    .as_ref()
                    .is_some_and(|before| *before != self.statements)
                {
                    self.lost = Some("it went back to a savepoint after a SET");
                }
            }
        }
    }
}

/// What a statement does to the session.
enum Effect {
    /// It is replayed.
    Setting,
    /// The session is as a new one.
    Nothing,
    Locked(bool),
    Lost(&'static str),
    Begin,
    End,
    RolledBack,
    /// `ROLLBACK TO SAVEPOINT a`.
    RolledBackPart,
}

/// Whether `sql` defines something that has statements of its own.
fn is_routine(sql: &[u8], postgres: bool) -> bool {
    let mut words = keywords(sql, postgres);
    matches!(words.next().as_deref(), Some("CREATE" | "ALTER"))
        && sql.split(|byte| !byte.is_ascii_alphabetic()).any(|word| {
            [&b"PROCEDURE"[..], b"FUNCTION", b"TRIGGER", b"EVENT"]
                .iter()
                .any(|kind| word.eq_ignore_ascii_case(kind))
        })
}

/// The first words of `sql`, upper-cased, after comments and white space.
fn keywords(sql: &[u8], postgres: bool) -> impl Iterator<Item = String> + '_ {
    let mut rest = sql;
    std::iter::from_fn(move || {
        rest = skip_comments(rest, postgres);
        let length = rest
            .iter()
            .position(|byte| !byte.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        if length == 0 {
            return None;
        }
        let (word, after) = rest.split_at(length);
        rest = after;
        Some(String::from_utf8_lossy(word).to_ascii_uppercase())
    })
}

fn skip_comments(mut sql: &[u8], postgres: bool) -> &[u8] {
    loop {
        sql = sql.trim_ascii_start();
        if let Some(rest) = sql.strip_prefix(b"/*!")
            && !postgres
        {
            // MySQL runs `/*!40101 SET NAMES utf8mb4 */`.
            let digits = rest.iter().take_while(|byte| byte.is_ascii_digit());
            sql = &rest[digits.count()..];
        } else if let Some(rest) = sql.strip_prefix(b"/*") {
            let end = rest.windows(2).position(|pair| pair == b"*/");
            sql = end.map_or(&[], |end| &rest[end + 2..]);
        } else if sql.starts_with(b"#") || sql.starts_with(b"--") {
            let end = sql.iter().position(|byte| *byte == b'\n');
            sql = end.map_or(&[], |end| &sql[end + 1..]);
        } else {
            return sql;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SessionLog;
    use crate::placeholders::Syntax;

    fn mysql() -> SessionLog {
        SessionLog::new(true, Syntax::MYSQL)
    }

    fn postgres() -> SessionLog {
        SessionLog::new(true, Syntax::POSTGRES)
    }

    fn noted(log: &SessionLog) -> Vec<&str> {
        log.statements()
            .iter()
            .map(|sql| std::str::from_utf8(sql).unwrap())
            .collect()
    }

    #[test]
    fn notes_session_statements_once_each_in_order() {
        let mut log = mysql();
        log.ran(b"SET NAMES utf8mb4");
        log.ran(b"  /* wp */ set session sql_mode = ''");
        log.ran(b"SELECT 1");
        log.ran(b"/*!40101 SET character_set_client = utf8 */;");
        log.ran(b"SET NAMES utf8mb4");
        assert_eq!(
            noted(&log),
            [
                "  /* wp */ set session sql_mode = ''",
                "/*!40101 SET character_set_client = utf8 */",
                "SET NAMES utf8mb4",
            ]
        );
        assert!(log.unreplayable().is_none());
    }

    #[test]
    fn notes_state_a_replay_cannot_make() {
        let mut log = mysql();
        log.ran(b"LOCK TABLES t WRITE");
        assert!(log.unreplayable().is_some());
        log.ran(b"-- done\nUNLOCK TABLES");
        assert!(log.unreplayable().is_none());
        log.ran(b"BEGIN");
        log.ran(b"ROLLBACK TO SAVEPOINT a");
        assert!(log.unreplayable().is_some());
        log.ran(b"commit");
        assert!(log.unreplayable().is_none());
        log.ran(b"create temporary table t (id int)");
        assert!(log.unreplayable().is_some());

        for sql in [
            "CREATE TEMP TABLE t (id int)",
            "create or replace temp view v AS SELECT 1",
            "PREPARE p AS SELECT 1",
            "DECLARE c CURSOR WITH HOLD FOR SELECT 1",
            "SELECT 1; LISTEN jobs",
        ] {
            let mut log = postgres();
            log.ran(sql.as_bytes());
            assert!(log.unreplayable().is_some(), "{sql}");
            log.ran(b"DISCARD ALL");
            assert!(log.unreplayable().is_none(), "{sql}");
        }
        let mut log = postgres();
        log.ran(b"CREATE TABLE temp (id int)");
        assert!(log.unreplayable().is_none());
    }

    #[test]
    fn judges_each_statement_of_a_text() {
        let mut log = mysql();
        log.ran(b"SET @a = ';'; INSERT INTO t VALUES (1); /* ; */ SET @b = 2 ; -- end;\n");
        assert_eq!(noted(&log), ["SET @a = ';'", " /* ; */ SET @b = 2 "]);

        let mut log = mysql();
        log.ran(b"CREATE PROCEDURE p() BEGIN SET @a = 1; SET @b = 2; COMMIT; END");
        assert!(log.statements().is_empty());

        let mut log = postgres();
        log.ran(b"SELECT 1; SET a.b = $$;$$; DELETE FROM t; BEGIN; SET a.c = 1; COMMIT");
        assert_eq!(noted(&log), [" SET a.b = $$;$$", " SET a.c = 1"]);
        assert!(log.unreplayable().is_none());

        // Two or three statements, depending on the server's mode.
        let mut log = mysql();
        log.ran(b"SET @a = 'a\\'; SET @b = ';'");
        assert!(log.unreplayable().is_some());
        let mut log = mysql();
        log.ran(b"SET @a = 'it\\'s'");
        assert_eq!(log.statements().len(), 1);
        assert!(log.unreplayable().is_none());
    }

    #[test]
    fn puts_the_values_into_a_prepared_statement() {
        let mut log = mysql();
        log.ran_with(b"SET @a = '?', @b := ?", &["'x;'".into()]);
        log.ran_with(b"SET @c = 1", &[]);
        assert_eq!(noted(&log), ["SET @a = '?', @b := 'x;'", "SET @c = 1"]);
        log.ran_with(b"SET @a = ?", &["1".into(), "2".into()]);
        assert!(log.unreplayable().is_some());
    }

    #[test]
    fn a_failure_among_several_statements_is_unknown_state() {
        let mut log = mysql();
        log.failed(b"SET NAMES nonsense");
        log.failed(b"SELECT 1; SELECT nonsense");
        assert!(log.unreplayable().is_none());
        log.failed(b"SET NAMES utf8mb4; SELECT nonsense");
        assert!(log.unreplayable().is_some());
    }

    #[test]
    fn postgres_undoes_settings() {
        let mut log = postgres();
        log.ran(b"SET a.b = 1");
        log.ran(b"RESET a.b");
        log.ran(b"BEGIN");
        log.ran(b"SET a.c = 1");
        log.ran(b"ROLLBACK");
        assert_eq!(noted(&log), ["SET a.b = 1", "RESET a.b"]);
        log.ran(b"BEGIN; SET a.c = 1; ROLLBACK TO SAVEPOINT s; COMMIT");
        assert!(log.unreplayable().is_some());
        log.ran(b"DISCARD ALL");
        assert!(log.statements().is_empty() && log.unreplayable().is_none());

        // MySQL's SET has nothing to do with the transaction, and its RESET
        // is about the server.
        let mut log = mysql();
        log.ran(b"BEGIN");
        log.ran(b"SET @a = 1");
        log.ran(b"ROLLBACK");
        log.ran(b"RESET MASTER");
        assert_eq!(noted(&log), ["SET @a = 1"]);
    }

    #[test]
    fn concerns_only_what_it_notes() {
        let log = mysql();
        assert!(log.concerns(b"\n# x\nSET autocommit = 0"));
        assert!(log.concerns(b"SELECT 1; SET autocommit = 0"));
        assert!(!log.concerns(b"SELECT 1"));
        assert!(!log.concerns(b"SELECT 'a; SET b = 1'"));
        assert!(!log.concerns(b"INSERT INTO t VALUES (1)"));
        assert!(!log.forked().concerns(b"SET TIME ZONE 'UTC'"));
    }
}
