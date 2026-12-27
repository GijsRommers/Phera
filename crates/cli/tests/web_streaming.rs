//! A real client reads `flush()` output while its PHP request is still running.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use http_body_util::{BodyExt, Empty};
use hyper::body::Bytes;
use hyper_util::rt::{TokioExecutor, TokioIo};
use phera_extension_api::testing::serve::Server;
use tempfile::TempDir;

const WAIT_FOR_CLIENT: &str = r#"<?php
function wait_for_client(): void {
    for ($left = 500; $left > 0; --$left) {
        if (file_exists(__DIR__ . '/continue')) return;
        usleep(10000);
    }
    throw new RuntimeException('client never continued');
}
"#;

fn serve(script: &str) -> (TempDir, Server) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("index.php"), script).unwrap();
    let server = Server::start(Path::new(env!("CARGO_BIN_EXE_phera")), root.path(), 1, &[]);
    (root, server)
}

fn start_request(server: &Server, target: &str) -> BufReader<TcpStream> {
    let mut stream = TcpStream::connect(&server.address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    write!(
        stream,
        "GET {target} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    BufReader::new(stream)
}

fn head(client: &mut impl BufRead) -> String {
    let mut head = String::new();
    loop {
        let mut line = String::new();
        assert_ne!(client.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            return head.to_ascii_lowercase();
        }
        head.push_str(&line);
    }
}

fn chunk(client: &mut impl BufRead) -> Vec<u8> {
    let mut size = String::new();
    client.read_line(&mut size).unwrap();
    let size = usize::from_str_radix(size.trim_end(), 16).unwrap();
    let mut bytes = vec![0; size];
    client.read_exact(&mut bytes).unwrap();
    let mut end = [0; 2];
    client.read_exact(&mut end).unwrap();
    assert_eq!(&end, b"\r\n");
    bytes
}

#[test]
fn the_first_flush_sends_headers_and_body_over_http1() {
    for (mode, put_first, first) in [
        ("explicit", "echo 'first'; flush();", &b"first"[..]),
        (
            "implicit",
            "ob_implicit_flush(); echo 'first';",
            &b"first"[..],
        ),
        (
            "ob-flush",
            "ob_start(); echo 'first'; ob_flush();",
            &b"first"[..],
        ),
        (
            "ob-end-flush",
            "ob_start(); echo 'first'; ob_end_flush();",
            &b"first"[..],
        ),
        ("head", "flush();", &b""[..]),
    ] {
        let script = format!(
            r#"{WAIT_FOR_CLIENT}
header('X-Stage: early');
header_register_callback(fn () => header('X-Callback: ran'));
{put_first}
wait_for_client();
echo headers_sent() ? 'sent' : 'open';
header('X-Stage: late');
"#
        );
        let (root, server) = serve(&script);
        let mut client = start_request(&server, "/");
        let headers = head(&mut client);
        assert!(headers.starts_with("http/1.1 200"), "{mode}: {headers}");
        assert!(headers.contains("x-stage: early\r\n"), "{mode}: {headers}");
        assert!(headers.contains("x-callback: ran\r\n"), "{mode}: {headers}");
        assert!(
            headers.contains("transfer-encoding: chunked\r\n"),
            "{mode}: {headers}"
        );
        if !first.is_empty() {
            assert_eq!(chunk(&mut client), first, "{mode}");
        }
        std::fs::write(root.path().join("continue"), "").unwrap();
        assert_eq!(chunk(&mut client), b"sent", "{mode}");
        assert!(chunk(&mut client).is_empty(), "{mode}");
    }
}

#[test]
fn a_buffered_response_keeps_its_exact_length() {
    let (_root, server) = serve("<?php ob_start(); ob_start(); echo 'buffered'; ob_flush();");
    let response = server.get_one("/");
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(!head.contains("transfer-encoding:"));
    assert!(head.contains("content-length: 8"));
    assert_eq!(body, "buffered");
}

#[tokio::test(flavor = "current_thread")]
async fn flush_sends_data_frames_over_http2() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let (root, server) = serve(&format!(
            r#"{WAIT_FOR_CLIENT}
echo $_SERVER['SERVER_PROTOCOL'], ' ', $_SERVER['HTTP_HOST'];
flush();
wait_for_client();
echo 'done';
"#
        ));
        let socket = tokio::net::TcpStream::connect(&server.address)
            .await
            .unwrap();
        let (mut client, connection) =
            hyper::client::conn::http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
                .await
                .unwrap();
        let connection = tokio::spawn(connection);
        let request = hyper::Request::get(format!("http://{}/", server.address))
            .body(Empty::<Bytes>::new())
            .unwrap();
        let response = client.send_request(request).await.unwrap();
        assert_eq!(response.version(), hyper::Version::HTTP_2);
        assert!(response.headers().get("transfer-encoding").is_none());
        assert!(response.headers().get("content-length").is_none());
        let mut body = response.into_body();

        let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
        assert_eq!(first, format!("HTTP/2.0 {}", server.address));
        std::fs::write(root.path().join("continue"), "").unwrap();
        assert_eq!(body.collect().await.unwrap().to_bytes(), "done");
        connection.abort();
    })
    .await
    .expect("the first frame arrived while PHP was waiting for the client");
}

#[test]
fn finish_closes_the_response_and_keeps_the_script_running() {
    let (root, server) = serve(&format!(
        r#"{WAIT_FOR_CLIENT}
ob_start(fn ($body, $flags) => "$body:$flags");
echo 'response';
$finish = $_GET['function'];
$started = $finish();
wait_for_client();
echo 'late output';
register_shutdown_function(function () use ($started, $finish) {{
    $report = [$started, $finish(), ob_get_level(), headers_sent(), connection_status()];
    file_put_contents(__DIR__ . '/status', json_encode($report));
}});
"#
    ));
    for function in ["fastcgi_finish_request", "litespeed_finish_request"] {
        let status = root.path().join("status");
        let marker = root.path().join("continue");
        let response = server.get_one(&format!("/?function={function}"));
        assert_eq!(response.split_once("\r\n\r\n").unwrap().1, "response:9");
        assert!(!status.exists());
        std::fs::write(&marker, "").unwrap();
        assert_eq!(wait_for_file(&status), "[true,false,0,true,0]");
        std::fs::remove_file(status).unwrap();
        std::fs::remove_file(marker).unwrap();
    }
}

#[test]
fn an_output_handler_exception_escapes_an_early_finish() {
    let (root, server) = serve(&format!(
        r#"{WAIT_FOR_CLIENT}
ob_start(fn ($body) => "outer[$body]");
ob_start(fn () => throw new RuntimeException('handler'));
echo 'response';
try {{
    fastcgi_finish_request();
}} catch (RuntimeException $error) {{
    wait_for_client();
    $report = [$error->getMessage(), ob_get_level(), headers_sent(), $error->getTrace()[1]['function']];
    file_put_contents(__DIR__ . '/status', json_encode($report));
}}
echo 'late output';
"#
    ));
    let response = server.get_one("/");
    assert_eq!(response.split_once("\r\n\r\n").unwrap().1, "response");
    std::fs::write(root.path().join("continue"), "").unwrap();
    assert_eq!(
        wait_for_file(&root.path().join("status")),
        r#"["handler",0,true,"fastcgi_finish_request"]"#
    );
}

#[test]
fn a_disconnected_client_is_observed_at_the_next_transport_write() {
    for (streaming, flush_after_disconnect, ignore) in [
        (true, false, false),
        (true, false, true),
        (false, false, false),
        (false, true, false),
    ] {
        let (root, server) = serve(&format!(
            r#"{WAIT_FOR_CLIENT}
ignore_user_abort({ignore});
class ConnectionProbe {{
    function __destruct() {{
        file_put_contents(__DIR__ . '/destructor', (string) connection_status());
    }}
}}
$probe = new ConnectionProbe();
register_shutdown_function(function () {{
    file_put_contents(__DIR__ . '/status', (string) connection_status());
}});
if ({streaming}) {{
    echo 'first';
    flush();
}}
file_put_contents(__DIR__ . '/waiting', 'ready');
wait_for_client();
usleep(150000);
file_put_contents(__DIR__ . '/before', (string) connection_status());
echo 'after the client left';
if ({flush_after_disconnect}) flush();
file_put_contents(__DIR__ . '/after', (string) connection_aborted());
"#
        ));
        let mut client = start_request(&server, "/");
        if streaming {
            assert!(head(&mut client).contains("transfer-encoding: chunked"));
            assert_eq!(chunk(&mut client), b"first");
        }
        assert_eq!(wait_for_file(&root.path().join("waiting")), "ready");
        client.get_ref().shutdown(Shutdown::Both).unwrap();
        drop(client);
        std::fs::write(root.path().join("continue"), "").unwrap();
        let aborted = streaming || flush_after_disconnect;
        let status = if aborted { "1" } else { "0" };
        assert_eq!(wait_for_file(&root.path().join("status")), status);
        assert_eq!(wait_for_file(&root.path().join("destructor")), status);
        assert_eq!(wait_for_file(&root.path().join("before")), "0");
        let after = root.path().join("after");
        if ignore || !aborted {
            assert_eq!(wait_for_file(&after), status);
        } else {
            assert!(!after.exists());
        }
    }
}

/// Notes which requests start. The one named `hold` runs until `continue`.
const WORK: &str = r#"
function work(string $name): string {
    if ($name === 'hold') {
        file_put_contents(__DIR__ . '/waiting', 'ready');
        wait_for_client();
        file_put_contents(__DIR__ . '/finished', 'yes');
    } else {
        file_put_contents(__DIR__ . '/started', "$name\n", FILE_APPEND);
    }
    return "did $name";
}
"#;

/// One request holds the only place. The others wait, and some of their
/// clients leave; the client of the running request leaves as well.
#[test]
fn a_waiting_request_whose_client_left_does_not_start() {
    let classic = format!("{WAIT_FOR_CLIENT}{WORK}echo work($_GET['name']);");
    let router = format!(
        r#"{WAIT_FOR_CLIENT}{WORK}
$router = new Phera\Http\Router();
$router->get('/', fn ($request) => work($request->query('name')));
return $router;
"#
    );
    for (mode, script, target) in [("classic", classic, ""), ("router", router, "index.php")] {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.php"), script).unwrap();
        let server = serve_one_at_a_time(&root.path().join(target));
        let running = start_request(&server, "/?name=hold");
        assert_eq!(wait_for_file(&root.path().join("waiting")), "ready");
        let mut staying = Vec::new();
        for number in 0..8 {
            let client = start_request(&server, &format!("/?name={number}"));
            // The server has the request before its client can leave.
            std::thread::sleep(Duration::from_millis(20));
            if number % 2 == 0 {
                staying.push((number, client));
            }
        }
        drop(running);
        std::thread::sleep(Duration::from_millis(100));
        std::fs::write(root.path().join("continue"), "").unwrap();

        for (number, mut client) in staying {
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            assert!(
                response.ends_with(&format!("did {number}")),
                "{mode}: {response}"
            );
        }
        assert_eq!(
            wait_for_file(&root.path().join("finished")),
            "yes",
            "{mode}"
        );
        assert!(
            server.get_one("/?name=last").ends_with("did last"),
            "{mode}"
        );
        let started = wait_for_file(&root.path().join("started"));
        assert_eq!(started, "0\n2\n4\n6\nlast\n", "{mode}");
    }
}

/// The same with streams of one connection that stays open.
#[tokio::test(flavor = "current_thread")]
async fn a_waiting_http2_stream_that_was_reset_does_not_start() {
    tokio::time::timeout(Duration::from_secs(20), reset_waiting_http2_streams())
        .await
        .expect("every request that was not reset got its answer");
}

async fn reset_waiting_http2_streams() {
    let root = tempfile::tempdir().unwrap();
    let script = format!("{WAIT_FOR_CLIENT}{WORK}echo work($_GET['name']);");
    std::fs::write(root.path().join("index.php"), script).unwrap();
    let server = serve_one_at_a_time(root.path());
    let socket = tokio::net::TcpStream::connect(&server.address)
        .await
        .unwrap();
    let (client, connection) =
        hyper::client::conn::http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
            .await
            .unwrap();
    let connection = tokio::spawn(connection);
    let start = |name: &str| {
        let request = hyper::Request::get(format!("http://{}/?name={name}", server.address))
            .body(Empty::<Bytes>::new())
            .unwrap();
        let mut client = client.clone();
        tokio::spawn(async move {
            let response = client.send_request(request).await.unwrap();
            response.into_body().collect().await.unwrap().to_bytes()
        })
    };
    let running = start("hold");
    while !root.path().join("waiting").exists() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let mut staying = Vec::new();
    for number in 0..4 {
        let stream = start(&number.to_string());
        tokio::time::sleep(Duration::from_millis(30)).await;
        if number % 2 == 0 {
            staying.push((number, stream));
        } else {
            stream.abort();
        }
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    std::fs::write(root.path().join("continue"), "").unwrap();
    assert_eq!(running.await.unwrap(), "did hold");
    for (number, stream) in staying {
        assert_eq!(stream.await.unwrap(), format!("did {number}"));
    }
    assert_eq!(start("last").await.unwrap(), "did last");
    let started = std::fs::read_to_string(root.path().join("started")).unwrap();
    assert_eq!(started, "0\n2\nlast\n");
    connection.abort();
}

fn serve_one_at_a_time(target: &Path) -> Server {
    Server::start_with(
        Path::new(env!("CARGO_BIN_EXE_phera")),
        target,
        1,
        &[],
        &["--max-active-requests", "1"],
        Stdio::null(),
    )
}

fn wait_for_file(path: &Path) -> String {
    let until = Instant::now() + Duration::from_secs(8);
    loop {
        if let Ok(text) = std::fs::read_to_string(path)
            && !text.is_empty()
        {
            return text;
        }
        assert!(Instant::now() < until, "{} was not written", path.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}
