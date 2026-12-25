use super::{CONNECTION, DEFERRED, LAST, SCHEMA};

/// The pragmas that `Database::session` does not look at: those that belong
/// to the file, only read, do something once, or hold for the process.
const OTHERS: &[&str] = &[
    "application_id",
    "case_sensitive_like", // repeated through LIKE
    "collation_list",
    "compile_options",
    "data_version",
    "database_list",
    "default_cache_size",
    "foreign_key_check",
    "foreign_key_list",
    "freelist_count",
    "function_list",
    "hard_heap_limit",
    "incremental_vacuum",
    "index_info",
    "index_list",
    "index_xinfo",
    "integrity_check",
    "lock_proxy_file", // only macOS has it, where it belongs to the file
    "locking_mode",    // refused when exclusive
    "module_list",
    "optimize",
    "page_count",
    "pragma_list",
    "quick_check",
    "schema_version",
    "shrink_memory",
    "soft_heap_limit",
    "table_info",
    "table_list",
    "table_xinfo",
    "temp_store_directory",
    "user_version",
    "wal_checkpoint",
];

#[test]
fn every_pragma_is_repeated_or_known_not_to_be() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    let mut statement = connection.prepare("PRAGMA pragma_list").unwrap();
    let names: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(names.len() > 50);
    for name in &names {
        let name = name.as_str();
        let lists = [CONNECTION, SCHEMA, LAST, &[DEFERRED], OTHERS];
        assert!(lists.iter().any(|list| list.contains(&name)), "{name}");
    }
    for name in [CONNECTION, SCHEMA, LAST].concat() {
        assert!(names.iter().any(|known| known == name), "{name}");
    }
}
