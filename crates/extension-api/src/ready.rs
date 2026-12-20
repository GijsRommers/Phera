//! An asynchronous body that has nothing to wait for finishes at once.
//!
//! ```php
//! str_replace(['-', '_'], ' ', $value); // no object, so no __toString()
//! ```

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use crate::{NativeError, NativeResult};

/// The result of `body`, which the caller knows not to wait for the given
/// arguments: a function whose body waits only for `__toString()` never does
/// without objects. Its first poll then finishes it, so a waker that does
/// nothing is enough.
pub fn finish_now(body: impl Future<Output = NativeResult>) -> NativeResult {
    match pin!(body).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => result,
        Poll::Pending => Err(NativeError::error(
            "a built-in waited although its arguments hold no object",
        )),
    }
}
