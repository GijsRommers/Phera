//! MySQL connection options configured before returning a PDO connection.

use std::time::Duration;

use mysql_async::prelude::Queryable;
use mysql_async::{Conn, OptsBuilder, Row};

use super::{Encoding, Mysql, configure, error, tls};
use crate::dsn::Dsn;
use crate::errors::DbError;

/// The most that the protocol allows.
const MAX_PACKET: usize = 1 << 30;

/// The default of MySQL.
const WAIT_TIMEOUT: usize = 28_800;

/// `ER_UNKNOWN_CHARACTER_SET`
const UNKNOWN_CHARSET: i64 = 1115;

/// PHP knows the names of the character sets itself.
fn unknown_charset() -> DbError {
    DbError {
        state: "HY000".into(),
        code: Some(2019),
        detail: "Unknown character set".into(),
    }
}

/// The full version of the server, asked for together with `SET NAMES`: each
/// question of its own would make every `new mysqli()` wait for the network.
async fn version(
    connection: &mut Conn,
    charset: Option<&str>,
) -> Result<String, mysql_async::Error> {
    let names = charset.map_or_else(String::new, |charset| format!("SET NAMES {charset}; "));
    let sql = format!("{names}SELECT VERSION()");
    let mut result = connection.query_iter(sql).await?;
    if charset.is_some() {
        result.collect::<Row>().await?;
    }
    let version = result.collect::<String>().await?.pop();
    result.drop_result().await?;
    Ok(version.unwrap_or_default())
}

impl Mysql {
    pub async fn connect(dsn: &Dsn, user: &str, password: &str) -> Result<Self, DbError> {
        let port = dsn.port()?;
        let settings = &dsn.options.mysql;
        let connect = async {
            let mut options = OptsBuilder::default()
                .ip_or_hostname(dsn.get("host", "localhost"))
                .tcp_port(port)
                .tcp_nodelay(true)
                .user(Some(user))
                .pass(Some(password))
                .db_name(Some(dsn.get("dbname", "")))
                .prefer_socket(false)
                .socket(dsn.fields.get("unix_socket").cloned())
                .client_found_rows(settings.found_rows);
            if settings.compress {
                options = options.compression(mysql_async::Compression::default());
            }
            // See `statements`: the client would share one between PHP statements.
            options = options.stmt_cache_size(0);
            // The client asks the server for these if they are not given. Like
            // PHP, it leaves a packet that is too large to the server to
            // refuse. Only the pool of `mysql_async` reads the other one.
            options = options
                .max_allowed_packet(Some(MAX_PACKET))
                .wait_timeout(Some(WAIT_TIMEOUT));
            if let Some(tls) = &settings.ssl {
                options = options.ssl_opts(tls::options(tls).await?);
            }
            Conn::new(options).await.map_err(|failure| {
                if settings.ssl.is_some() && !matches!(failure, mysql_async::Error::Server(_)) {
                    return tls::failure();
                }
                let mut failure = error(failure);
                failure.state = "HY000".into();
                failure
            })
        };
        let seconds = dsn.options.timeout.unwrap_or(30) as u32;
        let mut connection = if seconds == 0 {
            connect.await?
        } else {
            tokio::time::timeout(Duration::from_secs(u64::from(seconds)), connect)
                .await
                .map_err(|_| DbError {
                    state: "HY000".into(),
                    code: Some(2002),
                    detail: "Connection timed out".into(),
                })??
        };
        let charset = dsn.fields.get("charset").cloned();
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
        if charset
            .as_ref()
            .is_some_and(|name| !name.bytes().all(plain))
        {
            return Err(unknown_charset());
        }
        let version = version(&mut connection, charset.as_deref())
            .await
            .map_err(|failure| match error(failure) {
                failure if failure.code == Some(UNKNOWN_CHARSET) => unknown_charset(),
                failure => failure,
            })?;
        configure(&mut connection, settings).await?;
        let database = dsn.get("dbname", "").to_owned();
        let (reset_sql_with_db, reset_sql_keep_db) =
            super::build_reset_sql(&database, charset.as_deref(), settings);
        Ok(Self {
            connection: Some(connection),
            active: None,
            statements: Default::default(),
            version,
            last_insert_id: 0,
            pending_exec_rows: false,
            db_changed: false,
            session_dirty: false,
            reset_sql_with_db,
            reset_sql_keep_db,
            encoding: Encoding::of(charset.as_deref().unwrap_or("utf8mb4")),
            charset,
            database,
            options: settings.clone(),
            reusable: true,
            host: dsn.get("host", "localhost").to_owned(),
            unix_socket: dsn.fields.contains_key("unix_socket"),
        })
    }
}
