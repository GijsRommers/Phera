//! Exercise the last connection to a file, with no overlapping Phera session.
use super::{Connection, Database, idle_workers};
use crate::Cell;
use std::time::{Duration, Instant};

async fn wait_for_reader(path: &str) {
    // Drop sends a finalization request. Wait for the worker to finish it
    // before checking lock release or attempting to reuse the same handle.
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if idle_workers().lock().unwrap().workers.iter().any(|worker| {
            worker
                .cached_key
                .as_ref()
                .is_some_and(|(file, _, _)| file == path)
        }) {
            return;
        }
        assert!(Instant::now() < deadline, "reader did not park");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

#[test]
fn parked_reader_releases_cursor_and_reopens_changed_files() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let directory = tempfile::tempdir().unwrap();
            let file = directory.path().join("data.sqlite");
            let path = file.to_str().unwrap();
            let writer = Connection::open(path).unwrap();
            writer.busy_timeout(Duration::ZERO).unwrap();
            writer
                .execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1), (2)")
                .unwrap();

            for _ in 0..2 {
                let db = Database::open(path.into(), 6, 0).await.unwrap();
                let stmt = db.prepare("SELECT * FROM t".into()).await.unwrap();
                assert!(matches!(
                    stmt.execute(vec![]).await.unwrap().first.unwrap()[0],
                    Cell::Integer(1)
                ));
                drop(stmt);
                drop(db);
                wait_for_reader(path).await;
            }
            writer
                .execute_batch(
                    "BEGIN EXCLUSIVE; ALTER TABLE t ADD COLUMN y TEXT;
                UPDATE t SET x = 8; COMMIT",
                )
                .unwrap();
            let db = Database::open(path.into(), 6, 0).await.unwrap();
            let stmt = db.prepare("SELECT * FROM t".into()).await.unwrap();
            assert_eq!(stmt.description.columns.len(), 2);
            assert!(matches!(
                stmt.execute(vec![]).await.unwrap().first.unwrap()[0],
                Cell::Integer(8)
            ));
            drop(stmt);
            drop(db);
            wait_for_reader(path).await;

            let replacement = directory.path().join("other.sqlite");
            Connection::open(&replacement)
                .unwrap()
                .execute_batch("CREATE TABLE other(z)")
                .unwrap();
            std::fs::rename(replacement, &file).unwrap();
            let db = Database::open(path.into(), 6, 0).await.unwrap();
            db.prepare("SELECT z FROM other".into()).await.unwrap();
            db.close().await.unwrap();
        });
}
