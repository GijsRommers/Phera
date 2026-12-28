//! A server that gives up on a command between the columns of its result.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use phera_extension_api::testing::scripts::Comparison;

#[test]
fn errors_between_the_columns_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-stopped") else {
        return;
    };
    let server = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = server.local_addr().expect("its port").port().to_string();
    std::thread::spawn(move || {
        // PHP and Phera do not run at the same time.
        let heard = Arc::default();
        for client in server.incoming().flatten() {
            let heard = Arc::clone(&heard);
            std::thread::spawn(move || serve(client, &heard));
        }
    });
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/scripts/stopped.php");
    comparison.compare_all(&[script], |_, _, command| {
        command.arg(&port);
    });
}

const OK: &[u8] = &[0, 0, 0, 2, 0, 0, 0];
const END: &[u8] = &[0xfe, 0, 0, 2, 0];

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

fn column(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for text in ["def", "app", "t", "t", name, name] {
        out.push(text.len() as u8);
        out.extend_from_slice(text.as_bytes());
    }
    out.extend_from_slice(&[12, 45, 0, 11, 0, 0, 0, 253, 0, 0, 0, 0, 0]);
    out
}

fn error(text: &str) -> Vec<u8> {
    [b"\xff\x25\x05#70100", text.as_bytes()].concat()
}

/// `stop 1` sends one of two columns and then an error, `later 1` does that
/// when the statement runs. `heard` tells what came after such an error.
fn serve(mut client: TcpStream, heard: &Mutex<Vec<String>>) -> io::Result<()> {
    let mut greeting = b"\x0a8.0.0\0\x01\0\0\0abcdefgh\0\xdf\xf7\x2d\x02\0\x0f\0\x15".to_vec();
    greeting.extend_from_slice(&[0; 10]);
    greeting.extend_from_slice(b"ijklmnopqrst\0mysql_native_password\0");
    send(&mut client, 0, &[&greeting])?;
    packet(&mut client)?;
    send(&mut client, 2, &[OK])?;
    let (a, b) = (column("a"), column("b"));
    let (mut stopped, mut later) = (false, 0);
    loop {
        let command = packet(&mut client)?;
        let text = String::from_utf8_lossy(&command[1..]).into_owned();
        if stopped {
            let mut heard = heard.lock().expect("no panic");
            heard.push(format!("{:x} {text:?}", command[0]));
        }
        let (kind, number) = text.split_once(' ').unwrap_or((&text, "0"));
        let number = number.parse().unwrap_or(0);
        let stop = match (command[0], kind) {
            (1, _) => return Ok(()),
            // Nobody waits for an answer.
            (0x19, _) => continue,
            (9, _) => {
                send(&mut client, 1, &[b"Uptime: 1"])?;
                continue;
            }
            (0x1b, _) => {
                send(&mut client, 1, &[END])?;
                continue;
            }
            (3, "heard") => {
                let all = std::mem::take(&mut *heard.lock().expect("no panic"));
                send(&mut client, 1, &[&error(&all.join(", "))])?;
                continue;
            }
            (3 | 0x16, "stop") => number,
            (0x17, _) if later > 0 => later,
            (0x16, _) => {
                later = number;
                let head = b"\0\x07\0\0\0\x02\0\0\0\0\0\0";
                send(&mut client, 1, &[head, &a, &b, END])?;
                continue;
            }
            _ => {
                send(&mut client, 1, &[OK])?;
                continue;
            }
        };
        let head: &[u8] = match command[0] {
            0x16 => b"\0\x09\0\0\0\x02\0\0\0\0\0\0",
            _ => b"\x02",
        };
        let text = error("Query execution was interrupted");
        let mut answer: Vec<&[u8]> = vec![head, &a, &b];
        answer.truncate(1 + stop);
        answer.push(&text);
        send(&mut client, 1, &answer)?;
        stopped = true;
    }
}
