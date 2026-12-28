//! `foreach ($pdo->query('SELECT 1') as $row)` reads the rows that are left, one by one.

use phera_extension_api::value::Shared;

use phera_extension_api::traversal::IteratorStep;
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeIterator, NativeResult, Object, Value,
};

use crate::drivers::sqlite::fetch::next_row;
use crate::drivers::sqlite::now::has_next;
use crate::errors::{DbError, ErrorState, PdoError};
use crate::fetch::FetchMode;
use crate::statement::state;

pub fn iterator(
    _: &mut dyn Context,
    object: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    initialized(&object)?;
    Ok(Box::new(Rows::new(object, false)))
}

/// Unlike `foreach`, which rewinds at once, a caller can use the statement
/// before the iterator, so the first row is read here.
pub fn get_iterator(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let object = this.ok_or_else(|| NativeError::error("PDOStatement object is missing"))?;
        initialized(&object)?;
        let mut rows = Rows::new(object, true);
        rows.start(context).await?;
        context.create_iterator(Box::new(rows))
    })
}

fn initialized(object: &Shared<Object>) -> Result<(), NativeError> {
    state(Some(object)).map(drop).map_err(|_| {
        NativeError::error(format!(
            "{} object is uninitialized",
            object.class.display_name()
        ))
    })
}

struct Rows {
    statement: Shared<Object>,
    /// Made by `getIterator()`, not by `foreach`.
    explicit: bool,
    current: Option<Value>,
    /// The loop has the current row, and asks for the one after it next.
    given: bool,
    /// `None` after the last row, where PHP's key is null.
    key: Option<i64>,
    started: bool,
    moved: bool,
    /// `read_input` moved to the next row already.
    read: bool,
}

impl Rows {
    fn new(statement: Shared<Object>, explicit: bool) -> Self {
        Self {
            statement,
            explicit,
            current: None,
            given: false,
            key: Some(0),
            started: false,
            moved: false,
            read: false,
        }
    }

    /// PHP checks for an error after the last row, and takes a statement that
    /// never ran for one that failed.
    async fn next_row(&self, context: &mut dyn Context) -> Result<Option<Value>, NativeError> {
        let row = next_row(context, &self.statement).await?;
        if row.is_some() {
            return Ok(row);
        }
        let (error, mode) = {
            let state = state(Some(&self.statement))?;
            let statement = state.borrow();
            let error = match &statement.error {
                ErrorState::Success => return Ok(None),
                ErrorState::Failed(error) => error.clone(),
                ErrorState::Unused => DbError {
                    state: String::new(),
                    code: None,
                    detail: String::new(),
                },
                ErrorState::UnusedDriver(error) => DbError {
                    state: String::new(),
                    ..error.clone()
                },
            };
            (error, statement.connection.attributes.borrow().errors)
        };
        let function = match (self.explicit, self.started) {
            (false, _) => context.diagnostic_function().unwrap_or("main"),
            (true, false) => "PDOStatement::getIterator",
            (true, true) => "InternalIterator::next",
        }
        .to_owned();
        error.report(context, mode, &function)?;
        Ok(None)
    }

    async fn start(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        self.current = self.next_row(context).await?;
        self.started = true;
        if self.current.is_none() {
            self.key = None;
        }
        Ok(())
    }

    fn put(&mut self, row: Option<Value>) {
        self.moved = true;
        self.key = row
            .is_some()
            .then(|| self.key.map_or(0, |key| key.wrapping_add(1)));
        self.current = row;
    }

    /// MySQL and PostgreSQL send a whole result, so its next row is here
    /// already, and SQLite mostly reads one at once. Creating an object of a
    /// PHP class can still wait.
    fn is_ready(&self) -> bool {
        state(Some(&self.statement)).is_ok_and(|state| {
            !matches!(state.borrow().fetch, FetchMode::Class) && has_next(&state)
        })
    }
}

impl NativeIterator for Rows {
    fn needs_input(&self, operation: IteratorStep) -> bool {
        match operation {
            IteratorStep::Rewind => !self.started && !self.is_ready(),
            IteratorStep::Advance => !self.is_ready(),
            _ => false,
        }
    }

    fn read_input<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        operation: IteratorStep,
    ) -> LocalFuture<'a, Result<(), NativeError>> {
        Box::pin(async move {
            match operation {
                IteratorStep::Rewind => self.start(context).await,
                _ => {
                    self.current = None;
                    let row = self.next_row(context).await?;
                    self.put(row);
                    self.read = true;
                    Ok(())
                }
            }
        })
    }

    fn rewind(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        if self.moved {
            return Err(NativeError::error("Iterator does not support rewinding"));
        }
        if !self.started {
            self.current = Some(crate::fetch::fetch(context, Some(&self.statement), &[])?);
            self.started = true;
        }
        Ok(())
    }

    fn advance(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        if !std::mem::take(&mut self.read) {
            self.current = None;
            let row = crate::fetch::fetch(context, Some(&self.statement), &[])?;
            self.put(Some(row));
        }
        Ok(())
    }

    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        Ok(self.current.is_some())
    }

    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.given = true;
        Ok(self.current.clone().unwrap_or(Value::Null))
    }

    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Ok(self.key.map_or(Value::Null, Value::Int))
    }

    /// The row goes to the loop, which is then the only one that holds it.
    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        let row = if self.given {
            let state = state(Some(&self.statement)).ok()?;
            if !has_next(&state) {
                return None;
            }
            let row = crate::fetch::next_plain(&mut state.borrow_mut())?;
            self.moved = true;
            self.current = None;
            self.key = self.key.map(|key| key.wrapping_add(1));
            row
        } else {
            self.current.take()?
        };
        self.given = true;
        Some((row, with_key.then_some(Value::Int(self.key?))))
    }
}
