//! Requests that wait until the worker has room for another PHP VM.

use std::future::Future;
use std::pin::Pin;

use tokio::sync::{Semaphore, SemaphorePermit};

use crate::{HttpResponse, WebWorker};

impl WebWorker {
    /// Tells this worker how to ask whether the current request's client is
    /// gone. Such a request does not start if it had to wait for its turn.
    pub fn with_client_check(mut self, client_left: fn() -> bool) -> Self {
        self.client_left = Some(client_left);
        self
    }

    /// Waits for a permit of `limit`, for a request that found none free.
    /// `None` when nobody is left to read the response.
    #[cold]
    pub(crate) fn wait_for_turn<'a>(
        &'a self,
        limit: &'a Semaphore,
    ) -> Pin<Box<dyn Future<Output = Option<SemaphorePermit<'a>>> + 'a>> {
        Box::pin(async move {
            let permit = limit.acquire().await.ok()?;
            let client_left = self.client_left.is_some_and(|left| left());
            (!client_left).then_some(permit)
        })
    }
}

/// What a request that did not get its turn returns.
#[cold]
pub(crate) fn not_started() -> HttpResponse {
    HttpResponse::plain(503, "Service Unavailable")
}
