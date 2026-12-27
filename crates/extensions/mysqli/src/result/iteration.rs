//! `foreach ($result as $row)` traverses an associative cursor.

use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeIterator, NativeResult, Object, Value,
    traversal::IteratorStep,
};
use std::rc::Rc;

use super::{Fetch, Handle, closed, handle};

pub fn iterator(
    _: &mut dyn Context,
    object: Rc<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor {
        handle: handle(&object)?,
        object,
        current: None,
        given: false,
        index: 0,
    }))
}

struct Cursor {
    handle: Handle,
    object: Rc<Object>,
    current: Option<Value>,
    /// The loop has the current row, and asks for the one after it next.
    given: bool,
    index: i64,
}

impl Cursor {
    fn next(&mut self) -> Result<(), NativeError> {
        self.given = false;
        self.current = self
            .handle
            .borrow_mut()
            .as_mut()
            .ok_or_else(closed)?
            .array(Fetch::Assoc)?
            .map(Value::from);
        Ok(())
    }
}

impl NativeIterator for Cursor {
    fn needs_input(&self, operation: IteratorStep) -> bool {
        matches!(operation, IteratorStep::Rewind | IteratorStep::Advance)
            && self
                .handle
                .borrow()
                .as_ref()
                .is_some_and(|result| result.stream.is_some())
    }

    fn read_input<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        _: IteratorStep,
    ) -> LocalFuture<'a, Result<(), NativeError>> {
        Box::pin(async move {
            if !super::stream::load(context, &self.object, false, "mysqli_result::fetch_assoc")
                .await?
            {
                self.current = None;
            }
            Ok(())
        })
    }

    fn rewind(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        if let Some(result) = self.handle.borrow_mut().as_mut() {
            if !result.unbuffered {
                result.position = 0;
            } else if result.is_read_to_the_end() {
                context.warning(
                    "Data fetched with MYSQLI_USE_RESULT can be iterated only once".into(),
                );
                return Ok(());
            }
        }
        self.index = 0;
        self.next()
    }

    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.index = self.index.saturating_add(1);
        self.next()
    }

    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        Ok(self.current.is_some())
    }

    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.given = true;
        Ok(self.current.clone().unwrap_or(Value::Null))
    }

    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Ok(Value::Int(self.index))
    }

    /// The row goes to the loop, which is then the only one that holds it.
    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        let row = if self.given {
            let mut state = self.handle.borrow_mut();
            let result = state.as_mut().filter(|result| result.has_next())?;
            let row = result.array(Fetch::Assoc).ok()??;
            self.index = self.index.saturating_add(1);
            Value::from(row)
        } else {
            self.current.take()?
        };
        self.given = true;
        Some((row, with_key.then_some(Value::Int(self.index))))
    }
}

pub fn get_iterator(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    _: &[Value],
) -> NativeResult {
    let object = this.cloned().ok_or_else(closed)?;
    let iterator = iterator(context, object)?;
    context.create_iterator(iterator)
}
