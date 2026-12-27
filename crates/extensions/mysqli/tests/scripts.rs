//! The scripts in `tests/scripts` print the same with PHP 8.5 and with Phera.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

use phera_extension_api::testing::scripts::Comparison;

fn script(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/scripts");
    directory.join(name)
}

#[test]
fn stored_rows_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-rows") else {
        return;
    };
    comparison.compare_all(&[script("stored_rows.php")], |_, _, _| {});
}

#[test]
fn calls_in_a_loop_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-calls") else {
        return;
    };
    comparison.compare_all(&[script("calls_in_a_loop.php")], |_, _, _| {});
}

#[test]
fn unbuffered_rows_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-unbuffered") else {
        return;
    };
    comparison.compare_all(&[script("unbuffered_rows.php")], |_, _, _| {});
}

#[test]
fn malformed_rows_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-malformed") else {
        return;
    };
    let server = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = server.local_addr().expect("its port").port().to_string();
    std::thread::spawn(move || {
        for client in server.incoming().flatten() {
            std::thread::spawn(move || serve(client));
        }
    });
    comparison.compare_all(&[script("malformed_rows.php")], |_, _, command| {
        command.arg(&port);
    });
}

const OK: &[u8] = &[0, 0, 0, 2, 0, 0, 0];
const END: &[u8] = &[0xfe, 0, 0, 2, 0];

/// The rows for `rows good`, of an INT and a VARCHAR.
fn rows(name: &str) -> Option<&'static [&'static [u8]]> {
    Some(match name {
        "good" => &[b"\x011\x01a", b"\x012\x01b", b"\x013\x01c"],
        // A cell that is longer than the packet, also in the first row.
        "long" => &[b"\x011\x01a", b"\x012\x7fb", b"\x013\x01c"],
        "first" => &[b"\x7f1\x01a", b"\x012\x01b"],
        "few" => &[b"\x011\x01a", b"\x012", b"\x013\x01c"],
        "more" => &[b"\x011\x01a", b"\x012\x01b\x01x", b"\x013\x01c"],
        "number" => &[b"\x011\x01a", b"\x012\xfc\x01", b"\x013\x01c"],
        "null" => &[b"\xfb\xfb", b"\x012\xfb"],
        _ => return None,
    })
}

fn packet(client: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut head = [0; 4];
    client.read_exact(&mut head)?;
    let mut content = vec![0; u32::from_le_bytes([head[0], head[1], head[2], 0]) as usize];
    client.read_exact(&mut content)?;
    Ok(content)
}

fn send(client: &mut TcpStream, first: u8, packets: &[&[u8]]) -> io::Result<()> {
    let mut out = Vec::new();
    for (number, packet) in (first..).zip(packets) {
        out.extend_from_slice(&(packet.len() as u32).to_le_bytes()[..3]);
        out.push(number);
        out.extend_from_slice(packet);
    }
    client.write_all(&out)
}

fn column(name: &str, kind: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for text in ["def", "app", "t", "t", name, name] {
        out.push(text.len() as u8);
        out.extend_from_slice(text.as_bytes());
    }
    out.extend_from_slice(&[12, 45, 0, 11, 0, 0, 0, kind, 0, 0, 0, 0, 0]);
    out
}

fn serve(mut client: TcpStream) -> io::Result<()> {
    let mut greeting = b"\x0a8.0.0\0\x01\0\0\0abcdefgh\0\xdf\xf7\x2d\x02\0\x0f\0\x15".to_vec();
    greeting.extend_from_slice(&[0; 10]);
    greeting.extend_from_slice(b"ijklmnopqrst\0mysql_native_password\0");
    send(&mut client, 0, &[&greeting])?;
    packet(&mut client)?;
    send(&mut client, 2, &[OK])?;
    loop {
        let command = packet(&mut client)?;
        if command.first() == Some(&1) {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&command);
        let Some(rows) = text.strip_prefix("\x03rows ").and_then(rows) else {
            send(&mut client, 1, &[OK])?;
            continue;
        };
        let (number, name) = (column("a", 3), column("b", 253));
        let mut answer: Vec<&[u8]> = vec![b"\x02", &number, &name, END];
        answer.extend(rows);
        answer.push(END);
        send(&mut client, 1, &answer)?;
    }
}
