//! Graceful shutdown: in-flight requests finish, the port stops accepting.

mod common;

use std::future::Future;
use std::net::TcpStream;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use common::Client;
use phera_server::{Handler, HandlerFactory, Request, Response};

type Started = mpsc::Sender<tokio::sync::oneshot::Sender<()>>;

struct Slow(Started);

impl Handler for Slow {
    fn handle(&self, _request: Request) -> Pin<Box<dyn Future<Output = Response> + '_>> {
        Box::pin(async {
            let (finish, released) = tokio::sync::oneshot::channel();
            self.0.send(finish).unwrap();
            released.await.unwrap();
            Response::text(200, "done")
        })
    }
}

struct SlowFactory(Started);

impl HandlerFactory for SlowFactory {
    fn create(&self, _worker_index: usize) -> Rc<dyn Handler> {
        Rc::new(Slow(self.0.clone()))
    }
}

// Keep each request in its handler until shutdown closes the listener.
fn drain(
    server: &phera_server::ServerHandle,
    started: &mpsc::Receiver<tokio::sync::oneshot::Sender<()>>,
    count: usize,
) -> Duration {
    let requests: Vec<_> = (0..count)
        .map(|_| {
            started
                .recv_timeout(Duration::from_secs(5))
                .expect("request reached handler")
        })
        .collect();
    let start = Instant::now();
    thread::scope(|scope| {
        scope.spawn(|| server.shutdown());
        while TcpStream::connect(server.local_addr()).is_ok() {
            assert!(
                start.elapsed() < Duration::from_secs(3),
                "listener still open"
            );
            thread::sleep(Duration::from_millis(1));
        }
        for request in requests {
            request
                .send(())
                .expect("shutdown dropped an in-flight handler");
        }
    });
    start.elapsed()
}

#[test]
fn graceful_shutdown_completes_in_flight_requests() {
    let (tx, started) = mpsc::channel();
    let (server, addr) = common::start(SlowFactory(tx), 1, 64 * 1024);
    let mut client = Client::connect(addr);
    client.send("GET /first HTTP/1.1", &[], b"");
    started
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .send(())
        .unwrap();
    let first = client.read_response();
    assert_eq!(first.body, b"done");
    assert_ne!(first.header("connection"), Some("close"));

    client.send("GET /slow HTTP/1.1", &[], b"");

    let shutdown_took = drain(&server, &started, 1);
    assert!(
        shutdown_took < Duration::from_secs(3),
        "shutdown waited too long: {shutdown_took:?}"
    );

    // The in-flight request still got its response.
    let response = client.read_response();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"done");
    assert_eq!(response.header("connection"), Some("close"));

    // And the port has stopped accepting.
    assert!(
        TcpStream::connect(addr).is_err(),
        "port still accepts connections"
    );
}

#[test]
fn graceful_shutdown_completes_in_flight_requests_multi_worker() {
    let (tx, started) = mpsc::channel();
    let (server, addr) = common::start(SlowFactory(tx), 2, 64 * 1024);

    // Keep 2 idle keep-alive connections open alongside 4 in-flight slow
    // requests spread across both workers.
    let _idle: Vec<Client> = (0..2).map(|_| Client::connect(addr)).collect();
    let mut in_flight: Vec<Client> = (0..4).map(|_| Client::connect(addr)).collect();
    for client in &mut in_flight {
        client.send("GET /slow HTTP/1.1", &[], b"");
    }

    let shutdown_took = drain(&server, &started, in_flight.len());
    assert!(
        shutdown_took < Duration::from_secs(3),
        "multi-worker shutdown waited too long: {shutdown_took:?}"
    );

    for client in &mut in_flight {
        let response = client.read_response();
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"done");
        assert_eq!(response.header("connection"), Some("close"));
    }

    assert!(
        TcpStream::connect(addr).is_err(),
        "port still accepts connections after multi-worker shutdown"
    );
}

#[test]
fn graceful_shutdown_idle_multi_worker_server() {
    let (server, addr) = common::start(SlowFactory(mpsc::channel().0), 2, 64 * 1024);
    let start = Instant::now();
    server.shutdown();
    let shutdown_took = start.elapsed();
    assert!(
        shutdown_took < Duration::from_secs(2),
        "idle multi-worker shutdown waited too long: {shutdown_took:?}"
    );
    assert!(
        TcpStream::connect(addr).is_err(),
        "port still accepts connections after idle multi-worker shutdown"
    );
}
