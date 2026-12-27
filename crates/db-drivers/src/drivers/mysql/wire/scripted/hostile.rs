//! A server that breaks the protocol, or that nobody can trust. The client
//! has to end with an error: without a panic, without waiting for ever, and
//! without room for bytes that never came.

use std::future::Future;
use std::time::Duration;

use base64::Engine as _;
use tokio::time::{Instant, timeout};

use super::*;
use crate::drivers::mysql::Mysql;
use crate::drivers::mysql::columns::{flag, mysql};
use crate::dsn::{DriverName, Dsn};

/// What a buffer has without any large packet.
const USUAL: usize = 64 * 1024;
const MORE_RESULTS: u16 = 8;

/// Packets as they travel, the first one with this number.
fn framed(packets: &[Vec<u8>], first: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for (number, packet) in packets.iter().enumerate() {
        let [a, b, c, _] = (packet.len() as u32).to_le_bytes();
        out.extend_from_slice(&[a, b, c, first.wrapping_add(number as u8)]);
        out.extend_from_slice(packet);
    }
    out
}

fn typed(name: &str, kind: u8, flags: u16, decimals: u8) -> Vec<u8> {
    let mut out = column(name, kind);
    let at = out.len() - 5;
    out[at..at + 2].copy_from_slice(&flags.to_le_bytes());
    out[at + 2] = decimals;
    out
}

/// A cell of every type in a binary row.
fn every_type() -> Vec<(Vec<u8>, &'static [u8])> {
    let unsigned = flag::UNSIGNED;
    let zeros = flag::UNSIGNED | flag::ZEROFILL;
    vec![
        (typed("tiny", kind::TINY, 0, 0), b"\xfb"),
        (typed("small", kind::SHORT, unsigned, 0), b"\xff\xff"),
        (typed("int", kind::LONG, 0, 0), b"\xfe\xff\xff\xff"),
        (typed("big", kind::LONGLONG, unsigned, 0), &[0xff; 8]),
        (typed("float", kind::FLOAT, 0, 31), b"\xcd\xcc\xcc\x3d"),
        (
            typed("double", kind::DOUBLE, 0, 31),
            &[0, 0, 0, 0, 0, 0, 0xf0, 0x3f],
        ),
        (typed("date", kind::DATE, 0, 0), b"\x04\xe8\x07\x05\x01"),
        (
            typed("at", kind::DATETIME, 0, 6),
            b"\x0b\xe8\x07\x05\x01\x0c\x1e\x00\x40\xe2\x01\x00",
        ),
        (
            typed("time", kind::TIME, 0, 3),
            b"\x0c\x01\x22\x00\x00\x00\x16\x3b\x3b\x40\xe2\x01\x00",
        ),
        (typed("bits", kind::BIT, unsigned, 0), b"\x02\x01\x05"),
        (typed("price", kind::NEWDECIMAL, 0, 2), b"\x041.25"),
        (typed("text", kind::VAR_STRING, 0, 31), b"\x03abc"),
        (typed("year", kind::YEAR, zeros, 0), b"\xe8\x07"),
        (typed("filled", kind::LONG, zeros, 0), b"\x2a\0\0\0"),
    ]
}

/// What an honest server says to [`talk`]: the login, and the answer to each
/// command, which travels in frames when both sides compress.
fn conversation(capabilities: u32) -> (Vec<u8>, Vec<Vec<u8>>) {
    let ends_columns = capabilities & DEPRECATE_EOF == 0;
    let end = || match ends_columns {
        true => vec![0xfe, 0, 0, 2, 0],
        false => ok(0xfe, 0, 0, 2, ""),
    };
    let result = |columns: Vec<Vec<u8>>, rows: Vec<Vec<u8>>| {
        let mut packets = vec![vec![columns.len() as u8]];
        packets.extend(columns);
        if ends_columns {
            packets.push(end());
        }
        packets.extend(rows);
        packets.push(end());
        packets
    };
    let mut login = framed(&[greeting(capabilities, "mysql_native_password")], 0);
    login.extend(framed(&[ok(0, 0, 0, 2, "")], 2));

    let columns = vec![column("a", kind::LONG), column("b", kind::DOUBLE)];
    let rows = vec![b"\x02-7\xfb".to_vec(), b"\x0212\x030.5".to_vec()];
    let mut answers = vec![framed(&result(columns, rows), 1)];

    let cells = every_type();
    let count = cells.len() as u8;
    let definitions: Vec<_> = cells.iter().map(|(column, _)| column.clone()).collect();
    let mut prepared = vec![vec![0, 9, 0, 0, 0, count, 0, 1, 0, 0, 0, 0]];
    prepared.push(column("?", kind::VAR_STRING));
    if ends_columns {
        prepared.push(end());
    }
    prepared.extend(definitions.clone());
    if ends_columns {
        prepared.push(end());
    }
    answers.push(framed(&prepared, 1));

    let mut full = vec![0, 0, 0];
    cells.iter().for_each(|(_, bytes)| full.extend(*bytes));
    let empty = vec![0, 0xfc, 0xff];
    answers.push(framed(&result(definitions, vec![full, empty]), 1));
    answers.push(framed(&[ok(0, 1, 7, 2, "Records: 1")], 1));
    answers.push(framed(&[b"Uptime: 1".to_vec()], 1));
    (login, answers)
}

/// Uses every kind of command on a server that says `bytes`, whatever it is
/// asked: `login` of them at once, and the others after the first command.
/// Then it hangs up, or is silent.
async fn talk(bytes: &[u8], login: usize, compress: bool, silent: bool) -> Result<usize, DbError> {
    let (client, mut server) = tokio::io::duplex(1 << 20);
    let (first, others) = bytes.split_at(login.min(bytes.len()));
    let serve = async {
        server.write_all(first).await.expect("room for all of it");
        if !others.is_empty() {
            // The client can be waiting too, for more of a damaged login.
            let _ = timeout(Duration::from_secs(5), request(&mut server)).await;
            let _ = server.write_all(others).await;
        }
        if !silent {
            let _ = server.shutdown().await;
        }
        // The client hears nothing more, but can still write.
        std::future::pending::<()>().await;
    };
    tokio::select! {
        result = ask(client, compress) => result,
        () = serve => unreachable!("it stays"),
    }
}

/// Waits for the login, and for the start of a command.
async fn request(server: &mut tokio::io::DuplexStream) -> io::Result<()> {
    let mut header = [0; HEADER];
    server.read_exact(&mut header).await?;
    let [a, b, c, _] = header;
    let mut login = vec![0; u32::from_le_bytes([a, b, c, 0]) as usize];
    server.read_exact(&mut login).await?;
    server.read_u8().await.map(drop)
}

async fn ask(client: tokio::io::DuplexStream, compress: bool) -> Result<usize, DbError> {
    let options = MysqlOptions {
        compress,
        ..MysqlOptions::default()
    };
    let login = Login {
        account: Account {
            user: "app".into(),
            password: "secret".into(),
            database: "shop".into(),
        },
        host: "db",
        options: &options,
        charset: None,
        private: false,
    };
    let mut client = log_in(Box::new(client), login).await?;
    let mut cells = 0;
    let mut take = |rows: &RowBuffer| cells += rows.iter().map(<[Value]>::len).sum::<usize>();
    if let Head::Rows(columns) = client.query(b"SELECT a, b FROM t").await? {
        let decoder = Decoder::new(&columns, Format::Text, true);
        let mut values = RowBuffer::with_capacity(columns.len(), 0);
        let each = |row: &[u8]| decoder.row(row, &mut values);
        client.rows(usize::MAX, each).await?;
        take(&values);
    }
    let server = client.prepare(b"SELECT * FROM u WHERE a = ?").await?;
    let values = [Parameter::Bytes(b"x")];
    if let Head::Rows(columns) = client.execute(server.id, &values, &server.columns).await? {
        for column in columns.iter().filter_map(mysql) {
            let _ = (column.schema(), column.table(), column.original_name());
            let _ = (column.name(), column.type_name());
        }
        let decoder = Decoder::new(&columns, Format::Binary, true);
        let mut values = RowBuffer::with_capacity(columns.len(), 0);
        let each = |row: &[u8]| decoder.row(row, &mut values);
        client.rows(usize::MAX, each).await?;
        take(&values);
    }
    client.finish().await?;
    client.ping().await?;
    client.statistics().await?;
    client.close().await;
    Ok(cells)
}

/// The same, which has to end at once.
async fn ends<T>(work: impl Future<Output = T>) -> T {
    let ended = timeout(Duration::from_secs(20), work).await;
    ended.expect("the client waits for a server that is gone")
}

/// The conversations with every way to end columns, plain and compressed.
fn conversations() -> impl Iterator<Item = (bool, Vec<u8>, Vec<Vec<u8>>)> {
    let ways = [(ALL, false), (ALL & !DEPRECATE_EOF, false), (ALL, true)];
    ways.into_iter().map(|(capabilities, compress)| {
        let (login, answers) = conversation(capabilities);
        (compress, login, answers)
    })
}

/// The frames of an answer, which start with number 1.
fn compressed(answer: &[u8]) -> Vec<u8> {
    let mut compression = Compression::new();
    compression.encode(b"?").expect("the command");
    compression.encode(answer).expect("a frame").to_vec()
}

fn joined(login: &[u8], answers: &[Vec<u8>], compress: bool) -> Vec<u8> {
    let mut bytes = login.to_vec();
    for answer in answers {
        match compress {
            true => bytes.extend(compressed(answer)),
            false => bytes.extend(answer),
        }
    }
    bytes
}

#[tokio::test(start_paused = true)]
async fn a_server_can_hang_up_after_any_byte() {
    for (compress, login, answers) in conversations() {
        let bytes = joined(&login, &answers, compress);
        for end in 0..bytes.len() {
            let result = ends(talk(&bytes[..end], login.len(), compress, false)).await;
            let error = result.err().unwrap_or_else(|| panic!("{end} is enough"));
            assert_eq!(error.code, Some(2006), "{end}: {error:?}");
        }
        let cells = ends(talk(&bytes, login.len(), compress, false)).await;
        assert_eq!(cells.expect("nothing is wrong"), 4 + 2 * every_type().len());
    }
}

/// Every byte in turn gets the values that mean something: a length, NULL,
/// the end, an error.
#[tokio::test(start_paused = true)]
async fn any_byte_can_be_wrong() {
    let others = |byte: u8| {
        let near = [byte ^ 0x80, byte.wrapping_add(1), byte.wrapping_sub(1)];
        [0, 1, 0xfb, 0xfc, 0xfe, 0xff].into_iter().chain(near)
    };
    for (compress, login, mut answers) in conversations() {
        let bytes = joined(&login, &answers, compress);
        for at in 0..bytes.len() {
            for value in others(bytes[at]) {
                let mut bytes = bytes.clone();
                bytes[at] = value;
                // It may still make sense.
                let _ = ends(talk(&bytes, login.len(), compress, false)).await;
            }
        }
        if !compress {
            continue;
        }
        // Within the frames too.
        for answer in 0..answers.len() {
            for at in 0..answers[answer].len() {
                let before = answers[answer][at];
                for value in others(before) {
                    answers[answer][at] = value;
                    let bytes = joined(&login, &answers, compress);
                    let _ = ends(talk(&bytes, login.len(), compress, false)).await;
                }
                answers[answer][at] = before;
            }
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_silent_server_does_not_keep_a_request_for_ever() {
    let (login, answers) = conversation(ALL);
    let bytes = joined(&login, &answers, false);
    for end in (0..bytes.len()).step_by(7) {
        let start = Instant::now();
        let error = talk(&bytes[..end], login.len(), false, true).await;
        assert_eq!(error.expect_err("an answer is missing").code, Some(2006));
        assert!(start.elapsed() <= LONGEST_ANSWER + Duration::from_secs(1));
    }
}

#[tokio::test(start_paused = true)]
async fn a_server_that_does_not_read_is_left() {
    let (socket, server) = tokio::io::duplex(4);
    let mut server = Transport::new(Box::new(server));
    let accept = async {
        server.push(|out| out.extend(greeting(ALL, "mysql_native_password")));
        server.send().await.expect("the client reads");
        server.receive().await.expect("a login");
        server.push(|out| out.extend(ok(0, 0, 0, 2, "")));
        server.send().await.expect("the client reads");
    };
    let options = MysqlOptions::default();
    let login = || Login {
        account: Account::default(),
        host: "db",
        options: &options,
        charset: None,
        private: false,
    };
    let (client, ()) = tokio::join!(log_in(Box::new(socket), login()), accept);
    let start = Instant::now();
    client.expect("the login is accepted").close().await;
    assert!(start.elapsed() <= Duration::from_secs(1));

    let (socket, _server) = tokio::io::duplex(4);
    let mut client = Transport::new(Box::new(socket));
    client.push(|out| out.extend_from_slice(b"a long command"));
    assert!(client.send().await.is_err());
    assert!(client.is_closed());
    assert!(client.send().await.is_err());
}

/// A connection whose request was stopped before the answer, or within the rows.
async fn stopped(in_rows: bool) -> (Client, Peer) {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let mut result = peer.result(&["a"], &[], 2);
    result.pop();
    let serve = async {
        peer.expect(b"\x03SELECT a FROM t").await;
        if in_rows {
            peer.send(&result).await;
        }
    };
    let query = timeout(Duration::from_millis(10), client.query(b"SELECT a FROM t"));
    let (answer, ()) = tokio::join!(query, serve);
    assert_eq!(answer.is_ok(), in_rows);
    drop(answer);
    (client, peer)
}

#[tokio::test(start_paused = true)]
async fn a_running_query_keeps_the_connection_until_the_server_has_left() {
    for in_rows in [false, true] {
        let (client, mut peer) = stopped(in_rows).await;
        let mut socket = peer.transport.socket.take().expect("it is open");
        let left = std::cell::Cell::new(false);
        let serve = async {
            let mut goodbye = Vec::new();
            let end = socket.read_to_end(&mut goodbye).await;
            assert_eq!(end.expect("it hangs up"), 0, "{goodbye:?}");
            tokio::time::sleep(Duration::from_secs(15)).await;
            left.set(true);
            drop(socket);
        };
        let close = async {
            client.close().await;
            assert!(left.get());
        };
        ends(async { tokio::join!(serve, close) }).await;
    }
}

/// One is silent, the other sends rows without end.
#[tokio::test(start_paused = true)]
async fn a_server_that_goes_on_with_a_query_is_left() {
    for in_rows in [false, true] {
        let (client, mut peer) = stopped(in_rows).await;
        let mut socket = peer.transport.socket.take().expect("it is open");
        let serve = async {
            let mut sent = 0;
            while in_rows && socket.write_all(&[1; 4096]).await.is_ok() {
                sent += 4096;
            }
            sent
        };
        let start = Instant::now();
        let (sent, ()) = tokio::join!(serve, client.close());
        assert!(sent <= 4 * LEFT_OVER, "{sent}");
        let limit = Duration::from_secs(if in_rows { 1 } else { 30 });
        assert!(start.elapsed() <= limit + Duration::from_millis(10));
    }
}

/// A pooled connection that no longer answers has no query to wait for.
#[tokio::test(start_paused = true)]
async fn an_unanswered_ping_is_not_a_running_query() {
    let (mut client, _peer) = connected(ALL, &MysqlOptions::default()).await;
    let ping = timeout(Duration::from_millis(10), client.ping());
    assert!(ping.await.is_err());
    let start = Instant::now();
    client.close().await;
    assert!(start.elapsed() <= Duration::from_millis(1010));
}

/// `SET SESSION wait_timeout = 1`, and nothing for longer than that.
#[tokio::test]
async fn the_server_says_why_it_leaves() {
    let farewell = error(4031, "The client was disconnected by the server");
    let other = ok(0, 0, 0, 2, "");
    for (packet, code) in [(farewell, 4031), (other, 2006)] {
        let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
        peer.transport.sequence = 0;
        peer.send(&[packet]).await;
        let mut codes = Vec::new();
        for _ in 0..2 {
            let error = ends(client.query(b"SELECT 1")).await;
            codes.push(error.err().expect("it has left").code);
            assert!(client.is_closed());
        }
        assert_eq!(codes, [Some(code), Some(2006)]);
    }
}

#[tokio::test]
async fn a_length_alone_gets_no_room() {
    let short = |claim: [u8; 3]| [&claim[..], b"\0abc"].concat();
    let mut frame = Compression::new();
    let frame = frame.encode(&[7; 100]).expect("a frame").to_vec();
    let mut larger = frame.clone();
    larger[4..7].copy_from_slice(&[0xff; 3]);
    let mut cut = frame;
    cut[..3].copy_from_slice(&[0xff; 3]);
    let cases = [
        (short([0xff; 3]), false),
        (short([0xfe, 0xff, 0xff]), false),
        (b"\xff\xff\xff\0\0\0\0".to_vec(), true),
        (larger, true),
        (cut, true),
    ];
    for (bytes, compressed) in cases {
        let (socket, mut server) = tokio::io::duplex(1 << 10);
        server.write_all(&bytes).await.expect("room for it");
        server.shutdown().await.expect("it hangs up");
        let mut client = Transport::new(Box::new(socket));
        if compressed {
            client.compress();
        }
        assert!(ends(client.receive()).await.is_err());
        assert!(client.is_closed());
        assert!(client.input.capacity() <= USUAL);
        if let Some(compression) = &client.compression {
            assert!(compression.input.capacity() <= USUAL);
        }
    }
}

#[tokio::test]
async fn the_parts_of_a_large_packet_have_their_own_numbers() {
    for wrong in [None, Some(0), Some(1), Some(2)] {
        let content: Vec<_> = (0..2 * FULL + 5).map(|i| (i % 251) as u8).collect();
        let parts: Vec<_> = content.chunks(FULL).map(<[u8]>::to_vec).collect();
        let mut bytes = framed(&parts, 0);
        if let Some(part) = wrong {
            bytes[part * (FULL + HEADER) + 3] ^= 4;
        }
        let (socket, mut server) = tokio::io::duplex(1 << 16);
        let mut client = Transport::new(Box::new(socket));
        let send = async {
            // It may fail once the client has left.
            let _ = server.write_all(&bytes).await;
            drop(server);
        };
        let receive = async {
            let packet = client.receive().await;
            let same = packet.map(|packet| client.content(packet) == content);
            client.retire();
            same
        };
        let (same, ()) = ends(async { tokio::join!(receive, send) }).await;
        match wrong {
            None => assert!(same.expect("a whole packet")),
            Some(_) => assert!(same.is_err()),
        }
    }
}

#[tokio::test]
async fn rows_can_end_in_an_error_or_in_the_middle() {
    let lengths = [
        &b"\x05ab"[..],
        b"\xfc\xff\xff",
        b"\xfd\xff\xff\xff",
        b"\xfe\xff\xff\xff\xff\xff\xff\xff\xff",
        b"\xfe\xff\xff\xff\xff\xff\xff\xff\x7f\0\0",
        b"\xff\x05",
        b"",
    ];
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let serve = async {
        peer.expect(b"\x03SELECT a").await;
        let mut answers = peer.result(&["a"], &[b"\x011".to_vec()], 2);
        answers.pop();
        answers.push(error(1317, "Query execution was interrupted"));
        peer.send(&answers).await;
        peer.expect(b"\x0e").await;
        peer.send(&[ok(0, 0, 0, 2, "")]).await;
    };
    let query = async {
        let columns = columns(client.query(b"SELECT a").await);
        let decoder = Decoder::new(&columns, Format::Text, true);
        let mut values = RowBuffer::with_capacity(1, 0);
        let end = client.rows(usize::MAX, |row| decoder.row(row, &mut values));
        assert_eq!(end.await.err().expect("an error").code, Some(1317));
        assert_eq!(values.len(), 1);
        client.ping().await.expect("it goes on");
    };
    tokio::join!(serve, query);

    for row in lengths {
        let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
        let serve = async {
            peer.expect(b"\x03SELECT a").await;
            let answers = peer.result(&["a"], &[b"\x011".to_vec(), row.to_vec()], 2);
            peer.send(&answers).await;
        };
        let query = async {
            let columns = columns(client.query(b"SELECT a").await);
            let decoder = Decoder::new(&columns, Format::Text, true);
            let mut values = RowBuffer::with_capacity(1, 0);
            let end = client.rows(usize::MAX, |row| decoder.row(row, &mut values));
            assert!(end.await.is_err(), "{row:?}");
            assert_eq!(values.len(), 1);
        };
        tokio::join!(serve, query);
    }
}

#[tokio::test]
async fn a_server_can_ask_for_files_as_often_as_it_likes() {
    const TIMES: usize = 20_000;
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let serve = async {
        peer.expect(b"\x03SELECT 1").await;
        for time in 0..TIMES {
            peer.send(&[b"\xfb/etc/passwd".to_vec()]).await;
            let packet = peer.transport.receive().await.expect("an answer");
            assert!(peer.transport.content(packet).is_empty());
            let more = if time + 1 < TIMES { MORE_RESULTS } else { 0 };
            peer.send(&[ok(0, 0, 0, 2 | more, "")]).await;
        }
        peer.expect(b"\x0e").await;
        peer.send(&[ok(0, 0, 0, 2, "")]).await;
    };
    let query = async {
        let error = client.query(b"SELECT 1").await.err().expect("a refusal");
        assert_eq!(error.code, Some(2068));
        client.ping().await.expect("it goes on");
    };
    ends(async { tokio::join!(serve, query) }).await;
}

#[tokio::test]
async fn a_login_does_not_go_on_for_ever() {
    let native = || b"\xfemysql_native_password\0ABCDEFGHIJKLMNOPQRST\0".to_vec();
    let mut steps = vec![greeting(ALL, "mysql_native_password")];
    steps.extend((0..1000).map(|_| native()));
    let (result, heard) = ends(login(&steps, false)).await;
    assert_eq!(result.expect_err("it has to stop").code, Some(2027));
    assert!(heard.len() < 20);

    let caching = greeting(ALL, "caching_sha2_password");
    for odd in [&b"\x01"[..], b"\x01\x05", b"\x02", b"\xfb", b""] {
        let steps = [caching.clone(), odd.to_vec()];
        let (result, _) = ends(login(&steps, false)).await;
        assert!(result.is_err(), "{odd:?}");
    }
}

/// A new account on a connection that anybody can read.
#[tokio::test]
async fn a_change_of_account_does_not_show_the_password() {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let serve = async {
        peer.transport.sequence = 0;
        let packet = peer.transport.receive().await.expect("a command");
        assert_eq!(peer.transport.content(packet)[0], 0x11);
        peer.send(&[b"\xfemysql_clear_password\0".to_vec()]).await;
        assert!(peer.transport.receive().await.is_err());
    };
    let change = async {
        let account = Account {
            user: "other".into(),
            password: "secret".into(),
            database: String::new(),
        };
        let error = client.change_user(account).await.expect_err("a refusal");
        assert_eq!(error.code, Some(2054));
        assert!(client.is_closed());
    };
    ends(async { tokio::join!(serve, change) }).await;
}

fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let [a, b] = (content.len() as u16).to_be_bytes();
    [&[tag, 0x82, a, b][..], content].concat()
}

/// `-----BEGIN PUBLIC KEY-----` with any two numbers.
fn public_key(modulus: &[u8], exponent: &[u8]) -> Vec<u8> {
    let numbers = [der(2, modulus), der(2, exponent)].concat();
    let numbers = [&[0][..], &der(0x30, &numbers)].concat();
    let rsa = b"\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01\x05\x00";
    let key = der(0x30, &[der(0x30, rsa), der(3, &numbers)].concat());
    let key = base64::engine::general_purpose::STANDARD.encode(key);
    let lines: Vec<_> = key.as_bytes().chunks(64).collect();
    let begin = &b"-----BEGIN PUBLIC KEY-----\n"[..];
    [begin, &lines.join(&b'\n'), b"\n-----END PUBLIC KEY-----\n"].concat()
}

#[tokio::test]
async fn a_strange_public_key_is_refused() {
    let odd = |bytes: usize| [&[0][..], &vec![0xa5; bytes]].concat();
    let even = [&odd(255)[..], &[0xa4]].concat();
    let keys = [
        b"no key".to_vec(),
        public_key(&[0], &[3]),
        public_key(&[1], &[3]),
        public_key(&[15], &[3]),
        public_key(&[0xff], &[3]),
        public_key(&even, &[1, 0, 1]),
        public_key(&odd(256), &[0]),
        public_key(&odd(256), &[1]),
        public_key(&odd(256), &[2]),
        public_key(&odd(256), &odd(256)),
        public_key(&odd(16_000), &[1, 0, 1]),
    ];
    for (number, key) in keys.iter().enumerate() {
        let steps = [
            greeting(ALL, "caching_sha2_password"),
            b"\x01\x04".to_vec(),
            [&b"\x01"[..], key].concat(),
        ];
        let (result, heard) = ends(login(&steps, false)).await;
        assert!(result.is_err(), "{number}");
        assert_eq!(heard.len(), 2, "{number}: the password was sent");
    }
}

#[tokio::test]
async fn connecting_to_a_silent_server_takes_no_longer_than_asked() {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await;
    let listener = listener.expect("a port");
    let port = listener.local_addr().expect("its address").port();
    let mut dsn = Dsn {
        driver: DriverName::Mysql,
        fields: Default::default(),
        options: Default::default(),
    };
    dsn.fields.insert("host".into(), "127.0.0.1".into());
    dsn.fields.insert("port".into(), port.to_string());
    dsn.options.timeout = Some(1);
    // Nothing at all, or the start of a greeting.
    for said in [&b""[..], b"\x4a\0\0\0\x0a8.4"] {
        let accept = async {
            let (mut socket, _) = listener.accept().await.expect("a client");
            socket.write_all(said).await.expect("it reads");
            let _ = socket.read_to_end(&mut Vec::new()).await;
        };
        let connect = async {
            let result = Mysql::connect(&dsn, "app", "secret").await;
            assert_eq!(result.err().expect("no server").code, Some(2002));
        };
        ends(async { tokio::join!(connect, accept) }).await;
    }
}
