//! The threads for work that can wait for the disk or for a lock. A thread
//! takes the connection, does one thing and sends it back with the answer:
//!
//! ```php
//! $pdo->exec('DELETE FROM log');  // a trip
//! $pdo->query('SELECT 1');        // no trip: the connection is back
//! ```
//!
//! Only an open cursor keeps the connection there, until it ends.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

use crate::engine::{Answer, Engine, Luggage, Op};
use crate::idle;

/// The most threads that wait for another trip.
const MAX_IDLE_THREADS: usize = 64;

static IDLE: Mutex<Vec<Sender<Job>>> = Mutex::new(Vec::new());

pub(crate) enum Job {
    /// Anything that brings its own connection, or none.
    Task(Box<dyn FnOnce() + Send>),
    /// Takes the connection along for an operation.
    Board(Box<Luggage>, Op, Ticket),
    /// For the connection that stayed here.
    Run(Op, Ticket),
    /// The end of a cursor on the connection that stayed here.
    Close(u64, Ticket),
    /// Nobody uses the connection that stayed here any more.
    Release(Ticket),
}

/// Where a trip left the connection.
#[derive(Default)]
pub(crate) enum Left {
    /// It is back, for the first who takes it.
    Back(Box<Luggage>),
    /// It stays on the thread, for its open cursors.
    There,
    /// Someone took it, or the thread failed.
    #[default]
    Nowhere,
}

#[derive(Default)]
struct State {
    over: bool,
    answer: Option<Answer>,
    left: Left,
    /// Whether nobody waits for the connection any more.
    abandoned: bool,
    wakers: Vec<Waker>,
}

/// One trip, seen from the worker. Any fiber that needs the connection can
/// wait for it, also after the one that sent it was cancelled.
#[derive(Default)]
pub(crate) struct Trip(Mutex<State>);

/// The other end of a trip. A thread that panics completes it without an
/// answer.
pub(crate) struct Ticket(Arc<Trip>);

impl Trip {
    pub fn new() -> (Arc<Self>, Ticket) {
        let trip = Arc::new(Self::default());
        (trip.clone(), Ticket(trip))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_over(&self) -> bool {
        self.lock().over
    }

    /// The answer, once. `None` if the thread failed.
    pub fn take_answer(&self) -> Option<Answer> {
        self.lock().answer.take()
    }

    pub fn take_connection(&self) -> Left {
        std::mem::take(&mut self.lock().left)
    }

    /// Leaves the connection to the thread that has it now. If the trip is
    /// over, the caller has to do something with it.
    pub fn abandon(&self) -> Left {
        let mut state = self.lock();
        state.abandoned = true;
        std::mem::take(&mut state.left)
    }

    /// Waits until the trip is over.
    pub fn over(&self) -> impl Future<Output = ()> {
        std::future::poll_fn(|context| self.poll(context))
    }

    fn poll(&self, context: &Context<'_>) -> Poll<()> {
        let mut state = self.lock();
        if state.over {
            return Poll::Ready(());
        }
        if !state
            .wakers
            .iter()
            .any(|waker| waker.will_wake(context.waker()))
        {
            state.wakers.push(context.waker().clone());
        }
        Poll::Pending
    }

    /// Like `over`, but blocks the calling thread.
    pub fn block(&self) {
        self.block_until(None);
    }

    /// Blocks the calling thread until the trip or the time is over.
    pub fn block_until(&self, end: Option<Instant>) {
        struct Unpark(std::thread::Thread);
        impl Wake for Unpark {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
        let over = self.over();
        let mut over = std::pin::pin!(over);
        while over
            .as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
        {
            match end.map(|end| end.saturating_duration_since(Instant::now())) {
                None => std::thread::park(),
                Some(Duration::ZERO) => return,
                Some(rest) => std::thread::park_timeout(rest),
            }
        }
    }
}

impl Ticket {
    /// Ends the trip. The connection comes back to the thread if nobody is
    /// there to take it.
    fn land(&self, answer: Option<Answer>, left: Left) -> Option<Left> {
        let mut state = self.0.lock();
        state.over = true;
        state.answer = answer;
        let kept = if state.abandoned {
            Some(left)
        } else {
            state.left = left;
            None
        };
        let wakers = std::mem::take(&mut state.wakers);
        drop(state);
        wakers.into_iter().for_each(Waker::wake);
        kept
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if !self.0.is_over() {
            self.land(None, Left::Nowhere);
        }
    }
}

/// Sends `job` to a thread. The sender reaches the same thread as long as a
/// connection stays there.
pub(crate) fn send(job: Job) -> std::io::Result<Sender<Job>> {
    let mut job = job;
    loop {
        let idle = IDLE.lock().unwrap_or_else(PoisonError::into_inner).pop();
        let Some(thread) = idle else { break };
        match thread.send(job) {
            Ok(()) => return Ok(thread),
            Err(failed) => job = failed.0,
        }
    }
    let (sender, jobs) = channel();
    let own = sender.clone();
    std::thread::Builder::new()
        .name("phera-sqlite".into())
        .spawn(move || work(job, &jobs, &own))?;
    Ok(sender)
}

/// Runs `task` on a thread, or here if there can be no more threads.
pub(crate) fn run(task: impl FnOnce() + Send + 'static) {
    let task = Arc::new(Mutex::new(Some(task)));
    let take = move || {
        let task = task.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(task) = task {
            task();
        }
    };
    if send(Job::Task(Box::new(take.clone()))).is_err() {
        take();
    }
}

fn work(first: Job, jobs: &Receiver<Job>, own: &Sender<Job>) {
    let mut next = Some(first);
    let mut stays: Option<Engine> = None;
    while let Some(job) = next.take().or_else(|| jobs.recv().ok()) {
        let (op, ticket) = match job {
            Job::Task(task) => {
                task();
                if !wait_for_more(own) {
                    return;
                }
                continue;
            }
            Job::Board(luggage, op, ticket) => {
                stays = Engine::arrive(*luggage, false).ok();
                (op, ticket)
            }
            Job::Run(op, ticket) => (op, ticket),
            Job::Close(key, ticket) => {
                if let Some(engine) = &mut stays {
                    engine.close(key);
                }
                drop(ticket);
                continue;
            }
            Job::Release(ticket) => {
                if let Some(engine) = stays.take() {
                    idle::release(engine);
                    drop(ticket);
                    if !wait_for_more(own) {
                        return;
                    }
                }
                continue;
            }
        };
        let answer = stays.as_mut().map(|engine| engine.away(op));
        if stays.as_mut().is_some_and(|engine| !engine.is_idle()) {
            if ticket.land(answer, Left::There).is_none() {
                continue;
            }
            if let Some(engine) = stays.take() {
                idle::release(engine);
            }
            if !wait_for_more(own) {
                return;
            }
            continue;
        }
        let left = stays
            .take()
            .and_then(|engine| engine.depart().ok())
            .map_or(Left::Nowhere, |luggage| Left::Back(Box::new(luggage)));
        // First, so that the next trip finds this thread.
        let goes_on = wait_for_more(own);
        if let Some(Left::Back(luggage)) = ticket.land(answer, left) {
            idle::release_luggage(*luggage);
        }
        if !goes_on {
            return;
        }
    }
}

/// Whether the thread is one of those that wait for another trip.
fn wait_for_more(own: &Sender<Job>) -> bool {
    let mut idle = IDLE.lock().unwrap_or_else(PoisonError::into_inner);
    let has_place = idle.len() < MAX_IDLE_THREADS;
    if has_place {
        idle.push(own.clone());
    }
    has_place
}
