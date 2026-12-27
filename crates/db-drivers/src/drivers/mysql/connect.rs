//! MySQL connection options configured before returning a PDO connection.

use std::io;
use std::time::Duration;

use tokio::net::{TcpStream, UnixStream};

use super::wire::{Account, Client, Login, log_in};
use super::{Charset, Encoding, Mysql};
use crate::connect_options::MysqlOptions;
use crate::drivers::socket::{self, Socket};
use crate::dsn::Dsn;
use crate::errors::DbError;

fn failure(code: i64, detail: impl Into<String>) -> DbError {
    DbError {
        state: "HY000".into(),
        code: Some(code),
        detail: detail.into(),
    }
}

/// `Connection refused`, without the number that Rust adds to it.
fn refused(error: &io::Error) -> DbError {
    let mut detail = error.to_string();
    if let Some(end) = detail.find(" (os error") {
        detail.truncate(end);
    }
    failure(2002, detail)
}

async fn open(dsn: &Dsn) -> Result<Box<dyn Socket>, DbError> {
    if let Some(path) = dsn.fields.get("unix_socket") {
        let socket = UnixStream::connect(path).await;
        return Ok(Box::new(socket.map_err(|error| refused(&error))?));
    }
    let host = dsn.get("host", "localhost");
    let addresses = tokio::net::lookup_host((host, dsn.port()?)).await;
    let addresses = addresses.map_err(|error| {
        let cause = error.to_string();
        let cause = cause.rsplit_once(": ").map_or(&*cause, |(_, cause)| cause);
        failure(
            2002,
            format!("php_network_getaddresses: getaddrinfo for {host} failed: {cause}"),
        )
    })?;
    let mut last = io::ErrorKind::AddrNotAvailable.into();
    for address in addresses {
        match TcpStream::connect(address).await {
            Ok(socket) => {
                let ready = socket.set_nodelay(true).and_then(|()| socket::tcp(socket));
                return Ok(Box::new(ready.map_err(|error| refused(&error))?));
            }
            Err(error) => last = error,
        }
    }
    Err(refused(&last))
}

/// The statements that give a session after `COM_RESET_CONNECTION` what a new
/// one has.
fn after_reset(charset: Option<Charset>, options: &MysqlOptions) -> Vec<String> {
    let mut statements = Vec::new();
    statements.extend(charset.map(|charset| charset.set_names()));
    if options.ignore_space {
        statements.push(
            "SET sql_mode = CONCAT_WS(',', NULLIF(@@sql_mode, ''), 'IGNORE_SPACE')".to_owned(),
        );
    }
    statements.extend(options.init.clone());
    if !options.autocommit {
        statements.push("SET autocommit=0".to_owned());
    }
    statements
}

async fn configure(client: &mut Client, options: &MysqlOptions) -> Result<(), DbError> {
    if let Some(init) = &options.init {
        client.run(init.as_bytes()).await?;
    }
    if !options.autocommit {
        client.run(b"SET autocommit=0").await?;
    }
    Ok(())
}

impl Mysql {
    pub async fn connect(dsn: &Dsn, user: &str, password: &str) -> Result<Self, DbError> {
        let options = &dsn.options.mysql;
        // PHP knows the names of the character sets itself.
        let asked = match dsn.fields.get("charset") {
            Some(name) => {
                let charset = Charset::named(name);
                Some(charset.ok_or_else(|| failure(2019, "Unknown character set"))?)
            }
            None => None,
        };
        let connect = async {
            let login = Login {
                account: Account {
                    user: user.to_owned(),
                    password: password.to_owned(),
                    database: dsn.get("dbname", "").to_owned(),
                },
                host: dsn.get("host", "localhost"),
                options,
                charset: asked.map(|charset| charset.number.into()),
                private: dsn.fields.contains_key("unix_socket"),
            };
            log_in(open(dsn).await?, login).await.map_err(|error| {
                let state = "HY000".into();
                DbError { state, ..error }
            })
        };
        let seconds = dsn.options.timeout.unwrap_or(30) as u32;
        let mut client = if seconds == 0 {
            connect.await?
        } else {
            tokio::time::timeout(Duration::from_secs(u64::from(seconds)), connect)
                .await
                .map_err(|_| failure(2002, "Connection timed out"))??
        };
        configure(&mut client, options).await?;
        let greeted = || Charset::numbered(u8::try_from(client.charset()).ok()?);
        let charset = asked.or_else(greeted);
        Ok(Self {
            encoding: charset
                .map(|charset| Encoding::of(charset.name()))
                .unwrap_or_default(),
            version: client.version().to_owned(),
            client: Box::new(client),
            active: None,
            statements: Default::default(),
            last_insert_id: 0,
            pending_exec_rows: false,
            db_changed: false,
            session_dirty: false,
            after_reset: after_reset(asked, options),
            charset,
            database: dsn.get("dbname", "").to_owned(),
            options: options.clone(),
            reusable: true,
            host: dsn.get("host", "localhost").to_owned(),
            unix_socket: dsn.fields.contains_key("unix_socket"),
        })
    }
}
