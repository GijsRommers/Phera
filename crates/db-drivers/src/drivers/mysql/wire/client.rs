//! Commands and their answers. `SELECT 1; SELECT 2` has two results, each of
//! them a [`Head`] and its rows.

use std::io;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use super::packet::{Reader, malformed};
use super::{Farewell, Transport, login};
use crate::drivers::mysql::columns::{self, Columns};
use crate::drivers::mysql::values::{self, Parameter};
use crate::drivers::mysql::{Charset, Reply};
use crate::errors::DbError;

const QUIT: u8 = 0x01;
const QUERY: u8 = 0x03;
const STATISTICS: u8 = 0x09;
const PING: u8 = 0x0e;
const CHANGE_USER: u8 = 0x11;
const PREPARE: u8 = 0x16;
const EXECUTE: u8 = 0x17;
const CLOSE_STATEMENT: u8 = 0x19;
const SET_OPTION: u8 = 0x1b;
const RESET: u8 = 0x1f;

pub(super) const OK: u8 = 0x00;
const LOCAL_INFILE: u8 = 0xfb;
/// The text of PHP. The options that it names are refused with their own error.
const FILES_FORBIDDEN: &str = "LOAD DATA LOCAL INFILE is forbidden, check related settings like \
    mysqli.allow_local_infile|mysqli.local_infile_directory or \
    Pdo\\Mysql::ATTR_LOCAL_INFILE|Pdo\\Mysql::ATTR_LOCAL_INFILE_DIRECTORY";
pub(super) const END: u8 = 0xfe;
pub(super) const ERROR: u8 = 0xff;

const IN_TRANSACTION: u16 = 0x0001;
const MORE_RESULTS: u16 = 0x0008;
const NO_BACKSLASH_ESCAPES: u16 = 0x0200;

/// How the cells of a row are written: as text for SQL text, in binary for a
/// prepared statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Format {
    Text,
    Binary,
}

/// The start of a result.
pub(in super::super) enum Head {
    /// A statement without rows, `INSERT INTO t VALUES (1)`.
    Done(Reply),
    /// The rows follow, for [`Client::rows`].
    Rows(Columns),
}

/// A statement that the server has prepared.
#[derive(Clone, Default)]
pub(in super::super) struct Server {
    pub id: u32,
    /// The type of each parameter, one of [`columns::kind`].
    pub parameters: Arc<[u8]>,
    pub columns: Columns,
}

/// What the server sends next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Nothing, it waits for a command.
    Idle,
    /// The answer to a command, or its next result.
    Answer,
    /// A row, or the end of the rows.
    Rows,
    /// That it is still there.
    Pong,
    /// Nothing, but like PHP this still waits for the columns of a result that
    /// the server gave up on. No command can follow.
    Stuck,
}

/// How long a server gets to end a session that has nothing to do.
const GOODBYE: Duration = Duration::from_secs(1);
/// The same in the middle of a query, which it may not stop before the end:
/// `SELECT COUNT(*) FROM a, b, c` does not notice that nobody waits for it.
const LAST_QUERY: Duration = Duration::from_secs(30);

pub(in super::super) struct Client {
    pub(super) transport: Transport,
    pub(super) session: login::Session,
    /// The flags of the last answer; `None` after an error, which has none.
    status: Option<u16>,
    state: State,
    /// The server takes several statements in one text.
    multiple: bool,
}

impl Client {
    pub(super) fn new(transport: Transport, session: login::Session, multiple: bool) -> Self {
        Self {
            transport,
            session,
            status: None,
            state: State::Answer,
            multiple,
        }
    }

    pub(in super::super) fn is_closed(&self) -> bool {
        self.transport.is_closed()
    }

    pub(in super::super) fn id(&self) -> u32 {
        self.session.id
    }

    pub(in super::super) fn version(&self) -> &str {
        &self.session.version
    }

    /// The character set that the session started with.
    pub(in super::super) fn charset(&self) -> Charset {
        self.session.charset
    }

    /// Whether it needs that again after a reset.
    pub(in super::super) fn other_charset(&self) -> bool {
        self.session.other_charset
    }

    /// `None` when the last answer was an error.
    pub(in super::super) fn in_transaction(&self) -> Option<bool> {
        self.status.map(|status| status & IN_TRANSACTION != 0)
    }

    pub(in super::super) fn backslash_escapes(&self) -> Option<bool> {
        self.status.map(|status| status & NO_BACKSLASH_ESCAPES == 0)
    }

    pub(in super::super) async fn close(mut self) {
        let limit = match self.state {
            State::Idle | State::Pong | State::Stuck => GOODBYE,
            State::Answer | State::Rows => LAST_QUERY,
        };
        let goodbye = async {
            // In the middle of an answer the server does not read a command.
            if self.state == State::Idle && !self.is_closed() {
                self.transport.command(|out| out.push(QUIT));
                let _ = self.transport.send().await;
            }
            self.transport.finish().await;
        };
        // After that a server that hangs no longer keeps the place in the pool.
        let _ = tokio::time::timeout(limit, goodbye).await;
    }

    async fn command(&mut self, encode: impl FnOnce(&mut Vec<u8>)) -> Result<(), DbError> {
        match self.state {
            State::Idle => {}
            State::Stuck => return Err(out_of_sync()),
            // A request that was stopped left an answer behind.
            State::Answer | State::Rows | State::Pong => self.transport.retire(),
        }
        self.transport.command(encode);
        self.state = State::Answer;
        self.transport.send().await.map_err(lost)
    }

    /// The server sends no answer, so this goes with the next command.
    pub(in super::super) async fn close_statement(&mut self, id: u32) -> Result<(), DbError> {
        if self.state == State::Stuck {
            return Ok(());
        }
        let close = |out: &mut Vec<u8>| {
            out.push(CLOSE_STATEMENT);
            out.extend_from_slice(&id.to_le_bytes());
        };
        self.transport.command(close);
        if self.transport.compression.is_some() {
            // A frame holds the packets of one command.
            self.transport.send().await.map_err(lost)?;
        }
        Ok(())
    }

    pub(in super::super) async fn query(&mut self, sql: &[u8]) -> Result<Head, DbError> {
        self.command(|out| {
            out.push(QUERY);
            out.extend_from_slice(sql);
        })
        .await?;
        self.head(None).await
    }

    pub(in super::super) async fn prepare(&mut self, sql: &[u8]) -> Result<Server, DbError> {
        self.command(|out| {
            out.push(PREPARE);
            out.extend_from_slice(sql);
        })
        .await?;
        let packet = self.transport.receive().await.map_err(lost)?;
        let content = self.transport.content(packet.clone());
        if content.first() == Some(&ERROR) {
            return Err(self.refused(packet));
        }
        let mut read = Reader::new(content);
        let mut counts = || {
            if read.u8()? != OK {
                return Err(malformed());
            }
            Ok((read.u32()?, read.u16()?, read.u16()?))
        };
        let (id, columns, parameters) = counts().map_err(|cause| self.broken(cause))?;
        match self.described(parameters, columns).await {
            Ok((parameters, columns)) => {
                self.state = State::Idle;
                Ok(Server {
                    id,
                    parameters: columns::types(&parameters),
                    columns,
                })
            }
            Err(error) => {
                if self.state == State::Stuck {
                    // Nobody else knows the statement that the server made.
                    self.state = State::Idle;
                    let _ = self.close_statement(id).await;
                }
                Err(error)
            }
        }
    }

    /// The parameters and the columns of a statement.
    async fn described(
        &mut self,
        parameters: u16,
        columns: u16,
    ) -> Result<(Columns, Columns), DbError> {
        let parameters = self.columns(parameters.into(), None).await?;
        let columns = self.columns(columns.into(), None).await?;
        Ok((parameters, columns))
    }

    /// Runs a prepared statement, which has as many parameters as there are
    /// values. `known` are the columns that it had before.
    pub(in super::super) async fn execute<B: AsRef<[u8]>>(
        &mut self,
        id: u32,
        values: &[Parameter<B>],
        known: &Columns,
    ) -> Result<Head, DbError> {
        self.command(|out| {
            out.push(EXECUTE);
            out.extend_from_slice(&id.to_le_bytes());
            // No cursor, and run once.
            out.extend_from_slice(&[0, 1, 0, 0, 0]);
            if !values.is_empty() {
                values::push_parameters(values, out);
            }
        })
        .await?;
        self.head(Some(known)).await
    }

    /// The start of a result. Columns that are the same as `known` are not
    /// read again.
    async fn head(&mut self, known: Option<&Columns>) -> Result<Head, DbError> {
        match self.start(known).await? {
            Some(head) => Ok(head),
            None => Box::pin(self.refuse_files()).await,
        }
    }

    /// [`Client::head`], or `None` when the server asks for a file.
    async fn start(&mut self, known: Option<&Columns>) -> Result<Option<Head>, DbError> {
        let packet = self.transport.receive().await.map_err(lost)?;
        let content = self.transport.content(packet.clone());
        match content.first() {
            Some(&OK) => self.done(packet).map(|reply| Some(Head::Done(reply))),
            Some(&ERROR) => Err(self.refused(packet)),
            Some(&LOCAL_INFILE) => Ok(None),
            Some(_) => {
                let count = Reader::new(content).number();
                let count = count.map_err(|cause| self.broken(cause))?;
                let count = usize::try_from(count).unwrap_or(usize::MAX);
                let columns = self.columns(count, known).await?;
                self.state = State::Rows;
                Ok(Some(Head::Rows(columns)))
            }
            None => Err(self.broken(malformed())),
        }
    }

    /// The next result of the same command, if there is one.
    pub(in super::super) async fn next(&mut self) -> Result<Option<Head>, DbError> {
        if matches!(self.state, State::Idle | State::Stuck) {
            return Ok(None);
        }
        self.head(None).await.map(Some)
    }

    async fn columns(&mut self, count: usize, known: Option<&Columns>) -> Result<Columns, DbError> {
        if count == 0 {
            return Ok(Columns::default());
        }
        let mut definitions = columns::Definitions::new(count, known);
        for _ in 0..count {
            let packet = self.transport.receive().await.map_err(lost)?;
            self.check_part_of_columns(&packet)?;
            if let Err(cause) = definitions.push(self.transport.content(packet)) {
                return Err(self.broken(cause));
            }
        }
        if !self.session.no_end_of_columns {
            let packet = self.transport.receive().await.map_err(lost)?;
            self.check_part_of_columns(&packet)?;
            if self.transport.content(packet).first() != Some(&END) {
                return Err(self.broken(malformed()));
            }
        }
        definitions.finish().map_err(|cause| self.broken(cause))
    }

    /// The server can give up on the command before all columns are there, and
    /// then sends nothing more.
    #[inline]
    fn check_part_of_columns(&mut self, packet: &Range<usize>) -> Result<(), DbError> {
        let content = self.transport.content(packet.clone());
        if content.first() != Some(&ERROR) {
            return Ok(());
        }
        // The flags of the last answer stay: nobody can ask for them now.
        self.state = State::Stuck;
        Err(server_error(content))
    }

    /// Gives at most `limit` rows to `each`. After the last one it returns
    /// what the server says of the whole result.
    pub(in super::super) async fn rows(
        &mut self,
        limit: usize,
        mut each: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> Result<Option<Reply>, DbError> {
        // The last packet looks like a row that starts with a long cell, but
        // is too short to have one.
        let end = if self.session.no_end_of_columns {
            0xff_ffff
        } else {
            9
        };
        let mut left = limit;
        while left > 0 {
            let packet = match self.transport.ready() {
                Ok(Some(packet)) => packet,
                Ok(None) => {
                    self.transport.fill().await.map_err(lost)?;
                    continue;
                }
                Err(cause) => return Err(self.broken(cause)),
            };
            let content = self.transport.content(packet.clone());
            match content.first() {
                Some(&END) if content.len() < end => return self.done(packet).map(Some),
                Some(&ERROR) => return Err(self.refused(packet)),
                _ => each(content).map_err(|cause| self.broken(cause))?,
            }
            left -= 1;
        }
        Ok(None)
    }

    /// Gives the next row to `each` if all of it is here. Anything else stays
    /// for [`Client::rows`]: the end, an error, or half of a row.
    #[inline]
    pub(in super::super) fn row_that_arrived(
        &mut self,
        each: impl FnOnce(&[u8]) -> io::Result<()>,
    ) -> bool {
        if matches!(self.transport.peek(), None | Some(END | ERROR)) {
            return false;
        }
        let Ok(Some(packet)) = self.transport.ready() else {
            return false;
        };
        match each(self.transport.content(packet)) {
            Ok(()) => true,
            Err(cause) => {
                self.broken(cause);
                false
            }
        }
    }

    /// Reads all that is left of the command. An error of a later statement
    /// is the error of the command.
    pub(in super::super) async fn finish(&mut self) -> Result<(), DbError> {
        loop {
            if self.state == State::Rows {
                self.rows(usize::MAX, |_| Ok(())).await?;
            }
            if self.next().await?.is_none() {
                return Ok(());
            }
        }
    }

    /// Runs SQL text for its effect on the session.
    pub(in super::super) async fn run(&mut self, sql: &[u8]) -> Result<(), DbError> {
        self.query(sql).await?;
        self.finish().await
    }

    /// The first cell of the first row, as text.
    pub(in super::super) async fn ask(&mut self, sql: &[u8]) -> Result<Vec<u8>, DbError> {
        let mut answer = Vec::new();
        if let Head::Rows(_) = self.query(sql).await? {
            self.rows(usize::MAX, |row| {
                let mut row = Reader::new(row);
                if answer.is_empty() && !row.null() {
                    answer.extend_from_slice(row.text()?);
                }
                Ok(())
            })
            .await?;
        }
        self.finish().await?;
        Ok(answer)
    }

    /// `SELECT 1; SELECT 2` is an error of syntax without `multiple`.
    pub(in super::super) async fn allow_multiple(&mut self, multiple: bool) -> Result<(), DbError> {
        if self.multiple == multiple {
            return Ok(());
        }
        self.command(|out| out.extend_from_slice(&[SET_OPTION, u8::from(!multiple), 0]))
            .await?;
        self.answer().await?;
        self.multiple = multiple;
        Ok(())
    }

    pub(in super::super) async fn ping(&mut self) -> Result<(), DbError> {
        self.command(|out| out.push(PING)).await?;
        self.state = State::Pong;
        self.answer().await
    }

    /// `$mysqli->stat()`: a line of text without any framing.
    pub(in super::super) async fn statistics(&mut self) -> Result<Vec<u8>, DbError> {
        self.command(|out| out.push(STATISTICS)).await?;
        let packet = self.transport.receive().await.map_err(lost)?;
        let content = self.transport.content(packet.clone());
        if content.first() == Some(&ERROR) {
            return Err(self.refused(packet));
        }
        let text = content.to_vec();
        self.state = State::Idle;
        Ok(text)
    }

    /// Makes a new session of this one. False when the server is too old.
    pub(in super::super) async fn reset(&mut self) -> Result<bool, DbError> {
        if !self.session.can_reset() {
            return Ok(false);
        }
        self.command(|out| out.push(RESET)).await?;
        self.answer().await?;
        Ok(true)
    }

    pub(in super::super) async fn change_user(
        &mut self,
        account: login::Account,
    ) -> Result<(), DbError> {
        self.session.account = account;
        self.log_in_again().await
    }

    /// Makes a new session of this one, with the account that it has.
    pub(in super::super) async fn log_in_again(&mut self) -> Result<(), DbError> {
        let mut login = vec![CHANGE_USER];
        self.session.push_change_user(&mut login);
        if self.state == State::Stuck {
            // PHP gives up the connection.
            self.transport.retire();
            self.state = State::Answer;
            return Err(lost(io::ErrorKind::NotConnected.into()));
        }
        self.command(|out| out.extend_from_slice(&login)).await?;
        self.prove().await
    }

    /// The answer to a command that has no result.
    async fn answer(&mut self) -> Result<(), DbError> {
        let packet = self.transport.receive().await.map_err(lost)?;
        match self.transport.content(packet.clone()).first() {
            Some(&(OK | END)) => self.done(packet).map(|_| ()),
            Some(&ERROR) => Err(self.refused(packet)),
            _ => Err(self.broken(malformed())),
        }
    }

    pub(super) fn done(&mut self, packet: std::ops::Range<usize>) -> Result<Reply, DbError> {
        let content = self.transport.content(packet);
        match parse_done(content, self.session.no_end_of_columns) {
            Ok((reply, status)) => {
                self.status = Some(status);
                self.state = if status & MORE_RESULTS != 0 {
                    State::Answer
                } else {
                    State::Idle
                };
                Ok(reply)
            }
            Err(cause) => Err(self.broken(cause)),
        }
    }

    /// The server refused the command, which ends it.
    pub(super) fn refused(&mut self, packet: std::ops::Range<usize>) -> DbError {
        self.status = None;
        self.state = State::Idle;
        server_error(self.transport.content(packet))
    }

    /// Nothing that follows can be understood.
    pub(super) fn broken(&mut self, cause: io::Error) -> DbError {
        self.transport.retire();
        lost(cause)
    }

    /// `LOAD DATA LOCAL INFILE '/etc/passwd'`: the server asks for a file of
    /// the client, which it was told not to do. It gets an empty one, also for
    /// each later statement of the same text.
    #[cold]
    async fn refuse_files(&mut self) -> Result<Head, DbError> {
        loop {
            self.transport.push(|_| {});
            self.transport.send().await.map_err(lost)?;
            // It tells what came of the empty file.
            self.answer().await?;
            while self.state == State::Answer {
                let Some(head) = self.start(None).await? else {
                    break;
                };
                if let Head::Rows(_) = head {
                    self.rows(usize::MAX, |_| Ok(())).await?;
                }
            }
            if self.state == State::Idle {
                break;
            }
        }
        Err(DbError {
            state: "HY000".into(),
            code: Some(2068),
            detail: FILES_FORBIDDEN.into(),
        })
    }
}

/// What `INSERT INTO t VALUES (1)` answers, or the end of the rows.
fn parse_done(content: &[u8], no_end_of_columns: bool) -> io::Result<(Reply, u16)> {
    let mut read = Reader::new(content);
    if read.u8()? == END && !no_end_of_columns {
        let (warnings, status) = (read.u16()?, read.u16()?);
        let reply = Reply {
            warnings,
            ..Reply::default()
        };
        return Ok((reply, status));
    }
    let affected = read.number()?;
    let insert_id = read.number()?;
    let status = read.u16()?;
    let warnings = read.u16()?;
    // `Records: 2  Duplicates: 0  Warnings: 0`, with its length by most servers.
    let rest = read.rest();
    let info = match read.text() {
        Ok(text) if read.is_empty() => text,
        _ => rest,
    };
    let reply = Reply {
        affected,
        insert_id,
        info: String::from_utf8_lossy(info).into_owned(),
        warnings,
    };
    Ok((reply, status))
}

pub(super) fn server_error(content: &[u8]) -> DbError {
    let mut read = Reader::new(content);
    let code = read.u8().and_then(|_| read.u16()).unwrap_or_default();
    let rest = read.rest();
    let (state, message) = match rest.split_first_chunk::<6>() {
        Some(([b'#', state @ ..], message)) => (&state[..], message),
        _ => (&b"HY000"[..], rest),
    };
    DbError {
        state: String::from_utf8_lossy(state).into_owned(),
        code: Some(code.into()),
        detail: String::from_utf8_lossy(message).into_owned(),
    }
}

/// The last command did not end. This is the text of PDO, mysqli has its own.
#[cold]
pub(in super::super) fn out_of_sync() -> DbError {
    DbError {
        state: "HY000".into(),
        code: Some(2014),
        detail: "Cannot execute queries while other unbuffered queries are active.  \
         Consider using PDOStatement::fetchAll().  Alternatively, if your code \
         is only ever going to run against mysql, you may enable query buffering \
         by setting the Pdo\\Mysql::ATTR_USE_BUFFERED_QUERY attribute."
            .into(),
    }
}

#[cold]
pub(super) fn lost(cause: io::Error) -> DbError {
    if let Some(Farewell(packet)) = cause.get_ref().and_then(|cause| cause.downcast_ref()) {
        return server_error(packet);
    }
    let (code, detail) = match cause.kind() {
        io::ErrorKind::InvalidData => (2027, cause.to_string()),
        _ => (2006, "MySQL server has gone away".into()),
    };
    DbError {
        state: "HY000".into(),
        code: Some(code),
        detail,
    }
}
