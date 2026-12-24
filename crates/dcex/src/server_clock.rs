//! The exchange's clock for signed timestamps, kept right for as long as a client lives.
//!
//! The offset between the local and the exchange clock is measured before the first signed
//! request. It is measured again before the next one when the local clock was set or the
//! machine slept, or when the exchange refused a timestamp, and in the background once an hour.

use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::exchange::unix_timestamp_ms;
use crate::http::{AsyncHttpClient, HttpMethod, HttpRequest};
use crate::{DcexError, Result};

/// How long a measured offset serves before it is measured again in the background.
const RENEW_AFTER: Duration = Duration::from_secs(3_600);
/// How long to wait after a failed measurement before trying again.
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// How far the local clock may move against elapsed time before the offset no longer holds.
/// Exchanges refuse a timestamp one second ahead of theirs.
const MAX_CLOCK_STEP_MS: u64 = 500;

/// One measurement, with the local clock and the monotonic clock at that moment.
#[derive(Clone, Copy, Debug)]
struct Reading {
    offset_ms: i64,
    local_ms: u64,
    at: Instant,
    renew_at: Instant,
}

#[derive(Debug, Default)]
struct State {
    reading: Option<Reading>,
    /// Set after a failed measurement by a clock that falls back to the local time.
    retry_at: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    /// Sign with what is known.
    Use,
    /// Sign with the offset at hand and measure it again meanwhile.
    Renew,
    /// Measure before signing.
    Measure,
}

impl State {
    /// What a signed request does at `now`. `Renew` is returned to one caller only.
    fn next(&mut self, now: Instant, local_ms: u64) -> Action {
        let Some(reading) = &mut self.reading else {
            return match self.retry_at {
                Some(retry_at) if now < retry_at => Action::Use,
                _ => Action::Measure,
            };
        };
        let elapsed = now.saturating_duration_since(reading.at).as_millis() as u64;
        if local_ms.abs_diff(reading.local_ms.saturating_add(elapsed)) > MAX_CLOCK_STEP_MS {
            return Action::Measure;
        }
        if now >= reading.renew_at {
            reading.renew_at = now + RETRY_AFTER;
            return Action::Renew;
        }
        Action::Use
    }

    fn record(&mut self, offset_ms: i64, now: Instant, local_ms: u64) {
        self.retry_at = None;
        self.reading = Some(Reading {
            offset_ms,
            local_ms,
            at: now,
            renew_at: now + RENEW_AFTER,
        });
    }

    fn fall_back(&mut self, now: Instant) {
        self.reading = None;
        self.retry_at = Some(now + RETRY_AFTER);
    }
}

/// The offset of an exchange's clock, shared by the clones of a client.
#[derive(Clone, Debug, Default)]
pub(crate) struct ServerClock {
    state: Arc<Mutex<State>>,
    /// Held while the offset is measured: concurrent first requests share one measurement.
    measuring: Arc<tokio::sync::Mutex<()>>,
    /// Sign with the local clock while the server time cannot be read, instead of failing.
    local_fallback: bool,
}

impl ServerClock {
    pub(crate) fn with_local_fallback() -> Self {
        Self {
            local_fallback: true,
            ..Self::default()
        }
    }

    /// Make the offset ready for a signed request. `server_time` reads the exchange's clock
    /// in milliseconds and runs only when the offset has to be measured.
    pub(crate) async fn sync<F, Fut>(&self, server_time: F) -> Result<()>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<u64>> + Send + 'static,
    {
        match self.next()? {
            Action::Use => return Ok(()),
            Action::Renew => {
                let (clock, server_time) = (self.clone(), server_time());
                // A failure keeps the offset at hand; another request tries again later.
                tokio::spawn(async move { clock.measure(server_time).await });
                return Ok(());
            }
            Action::Measure => {}
        }
        let _measuring = self.measuring.lock().await;
        if self.next()? != Action::Measure {
            return Ok(());
        }
        match self.measure(server_time()).await {
            Err(_) if self.local_fallback => {
                self.state()?.fall_back(Instant::now());
                Ok(())
            }
            result => result,
        }
    }

    /// The local time corrected to the exchange's clock.
    pub(crate) fn now_ms(&self) -> Result<u64> {
        self.correct(unix_timestamp_ms()?)
    }

    pub(crate) fn correct(&self, local_ms: u64) -> Result<u64> {
        let offset_ms = self.state()?.reading.map_or(0, |reading| reading.offset_ms);
        Ok(local_ms.saturating_add_signed(offset_ms))
    }

    /// The exchange refused a timestamp: measure again before the next signed request.
    pub(crate) fn refused(&self) {
        if let Ok(mut state) = self.state() {
            *state = State::default();
        }
    }

    async fn measure(&self, server_time: impl Future<Output = Result<u64>>) -> Result<()> {
        let start = unix_timestamp_ms()?;
        let server_ms = server_time.await?;
        let end = unix_timestamp_ms()?;
        let offset_ms = server_ms as i64 - ((start + end) / 2) as i64;
        self.state()?.record(offset_ms, Instant::now(), end);
        Ok(())
    }

    fn next(&self) -> Result<Action> {
        let local_ms = unix_timestamp_ms()?;
        Ok(self.state()?.next(Instant::now(), local_ms))
    }

    fn state(&self) -> Result<MutexGuard<'_, State>> {
        self.state
            .lock()
            .map_err(|_| DcexError::Runtime("server clock lock poisoned".into()))
    }

    #[cfg(test)]
    pub(crate) fn with_offset(offset_ms: i64) -> Self {
        let clock = Self::default();
        clock.state().expect("state").record(
            offset_ms,
            Instant::now(),
            unix_timestamp_ms().expect("time"),
        );
        clock
    }

    /// Pretend the local clock was set `step_ms` ahead since the last measurement.
    #[cfg(test)]
    pub(crate) fn step_local_clock(&self, step_ms: u64) {
        let mut state = self.state().expect("state");
        let reading = state.reading.as_mut().expect("a measured offset");
        reading.local_ms -= step_ms;
    }

    /// Pretend the last measurement was made long enough ago to be renewed.
    #[cfg(test)]
    pub(crate) fn make_due(&self) {
        let mut state = self.state().expect("state");
        state.reading.as_mut().expect("a measured offset").renew_at = Instant::now();
    }
}

/// The clock behind a WebSocket's signed requests, read from a REST time endpoint. Without a
/// URL it is the local clock (custom or test endpoints).
pub(crate) struct RestClock {
    url: Option<String>,
    extract: fn(&Value) -> Option<u64>,
    clock: ServerClock,
}

impl RestClock {
    pub(crate) fn new(url: Option<String>, extract: fn(&Value) -> Option<u64>) -> Self {
        Self {
            url,
            extract,
            clock: ServerClock::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub(crate) fn set_url(&mut self, url: Option<String>) {
        self.url = url;
        self.clock = ServerClock::default();
    }

    pub(crate) async fn sync(&self, exchange: &'static str, timeout: Duration) -> Result<()> {
        let Some(url) = &self.url else {
            return Ok(());
        };
        let extract = self.extract;
        self.clock
            .sync(|| {
                let request = HttpRequest::new(HttpMethod::Get, url, "");
                async move {
                    let response = AsyncHttpClient::new(timeout)?.execute(request).await?;
                    response.ensure_success(exchange)?;
                    extract(&response.json()?).ok_or_else(|| {
                        DcexError::Decode(format!(
                            "{exchange} server time response missing its time"
                        ))
                    })
                }
            })
            .await
    }

    pub(crate) fn now_ms(&self) -> Result<u64> {
        self.clock.now_ms()
    }

    pub(crate) fn refused(&self) {
        self.clock.refused();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::http::block_on;

    const LOCAL: u64 = 1_700_000_000_000;

    fn after(state: &mut State, start: Instant, elapsed: Duration, local_step: i64) -> Action {
        let local = LOCAL + elapsed.as_millis() as u64;
        state.next(start + elapsed, local.saturating_add_signed(local_step))
    }

    #[test]
    fn an_offset_serves_until_it_is_due_and_one_caller_renews_it() {
        let start = Instant::now();
        let mut state = State::default();
        assert_eq!(after(&mut state, start, Duration::ZERO, 0), Action::Measure);
        state.record(250, start, LOCAL);
        for seconds in [0, 1, 3_599] {
            let elapsed = Duration::from_secs(seconds);
            assert_eq!(after(&mut state, start, elapsed, 0), Action::Use);
        }
        let due = Duration::from_secs(3_600);
        assert_eq!(after(&mut state, start, due, 0), Action::Renew);
        assert_eq!(after(&mut state, start, due, 0), Action::Use);
        // The renewal failed: the next try comes 30 seconds later.
        let retry = due + Duration::from_secs(30);
        assert_eq!(after(&mut state, start, retry, 0), Action::Renew);
    }

    #[test]
    fn a_local_clock_that_was_set_needs_a_new_measurement() {
        let start = Instant::now();
        let mut state = State::default();
        state.record(250, start, LOCAL);
        let elapsed = Duration::from_secs(60);
        for step in [-500, -20, 20, 500] {
            assert_eq!(after(&mut state, start, elapsed, step), Action::Use);
        }
        for step in [-60_000, -501, 501, 3_600_000] {
            assert_eq!(after(&mut state, start, elapsed, step), Action::Measure);
        }
    }

    #[test]
    fn a_failed_measurement_falls_back_for_a_while() {
        let start = Instant::now();
        let mut state = State::default();
        state.record(250, start, LOCAL);
        state.fall_back(start);
        assert!(state.reading.is_none());
        let after_1s = Duration::from_secs(1);
        assert_eq!(after(&mut state, start, after_1s, 0), Action::Use);
        let after_30s = Duration::from_secs(30);
        assert_eq!(after(&mut state, start, after_30s, 0), Action::Measure);
    }

    /// A server clock `ahead_ms` ahead, counting how often it is read.
    fn read(
        reads: &Arc<AtomicU64>,
        ahead_ms: u64,
    ) -> impl FnOnce() -> futures_util::future::Ready<Result<u64>> {
        let reads = reads.clone();
        move || {
            reads.fetch_add(1, Ordering::SeqCst);
            futures_util::future::ready(unix_timestamp_ms().map(|now| now + ahead_ms))
        }
    }

    fn ahead_ms(clock: &ServerClock) -> i64 {
        clock.now_ms().expect("time") as i64 - unix_timestamp_ms().expect("time") as i64
    }

    #[test]
    fn the_offset_follows_a_set_clock_a_refusal_and_the_hourly_renewal() {
        block_on(async {
            let reads = Arc::new(AtomicU64::new(0));
            let count = || reads.load(Ordering::SeqCst);
            let clock = ServerClock::default();
            clock.sync(read(&reads, 60_000)).await?;
            clock.sync(read(&reads, 0)).await?;
            assert_eq!(count(), 1);
            assert!((59_900..=60_100).contains(&ahead_ms(&clock)));

            clock.step_local_clock(60_000);
            clock.sync(read(&reads, 5_000)).await?;
            assert_eq!(count(), 2);
            assert!((4_900..=5_100).contains(&ahead_ms(&clock)));

            clock.refused();
            clock.sync(read(&reads, 9_000)).await?;
            assert_eq!(count(), 3);
            assert!((8_900..=9_100).contains(&ahead_ms(&clock)));

            // The renewal does not hold up the request that starts it.
            clock.make_due();
            clock.sync(read(&reads, 20_000)).await?;
            for _ in 0..200 {
                if ahead_ms(&clock) > 19_000 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert_eq!(count(), 4);
            assert!((19_900..=20_100).contains(&ahead_ms(&clock)));
            Ok(())
        })
        .expect("clock");
    }

    #[test]
    fn a_failure_is_reported_unless_the_local_clock_stands_in() {
        block_on(async {
            let failing = || async { Err(DcexError::Transport("offline".into())) };
            assert!(ServerClock::default().sync(failing).await.is_err());

            let clock = ServerClock::with_local_fallback();
            clock.sync(failing).await?;
            assert!(ahead_ms(&clock).abs() < 100);

            // A failed renewal keeps the offset at hand.
            let clock = ServerClock::with_offset(60_000);
            clock.make_due();
            clock.sync(failing).await?;
            tokio::time::sleep(Duration::from_millis(20)).await;
            assert!((59_900..=60_100).contains(&ahead_ms(&clock)));
            Ok(())
        })
        .expect("clock");
    }
}
