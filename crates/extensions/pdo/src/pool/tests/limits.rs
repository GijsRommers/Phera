//! FIFO admission, dropped futures, idle/lifetime retirement and dead sockets.

use std::time::Duration;

use phera_extension_api::Value;
use tokio::task::LocalSet;

use super::{TestPool, direct, id, isolation, options, rows, scalar, threads};

pub async fn fifo_timeout_cancellation(name: &'static str) {
    LocalSet::new()
        .run_until(async move {
            let pool = TestPool::new(name, options(1));
            let first = pool.connect().await;
            let error = pool.try_connect().await.err().unwrap();
            assert!(error.detail.contains("pool exhausted (limit 1)"));
            let mut waiters = Vec::new();
            let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
            for index in 0..8 {
                let pool = pool.clone();
                let sender = sender.clone();
                waiters.push(tokio::task::spawn_local(async move {
                    let _connection = pool.connect().await;
                    sender.send(index).unwrap();
                }));
                // Submit and poll each waiter before the next one joins the FIFO.
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            waiters.remove(3).abort();
            drop(first);
            for expected in [0, 1, 2, 4, 5, 6, 7] {
                assert_eq!(receiver.recv().await.unwrap(), expected);
            }
            for waiter in waiters {
                waiter.await.unwrap();
            }
            eprintln!("{name}: FIFO, cancelled waiter and wait timeout passed");
        })
        .await;
}

pub async fn interrupted_socket_is_retired(name: &'static str) {
    let mut observer = direct(name).await;
    threads::wait_for_socket_count(&mut observer, name, 0).await;
    let pool = TestPool::new(name, options(1));
    let mut connection = pool.connect().await;
    let original = id(&mut connection, name).await;
    isolation::dirty(&mut connection, name).await;
    assert_eq!(connection.transaction_state().await, Some(true));
    assert_eq!(threads::socket_count(&mut observer, name).await, 1);
    let query = if name == "pgsql" {
        "SELECT pg_sleep(0.3)"
    } else {
        "SELECT SLEEP(0.3)"
    };
    assert!(
        tokio::time::timeout(Duration::from_millis(50), rows(&mut connection, query))
            .await
            .is_err()
    );
    drop(connection);
    threads::wait_for_socket_count(&mut observer, name, 0).await;
    let mut next = pool.connect().await;
    assert_eq!(threads::socket_count(&mut observer, name).await, 1);
    assert_ne!(id(&mut next, name).await, original);
    assert_eq!(next.transaction_state().await, Some(false));
    isolation::clean(&mut next, name).await;
    eprintln!("{name}: interrupted socket closed and replacement has a clean session");
}

/// PostgreSQL goes on with the query of a request that was stopped. Its session
/// counts, so the next one starts after it.
pub async fn stopped_postgres_query_keeps_its_place() {
    let mut observer = direct("pgsql").await;
    let pool = TestPool::new("pgsql", options(1));
    let mut connection = pool.connect().await;
    let original = id(&mut connection, "pgsql").await;
    let query = rows(&mut connection, "SELECT pg_sleep(3)");
    assert!(
        tokio::time::timeout(Duration::from_millis(50), query)
            .await
            .is_err()
    );
    drop(connection);
    let running = format!("SELECT count(*) FROM pg_stat_activity WHERE pid = {original}");
    assert_eq!(scalar(&mut observer, &running).await, Value::Int(1));
    // The pool waits for two seconds.
    assert!(pool.try_connect().await.is_err());
    let mut next = pool.connect().await;
    assert_eq!(scalar(&mut observer, &running).await, Value::Int(0));
    assert_ne!(id(&mut next, "pgsql").await, original);
}

/// The server is still busy with the query of a request that was stopped. Its
/// session counts, so the next one starts after it. `SLEEP()` notices that its
/// client is gone after five seconds, and the pool waits for two.
pub async fn running_query_keeps_its_place(name: &'static str) {
    let mut observer = direct(name).await;
    let pool = TestPool::new(name, options(1));
    let mut connection = pool.connect().await;
    let original = id(&mut connection, name).await;
    let query = rows(&mut connection, "SELECT SLEEP(3)");
    assert!(
        tokio::time::timeout(Duration::from_millis(50), query)
            .await
            .is_err()
    );
    let running = format!(
        "SELECT count(*) FROM information_schema.PROCESSLIST \
         WHERE ID={original} AND INFO LIKE '%SLEEP%'"
    );
    assert_eq!(scalar(&mut observer, &running).await, Value::Int(1));
    drop(connection);
    let error = pool.try_connect().await.err().unwrap();
    assert!(
        error.detail.contains("(1 held by closing connections;"),
        "{}",
        error.detail
    );
    let mut next = pool.connect().await;
    assert_eq!(scalar(&mut observer, &running).await, Value::Int(0));
    assert_ne!(id(&mut next, name).await, original);
    eprintln!("{name}: a query that still runs keeps its place in the pool");
}

pub async fn expiry_and_killed(name: &'static str) {
    let pool = TestPool::new(name, options(1));
    let mut first = pool.connect().await;
    let original = id(&mut first, name).await;
    drop(first);
    tokio::time::sleep(Duration::from_millis(350)).await;
    let mut next = pool.connect().await;
    assert_ne!(id(&mut next, name).await, original, "idle expiry");
    drop(next);
    drop(pool);

    let mut settings = options(1);
    settings.idle = Duration::from_secs(20);
    settings.lifetime = Duration::from_millis(200);
    let pool = TestPool::new(name, settings);
    let mut first = pool.connect().await;
    let original = id(&mut first, name).await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    drop(first);
    let mut next = pool.connect().await;
    assert_ne!(
        id(&mut next, name).await,
        original,
        "borrowed lifetime expiry"
    );
    let idle_original = id(&mut next, name).await;
    drop(next);
    tokio::time::sleep(Duration::from_millis(450)).await;
    let mut next = pool.connect().await;
    assert_ne!(
        id(&mut next, name).await,
        idle_original,
        "idle lifetime expiry"
    );
    drop(next);
    drop(pool);

    settings.lifetime = Duration::from_secs(30);
    let pool = TestPool::new(name, settings);
    let mut first = pool.connect().await;
    let original = id(&mut first, name).await;
    drop(first);
    // Wait beyond the cheap-health-check threshold, without idle expiry.
    tokio::time::sleep(Duration::from_millis(3100)).await;
    let mut killer = direct(name).await;
    if name == "pgsql" {
        rows(
            &mut killer,
            &format!("SELECT pg_terminate_backend({original})"),
        )
        .await;
    } else {
        killer
            .run_unprepared(&format!("KILL {original}"))
            .await
            .unwrap();
    }
    let mut replacement = pool.connect().await;
    assert_ne!(
        id(&mut replacement, name).await,
        original,
        "killed idle socket replaced"
    );
    let borrowed_id = id(&mut replacement, name).await;
    if name == "pgsql" {
        rows(
            &mut killer,
            &format!("SELECT pg_terminate_backend({borrowed_id})"),
        )
        .await;
    } else {
        killer
            .run_unprepared(&format!("KILL {borrowed_id}"))
            .await
            .unwrap();
    }
    drop(replacement);
    let mut after_reset_failure = pool.connect().await;
    assert_ne!(
        id(&mut after_reset_failure, name).await,
        borrowed_id,
        "failed reset discarded socket"
    );
}
