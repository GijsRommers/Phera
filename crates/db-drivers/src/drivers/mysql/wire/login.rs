//! `new PDO('mysql:host=db;charset=utf8mb4', 'app', 'secret')`: the server
//! greets, and the client answers with the account and what it can do.

use rustls::pki_types::ServerName;
use tokio_rustls::TlsConnector;

use super::auth::Plugin;
use super::client::{Client, ERROR, lost, server_error};
use super::packet::{Reader, malformed, push_text};
use super::{Socket, Transport};
use crate::connect_options::MysqlOptions;
use crate::drivers::mysql::charsets::Charset;
use crate::drivers::mysql::tls;
use crate::errors::DbError;

/// What the client and the server agree on.
mod can {
    pub const LONG_PASSWORD: u32 = 1;
    pub const FOUND_ROWS: u32 = 1 << 1;
    pub const LONG_FLAG: u32 = 1 << 2;
    pub const CONNECT_WITH_DB: u32 = 1 << 3;
    pub const COMPRESS: u32 = 1 << 5;
    pub const LOCAL_FILES: u32 = 1 << 7;
    pub const IGNORE_SPACE: u32 = 1 << 8;
    pub const PROTOCOL_41: u32 = 1 << 9;
    pub const TLS: u32 = 1 << 11;
    pub const TRANSACTIONS: u32 = 1 << 13;
    pub const SECURE_CONNECTION: u32 = 1 << 15;
    pub const MULTI_STATEMENTS: u32 = 1 << 16;
    pub const MULTI_RESULTS: u32 = 1 << 17;
    pub const PS_MULTI_RESULTS: u32 = 1 << 18;
    pub const PLUGIN_AUTH: u32 = 1 << 19;
    pub const CONNECT_ATTRS: u32 = 1 << 20;
    pub const LONG_AUTH_DATA: u32 = 1 << 21;
    pub const DEPRECATE_EOF: u32 = 1 << 24;
}

/// The largest packet that the protocol allows. One that the server finds too
/// large is for the server to refuse, as with PHP.
const MAX_PACKET: u32 = 1 << 30;

#[derive(Clone, Default)]
pub(in super::super) struct Account {
    pub user: String,
    pub password: String,
    pub database: String,
}

/// How to log in.
pub(in super::super) struct Login<'a> {
    pub account: Account,
    pub host: &'a str,
    pub options: &'a MysqlOptions,
    /// `None` takes the one that the server proposes.
    pub charset: Option<Charset>,
    /// Nobody can read along, as on a Unix socket.
    pub private: bool,
}

/// What stays the same after the login.
pub(super) struct Session {
    pub id: u32,
    pub version: String,
    pub charset: Charset,
    /// A session that starts again has another one.
    pub other_charset: bool,
    pub account: Account,
    /// The server leaves out the packet between the columns and the rows.
    pub no_end_of_columns: bool,
    pub private: bool,
    pub nonce: Vec<u8>,
    /// How the account showed that it knows the password.
    pub plugin: Plugin,
    capabilities: u32,
}

struct Greeting {
    version: String,
    id: u32,
    nonce: Vec<u8>,
    capabilities: u32,
    charset: u8,
    plugin: Plugin,
}

impl Greeting {
    fn parse(content: &[u8]) -> std::io::Result<Self> {
        let mut read = Reader::new(content);
        if read.u8()? != 10 {
            return Err(malformed());
        }
        // MariaDB hides behind `5.5.5-` for old replication clients.
        let version = read.until_zero();
        let version = version.strip_prefix(b"5.5.5-").unwrap_or(version);
        let version = String::from_utf8_lossy(version).into_owned();
        let id = read.u32()?;
        let mut nonce = read.bytes(8)?.to_vec();
        read.u8()?;
        let low = read.u16()?;
        let charset = read.u8()?;
        read.u16()?;
        let high = read.u16()?;
        let length = usize::from(read.u8()?);
        read.bytes(10)?;
        // It ends with a zero byte that is not part of it.
        let rest = read.bytes(length.saturating_sub(8).max(13))?;
        nonce.extend_from_slice(rest.strip_suffix(&[0]).unwrap_or(rest));
        Ok(Self {
            version,
            id,
            nonce,
            capabilities: u32::from(low) | u32::from(high) << 16,
            charset,
            plugin: Plugin::parse(read.until_zero()).unwrap_or(Plugin::Native),
        })
    }
}

impl Session {
    /// `COM_RESET_CONNECTION` came with MySQL 5.7.3 and MariaDB 10.2.4.
    pub fn can_reset(&self) -> bool {
        let maria = self.version.contains("MariaDB");
        let mut parts = self
            .version
            .split(|c: char| !c.is_ascii_digit())
            .map(|part| part.parse().unwrap_or(0));
        let mut part = || parts.next().unwrap_or(0);
        let version = (part(), part(), part());
        version >= if maria { (10, 2, 4) } else { (5, 7, 3) }
    }

    fn has(&self, capability: u32) -> bool {
        self.capabilities & capability != 0
    }

    /// The start of the login, which also asks for TLS.
    fn push_request(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.capabilities.to_le_bytes());
        out.extend_from_slice(&MAX_PACKET.to_le_bytes());
        // Every collation that is the first of its character set fits.
        out.push(self.charset.number);
        out.extend_from_slice(&[0; 23]);
    }

    /// What shows the server that the account knows its password.
    pub fn proof(&self) -> Vec<u8> {
        let password = &self.account.password;
        self.plugin.proof(password, &self.nonce, self.private)
    }

    fn push_login(&self, out: &mut Vec<u8>) {
        self.push_request(out);
        push_until_zero(out, &self.account.user);
        push_text(out, &self.proof());
        if self.has(can::CONNECT_WITH_DB) {
            push_until_zero(out, &self.account.database);
        }
        self.push_client(out);
    }

    /// The other account of `$mysqli->change_user()`.
    pub fn push_change_user(&self, out: &mut Vec<u8>) {
        push_until_zero(out, &self.account.user);
        push_text(out, &self.proof());
        push_until_zero(out, &self.account.database);
        out.extend_from_slice(&u16::from(self.charset.number).to_le_bytes());
        self.push_client(out);
    }

    fn push_client(&self, out: &mut Vec<u8>) {
        if self.has(can::PLUGIN_AUTH) {
            push_until_zero(out, self.plugin.name());
        }
        if self.has(can::CONNECT_ATTRS) {
            let mut attributes = Vec::new();
            push_text(&mut attributes, b"_client_name");
            push_text(&mut attributes, b"phera");
            push_text(out, &attributes);
        }
    }
}

/// A zero byte ends the text, so it cannot have one itself.
fn push_until_zero(out: &mut Vec<u8>, text: &str) {
    let text = text.as_bytes();
    let end = text.iter().position(|&byte| byte == 0);
    out.extend_from_slice(&text[..end.unwrap_or(text.len())]);
    out.push(0);
}

fn wanted(login: &Login<'_>) -> u32 {
    let options = login.options;
    let mut wanted = can::LONG_PASSWORD
        | can::LONG_FLAG
        | can::PROTOCOL_41
        | can::TRANSACTIONS
        // As in PHP, which refuses each request for a file by itself.
        | can::LOCAL_FILES
        | can::SECURE_CONNECTION
        | can::MULTI_RESULTS
        | can::PS_MULTI_RESULTS
        | can::PLUGIN_AUTH
        | can::CONNECT_ATTRS
        | can::LONG_AUTH_DATA
        | can::DEPRECATE_EOF;
    for (condition, capability) in [
        (options.multiple, can::MULTI_STATEMENTS),
        (options.found_rows, can::FOUND_ROWS),
        (options.ignore_space, can::IGNORE_SPACE),
        (options.compress, can::COMPRESS),
        (options.ssl.is_some(), can::TLS),
        (!login.account.database.is_empty(), can::CONNECT_WITH_DB),
    ] {
        if condition {
            wanted |= capability;
        }
    }
    wanted
}

/// Logs in over a socket that was just opened.
pub(in super::super) async fn log_in(
    socket: Box<dyn Socket>,
    login: Login<'_>,
) -> Result<Client, DbError> {
    let mut transport = Transport::new(socket);
    let packet = transport.receive().await.map_err(lost)?;
    let content = transport.content(packet);
    if content.first() == Some(&ERROR) {
        // `Too many connections`
        return Err(server_error(content));
    }
    let greeting = Greeting::parse(content).map_err(lost)?;
    let capabilities = wanted(&login) & greeting.capabilities;
    let greeted = Charset::numbered(greeting.charset);
    let mut session = Session {
        id: greeting.id,
        version: greeting.version,
        // MariaDB 11.8 greets with one that has a number above 255.
        charset: login.charset.or(greeted).unwrap_or_default(),
        other_charset: login.charset.is_some() || greeted.is_none(),
        account: login.account,
        no_end_of_columns: capabilities & can::DEPRECATE_EOF != 0,
        private: login.private,
        nonce: greeting.nonce,
        plugin: greeting.plugin,
        capabilities,
    };
    if let Some(settings) = &login.options.ssl {
        if !session.has(can::TLS) {
            return Err(tls::failure());
        }
        transport.push(|out| session.push_request(out));
        transport.send().await.map_err(|_| tls::failure())?;
        transport = encrypt(transport, login.host, settings).await?;
        session.private = true;
    }
    transport.push(|out| session.push_login(out));
    transport.send().await.map_err(lost)?;
    let compress = session.has(can::COMPRESS);
    let mut client = Client::new(transport, session, login.options.multiple);
    client.prove().await?;
    if compress {
        client.transport.compress();
    }
    Ok(client)
}

async fn encrypt(
    transport: Transport,
    host: &str,
    settings: &crate::connect_options::MysqlTls,
) -> Result<Transport, DbError> {
    let config = tls::config(settings).await?;
    let name = ServerName::try_from(host.to_owned()).map_err(|_| tls::failure())?;
    let sequence = transport.sequence;
    let socket = transport.into_socket().map_err(|_| tls::failure())?;
    let socket = TlsConnector::from(config)
        .connect(name, socket)
        .await
        .map_err(|_| tls::failure())?;
    let mut transport = Transport::new(Box::new(socket));
    transport.sequence = sequence;
    Ok(transport)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reset_needs_a_server_that_knows_it() {
        for (version, expected) in [
            ("8.4.0", true),
            ("5.7.3-log", true),
            ("5.7.2", false),
            ("10.6.12-MariaDB-log", true),
            ("10.2.3-MariaDB", false),
            ("11.4.2-MariaDB", true),
            ("odd", false),
        ] {
            let session = Session {
                id: 0,
                version: version.into(),
                charset: Charset::default(),
                other_charset: false,
                account: Account::default(),
                no_end_of_columns: true,
                private: false,
                nonce: Vec::new(),
                plugin: Plugin::Native,
                capabilities: 0,
            };
            assert_eq!(session.can_reset(), expected, "{version}");
        }
    }
}
