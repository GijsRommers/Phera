//! Keep-alive: two requests over one connection.

mod common;

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use common::Client;
use phera_server::{Handler, HandlerFactory, Request, Response};

struct Routes;

impl Handler for Routes {
    fn handle(&self, request: Request) -> Pin<Box<dyn Future<Output = Response> + '_>> {
        Box::pin(async move { Response::text(200, &format!("path={}", request.path)) })
    }
}

struct RoutesFactory;

impl HandlerFactory for RoutesFactory {
    fn create(&self, _worker_index: usize) -> Rc<dyn Handler> {
        Rc::new(Routes)
    }
}

#[test]
fn two_requests_on_one_connection() {
    let (server, addr) = common::start(RoutesFactory, 2, 64 * 1024);
    let mut client = Client::connect(addr);

    let first = client.request("GET /one HTTP/1.1", &[], b"");
    assert_eq!(first.status, 200);
    assert_eq!(first.body, b"path=/one");
    assert_ne!(first.header("connection"), Some("close"));

    let second = client.request("GET /two HTTP/1.1", &[], b"");
    assert_eq!(second.status, 200);
    assert_eq!(second.body, b"path=/two");

    server.shutdown();
}

#[test]
fn keepalive_sheds_with_connection_close_at_threshold() {
    let config = phera_server::ServerConfig {
        workers: 1,
        keepalive_shed_at: Some(2),
        ..common::test_config()
    };
    let (server, addr) = common::start_with(RoutesFactory, config);

    // 1 active connection (< 2): stays keep-alive.
    let mut first = Client::connect(addr);
    let r1 = first.request("GET /one HTTP/1.1", &[], b"");
    assert_eq!(r1.status, 200);
    assert_ne!(r1.header("connection"), Some("close"));

    // 2 active connections (>= 2): emits Connection: close so sockets drain.
    let mut second = Client::connect(addr);
    let r2 = second.request("GET /two HTTP/1.1", &[], b"");
    assert_eq!(r2.status, 200);
    assert_eq!(r2.header("connection"), Some("close"));

    drop(second);
    server.shutdown();
}

#[test]
fn streamed_chunks_preserve_framing_and_handler_close() {
    use phera_server::ResponseWriter;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    struct Stream;
    impl HandlerFactory for Stream {
        fn create(&self, _: usize) -> Rc<dyn Handler> {
            Rc::new(Stream)
        }
    }
    impl Handler for Stream {
        fn handle(&self, _: Request) -> Pin<Box<dyn Future<Output = Response> + '_>> {
            Box::pin(async {
                let response = Response::new(200)
                    .with_header("Connection", "keep-alive")
                    .with_header("Date", "Sun, 06 Nov 1994 08:49:37 GMT")
                    .with_header("cOnNeCtIoN", "foo, CLOSE")
                    .with_header("Content-Length", "999");
                let writer = ResponseWriter::take_current()
                    .unwrap()
                    .stream(response)
                    .unwrap();
                assert!(writer.write(b"abcdefghijk".to_vec()).await);
                assert!(writer.write(b"xyz".to_vec()).await);
                writer.finish();
                Response::new(200)
            })
        }
    }

    let (server, addr) = common::start(Stream, 1, 64 * 1024);
    let mut socket = TcpStream::connect(addr).unwrap();
    socket
        .write_all(b"GET / HTTP/1.1\r\nHost: test\r\n\r\n")
        .unwrap();
    let mut wire = String::new();
    socket.read_to_string(&mut wire).unwrap();
    assert_eq!(
        wire,
        concat!(
            "HTTP/1.1 200 OK\r\nDate: Sun, 06 Nov 1994 08:49:37 GMT\r\n",
            "transfer-encoding: chunked\r\nconnection: close\r\n\r\n",
            "b\r\nabcdefghijk\r\n3\r\nxyz\r\n0\r\n\r\n"
        )
    );
    server.shutdown();
}

#[test]
fn pipelined_head_and_gathered_bodies_stay_delimited() {
    struct Payload;
    impl HandlerFactory for Payload {
        fn create(&self, _: usize) -> Rc<dyn Handler> {
            Rc::new(Payload)
        }
    }
    impl Handler for Payload {
        fn handle(&self, request: Request) -> Pin<Box<dyn Future<Output = Response> + '_>> {
            Box::pin(async move {
                let size = request.path[1..].parse::<usize>().unwrap();
                Response::new(200)
                    .with_header("Content-Length", "1")
                    .with_body(vec![0xff; size])
            })
        }
    }

    let (server, addr) = common::start(Payload, 1, 64 * 1024);
    let mut client = Client::connect(addr);
    client.send("HEAD /16384 HTTP/1.1", &[], b"");
    let sizes = [4096, 16000, 16384, 32768, 65536, 7];
    for size in sizes {
        client.send(&format!("GET /{size} HTTP/1.1"), &[], b"");
    }
    let head = client.read_response_head();
    assert_eq!(head.header("content-length"), Some("16384"));
    for size in sizes {
        let response = client.read_response();
        assert_eq!(response.status, 200);
        assert_eq!(response.body, vec![0xff; size]);
    }
    server.shutdown();
}
