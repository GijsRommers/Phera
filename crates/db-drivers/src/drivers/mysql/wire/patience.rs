//! The time limit for a server that is gone without a word.

use std::future::{Future, poll_fn};
use std::io;
use std::pin::{Pin, pin};
use std::task::Poll;
use std::time::Duration;

use tokio::time::{Instant, Sleep, sleep};

/// How long an answer may take, `mysqlnd.net_read_timeout` in PHP: a query
/// can be busy for hours, but a server that is gone does not hold a request
/// for ever.
pub(super) const LONGEST_ANSWER: Duration = Duration::from_secs(86_400);

/// The one timer of a connection. Every wait is far shorter than the limit,
/// so the timer stays as an earlier wait has set it, and only when it goes
/// off moves to the end of the wait that is busy then.
#[derive(Default)]
pub(super) struct Patience {
    alarm: Option<Pin<Box<Sleep>>>,
}

impl Patience {
    pub(super) async fn limit<T>(
        &mut self,
        work: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        let mut work = pin!(work);
        let mut end = None;
        poll_fn(|context| {
            if let Poll::Ready(result) = work.as_mut().poll(context) {
                return Poll::Ready(result);
            }
            let end = *end.get_or_insert_with(|| Instant::now() + LONGEST_ANSWER);
            let alarm = self
                .alarm
                .get_or_insert_with(|| Box::pin(sleep(LONGEST_ANSWER)));
            while alarm.as_mut().poll(context).is_ready() {
                if Instant::now() >= end {
                    return Poll::Ready(Err(super::closed()));
                }
                alarm.as_mut().reset(end);
            }
            Poll::Pending
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn each_wait_has_the_whole_limit() {
        let mut patience = Patience::default();
        let hours = |count: u64| Duration::from_secs(count * 3_600);
        for wait in [1, 20, 23, 0, 23, 23] {
            let work = async {
                sleep(hours(wait)).await;
                Ok(wait)
            };
            assert_eq!(patience.limit(work).await.ok(), Some(wait));
            sleep(hours(wait)).await;
        }
        for _ in 0..2 {
            let start = Instant::now();
            let wait = patience.limit(std::future::pending::<io::Result<()>>());
            assert!(wait.await.is_err());
            let took = start.elapsed();
            assert!(took >= hours(24) && took < hours(24) + Duration::from_secs(1));
        }
    }
}
