//! `new PDO('sqlite:app.db')`: a connection of one PHP worker, which goes to
//! a thread for work that can take long. See `engine` and `trip`.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use phera_extension_api::{Context, Object};
use rusqlite::{Connection, OpenFlags};

use crate::data::{SQLITE_ERROR, SQLITE_MISUSE};
use crate::engine::{Answer, Engine, Luggage, Op, Tried, in_use};
use crate::idle::{self, Origin};
use crate::paths::Files;
use crate::script::Owner;
use crate::trip::{self, Job, Left, Trip};
use crate::{Error, Statement, turn};

/// How a database is opened, to open it a second time.
pub struct Opening {
    pub filename: String,
    pub flags: i32,
    pub timeout_ms: u64,
}

impl Opening {
    pub(crate) fn open(&self) -> Result<Connection, Error> {
        // One thread at a time has a connection, so SQLite needs no lock.
        let flags = OpenFlags::from_bits_truncate(self.flags) | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let connection = Connection::open_with_flags(&self.filename, flags)?;
        connection.busy_timeout(Duration::from_millis(self.timeout_ms))?;
        Ok(connection)
    }

    /// Opens it. Like PHP, it leaves the schema to the first statement: that
    /// makes the files of a write-ahead log.
    fn load(&self, files: Arc<Files>) -> Result<Luggage, Error> {
        let origin = Origin::new(&self.filename, self.flags);
        let mut luggage = Luggage::new(self.open()?, files, self.timeout_ms)?;
        if let Some(origin) = &origin {
            origin.opened();
        }
        luggage.book.origin = origin;
        Ok(luggage)
    }

    fn is_in_memory(&self) -> bool {
        self.filename == ":memory:"
    }
}

/// Where the connection is.
enum Place {
    Home(Box<Engine>),
    /// On a trip, or on the thread of the last one if there is none now.
    Away(Sender<Job>, Option<Arc<Trip>>),
    Closed,
}

pub(crate) struct Local {
    place: RefCell<Place>,
    files: Arc<Files>,
    /// `None` in a program that is not PHP.
    owner: OnceCell<Owner>,
}

/// What became of an operation.
pub(crate) enum Attempt {
    Answer(Answer),
    /// It left with the connection.
    Left(Arc<Trip>),
    /// It has to wait until another one is back.
    Wait(Arc<Trip>, Op),
}

/// The end of a cursor on another thread.
pub(crate) struct Closing {
    pub trip: Arc<Trip>,
    /// Whether the thread has nothing else to do first.
    pub is_next: bool,
}

impl Local {
    /// Does `op` here, or takes it to a thread.
    pub fn attempt(&self, op: Op) -> Result<Attempt, Error> {
        self.land();
        let mut place = self.place.borrow_mut();
        let op = match &mut *place {
            Place::Home(engine) => match engine.at_home(op) {
                Tried::Done(answer) => {
                    turn::count_call();
                    return Ok(Attempt::Answer(answer));
                }
                Tried::Refused(op) => op,
            },
            Place::Away(_, Some(trip)) => return Ok(Attempt::Wait(trip.clone(), op)),
            Place::Away(thread, stays) => {
                let (trip, ticket) = Trip::new();
                if thread.send(Job::Run(op, ticket)).is_err() {
                    *place = Place::Closed;
                    return Err(Error::closed());
                }
                *stays = Some(trip.clone());
                return Ok(Attempt::Left(trip));
            }
            Place::Closed => return Err(Error::closed()),
        };
        let Place::Home(engine) = std::mem::replace(&mut *place, Place::Closed) else {
            return Err(Error::closed());
        };
        let (trip, ticket) = Trip::new();
        let thread =
            trip::send(Job::Board(Box::new(engine.depart()?), op, ticket)).map_err(no_thread)?;
        *place = Place::Away(thread, Some(trip.clone()));
        self.tell(true);
        Ok(Attempt::Left(trip))
    }

    /// Makes it a connection of the request of `object`.
    pub fn work_for(self: &Rc<Self>, context: &mut dyn Context, object: &Object) {
        if self.owner.get().is_none()
            && let Some(owner) = Owner::new(context, object, self)
        {
            let owner = self.owner.get_or_init(|| owner);
            owner.expect(matches!(&*self.place.borrow(), Place::Away(..)));
        }
    }

    /// Tells the interpreter where the connection is now.
    fn tell(&self, is_away: bool) {
        if let Some(owner) = self.owner.get() {
            owner.expect(is_away);
        }
    }

    /// Waits until a cursor or the connection is closed: the script does so
    /// if there is one, or else this thread, until `end`.
    pub fn wait_for(&self, closing: Arc<Trip>, end: Option<Instant>) {
        match self.owner.get() {
            Some(owner) => owner.wait_for(closing),
            None => closing.block_until(end),
        }
    }

    /// Does `op` if the connection is here and it cannot take long. Not if
    /// other requests waited long enough: `ask` lets them go first.
    pub fn at_once(&self, op: Op) -> Tried {
        if turn::is_over() {
            return Tried::Refused(op);
        }
        turn::count_call();
        self.land();
        match &mut *self.place.borrow_mut() {
            Place::Home(engine) => engine.at_home(op),
            _ => Tried::Refused(op),
        }
    }

    /// Lends the engine like `at_once`, for what is not an `Op`.
    fn lend<T>(&self, work: impl FnOnce(&mut Engine) -> Option<T>) -> Option<T> {
        if turn::is_over() {
            return None;
        }
        turn::count_call();
        self.at_home(work)
    }

    /// Lends the engine if the connection is here.
    fn at_home<T>(&self, work: impl FnOnce(&mut Engine) -> Option<T>) -> Option<T> {
        self.land();
        match &mut *self.place.borrow_mut() {
            Place::Home(engine) => work(engine),
            _ => None,
        }
    }

    pub async fn ask(&self, op: Op) -> Result<Answer, Error> {
        turn::pass().await;
        let mut op = op;
        loop {
            match self.attempt(op)? {
                Attempt::Answer(answer) => return Ok(answer),
                Attempt::Left(trip) => {
                    trip.over().await;
                    self.land();
                    return trip.take_answer().ok_or_else(Error::closed);
                }
                Attempt::Wait(trip, waiting) => {
                    trip.over().await;
                    op = waiting;
                }
            }
        }
    }

    /// Takes the connection back if its trip is over.
    fn land(&self) {
        let mut place = self.place.borrow_mut();
        let Place::Away(_, trip) = &mut *place else {
            return;
        };
        let Some(over) = trip.take_if(|trip| trip.is_over()) else {
            return;
        };
        match over.take_connection() {
            Left::Back(luggage) => {
                *place = Engine::arrive(*luggage, true)
                    .map_or(Place::Closed, |engine| Place::Home(Box::new(engine)));
            }
            Left::There => return,
            Left::Nowhere => *place = Place::Closed,
        }
        self.tell(false);
    }

    /// Asks the connection for something that takes no time.
    pub async fn look<T: Send + 'static>(
        &self,
        look: impl FnOnce(&mut Engine, bool) -> T + Send + 'static,
    ) -> Result<T, Error> {
        self.land();
        if let Place::Home(engine) = &mut *self.place.borrow_mut() {
            return Ok(look(engine, true));
        }
        self.call(move |engine| look(engine, false)).await
    }

    /// Runs `call` on a thread.
    async fn call<T: Send + 'static>(
        &self,
        call: impl FnOnce(&mut Engine) -> T + Send + 'static,
    ) -> Result<T, Error> {
        let result = Arc::new(Mutex::new(None));
        let slot = result.clone();
        self.ask(Op::Call(Box::new(move |engine| {
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(call(engine));
        })))
        .await?;
        let mut result = result.lock().unwrap_or_else(PoisonError::into_inner);
        result.take().ok_or_else(Error::closed)
    }

    /// Runs `call` while this thread waits.
    fn block<T: Send + 'static>(
        &self,
        call: impl FnOnce(&Connection) -> T + Send + 'static,
    ) -> Result<T, Error> {
        self.wait_here();
        // An open cursor kept it on its thread, and a snapshot has none.
        if matches!(&*self.place.borrow(), Place::Away(..)) {
            if let Attempt::Left(trip) = self.attempt(Op::Leave)? {
                trip.block();
            }
            self.land();
        }
        let Place::Home(engine) = &mut *self.place.borrow_mut() else {
            return Err(Error::closed());
        };
        let mut result = None;
        engine.call(|engine| result = Some(call(engine.connection())), true);
        result.ok_or_else(Error::closed)
    }

    fn wait_here(&self) {
        let trip = match &*self.place.borrow() {
            Place::Away(_, Some(trip)) => trip.clone(),
            _ => return,
        };
        trip.block();
        self.land();
    }

    /// Ends a statement's cursor if the connection is here.
    pub fn try_close_cursor(&self, key: u64) -> bool {
        self.at_home(|engine| {
            engine.close(key);
            Some(())
        })
        .is_some()
    }

    /// The end of a statement's cursor, also if its thread is busy. The
    /// cursor has its lock until the trip that this returns is over.
    pub fn close_cursor(&self, key: u64) -> Option<Closing> {
        if self.try_close_cursor(key) {
            return None;
        }
        let place = self.place.borrow();
        let Place::Away(thread, busy) = &*place else {
            return None;
        };
        let (trip, ticket) = Trip::new();
        thread.send(Job::Close(key, ticket)).ok()?;
        Some(Closing {
            trip,
            is_next: busy.is_none(),
        })
    }

    pub fn files(&self) -> &Arc<Files> {
        &self.files
    }

    /// Ends the cursors of a connection that is on a thread, and waits until
    /// it is back.
    pub async fn come_home(&self) {
        loop {
            self.land();
            let trip = match &*self.place.borrow() {
                Place::Away(_, trip) => trip.clone(),
                Place::Home(_) | Place::Closed => return,
            };
            match trip {
                Some(trip) => trip.over().await,
                None => {
                    if self.ask(Op::Leave).await.is_err() {
                        return;
                    }
                }
            }
        }
    }

    async fn close(&self) -> Result<(), Error> {
        // Its cursors end first, wherever they are.
        self.come_home().await;
        let closed = std::mem::replace(&mut *self.place.borrow_mut(), Place::Closed);
        let Place::Home(mut engine) = closed else {
            return Err(Error::closed());
        };
        // The caller waits for the file, so it is not kept for another.
        engine.book.clean = false;
        engine.close_all();
        let (done, over) = tokio::sync::oneshot::channel();
        idle::release_with(engine.depart()?, Some(done));
        let _ = over.await;
        Ok(())
    }
}

/// `$pdo = null; copy('app.db', 'backup.db')`: the file is closed when the
/// script goes on. Only an operation that nobody waits for any more can end
/// later, and its thread closes the file then.
impl Drop for Local {
    fn drop(&mut self) {
        let place = std::mem::replace(self.place.get_mut(), Place::Closed);
        match place {
            Place::Home(engine) => idle::release(*engine),
            Place::Away(thread, None) => {
                let (trip, ticket) = Trip::new();
                if thread.send(Job::Release(ticket)).is_ok() {
                    self.wait_for(trip, None);
                }
            }
            Place::Away(thread, Some(trip)) => match trip.abandon() {
                Left::Back(luggage) => idle::release_luggage(*luggage),
                Left::There => drop(thread.send(Job::Release(Trip::new().1))),
                Left::Nowhere => {}
            },
            Place::Closed => {}
        }
    }
}

fn no_thread(error: std::io::Error) -> Error {
    Error {
        code: SQLITE_ERROR,
        message: error.to_string(),
    }
}

thread_local! {
    /// The connections that this thread opened, for their handles.
    static OPEN: RefCell<HashMap<u64, Rc<Local>, foldhash::fast::FixedState>> =
        RefCell::default();
    /// Whether `DROPPED` can have something for this thread.
    static NUMBER: Cell<u64> = const { Cell::new(0) };
}

/// Connections whose last handle went away on another thread than their own.
static DROPPED: Mutex<Vec<(ThreadId, u64)>> = Mutex::new(Vec::new());

/// A number that no other connection or statement of the process has.
pub(crate) fn next_number() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

struct Handle {
    number: u64,
    thread: ThreadId,
}

impl Drop for Handle {
    fn drop(&mut self) {
        if self.thread == thread::current().id() {
            // The map is gone once the thread ends, and its connections too.
            let closed = OPEN.try_with(|open| open.borrow_mut().remove(&self.number));
            drop(closed);
        } else {
            DROPPED
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((self.thread, self.number));
        }
    }
}

/// A connection. The handle can go to another thread, but works only on the
/// one that opened it.
#[derive(Clone)]
pub struct Database(Arc<Handle>);

impl Database {
    pub async fn open(filename: String, flags: i32, timeout_ms: u64) -> Result<Self, Error> {
        if OpenFlags::from_bits(flags).is_none() {
            return Err(Error {
                code: SQLITE_MISUSE,
                message: "bad parameter or other API misuse".into(),
            });
        }
        let files = Arc::new(Files::new(flags & OpenFlags::SQLITE_OPEN_URI.bits() != 0));
        let opening = Opening {
            filename,
            flags,
            timeout_ms,
        };
        let luggage = match idle::take(&opening.filename, flags) {
            Some(mut luggage) => {
                luggage.book.timeout = timeout_ms;
                luggage
            }
            None if opening.is_in_memory() => opening.load(files)?,
            None => {
                let (sender, opened) = tokio::sync::oneshot::channel();
                trip::send(Job::Task(Box::new(move || {
                    if let Err(Ok(unused)) = sender.send(opening.load(files)) {
                        idle::release_luggage(unused);
                    }
                })))
                .map_err(no_thread)?;
                opened.await.map_err(|_| Error::closed())??
            }
        };
        let handle = Handle {
            number: next_number(),
            thread: thread::current().id(),
        };
        let local = Rc::new(Local {
            files: luggage.book.files.clone(),
            place: RefCell::new(Place::Home(Box::new(Engine::arrive(luggage, true)?))),
            owner: OnceCell::new(),
        });
        close_dropped();
        OPEN.with(|open| open.borrow_mut().insert(handle.number, local));
        Ok(Self(Arc::new(handle)))
    }

    fn local(&self) -> Result<Rc<Local>, Error> {
        OPEN.with(|open| open.borrow().get(&self.0.number).cloned())
            .ok_or_else(Error::closed)
    }

    /// Makes it a connection of the request of `object`: that script waits
    /// for what it lets go of, and not the PHP worker.
    pub fn work_for(&self, context: &mut dyn Context, object: &Object) {
        if let Ok(local) = self.local() {
            local.work_for(context, object);
        }
    }

    /// Like `prepare`, or `None` if that could take long.
    pub fn try_prepare(&self, sql: &str) -> Option<Result<Statement, Error>> {
        let local = self.local().ok()?;
        let compiled = local.lend(|engine| engine.prepare(sql, true, true))?;
        Some(compiled.map(|compiled| Statement::new(local, compiled)))
    }

    /// Like `exec`, or `None` if that could take long.
    pub fn try_exec(&self, sql: &str) -> Option<Result<u64, Error>> {
        self.local().ok()?.lend(|engine| engine.exec_one(sql))
    }

    /// Like `last_id`, or `None` if the connection is on a thread.
    pub fn try_last_id(&self) -> Option<i64> {
        self.local()
            .ok()?
            .at_home(|engine| Some(engine.connection().last_insert_rowid()))
    }

    /// Like `transaction`, or `None` if the connection is on a thread.
    pub fn try_transaction(&self) -> Option<bool> {
        self.local()
            .ok()?
            .at_home(|engine| Some(engine.in_transaction()))
    }

    /// Closes the file and waits for it. Statements are of no use after it.
    pub async fn close(&self) -> Result<(), Error> {
        self.local()?.close().await
    }

    /// Where the relative names in `ATTACH` and `VACUUM INTO` start. To call
    /// before a text for which `names_files` holds is prepared or run.
    pub fn set_directory(&self, directory: Option<&Path>) {
        if let Ok(local) = self.local() {
            local.files.set_directory(directory);
        }
    }

    /// Runs `operation` with the connection on a thread and waits for its
    /// result, without blocking the PHP worker.
    pub async fn call<T, F>(&self, operation: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, Error> + Send + 'static,
    {
        self.local()?
            .call(move |engine| operation(engine.connection()))
            .await?
    }

    /// Like `call`, but blocks the calling thread.
    pub(crate) fn wait<T, F>(&self, operation: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> T + Send + 'static,
    {
        self.local()?.block(operation)
    }

    pub(crate) fn files(&self) -> Result<Arc<Files>, Error> {
        Ok(self.local()?.files.clone())
    }

    /// Prepares the first statement of `sql`.
    pub async fn prepare(&self, sql: String) -> Result<Statement, Error> {
        let local = self.local()?;
        match local.ask(Op::Prepare(sql)).await? {
            Answer::Prepared(compiled) => Ok(Statement::new(local, compiled?)),
            _ => Err(Error::closed()),
        }
    }

    /// Like `call`, with the connection mutable, which a backup needs; that
    /// is only possible while no statement of this database runs.
    pub async fn exclusive<T, F>(&self, operation: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, Error> + Send + 'static,
    {
        self.local()?
            .call(move |engine| {
                engine
                    .connection_mut()
                    .map_or_else(|| Err(in_use()), operation)
            })
            .await?
    }

    pub fn same_connection(&self, other: &Self) -> bool {
        self.0.number == other.0.number
    }

    /// Runs every statement of `sql`.
    pub async fn exec(&self, sql: String) -> Result<u64, Error> {
        match self.local()?.ask(Op::Exec(sql)).await? {
            Answer::Changed(changes) => changes,
            _ => Err(Error::closed()),
        }
    }

    pub async fn last_id(&self) -> Result<i64, Error> {
        self.local()?
            .look(|engine, _| engine.connection().last_insert_rowid())
            .await
    }

    pub async fn changes(&self) -> Result<u64, Error> {
        self.local()?
            .look(|engine, _| engine.connection().changes())
            .await
    }

    pub async fn transaction(&self) -> Result<bool, Error> {
        self.local()?
            .look(|engine, _| engine.in_transaction())
            .await
    }

    pub async fn timeout(&self, milliseconds: u64) -> Result<(), Error> {
        self.local()?
            .look(move |engine, home| engine.set_timeout(milliseconds, home))
            .await?
    }
}

/// Closes the connections whose handles went away elsewhere.
fn close_dropped() {
    let own = thread::current().id();
    let mut dropped = DROPPED.lock().unwrap_or_else(PoisonError::into_inner);
    if dropped.is_empty() {
        return;
    }
    let numbers: Vec<u64> = dropped
        .extract_if(.., |(thread, _)| *thread == own)
        .map(|(_, number)| number)
        .collect();
    drop(dropped);
    for number in numbers {
        let closed = OPEN.with(|open| open.borrow_mut().remove(&number));
        drop(closed);
    }
}

#[cfg(all(test, unix))]
mod tests;
