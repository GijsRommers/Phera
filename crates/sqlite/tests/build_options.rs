//! The connections of all workers share no lock of SQLite.

use rusqlite::Connection;

fn options() -> Vec<String> {
    let connection = Connection::open_in_memory().unwrap();
    let mut statement = connection.prepare("PRAGMA compile_options").unwrap();
    let options = statement.query_map([], |row| row.get(0)).unwrap();
    options.collect::<Result<_, _>>().unwrap()
}

/// A build that sets `LIBSQLITE3_FLAGS` itself would lose the options of
/// `.cargo/config.toml`, and nothing but the speed of a busy server tells.
#[test]
fn sqlite_counts_no_memory_of_the_process() {
    let options = options();
    let has = |name: &str| options.iter().any(|option| option == name);
    assert!(has("DEFAULT_MEMSTATUS=0"), "{options:?}");
    assert!(!has("ENABLE_MEMORY_MANAGEMENT"), "{options:?}");
}

/// The list next to the README is of this build. It leaves out what the
/// compiler and the platform decide.
#[test]
fn the_list_of_options_is_that_of_this_build() {
    const PLATFORM: [&str; 5] = [
        "ATOMIC_INTRINSICS",
        "COMPILER",
        "HAVE_ISNAN",
        "MAX_MMAP_SIZE",
        "MUTEX_",
    ];
    let is_ours = |option: &&str| !PLATFORM.iter().any(|name| option.starts_with(name));
    let options = options();
    let built: Vec<_> = options.iter().map(String::as_str).filter(is_ours).collect();
    let listed: Vec<_> = include_str!("../phera-compile-options.txt")
        .lines()
        .skip(1)
        .take_while(|line| *line != "foreign_keys=0")
        .filter(is_ours)
        .collect();
    assert_eq!(built, listed);
}
