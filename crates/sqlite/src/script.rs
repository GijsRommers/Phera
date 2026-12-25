//! What a script waits for after it let go of a cursor or a connection that
//! is on a thread:
//!
//! ```php
//! echo $pdo->query("INSERT INTO t (a) VALUES (1) RETURNING id")->fetchColumn();
//! ```
//!
//! The end of that cursor is the commit, which waits for the lock of whoever
//! reads the file. That can be another request of the same PHP worker, so the
//! worker must not block. The interpreter waits, before the next instruction,
//! and other requests go on.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value};
use phera_value::ObjectIds;

use crate::connection::Local;
use crate::trip::Trip;

/// The SQLite connections of a request.
#[derive(Default)]
pub struct Connections(Rc<Script>);

#[derive(Default)]
struct Script {
    connections: RefCell<Vec<Weak<Local>>>,
    /// What cursors and connections that went away still do.
    closings: RefCell<Vec<Arc<Trip>>>,
}

/// The script that a connection works for.
pub(crate) struct Owner {
    script: Rc<Script>,
    ids: Weak<ObjectIds>,
    /// Whether the interpreter knows that a release can take time.
    expects: Cell<bool>,
}

impl Owner {
    /// The owner of `local`, whose statements and connection are objects of
    /// the request of `object`.
    pub fn new(context: &mut dyn Context, object: &Object, local: &Rc<Local>) -> Option<Self> {
        let ids = Rc::downgrade(&object.pool()?);
        let script = context.state().get_or_default::<Connections>().0.clone();
        let mut connections = script.connections.borrow_mut();
        if connections.is_empty() {
            context.register_resource_finalizer("SQLite", finish);
        }
        connections.retain(|local| local.strong_count() > 0);
        connections.push(Rc::downgrade(local));
        drop(connections);
        Some(Self {
            script,
            ids,
            expects: Cell::new(false),
        })
    }

    /// Tells the interpreter whether it has to look after each release.
    pub fn expect(&self, expects: bool) {
        if self.expects.replace(expects) != expects
            && let Some(ids) = self.ids.upgrade()
        {
            if expects {
                ids.expect_close();
            } else {
                ids.no_longer_expect_close();
            }
        }
    }

    /// Lets the script wait for `closing`, but not this thread.
    pub fn wait_for(&self, closing: Arc<Trip>) {
        self.script.closings.borrow_mut().push(closing);
        if let Some(ids) = self.ids.upgrade() {
            let script = self.script.clone();
            ids.wait_for(async move { script.closed().await });
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.expect(false);
    }
}

impl Script {
    async fn closed(&self) {
        loop {
            let Some(closing) = self.closings.borrow().last().cloned() else {
                return;
            };
            closing.over().await;
            self.closings
                .borrow_mut()
                .retain(|other| !Arc::ptr_eq(other, &closing));
        }
    }
}

/// `$GLOBALS['open'] = [$statement]` lives until nobody can wait any more, so
/// its cursor ends here.
fn finish(context: &mut dyn Context, _: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let script = context.state().take::<Connections>();
    Box::pin(async move {
        if let Some(Connections(script)) = script {
            for local in script.connections.take() {
                if let Some(local) = local.upgrade() {
                    local.come_home().await;
                }
            }
            script.closed().await;
        }
        Ok(Value::Null)
    })
}
