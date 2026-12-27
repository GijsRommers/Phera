//! `Pdo\Mysql::ATTR_COMPRESS`: packets travel in zlib frames.
//!
//! ```text
//! 3 bytes  length of the frame    1 byte  its number
//! 3 bytes  length of what is in it, or 0 when it is not compressed
//! ```

use std::io::{self, Read, Write};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

use super::buffer::Buffer;
use super::packet::malformed;

const HEADER: usize = 7;
const LARGEST: usize = 0xff_ffff;
/// Shorter packets do not get smaller, as in MySQL's own client.
const WORTH_IT: usize = 50;

pub(super) struct Compression {
    /// Frames from the server.
    pub(super) input: Buffer,
    output: Vec<u8>,
    sequence: u8,
}

impl Compression {
    pub(super) fn new() -> Self {
        Self {
            input: Buffer::new(),
            output: Vec::new(),
            sequence: 0,
        }
    }

    /// A command starts its own numbers.
    pub(super) fn restart(&mut self) {
        self.sequence = 0;
    }

    /// The frames for these packets.
    pub(super) fn encode(&mut self, packets: &[u8]) -> io::Result<&[u8]> {
        self.output.clear();
        for part in packets.chunks(LARGEST) {
            let header = self.output.len();
            self.output.extend_from_slice(&[0; HEADER]);
            let mut content = 0;
            if part.len() >= WORTH_IT {
                let level = flate2::Compression::default();
                let mut encoder = ZlibEncoder::new(&mut self.output, level);
                encoder.write_all(part)?;
                encoder.finish()?;
                content = part.len();
                if self.output.len() - header - HEADER >= part.len() {
                    self.output.truncate(header + HEADER);
                    content = 0;
                }
            }
            if content == 0 {
                self.output.extend_from_slice(part);
            }
            let length = self.output.len() - header - HEADER;
            let [a, b, c, _] = (length as u32).to_le_bytes();
            let [d, e, f, _] = (content as u32).to_le_bytes();
            self.output[header..header + HEADER].copy_from_slice(&[
                a,
                b,
                c,
                self.sequence,
                d,
                e,
                f,
            ]);
            self.sequence = self.sequence.wrapping_add(1);
        }
        Ok(&self.output)
    }

    /// Adds the content of the next frame to `packets`. Returns how many
    /// bytes have to be read first when it is not complete.
    pub(super) fn decode(&mut self, packets: &mut Buffer) -> io::Result<Option<usize>> {
        let unread = self.input.unread();
        let Some((&[a, b, c, sequence, d, e, f], rest)) = unread.split_first_chunk() else {
            return Ok(Some(HEADER - unread.len()));
        };
        let length = u32::from_le_bytes([a, b, c, 0]) as usize;
        let content = u32::from_le_bytes([d, e, f, 0]) as usize;
        let Some(frame) = rest.get(..length) else {
            return Ok(Some(length - rest.len()));
        };
        // PHP looks at these numbers too, and then the server has gone away.
        if sequence != self.sequence {
            return Err(io::ErrorKind::NotConnected.into());
        }
        if content == 0 {
            packets.room(length)[..length].copy_from_slice(frame);
            packets.filled(length);
        } else {
            let mut decoder = ZlibDecoder::new(frame);
            let mut left = content;
            while left > 0 {
                let room = packets.room_for(left);
                let size = room.len().min(left);
                let read = decoder.read(&mut room[..size]);
                let read = read.ok().filter(|&read| read > 0).ok_or_else(malformed)?;
                packets.filled(read);
                left -= read;
            }
        }
        self.sequence = sequence.wrapping_add(1);
        self.input.consume(HEADER + length);
        Ok(None)
    }
}
