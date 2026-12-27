//! An unbuffered MySQL statement reads rows from MySQL only when PHP fetches them.

use std::sync::{Arc, Weak};

use super::Mysql;
use super::columns::Columns;
use super::values::Decoder;
use crate::drivers::{RowBuffer, Rows};
use crate::errors::DbError;

/// The result whose rows the connection still has to read.
pub(super) struct Active {
    pub owner: Weak<()>,
    pub columns: Columns,
    pub decoder: Decoder,
}

impl Active {
    fn belongs_to(&self, owner: &Arc<()>) -> bool {
        Weak::ptr_eq(&self.owner, &Arc::downgrade(owner))
    }

    pub(super) fn abandoned(&self) -> bool {
        self.owner.strong_count() == 0
    }
}

impl Mysql {
    /// The next row, or `all` that are left, and whether that was the end.
    pub async fn read_stream(
        &mut self,
        owner: &Arc<()>,
        all: bool,
    ) -> Result<Option<(Rows, bool)>, DbError> {
        let active = self.active.as_ref();
        let Some(active) = active.filter(|active| active.belongs_to(owner)) else {
            return Ok(None);
        };
        let columns = active.columns.clone();
        let mut values = RowBuffer::with_capacity(columns.len(), 1);
        let limit = if all { usize::MAX } else { 1 };
        let decoder = &active.decoder;
        let end = self
            .client
            .rows(limit, |row| decoder.row(row, &mut values))
            .await;
        let done = !matches!(end, Ok(None));
        if done {
            self.finish_stream().await;
        }
        end?;
        let rows = Rows {
            affected: values.len() as u64,
            columns,
            values,
            has_pending_rows: false,
        };
        Ok(Some((rows, done)))
    }

    pub async fn close_stream(&mut self, owner: &Arc<()>) {
        let active = self.active.as_ref();
        if active.is_some_and(|active| active.belongs_to(owner)) {
            self.finish_stream().await;
        }
    }

    /// Skips the rows that nobody wants any more.
    pub(super) async fn finish_stream(&mut self) {
        if self.active.take().is_some() {
            let _ = self.client.finish().await;
        }
    }
}
