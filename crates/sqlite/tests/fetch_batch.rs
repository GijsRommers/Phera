//! `fetch_batch` reads several rows in one thread hop; a short batch means
//! the cursor is exhausted.

use phera_sqlite::{Cell, Database};

#[test]
fn fetch_batch_reads_up_to_the_limit_and_reports_exhaustion() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let database = Database::open(":memory:".into(), 6, 0).await.unwrap();
            database
                .exec("CREATE TABLE t(x); INSERT INTO t VALUES (1),(2),(3),(4),(5)".into())
                .await
                .unwrap();

            let cursor = database
                .prepare("SELECT x FROM t ORDER BY x".into())
                .await
                .unwrap();
            let execution = cursor.execute(Vec::new()).await.unwrap();
            // Execute returns the first row; the cursor stays open.
            assert!(matches!(execution.first.unwrap()[0], Cell::Integer(1)));

            // A batch of 2 reads rows 2 and 3.
            let batch = cursor.fetch_batch(2).await.unwrap();
            assert_eq!(batch.len(), 2);
            assert!(matches!(batch[0][0], Cell::Integer(2)));
            assert!(matches!(batch[1][0], Cell::Integer(3)));

            // A batch of 64 reads the remaining rows (4 and 5): shorter than
            // the limit, so the cursor is exhausted.
            let batch = cursor.fetch_batch(64).await.unwrap();
            assert_eq!(batch.len(), 2);
            assert!(matches!(batch[0][0], Cell::Integer(4)));
            assert!(matches!(batch[1][0], Cell::Integer(5)));

            // The cursor is done; another batch returns nothing.
            let batch = cursor.fetch_batch(64).await.unwrap();
            assert!(batch.is_empty());

            // Single fetches still work after batch fetches.
            let cursor = database
                .prepare("SELECT x FROM t ORDER BY x".into())
                .await
                .unwrap();
            cursor.execute(Vec::new()).await.unwrap();
            assert!(matches!(
                cursor.fetch().await.unwrap().unwrap()[0],
                Cell::Integer(2)
            ));
            let rest = cursor.fetch_all().await.unwrap();
            assert_eq!(rest.len(), 3);

            database.close().await.unwrap();
        });
}

#[test]
fn fetch_batch_on_exhausted_or_unexecuted_cursor_returns_empty() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let database = Database::open(":memory:".into(), 6, 0).await.unwrap();
            database
                .exec("CREATE TABLE t(x); INSERT INTO t VALUES (1)".into())
                .await
                .unwrap();

            // Never executed: the outer loop answers an empty batch.
            let cursor = database.prepare("SELECT x FROM t".into()).await.unwrap();
            assert!(cursor.fetch_batch(8).await.unwrap().is_empty());

            // Executed with no rows: also empty.
            let cursor = database
                .prepare("SELECT x FROM t WHERE x > 99".into())
                .await
                .unwrap();
            cursor.execute(Vec::new()).await.unwrap();
            assert!(cursor.fetch_batch(8).await.unwrap().is_empty());

            // Exhausted by fetch_all: empty.
            let cursor = database.prepare("SELECT x FROM t".into()).await.unwrap();
            cursor.execute(Vec::new()).await.unwrap();
            cursor.fetch_all().await.unwrap();
            assert!(cursor.fetch_batch(8).await.unwrap().is_empty());

            database.close().await.unwrap();
        });
}

#[test]
fn fetch_batch_preserves_cell_types_across_rows() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let database = Database::open(":memory:".into(), 6, 0).await.unwrap();
            database
                .exec(
                    "CREATE TABLE t(a, b, c); \
                     INSERT INTO t VALUES (1, 'one', X'FF'), (2.5, NULL, 'three')"
                        .into(),
                )
                .await
                .unwrap();

            let cursor = database
                .prepare("SELECT a, b, c FROM t".into())
                .await
                .unwrap();
            cursor.execute(Vec::new()).await.unwrap();
            let batch = cursor.fetch_batch(8).await.unwrap();
            assert_eq!(batch.len(), 1);
            let row = &batch[0];
            assert!(matches!(row[0], Cell::Real(v) if v == 2.5));
            assert!(matches!(row[1], Cell::Null));
            assert!(matches!(&row[2], Cell::Text(t) if t == b"three"));

            database.close().await.unwrap();
        });
}
