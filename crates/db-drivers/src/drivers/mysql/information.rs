//! `PDO::ATTR_SERVER_INFO` reports the server's current MySQL counters.

use super::Mysql;
use crate::errors::DbError;

impl Mysql {
    pub fn connection_status(&self) -> String {
        if self.unix_socket {
            "Localhost via UNIX socket".into()
        } else {
            format!("{} via TCP/IP", self.host)
        }
    }

    /// `Uptime: 7  Threads: 1  Questions: 2 ...`, as the server puts it.
    pub async fn server_info(&mut self) -> Result<String, DbError> {
        self.check_pending().await?;
        let text = self.client.statistics().await?;
        Ok(String::from_utf8_lossy(&text).into_owned())
    }
}
