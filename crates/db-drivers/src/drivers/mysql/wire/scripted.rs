//! A server that plays its part word for word.

use super::*;
use crate::connect_options::MysqlOptions;
use crate::drivers::RowBuffer;
use crate::drivers::mysql::charsets::Charset;
use crate::drivers::mysql::columns::{Columns, kind};
use crate::drivers::mysql::values::{Decoder, Parameter};
use crate::errors::DbError;
use packet::push_number;
use phera_extension_api::Value;

mod hostile;

const DEPRECATE_EOF: u32 = 1 << 24;
const MULTI_STATEMENTS: u32 = 1 << 16;
const COMPRESS: u32 = 1 << 5;
const ALL: u32 = !(1 << 11);

fn greeting(capabilities: u32, plugin: &str) -> Vec<u8> {
    let mut out = b"\x0a5.5.5-11.4.2-MariaDB\0\x2a\0\0\0abcdefgh\0".to_vec();
    let [a, b, c, d] = capabilities.to_le_bytes();
    out.extend_from_slice(&[a, b, 45, 2, 0, c, d, 21]);
    out.extend_from_slice(&[0; 10]);
    out.extend_from_slice(b"ijklmnopqrst\0");
    out.extend_from_slice(plugin.as_bytes());
    out.push(0);
    out
}

/// `status` 2 is autocommit, 1 a transaction and 8 more results.
fn ok(first: u8, affected: u64, insert_id: u64, status: u16, info: &str) -> Vec<u8> {
    let mut out = vec![first];
    push_number(&mut out, affected);
    push_number(&mut out, insert_id);
    out.extend_from_slice(&status.to_le_bytes());
    out.extend_from_slice(&[3, 0]);
    if !info.is_empty() {
        push_text(&mut out, info.as_bytes());
    }
    out
}

fn error(code: u16, message: &str) -> Vec<u8> {
    let mut out = vec![0xff];
    out.extend_from_slice(&code.to_le_bytes());
    out.extend_from_slice(b"#42000");
    out.extend_from_slice(message.as_bytes());
    out
}

fn column(name: &str, kind: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for text in ["def", "app", "t", "t", name, name] {
        push_text(&mut out, text.as_bytes());
    }
    out.extend_from_slice(&[12, 45, 0, 11, 0, 0, 0, kind, 0, 0, 0, 0, 0]);
    out
}

struct Peer {
    transport: Transport,
    capabilities: u32,
}

impl Peer {
    async fn send(&mut self, packets: &[Vec<u8>]) {
        for packet in packets {
            self.transport.push(|out| out.extend_from_slice(packet));
        }
        self.transport.send().await.expect("the client reads");
    }

    async fn expect(&mut self, command: &[u8]) {
        self.transport.sequence = 0;
        if let Some(compression) = &mut self.transport.compression {
            compression.restart();
        }
        let packet = self.transport.receive().await.expect("a command");
        assert_eq!(self.transport.content(packet), command);
    }

    fn ends_columns(&self) -> bool {
        self.capabilities & DEPRECATE_EOF == 0
    }

    /// A result of integers, with the packets that both sides agreed on.
    fn result(&self, names: &[&str], rows: &[Vec<u8>], status: u16) -> Vec<Vec<u8>> {
        let mut packets = vec![vec![names.len() as u8]];
        packets.extend(names.iter().map(|name| column(name, kind::LONG)));
        let eof = vec![0xfe, 0, 0, status as u8, 0];
        if self.ends_columns() {
            packets.push(eof.clone());
        }
        packets.extend(rows.iter().cloned());
        packets.push(if self.ends_columns() {
            eof
        } else {
            ok(0xfe, 0, 0, status, "")
        });
        packets
    }
}

/// Logs in with a server that can do these things.
async fn connected(capabilities: u32, options: &MysqlOptions) -> (Client, Peer) {
    let (client, server) = tokio::io::duplex(1 << 20);
    let mut server = Transport::new(Box::new(server));
    let accept = async {
        server.push(|out| out.extend(greeting(capabilities, "mysql_native_password")));
        server.send().await.expect("the client reads");
        let packet = server.receive().await.expect("a login");
        let agreed = Reader::new(server.content(packet)).u32().expect("flags");
        server.push(|out| out.extend(ok(0, 0, 0, 2, "")));
        server.send().await.expect("the client reads");
        agreed
    };
    let login = Login {
        account: Account {
            user: "app".into(),
            password: "secret".into(),
            database: String::new(),
        },
        host: "db",
        options,
        charset: None,
        private: false,
    };
    let (client, agreed) = tokio::join!(log_in(Box::new(client), login), accept);
    assert_eq!(agreed & !capabilities, 0);
    if agreed & COMPRESS != 0 {
        server.compress();
    }
    let peer = Peer {
        transport: server,
        capabilities: agreed,
    };
    (client.expect("the login is accepted"), peer)
}

async fn rows(client: &mut Client, columns: &Columns, format: Format) -> Vec<Vec<Value>> {
    let decoder = Decoder::new(columns, format, true);
    let mut values = RowBuffer::with_capacity(columns.len(), 0);
    let end = client.rows(usize::MAX, |row| decoder.row(row, &mut values));
    assert!(end.await.expect("rows").is_some());
    values.iter().map(<[Value]>::to_vec).collect()
}

fn columns(head: Result<Head, DbError>) -> Columns {
    match head.expect("a result") {
        Head::Rows(columns) => columns,
        Head::Done(_) => panic!("a result without columns"),
    }
}

#[tokio::test]
async fn text_results_come_with_every_way_to_end_them() {
    for capabilities in [ALL, ALL & !DEPRECATE_EOF] {
        for compress in [false, true] {
            let options = MysqlOptions {
                compress,
                ..MysqlOptions::default()
            };
            let (mut client, mut peer) = connected(capabilities, &options).await;
            assert_eq!((client.id(), client.version()), (42, "11.4.2-MariaDB"));
            assert_eq!(client.charset().number, 45);
            assert_eq!(client.in_transaction(), Some(false));
            let serve = async {
                peer.expect(b"\x03SELECT a, b FROM t").await;
                let answers = [b"\x02-7\xfb".to_vec(), b"\x00\x0312x".to_vec()];
                let answers = peer.result(&["a", "b"], &answers, 3);
                peer.send(&answers).await;
                peer.expect(b"\x03INSERT INTO t VALUES (1), (2)").await;
                peer.send(&[ok(0, 2, 300, 2, "Records: 2")]).await;
            };
            let query = async {
                let columns = columns(client.query(b"SELECT a, b FROM t").await);
                let rows = rows(&mut client, &columns, Format::Text).await;
                assert_eq!(rows[0], [Value::Int(-7), Value::Null]);
                assert_eq!(rows[1], [Value::from(""), Value::from("12x")]);
                assert_eq!(client.in_transaction(), Some(true));
                let head = client.query(b"INSERT INTO t VALUES (1), (2)").await;
                let Ok(Head::Done(reply)) = head else {
                    panic!("an insert has no rows");
                };
                assert_eq!((reply.affected, reply.insert_id), (2, 300));
                assert_eq!((&*reply.info, reply.warnings), ("Records: 2", 3));
            };
            tokio::join!(serve, query);
        }
    }
}

#[tokio::test]
async fn an_error_ends_the_command_and_not_the_connection() {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let serve = async {
        peer.expect(b"\x03SELECT 1; SELECT x").await;
        let mut answers = peer.result(&["1"], &[b"\x011".to_vec()], 2 | 8);
        answers.push(error(1054, "Unknown column 'x'"));
        peer.send(&answers).await;
        peer.expect(b"\x0e").await;
        peer.send(&[ok(0, 0, 0, 2, "")]).await;
    };
    let query = async {
        let head = client.query(b"SELECT 1; SELECT x").await;
        rows(&mut client, &columns(head), Format::Text).await;
        let error = client.finish().await.expect_err("the second one fails");
        assert_eq!((&*error.state, error.code), ("42000", Some(1054)));
        assert_eq!(error.detail, "Unknown column 'x'");
        assert_eq!(client.in_transaction(), None);
        client.ping().await.expect("it goes on");
    };
    tokio::join!(serve, query);
}

/// Two columns, and the packet after them, of which `sent` arrive before the
/// error.
async fn stopped_after(peer: &mut Peer, sent: usize) {
    let mut answers = peer.result(&["a", "b"], &[], 2);
    answers.truncate(sent);
    answers.push(error(1317, "Query execution was interrupted"));
    peer.send(&answers).await;
}

#[tokio::test]
async fn no_command_follows_an_error_between_the_columns() {
    for capabilities in [ALL, ALL & !DEPRECATE_EOF] {
        for sent in 1..=2 {
            for prepared in [false, true] {
                let (mut client, mut peer) =
                    connected(capabilities, &MysqlOptions::default()).await;
                let serve = async {
                    if prepared {
                        peer.transport.sequence = 0;
                        let packet = peer.transport.receive().await.expect("a command");
                        assert_eq!(peer.transport.content(packet)[0], 0x17);
                    } else {
                        peer.expect(b"\x03SELECT a, b FROM t").await;
                    }
                    stopped_after(&mut peer, sent).await;
                    // Not even that the session ends.
                    assert!(peer.transport.receive().await.is_err());
                };
                let query = async {
                    let result = if prepared {
                        let none: [Parameter<&[u8]>; 0] = [];
                        client.execute(9, &none, &Columns::default()).await
                    } else {
                        client.query(b"SELECT a, b FROM t").await
                    };
                    assert_eq!(result.err().expect("an error").code, Some(1317));
                    let error = client.query(b"SELECT 1").await.err();
                    assert_eq!(error.expect("a refusal").code, Some(2014));
                    let error = client.reset().await.expect_err("a refusal");
                    assert_eq!(error.code, Some(2014));
                    assert!(client.next().await.expect("no error").is_none());
                    client.close_statement(9).await.expect("no error");
                    // `quote()` needs no answer of the server.
                    assert_eq!(client.backslash_escapes(), Some(true));
                    let account = client.session.account.clone();
                    for _ in 0..2 {
                        let error = client.change_user(account.clone()).await;
                        assert_eq!(error.expect_err("it is over").code, Some(2006));
                    }
                    client.close().await;
                };
                let both = async { tokio::join!(serve, query) };
                let both = tokio::time::timeout(std::time::Duration::from_secs(5), both);
                both.await.expect("nobody waits for the rest");
            }
        }
    }
}

#[tokio::test]
async fn a_statement_with_an_error_between_its_columns_is_closed() {
    for capabilities in [ALL, ALL & !DEPRECATE_EOF] {
        // Among the parameters, and among the columns after them.
        for (parameters, columns, sent) in [(2, 0, 1), (0, 2, 1), (1, 2, 2), (1, 2, 3)] {
            let (mut client, mut peer) = connected(capabilities, &MysqlOptions::default()).await;
            let serve = async {
                peer.expect(b"\x16SELECT a, b FROM t").await;
                let mut answers = vec![vec![0, 9, 0, 0, 0, columns, 0, parameters, 0, 0, 0, 0]];
                for count in [parameters, columns] {
                    answers.extend((0..count).map(|_| column("a", 253)));
                    if count > 0 && capabilities & DEPRECATE_EOF == 0 {
                        answers.push(vec![0xfe, 0, 0, 2, 0]);
                    }
                }
                answers.truncate(sent);
                answers.push(error(1317, "Query execution was interrupted"));
                peer.send(&answers).await;
                peer.expect(b"\x19\x09\0\0\0").await;
                peer.expect(b"\x0e").await;
                peer.send(&[ok(0, 0, 0, 2, "")]).await;
            };
            let query = async {
                let error = client.prepare(b"SELECT a, b FROM t").await.err();
                assert_eq!(error.expect("an error").code, Some(1317));
                client.ping().await.expect("it goes on");
            };
            let both = async { tokio::join!(serve, query) };
            let both = tokio::time::timeout(std::time::Duration::from_secs(5), both);
            both.await.expect("nobody waits for the rest");
        }
    }
}

#[tokio::test]
async fn a_collation_that_php_does_not_know_becomes_utf8mb4() {
    // 76 and 152 are of no character set. MariaDB 11.8 greets with 0.
    for (greeted, taken) in [(0, 45), (76, 45), (152, 45), (8, 8), (255, 255)] {
        let mut greeting = greeting(ALL, "mysql_native_password");
        let start = greeting
            .iter()
            .position(|&byte| byte == 0)
            .expect("a version");
        greeting[start + 16] = greeted;
        let (result, heard) = login_with(None, &[greeting, ok(0, 0, 0, 2, "")], false).await;
        assert!(result.is_ok());
        assert_eq!(heard[0][8], taken, "{greeted}");
    }
}

#[tokio::test]
async fn the_server_gets_no_file_of_the_client() {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let serve = async {
        peer.expect(b"\x03LOAD DATA").await;
        peer.send(&[b"\xfb/etc/passwd".to_vec()]).await;
        let packet = peer.transport.receive().await.expect("an answer");
        assert!(peer.transport.content(packet).is_empty());
        peer.send(&[ok(0, 0, 0, 2, "")]).await;
        peer.expect(b"\x0e").await;
        peer.send(&[ok(0, 0, 0, 2, "")]).await;
    };
    let query = async {
        let error = client.query(b"LOAD DATA").await.err().expect("a refusal");
        assert_eq!(error.code, Some(2068));
        client.ping().await.expect("it goes on");
    };
    tokio::join!(serve, query);
}

#[tokio::test]
async fn a_statement_runs_with_values_and_keeps_its_columns() {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    let row = |number: i32| [&[0, 0][..], &number.to_le_bytes()].concat();
    let serve = async {
        peer.expect(b"\x16SELECT ?").await;
        let head = vec![0, 9, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0];
        peer.send(&[head, column("?", 253), column("a", kind::LONG)])
            .await;
        for number in [5, 6] {
            let mut command = b"\x17\x09\0\0\0\0\x01\0\0\0\0\x01\x08\0".to_vec();
            command.extend_from_slice(&i64::from(number).to_le_bytes());
            // The statement that is closed comes with the next command.
            if number == 6 {
                peer.expect(b"\x19\x04\0\0\0").await;
            }
            peer.expect(&command).await;
            let answers = peer.result(&["a"], &[row(number), vec![0, 4]], 2);
            peer.send(&answers).await;
        }
    };
    let query = async {
        let server = client.prepare(b"SELECT ?").await.expect("a statement");
        assert_eq!((server.id, &*server.parameters), (9, &[253][..]));
        for number in [5, 6] {
            let values = [Parameter::<&[u8]>::Int(number)];
            let head = client.execute(9, &values, &server.columns).await;
            let columns = columns(head);
            assert!(std::sync::Arc::ptr_eq(&columns, &server.columns));
            let rows = rows(&mut client, &columns, Format::Binary).await;
            assert_eq!(rows, [[Value::Int(number)], [Value::Null]]);
            client
                .close_statement(4)
                .await
                .expect("nothing to wait for");
        }
    };
    tokio::join!(serve, query);
}

#[tokio::test]
async fn several_statements_are_allowed_only_when_they_are_wanted() {
    let options = MysqlOptions {
        multiple: false,
        ..MysqlOptions::default()
    };
    let (mut client, mut peer) = connected(ALL, &options).await;
    assert_eq!(peer.capabilities & MULTI_STATEMENTS, 0);
    let serve = async {
        for value in [0, 1] {
            peer.expect(&[0x1b, value, 0]).await;
            peer.send(&[vec![0xfe, 0, 0, 2, 0, 0, 0]]).await;
        }
    };
    let allow = async {
        for multiple in [false, true, true, false] {
            client.allow_multiple(multiple).await.expect("an answer");
        }
    };
    tokio::join!(serve, allow);
}

#[tokio::test]
async fn an_answer_that_nobody_read_ends_the_connection() {
    let (mut client, mut peer) = connected(ALL, &MysqlOptions::default()).await;
    {
        // The request stops while the server is busy.
        let query = client.query(b"SELECT SLEEP(9)");
        tokio::select! {
            biased;
            _ = query => panic!("there is no answer yet"),
            () = async {} => {}
        }
    }
    peer.expect(b"\x03SELECT SLEEP(9)").await;
    let answers = peer.result(&["secret"], &[b"\x011".to_vec()], 2);
    peer.send(&answers).await;
    let error = client.query(b"SELECT 2").await.err().expect("it is closed");
    assert_eq!(error.code, Some(2006));
    assert!(client.is_closed());
}

/// The outcome of a login with a server that sends these packets.
async fn login(packets: &[Vec<u8>], private: bool) -> (Result<(), DbError>, Vec<Vec<u8>>) {
    login_with(Charset::named("utf8"), packets, private).await
}

async fn login_with(
    charset: Option<Charset>,
    packets: &[Vec<u8>],
    private: bool,
) -> (Result<(), DbError>, Vec<Vec<u8>>) {
    let (client, server) = tokio::io::duplex(1 << 16);
    let mut server = Transport::new(Box::new(server));
    let mut heard = Vec::new();
    let serve = async {
        for packet in packets {
            server.push(|out| out.extend_from_slice(packet));
            if server.send().await.is_err() {
                break;
            }
            let Ok(packet) = server.receive().await else {
                break;
            };
            heard.push(server.content(packet).to_vec());
        }
    };
    let options = MysqlOptions::default();
    let login = Login {
        account: Account {
            user: "app".into(),
            password: "secret".into(),
            database: "shop".into(),
        },
        host: "db",
        options: &options,
        charset,
        private,
    };
    let connect = async {
        match log_in(Box::new(client), login).await {
            Ok(client) => {
                drop(client);
                Ok(())
            }
            Err(error) => Err(error),
        }
    };
    let (result, ()) = tokio::join!(connect, serve);
    (result, heard)
}

#[tokio::test]
async fn the_server_chooses_how_the_password_is_shown() {
    let switch = |plugin: &str| [b"\xfe", plugin.as_bytes(), b"\0ABCDEFGHIJKLMNOPQRST\0"].concat();
    let done = || ok(0, 0, 0, 2, "");
    let native = greeting(ALL, "mysql_native_password");

    let caching = greeting(ALL, "caching_sha2_password");
    let steps = [caching.clone(), switch("mysql_native_password"), done()];
    let (result, heard) = login(&steps, false).await;
    result.expect("the server accepts it");
    assert_eq!(heard[0][8], 33);
    // A proof of 32 bytes follows the name.
    assert!(heard[0].windows(5).any(|part| part == b"app\0\x20"));
    assert!(heard[0].windows(5).any(|part| part == b"shop\0"));
    assert_eq!(heard[1].len(), 20);

    // Nobody can read along on a private connection.
    let steps = [caching, vec![1, 4], done()];
    let (result, heard) = login(&steps, true).await;
    result.expect("the server accepts it");
    assert_eq!(heard[1], b"secret\0");

    let steps = [native.clone(), switch("mysql_clear_password"), done()];
    let (result, heard) = login(&steps, true).await;
    result.expect("the server accepts it");
    assert_eq!(heard[1], b"secret\0");
    let (result, heard) = login(&steps, false).await;
    assert_eq!(result.expect_err("anybody could read it").code, Some(2054));
    assert_eq!(heard.len(), 1);

    let (result, _) = login(&[native.clone(), switch("dialog")], false).await;
    assert_eq!(
        result.expect_err("no such way").detail,
        "The server requested authentication method unknown to the client [dialog]"
    );
    let (result, _) = login(&[native, error(1045, "Access denied")], false).await;
    assert_eq!(result.expect_err("a wrong password").code, Some(1045));
    let (result, _) = login(&[error(1040, "Too many connections")], false).await;
    assert_eq!(result.expect_err("no room").detail, "Too many connections");
    let (result, _) = login(&[b"SSH-2.0-OpenSSH".to_vec()], false).await;
    assert_eq!(result.expect_err("not MySQL").code, Some(2027));
}
