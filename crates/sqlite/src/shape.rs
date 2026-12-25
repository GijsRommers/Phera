//! Whether a statement does a bounded amount of work, read from its program:
//!
//! ```sql
//! UPDATE users SET name = ? WHERE id = ?     -- finds one row
//! UPDATE users SET name = ? WHERE email = ?  -- walks the table without an index
//! ```
//!
//! A writing statement cannot be interrupted inside a transaction, as SQLite
//! then rolls back all of it. So only one without loops over a table runs on
//! the PHP worker.

use rusqlite::Connection;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Shape {
    /// It has no loop over a table, no trigger and no virtual table.
    pub bounded: bool,
    /// The number of pages it can change at places that differ each time.
    pub scattered: u32,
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
    pub fn of(connection: &Connection, sql: &str) -> rusqlite::Result<Self> {
        let mut statement = connection.prepare(&format!("EXPLAIN {sql}"))?;
        let mut rows = statement.raw_query();
        // The table that AUTOINCREMENT searches has a row for each table.
        let mut sequence = None;
        // Cursors on tables that the statement itself fills.
        let mut own: u64 = 0;
        let mut written = 0;
        let mut appends = 0;
        while let Some(row) = rows.next()? {
            let name = row.get_ref(1)?.as_str().unwrap_or_default();
            let cursor: i64 = row.get(2)?;
            let bit = u32::try_from(cursor)
                .ok()
                .and_then(|cursor| 1_u64.checked_shl(cursor))
                .unwrap_or(0);
            match name {
                "OpenEphemeral" | "SorterOpen" => {
                    if bit == 0 {
                        return Ok(Self::default());
                    }
                    own |= bit;
                }
                "Next" | "Prev" | "SorterNext" | "SorterSort" | "Sort" | "SorterInsert"
                | "SorterData" | "SorterCompare" | "OpenDup"
                    if own & bit != 0 => {}
                // A recursive query takes rows off the table that it fills.
                "Delete" if own & bit == 0 => {}
                "OpenWrite" | "OpenRead" => {
                    let root: i64 = row.get(3)?;
                    if sequence.is_none() {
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
                _ => return Ok(Self::default()),
            }
        }
        Ok(Self {
            bounded: true,
            scattered: written - appends.min(written),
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
            let shape = Shape::of(&connection, sql).unwrap();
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
            assert!(!Shape::of(&connection, sql).unwrap().bounded, "{sql}");
        }
    }
}
