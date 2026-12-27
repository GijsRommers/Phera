//! Common socket type for TCP, TLS and Unix-domain streams.

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
mod read_interest;

pub(super) trait Socket: AsyncRead + AsyncWrite + Send + Sync + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Sync + Unpin> Socket for T {}

/// The TCP socket as the drivers use it.
#[cfg(target_os = "macos")]
pub(super) fn tcp(socket: TcpStream) -> std::io::Result<read_interest::Tcp> {
    read_interest::Tcp::new(socket)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn tcp(socket: TcpStream) -> std::io::Result<TcpStream> {
    Ok(socket)
}
