//! What a statement does, read from the program that SQLite made of it. The
//! views and triggers that the text names are part of that:
//!
//! ```sql
//! UPDATE users SET name = ? WHERE id = ?     -- bounded: finds one row
//! UPDATE users SET name = ? WHERE email = ?  -- walks the table without an index
//! SELECT * FROM users                        -- repeats: finds the same rows again
//! SELECT * FROM shuffled                     -- a view with ORDER BY random()
//! ```
//!
//! A writing statement cannot be interrupted inside a transaction, as SQLite
//! then rolls back all of it. So only a bounded one runs on the PHP worker. A
//! cursor can only leave the worker if it can start again on a thread, so only
//! one that repeats stays there.

use rusqlite::Connection;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
    /// It has no loop over a table, no trigger and no virtual table.
    pub bounded: bool,
    /// The number of pages it can change at places that differ each time.
    pub scattered: u32,
    /// Whether a second run can take over a cursor: it gives the same rows in
    /// the same order, as long as the tables are the same. Or it has no loop,
    /// like `SELECT date('now') FROM t WHERE id = ?`: after its one row there
    /// is nothing to find again.
    pub repeats: bool,
    /// Whether it reads the main file.
    pub reads: bool,
    /// Whether it reads any file. SQLite keeps the locks of all files until
    /// the last such statement ends.
    pub locks: bool,
    /// Whether `count(*)` visits every page of a table in the main file, which
    /// is one instruction.
    pub counts: bool,
    /// Whether another instruction can be long: one of a virtual table, or
    /// `count(*)` of a table in another file.
    pub long: bool,
}

/// The instructions beside `BOUNDED` that depend on tables and values only.
/// Not virtual tables, whose rows can come from anywhere.
const REPEATING: &[&str] = &[
    "AggInverse",
    "AggStep1",
    "AggValue",
    "CollSeq",
    "Count",
    "Delete",
    "Filter",
    "FilterAdd",
    "IfSizeBetween",
    "Next",
    "OpenAutoindex",
    "OpenDup",
    "OpenEphemeral",
    "Prev",
    "ResetSorter",
    "RowSetAdd",
    "RowSetRead",
    "RowSetTest",
    "SeekScan",
    "SequenceTest",
    "Sort",
    "SorterCompare",
    "SorterData",
    "SorterInsert",
    "SorterNext",
    "SorterOpen",
    "SorterSort",
    "Stale",
];

/// SQLite's functions of their arguments alone. The ones for dates are not
/// here: `date('now')` changes, and the word can come from a column. PHP code
/// cannot replace one, as there is no `Pdo\Sqlite::createFunction()` yet.
pub(crate) const PURE: &[&str] = &[
    "->",
    "->>",
    "abs",
    "avg",
    "char",
    "coalesce",
    "concat",
    "concat_ws",
    "count",
    "cume_dist",
    "dense_rank",
    "first_value",
    "format",
    "glob",
    "group_concat",
    "hex",
    "ifnull",
    "iif",
    "instr",
    "json",
    "json_array",
    "json_array_length",
    "json_extract",
    "json_group_array",
    "json_group_object",
    "json_insert",
    "json_object",
    "json_patch",
    "json_quote",
    "json_remove",
    "json_replace",
    "json_set",
    "json_type",
    "json_valid",
    "lag",
    "last_value",
    "lead",
    "length",
    "like",
    "lower",
    "ltrim",
    "max",
    "min",
    "nth_value",
    "ntile",
    "nullif",
    "octet_length",
    "percent_rank",
    "printf",
    "quote",
    "rank",
    "replace",
    "round",
    "row_number",
    "rtrim",
    "sign",
    "string_agg",
    "substr",
    "substring",
    "subtype",
    "sum",
    "total",
    "trim",
    "typeof",
    "unhex",
    "unicode",
    "upper",
    "zeroblob",
];

/// Whether an instruction with this name gives the same result again.
/// `called` is its function, as `max(1)`.
fn repeats(name: &str, called: &str) -> bool {
    match name {
        "Function" | "PureFunc" | "AggStep" | "AggStep1" | "AggFinal" | "AggValue"
        | "AggInverse" => called
            .rsplit_once('(')
            .is_some_and(|(function, _)| PURE.binary_search(&function).is_ok()),
        _ => BOUNDED.binary_search(&name).is_ok() || REPEATING.binary_search(&name).is_ok(),
    }
}

/// The instructions that a bounded program may have. One that SQLite adds
/// later is not bounded until someone looks at it.
const BOUNDED: &[&str] = &[
    "Add",
    "AddImm",
    "Affinity",
    "AggFinal",
    "AggStep",
    "And",
    "BeginSubrtn",
    "BitAnd",
    "BitNot",
    "BitOr",
    "Blob",
    "Cast",
    "Close",
    "ClrSubtype",
    "Column",
    "Compare",
    "Concat",
    "Copy",
    "DecrJumpZero",
    "DeferredSeek",
    "Divide",
    "ElseEq",
    "EndCoroutine",
    "Eq",
    "Explain",
    "FinishSeek",
    "FkCheck",
    "FkCounter",
    "FkIfZero",
    "Found",
    "Function",
    "Ge",
    "Gosub",
    "Goto",
    "Gt",
    "Halt",
    "HaltIfNull",
    "IdxDelete",
    "IdxGE",
    "IdxGT",
    "IdxInsert",
    "IdxLE",
    "IdxLT",
    "IdxRowid",
    "If",
    "IfEmpty",
    "IfNoHope",
    "IfNot",
    "IfNotOpen",
    "IfNotZero",
    "IfNullRow",
    "IfPos",
    "Init",
    "InitCoroutine",
    "Insert",
    "Int64",
    "IntCopy",
    "Integer",
    "IsNull",
    "IsTrue",
    "IsType",
    "Jump",
    "Last",
    "Le",
    "Lt",
    "MakeRecord",
    "MemMax",
    "Move",
    "Multiply",
    "MustBeInt",
    "Ne",
    "NewRowid",
    "NoConflict",
    "Noop",
    "Not",
    "NotExists",
    "NotFound",
    "NotNull",
    "Null",
    "NullRow",
    "Offset",
    "OffsetLimit",
    "Once",
    "OpenPseudo",
    "OpenRead",
    "OpenWrite",
    "Or",
    "Permutation",
    "PureFunc",
    "Real",
    "RealAffinity",
    "ReleaseReg",
    "Remainder",
    "ReopenIdx",
    "ResetCount",
    "ResultRow",
    "Return",
    "Rewind",
    "RowCell",
    "RowData",
    "Rowid",
    "SCopy",
    "SeekEnd",
    "SeekGE",
    "SeekGT",
    "SeekHit",
    "SeekLE",
    "SeekLT",
    "SeekRowid",
    "Sequence",
    "ShiftLeft",
    "ShiftRight",
    "SoftNull",
    "String",
    "String8",
    "Subtract",
    "TableLock",
    "Trace",
    "Transaction",
    "TypeCheck",
    "Variable",
    "Yield",
    "ZeroOrNull",
];

impl Shape {
    /// Of a statement that SQLite cannot explain.
    pub const UNKNOWN: Self = Self {
        bounded: false,
        scattered: 0,
        repeats: false,
        reads: false,
        locks: true,
        counts: true,
        long: true,
    };

    /// Compiles the statement but runs nothing of it, so it takes no lock.
    /// For one that `writes` it reads the schema as well, and the answer
    /// resets `changes()`.
    pub fn of(connection: &Connection, sql: &str, writes: bool) -> rusqlite::Result<Self> {
        let mut statement = connection.prepare(&format!("EXPLAIN {sql}"))?;
        let mut rows = statement.raw_query();
        // The table that AUTOINCREMENT searches has a row for each table.
        let mut sequence = None;
        // Cursors on tables that the statement itself fills.
        let mut own: u64 = 0;
        // Cursors on tables of the main file.
        let mut main: u64 = 0;
        let mut reads = false;
        let mut locks = false;
        let mut counts = false;
        let mut long = false;
        let mut written = 0;
        let mut appends = 0;
        let mut bounded = true;
        let mut repeated = true;
        let mut single = true;
        let mut results = 0;
        while let Some(row) = rows.next()? {
            let name = row.get_ref(1)?.as_str().unwrap_or_default();
            repeated = repeated && repeats(name, row.get_ref(5)?.as_str().unwrap_or_default());
            results += u32::from(name == "ResultRow");
            // A coroutine or a subroutine can give more rows.
            single = single
                && results < 2
                && !matches!(name, "Yield" | "Gosub")
                && BOUNDED.binary_search(&name).is_ok();
            let cursor: i64 = row.get(2)?;
            let bit = u32::try_from(cursor)
                .ok()
                .and_then(|cursor| 1_u64.checked_shl(cursor))
                .unwrap_or(0);
            match name {
                "Transaction" => {
                    reads |= cursor == 0;
                    locks = true;
                }
                "VOpen" => long = true,
                "OpenRead" if row.get_ref(4)?.as_i64() == Ok(0) => main |= bit,
                "Count" if main & bit != 0 => counts = true,
                "Count" => long = true,
                _ => {}
            }
            if !bounded {
                continue;
            }
            match name {
                "OpenEphemeral" | "SorterOpen" => {
                    bounded = bit != 0;
                    own |= bit;
                }
                "Next" | "Prev" | "SorterNext" | "SorterSort" | "Sort" | "SorterInsert"
                | "SorterData" | "SorterCompare" | "OpenDup"
                    if own & bit != 0 => {}
                // A recursive query takes rows off the table that it fills.
                "Delete" if own & bit == 0 => {}
                "OpenWrite" | "OpenRead" => {
                    let root: i64 = row.get(3)?;
                    if writes && sequence.is_none() {
                        sequence = Some(sequence_root(connection)?);
                    }
                    if name == "OpenWrite" {
                        written += 1;
                    }
                    if sequence == Some(Some(root)) {
                        own |= bit;
                    }
                }
                name if BOUNDED.binary_search(&name).is_ok() => {
                    if name == "NewRowid" {
                        appends = 1;
                    }
                }
                _ => bounded = false,
            }
        }
        Ok(Self {
            bounded,
            scattered: if bounded {
                written - appends.min(written)
            } else {
                0
            },
            repeats: repeated || single,
            reads,
            locks,
            counts,
            long,
        })
    }
}

fn sequence_root(connection: &Connection) -> rusqlite::Result<Option<i64>> {
    let mut statement = connection.prepare_cached(
        "SELECT rootpage FROM main.sqlite_schema WHERE type = 'table' AND name = 'sqlite_sequence'",
    )?;
    let mut rows = statement.query([])?;
    Ok(match rows.next()? {
        Some(row) => Some(row.get(0)?),
        None => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_can_be_searched() {
        assert!(BOUNDED.is_sorted());
        assert!(REPEATING.is_sorted());
        assert!(PURE.is_sorted());
    }

    #[test]
    fn a_program_tells_what_can_give_other_rows() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE t(id INTEGER PRIMARY KEY, name, at); CREATE INDEX n ON t(name);
                 INSERT INTO t VALUES (1, 'a', 'now'), (2, 'b', 'now');
                 CREATE VIEW shuffled AS SELECT id FROM t ORDER BY random();
                 CREATE VIEW outer_view AS SELECT * FROM shuffled;
                 CREATE VIEW plain AS SELECT id, upper(name) AS name FROM t;
                 CREATE TEMP VIEW mine AS SELECT * FROM main.outer_view;",
            )
            .unwrap();
        for sql in [
            "SELECT * FROM t",
            "SELECT * FROM t WHERE id = ?",
            "SELECT * FROM plain ORDER BY name DESC LIMIT 5",
            "SELECT count(*), max(name), group_concat(name) FROM t GROUP BY at ORDER BY 1",
            "SELECT DISTINCT name FROM t WHERE name LIKE 'a%' OR id IN (SELECT id FROM t)",
            "SELECT a.id FROM t a JOIN t b ON a.at = b.at LEFT JOIN t c USING (name)",
            "SELECT id, row_number() OVER (PARTITION BY at ORDER BY name) FROM t",
            "SELECT sum(id) OVER (ORDER BY id ROWS 1 PRECEDING) FROM t",
            "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x + 1 FROM n WHERE x < 9) SELECT x FROM n",
            "SELECT id FROM t UNION SELECT id FROM plain EXCEPT SELECT 3",
            "SELECT * FROM t a FULL JOIN t b ON a.name = b.name ORDER BY a.name LIMIT 5 OFFSET 2",
            "SELECT * FROM t WHERE at IN (1, 2) OR name = 3 OR id = 4",
            "SELECT count(DISTINCT name), sum(id) FILTER (WHERE id > 1) FROM t GROUP BY at HAVING count(*) > 1",
            "SELECT lag(id, 1) OVER (ORDER BY at), first_value(id) OVER (ORDER BY id) FROM t",
            "SELECT CAST(name AS INTEGER), printf('%d', id), at ->> 'a', name GLOB 'a*' FROM t",
            "SELECT EXISTS (SELECT 1 FROM t WHERE id = 5), (SELECT max(id) FROM t)",
            "VALUES (1), (2)",
            "SELECT random()",
            "SELECT random(), date(at) FROM t WHERE id = 5 AND at < datetime('now')",
            "SELECT id, random() FROM t WHERE id = 5 LIMIT 1",
            "SELECT datetime('now'), changes()",
        ] {
            assert!(Shape::of(&connection, sql, false).unwrap().repeats, "{sql}");
        }
        for sql in [
            "SELECT * FROM shuffled",
            "SELECT * FROM outer_view",
            "SELECT * FROM mine",
            "SELECT id FROM t WHERE id IN (SELECT id FROM shuffled LIMIT 1)",
            "SELECT \"RANDOM\"() FROM t",
            "SELECT 1 UNION ALL SELECT random()",
            "VALUES (random()), (2)",
            "SELECT random() FROM t LIMIT 1",
            "SELECT random() FROM t WHERE id IN (5, 6)",
            "SELECT random() FROM t WHERE id = 5 OR id = 6",
            "SELECT random() FROM t WHERE name = 'a'",
            "SELECT x FROM (SELECT random() x UNION ALL SELECT 2)",
            "SELECT random() FROM t a JOIN t b ON a.id = b.id",
            "SELECT randomblob(4) FROM t",
            "SELECT changes() FROM t",
            "SELECT total_changes(), id FROM t",
            "SELECT last_insert_rowid() FROM t",
            "SELECT date(at) FROM t",
            "SELECT current_timestamp FROM t",
            "SELECT name FROM pragma_table_info('t')",
            "SELECT * FROM json_each('[1, 2]')",
        ] {
            assert!(
                !Shape::of(&connection, sql, false).unwrap().repeats,
                "{sql}"
            );
        }
    }

    #[test]
    fn a_program_tells_what_sqlite_does_not_count() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE t(a); CREATE TEMP TABLE mine(a);
                 CREATE VIEW counted AS SELECT count(*) FROM t;
                 CREATE VIRTUAL TABLE words USING fts5(word);
                 CREATE VIEW found AS SELECT * FROM words;",
            )
            .unwrap();
        for (sql, reads, counts, long) in [
            ("SELECT * FROM t", true, false, false),
            ("SELECT count(*) FROM t WHERE a = 1", true, false, false),
            ("SELECT count(*)", false, false, false),
            ("SELECT * FROM mine", false, false, false),
            ("SELECT count(*) FROM t", true, true, false),
            ("SELECT * FROM counted", true, true, false),
            ("SELECT count(*) FROM mine", false, false, true),
            ("SELECT * FROM words", true, false, true),
            ("SELECT * FROM t, found", true, false, true),
        ] {
            let shape = Shape::of(&connection, sql, false).unwrap();
            let found = (shape.reads, shape.counts, shape.long);
            assert_eq!(found, (reads, counts, long), "{sql}");
            assert_eq!(shape.locks, sql != "SELECT count(*)", "{sql}");
        }
    }

    #[test]
    fn asking_about_a_query_keeps_the_number_of_changes() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch("CREATE TABLE t(a); INSERT INTO t VALUES (1), (2)")
            .unwrap();
        for sql in [
            "SELECT * FROM t",
            "SELECT changes()",
            "SELECT max(a) FROM t GROUP BY a",
        ] {
            Shape::of(&connection, sql, false).unwrap();
            assert_eq!(connection.changes(), 2, "{sql}");
        }
    }

    #[test]
    fn only_a_statement_without_a_walk_over_a_table_is_bounded() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "PRAGMA foreign_keys = 1;
                 CREATE TABLE u(id INTEGER PRIMARY KEY, email TEXT UNIQUE, name TEXT, age);
                 CREATE INDEX u_name ON u(name);
                 CREATE TABLE p(id INTEGER PRIMARY KEY AUTOINCREMENT, u REFERENCES u(id), t);
                 CREATE TABLE a(x); CREATE TABLE log(x);
                 CREATE TRIGGER g AFTER INSERT ON a BEGIN INSERT INTO log SELECT x FROM a; END;",
            )
            .unwrap();
        for (sql, scattered) in [
            ("INSERT INTO log VALUES (?)", 0),
            ("INSERT INTO log VALUES (1), (2), (3)", 0),
            ("INSERT INTO p(u, t) VALUES (?, ?)", 1),
            ("INSERT INTO u VALUES (?, ?, ?, ?)", 3),
            ("INSERT OR REPLACE INTO log VALUES (?)", 0),
            ("UPDATE u SET age = age + 1 WHERE id = ?", 1),
            ("UPDATE u SET age = ? WHERE email = ?", 2),
            ("DELETE FROM log WHERE rowid = 4", 1),
            ("SELECT * FROM u WHERE id = ?", 0),
            ("SELECT * FROM u WHERE email = ? LIMIT 1", 0),
        ] {
            let shape = Shape::of(&connection, sql, true).unwrap();
            assert!(shape.bounded, "{sql}");
            assert!(shape.scattered >= scattered.min(1), "{sql}: {shape:?}");
        }
        for sql in [
            "INSERT INTO log SELECT id FROM u",
            "INSERT INTO a VALUES (1)",
            "UPDATE u SET age = 1",
            "UPDATE u SET age = 1 WHERE age = 2",
            "UPDATE u SET age = 1 WHERE name = 'a'",
            "DELETE FROM log",
            "DELETE FROM u WHERE id = 1",
            "SELECT count(*) FROM u",
            "SELECT * FROM u",
            "SELECT * FROM u WHERE name = 'a'",
            "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x + 1 FROM n WHERE x < 9) SELECT x FROM n",
            "INSERT INTO log WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x + 1 FROM n) SELECT x FROM n",
            "UPDATE u SET age = 1 WHERE id IN (WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x + 1 FROM n) SELECT x FROM n)",
        ] {
            assert!(!Shape::of(&connection, sql, true).unwrap().bounded, "{sql}");
        }
    }
}
