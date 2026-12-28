//! The packets of one MySQL connection.
//!
//! ```text
//! 3 bytes  length    1 byte  number, from 0 for each command    the content
//! ```
//!
//! A content of 16 MB or more is cut into several packets; the last one is
//! the first that is not full.

use std::io;
use std::ops::Range;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::drivers::socket::Socket;

mod auth;
mod buffer;
mod client;
mod compression;
mod login;
mod packet;
mod patience;

#[cfg(test)]
mod scripted;

pub(super) use client::{Client, Format, Head, Server, out_of_sync};
pub(super) use login::{Account, Login, log_in};
pub(super) use packet::{Reader, malformed, push_text};

use buffer::Buffer;
use compression::Compression;
#[cfg(test)]
use patience::LONGEST_ANSWER;
use patience::Patience;

const HEADER: usize = 4;
const FULL: usize = 0xff_ffff;
/// How much of a result may still come after the goodbye.
const LEFT_OVER: u64 = 1024 * 1024;

pub(super) struct Transport {
    /// `None` after an error: part of a packet may be left unread.
    socket: Option<Box<dyn Socket>>,
    input: Buffer,
    output: Vec<u8>,
    compression: Option<Box<Compression>>,
    sequence: u8,
    patience: Patience,
}

impl Transport {
    pub(super) fn new(socket: Box<dyn Socket>) -> Self {
        Self {
            socket: Some(socket),
            input: Buffer::new(),
            output: Vec::new(),
            compression: None,
            sequence: 0,
            patience: Patience::default(),
        }
    }

    pub(super) fn is_closed(&self) -> bool {
        self.socket.is_none()
    }

    pub(super) fn retire(&mut self) {
        self.socket = None;
    }

    /// The socket, to go on over TLS. What the server sent before that is
    /// refused: nobody vouches for it.
    fn into_socket(mut self) -> io::Result<Box<dyn Socket>> {
        if !self.input.unread().is_empty() {
            return Err(malformed());
        }
        self.socket.take().ok_or_else(closed)
    }

    fn compress(&mut self) {
        self.compression = Some(Box::new(Compression::new()));
    }

    /// Adds a packet to what [`Transport::send`] writes.
    fn push(&mut self, encode: impl FnOnce(&mut Vec<u8>)) {
        let header = self.output.len();
        self.output.extend_from_slice(&[0; HEADER]);
        encode(&mut self.output);
        let length = self.output.len() - header - HEADER;
        if length >= FULL {
            return self.push_parts(header);
        }
        let [a, b, c, _] = (length as u32).to_le_bytes();
        self.output[header..header + HEADER].copy_from_slice(&[a, b, c, self.sequence]);
        self.sequence = self.sequence.wrapping_add(1);
    }

    #[cold]
    fn push_parts(&mut self, header: usize) {
        let content = self.output.split_off(header + HEADER);
        self.output.truncate(header);
        self.output
            .reserve(content.len() + (content.len() / FULL + 1) * HEADER);
        let mut parts = content.chunks(FULL);
        loop {
            // An empty one follows the last full one.
            let part = parts.next().unwrap_or_default();
            let [a, b, c, _] = (part.len() as u32).to_le_bytes();
            self.output.extend_from_slice(&[a, b, c, self.sequence]);
            self.output.extend_from_slice(part);
            self.sequence = self.sequence.wrapping_add(1);
            if part.len() < FULL {
                return;
            }
        }
    }

    /// Adds a command, which starts the numbers again.
    fn command(&mut self, encode: impl FnOnce(&mut Vec<u8>)) {
        self.sequence = 0;
        if let Some(compression) = &mut self.compression {
            compression.restart();
        }
        self.push(encode);
    }

    async fn send(&mut self) -> io::Result<()> {
        // One that is lost here is made again.
        let mut patience = std::mem::take(&mut self.patience);
        let result = patience.limit(self.write()).await;
        self.patience = patience;
        self.output.clear();
        if self.output.capacity() > FULL {
            self.output = Vec::new();
        }
        result
    }

    async fn write(&mut self) -> io::Result<()> {
        // It comes back when all is written, and not when a request stops.
        let mut socket = self.socket.take().ok_or_else(closed)?;
        let output = match &mut self.compression {
            Some(compression) => compression.encode(&self.output)?,
            None => &self.output,
        };
        socket.write_all(output).await?;
        socket.flush().await?;
        self.socket = Some(socket);
        Ok(())
    }

    /// The first byte of the next packet, if that has arrived.
    #[inline]
    fn peek(&self) -> Option<u8> {
        self.input.unread().get(HEADER).copied()
    }

    /// Where the next packet is in [`Transport::content`], if all of it is
    /// there. It stays there until more is read.
    #[inline]
    fn ready(&mut self) -> io::Result<Option<Range<usize>>> {
        let unread = self.input.unread();
        let Some(&[a, b, c, sequence]) = unread.first_chunk::<HEADER>() else {
            return Ok(None);
        };
        let length = u32::from_le_bytes([a, b, c, 0]) as usize;
        if length == FULL {
            return self.ready_in_parts();
        }
        if unread.len() < HEADER + length {
            return Ok(None);
        }
        let start = self.input.start() + HEADER;
        if self.expect(sequence).is_err() {
            return Err(self.out_of_order(start..start + length));
        }
        self.input.consume(HEADER + length);
        Ok(Some(start..start + length))
    }

    #[inline]
    fn expect(&mut self, sequence: u8) -> io::Result<()> {
        // The numbers of packets in frames are not reliable.
        if sequence != self.sequence && self.compression.is_none() {
            return Err(closed());
        }
        self.sequence = sequence.wrapping_add(1);
        Ok(())
    }

    /// A server that gives up on the connection says why before it leaves,
    /// `The client was disconnected by the server because of inactivity`. That
    /// is no answer to a command, so its number is another one.
    #[cold]
    fn out_of_order(&self, packet: Range<usize>) -> io::Error {
        match self.content(packet) {
            content @ [client::ERROR, ..] => io::Error::other(Farewell(content.to_vec())),
            _ => closed(),
        }
    }

    #[cold]
    fn ready_in_parts(&mut self) -> io::Result<Option<Range<usize>>> {
        let mut parts = Vec::new();
        let mut unread = self.input.unread();
        loop {
            let Some((&[a, b, c, sequence], rest)) = unread.split_first_chunk::<HEADER>() else {
                return Ok(None);
            };
            let length = u32::from_le_bytes([a, b, c, 0]) as usize;
            let Some((_, rest)) = rest.split_at_checked(length) else {
                return Ok(None);
            };
            parts.push((length, sequence));
            unread = rest;
            if length < FULL {
                break;
            }
        }
        // Close the gaps that the headers leave.
        let start = self.input.start() + HEADER;
        let (mut from, mut to) = (self.input.start(), start);
        for &(length, sequence) in &parts {
            self.expect(sequence)?;
            from += HEADER;
            self.input.all_mut().copy_within(from..from + length, to);
            from += length;
            to += length;
        }
        self.input.consume(from - self.input.start());
        Ok(Some(start..to))
    }

    #[inline]
    fn content(&self, packet: Range<usize>) -> &[u8] {
        &self.input.all()[packet]
    }

    /// How many bytes the packet that is not complete yet still needs.
    fn missing(&self) -> usize {
        let unread = self.input.unread();
        match unread.first_chunk::<HEADER>() {
            Some(&[a, b, c, _]) => {
                let length = u32::from_le_bytes([a, b, c, 0]) as usize;
                // Of one in parts only the next part is known.
                (HEADER + length).saturating_sub(unread.len()).max(HEADER)
            }
            None => HEADER - unread.len(),
        }
    }

    /// Reads what the server has sent, and waits if that is nothing.
    async fn fill(&mut self) -> io::Result<()> {
        let mut patience = std::mem::take(&mut self.patience);
        let result = patience.limit(self.read()).await;
        self.patience = patience;
        if result.is_err() {
            self.retire();
        }
        result
    }

    async fn read(&mut self) -> io::Result<()> {
        let missing = self.missing();
        let socket = self.socket.as_mut().ok_or_else(closed)?;
        let Some(compression) = &mut self.compression else {
            return receive(socket, &mut self.input, missing).await;
        };
        while let Some(missing) = compression.decode(&mut self.input)? {
            receive(socket, &mut compression.input, missing).await?;
        }
        Ok(())
    }

    async fn receive(&mut self) -> io::Result<Range<usize>> {
        loop {
            match self.ready() {
                Ok(Some(packet)) => return Ok(packet),
                Ok(None) => self.fill().await?,
                Err(error) => {
                    self.retire();
                    return Err(error);
                }
            }
        }
    }

    /// Hangs up, and waits until the server has left too. Until then it counts
    /// the session, and a pool that is full would open one more than
    /// `max_user_connections` allows.
    async fn finish(&mut self) {
        let Some(mut socket) = self.socket.take() else {
            return;
        };
        if socket.shutdown().await.is_ok() {
            // A server that is sending rows only sees that nobody reads them
            // once the socket is closed.
            let mut left_over = socket.take(LEFT_OVER);
            let _ = tokio::io::copy(&mut left_over, &mut tokio::io::sink()).await;
        }
    }
}

async fn receive(
    socket: &mut Box<dyn Socket>,
    buffer: &mut Buffer,
    missing: usize,
) -> io::Result<()> {
    let read = socket.read(buffer.room_for(missing)).await?;
    if read == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    buffer.filled(read);
    Ok(())
}

/// The error packet of a server that ends the connection.
#[derive(Debug)]
struct Farewell(Vec<u8>);

impl std::fmt::Display for Farewell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("the server ended the connection")
    }
}

impl std::error::Error for Farewell {}

fn closed() -> io::Error {
    io::ErrorKind::NotConnected.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn exchange(compressed: bool, sizes: &[usize]) -> io::Result<()> {
        let (client, server) = tokio::io::duplex(100_000);
        let mut client = Transport::new(Box::new(client));
        let mut server = Transport::new(Box::new(server));
        if compressed {
            client.compress();
            server.compress();
        }
        let content = |size: usize| (0..size).map(|i| (i * 7 % 251) as u8).collect::<Vec<_>>();
        let send = async {
            client.sequence = 0;
            for &size in sizes {
                client.push(|out| out.extend_from_slice(&content(size)));
            }
            client.send().await
        };
        let read = async {
            for &size in sizes {
                let packet = server.receive().await?;
                assert!(server.content(packet) == content(size), "{size}");
            }
            Ok(())
        };
        tokio::try_join!(send, read)?;
        Ok(())
    }

    #[tokio::test]
    async fn packets_of_any_size_come_whole() -> io::Result<()> {
        for compressed in [false, true] {
            exchange(compressed, &[0, 1, 3, 49, 50, 16_380, 16_384, 0, 40_000]).await?;
            exchange(compressed, &[FULL - 1, FULL, 5, FULL + 1, 2 * FULL, 1]).await?;
        }
        Ok(())
    }

    #[tokio::test]
    async fn a_connection_is_finished_when_the_server_has_left() {
        let (client, mut server) = tokio::io::duplex(100);
        let mut client = Transport::new(Box::new(client));
        let left = std::cell::Cell::new(false);
        let serve = async {
            let mut rest = Vec::new();
            server.read_to_end(&mut rest).await.expect("read the end");
            tokio::task::yield_now().await;
            left.set(true);
            drop(server);
        };
        let finish = async {
            client.finish().await;
            assert!(left.get());
        };
        tokio::join!(finish, serve);
    }

    #[tokio::test]
    async fn a_wrong_number_or_a_short_packet_ends_the_connection() {
        for bytes in [&b"\x01\0\0\x01a"[..], b"\x05\0\0\0ab"] {
            let (client, mut server) = tokio::io::duplex(100);
            server.write_all(bytes).await.expect("room for it");
            drop(server);
            let mut client = Transport::new(Box::new(client));
            assert!(client.receive().await.is_err());
            assert!(client.is_closed());
        }
    }
}
