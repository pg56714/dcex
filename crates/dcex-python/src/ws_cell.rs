//! The WebSocket clients as Python sees them: shared between calls, and read from asyncio.

use std::future::{Future, poll_fn};
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use pyo3::exceptions::{PyRuntimeError, PyStopIteration};
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple};
use tokio::time::Instant;

use super::to_py_runtime_error;

type Received = dcex::Result<Vec<u8>>;
type ReceiveFuture<'a> = Pin<Box<dyn Future<Output = Received> + Send + 'a>>;
/// A client's `recv_bytes`.
type Receive<T> = for<'a> fn(&'a mut T) -> ReceiveFuture<'a>;

/// Messages a stream hands out in a row before the event loop gets a turn, so a stream
/// that never falls silent cannot keep the other asyncio tasks from running.
const MESSAGES_PER_TURN: usize = 64;

/// How long a synchronous call (a getter or a setting) waits for the client before it
/// reports the client busy. It blocks the asyncio thread, so the wait stays short.
const SYNC_CALL_WAIT: Duration = Duration::from_millis(200);

/// A WebSocket client shared by the Python-facing calls.
///
/// A receive holds the client only while it looks for a message, not while it waits for
/// one, so a ping or subscription is sent at once however quiet the stream is.
pub(crate) struct WsCell<T> {
    client: tokio::sync::Mutex<T>,
    /// Held for a whole receive: messages go to receives in the order they were called.
    receiving: tokio::sync::Mutex<()>,
    /// Another call has used the client and may have closed or reopened the connection.
    used: tokio::sync::Notify,
    /// The client's receive timeout, which covers one receive however often it looks.
    timeout: Duration,
    /// Receives since the event loop last had a turn.
    in_a_row: AtomicUsize,
}

/// The client, held by any call but a receive.
pub(crate) struct WsGuard<'a, T> {
    client: tokio::sync::MutexGuard<'a, T>,
    used: &'a tokio::sync::Notify,
}

impl<T> Deref for WsGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.client
    }
}

impl<T> DerefMut for WsGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.client
    }
}

impl<T> Drop for WsGuard<'_, T> {
    fn drop(&mut self) {
        // A waiting receive looks again: its connection may be gone or a new one.
        self.used.notify_one();
    }
}

impl<T: Send> WsCell<T> {
    pub(crate) fn new(client: T, timeout: Duration) -> Self {
        Self {
            client: tokio::sync::Mutex::new(client),
            receiving: tokio::sync::Mutex::new(()),
            used: tokio::sync::Notify::new(),
            timeout,
            in_a_row: AtomicUsize::new(0),
        }
    }

    /// Take the client for any call but a receive.
    pub(crate) async fn lock(&self) -> WsGuard<'_, T> {
        WsGuard {
            client: self.client.lock().await,
            used: &self.used,
        }
    }

    /// Take the client for a synchronous call; only a call that keeps the client for
    /// long, such as a connect, makes it fail.
    pub(crate) fn lock_sync(&self, py: Python<'_>) -> PyResult<WsGuard<'_, T>> {
        if let Ok(client) = self.client.try_lock() {
            return Ok(WsGuard {
                client,
                used: &self.used,
            });
        }
        let busy = || PyRuntimeError::new_err("WebSocket client is busy; try again later.");
        // Blocking on the runtime from one of its own threads would panic.
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(busy());
        }
        py.detach(|| {
            // The timer is created inside the runtime: it needs the runtime's clock.
            dcex::http::shared_runtime()
                .block_on(async { tokio::time::timeout(SYNC_CALL_WAIT, self.lock()).await.ok() })
        })
        .ok_or_else(busy)
    }

    /// Wait for the next message. Dropping this at any point loses nothing: a message is
    /// taken from the connection only in the poll that returns it. `receive` is dropped
    /// whenever it finds no message, so it must lose nothing by that either.
    pub(crate) async fn receive(&self, receive: Receive<T>) -> Received {
        let _turn = self.receiving.lock().await;
        if self.in_a_row.fetch_add(1, Ordering::Relaxed) >= MESSAGES_PER_TURN {
            self.in_a_row.store(0, Ordering::Relaxed);
            give_way().await;
        }
        let mut deadline = None;
        loop {
            {
                let mut client = self.client.lock().await;
                let mut receiving = receive(&mut client);
                let polled = poll_fn(|cx| Poll::Ready(receiving.as_mut().poll(cx))).await;
                if let Poll::Ready(received) = polled {
                    return received;
                }
            }
            self.in_a_row.store(0, Ordering::Relaxed);
            // Looking again restarts the client's own timeout, so the deadline is kept
            // here: frequent pings cannot hide a connection that has gone silent.
            let deadline = *deadline.get_or_insert_with(|| Instant::now() + self.timeout);
            tokio::select! {
                biased;
                () = self.used.notified() => {}
                () = next_wake() => {}
                () = tokio::time::sleep_until(deadline) => {
                    return Err(dcex::DcexError::Transport(
                        "WebSocket receive timed out.".to_string(),
                    ));
                }
            }
        }
    }
}

/// Let the event loop run its other tasks once.
async fn give_way() {
    let mut given = false;
    poll_fn(|cx| {
        if given {
            return Poll::Ready(());
        }
        given = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}

/// Wait until the task is woken, which the connection does when there is more to read.
async fn next_wake() {
    let mut waited = false;
    poll_fn(|_| {
        if waited {
            return Poll::Ready(());
        }
        waited = true;
        Poll::Pending
    })
    .await;
}

/// The next WebSocket message as a Python awaitable of `bytes`.
pub(crate) fn receive_into_py<F>(py: Python<'_>, receive: F) -> PyResult<Bound<'_, PyAny>>
where
    F: Future<Output = Received> + Send + 'static,
{
    let receiving = Receiving {
        event_loop: pyo3_async_runtimes::tokio::get_current_loop(py)?.unbind(),
        receive: Mutex::new(Some(Box::pin(receive))),
        wakeup: Arc::new(Wakeup(Mutex::new(WakeupState::Woken))),
    };
    Ok(Bound::new(py, receiving)?.into_any())
}

/// A receive that asyncio itself drives.
///
/// The runtime only tells the event loop that there is something to read; the task that
/// awaits the message then takes it from the connection. A task cancelled before that, by
/// `asyncio.wait_for` for example, leaves the message for the next receive, where one
/// passed over from a runtime thread would be lost. It also makes a message that has
/// already arrived as cheap as a function call.
#[pyclass]
struct Receiving {
    event_loop: Py<PyAny>,
    /// `None` once it has returned or was cancelled.
    receive: Mutex<Option<ReceiveFuture<'static>>>,
    wakeup: Arc<Wakeup>,
}

#[pymethods]
impl Receiving {
    fn __await__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    /// Yield what the asyncio task has to wait for, or stop with the message.
    fn __next__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let polled = py.detach(|| {
            let mut receive = locked(&self.receive);
            let waker = Waker::from(self.wakeup.clone());
            *locked(&self.wakeup.0) = WakeupState::Polling;
            // The receive timeout is a runtime timer.
            let _runtime = dcex::http::shared_runtime().enter();
            let polled = receive
                .as_mut()?
                .as_mut()
                .poll(&mut Context::from_waker(&waker));
            if polled.is_ready() {
                *receive = None;
            }
            Some(polled)
        });
        match polled {
            None => Err(PyRuntimeError::new_err(
                "this WebSocket receive was already awaited",
            )),
            Some(Poll::Ready(Ok(body))) => {
                Err(PyStopIteration::new_err(PyBytes::new(py, &body).unbind()))
            }
            Some(Poll::Ready(Err(error))) => Err(to_py_runtime_error(error)),
            Some(Poll::Pending) => self.wait(py),
        }
    }

    /// Called when the awaiting task is cancelled: raise the error there again.
    #[pyo3(signature = (error, value=None, _traceback=None))]
    fn throw<'py>(
        &self,
        py: Python<'py>,
        error: Bound<'py, PyAny>,
        value: Option<Bound<'py, PyAny>>,
        _traceback: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.close(py);
        Err(PyErr::from_value(value.unwrap_or(error)))
    }

    /// Give up the receive, so that it does not keep the next one waiting.
    fn close(&self, py: Python<'_>) {
        py.detach(|| {
            let _runtime = dcex::http::shared_runtime().enter();
            locked(&self.receive).take();
        });
        *locked(&self.wakeup.0) = WakeupState::Woken;
    }
}

impl Receiving {
    /// An asyncio future that is done once there is a reason to poll again, or `None`,
    /// which asks asyncio to come back on its next turn, if there already is one.
    fn wait<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let event_loop = self.event_loop.bind(py);
        let future = event_loop.call_method0(intern!(py, "create_future"))?;
        {
            let mut state = locked(&self.wakeup.0);
            if matches!(*state, WakeupState::Woken) {
                return Ok(py.None().into_bound(py));
            }
            *state = WakeupState::Waiting {
                event_loop: self.event_loop.clone_ref(py),
                future: future.clone().unbind(),
            };
        }
        // Iterating marks the future as awaited, then yields the future itself.
        future
            .try_iter()?
            .next()
            .unwrap_or_else(|| Err(PyRuntimeError::new_err("asyncio future did not wait")))
    }
}

/// Resumes the asyncio task when the runtime wakes the receive.
struct Wakeup(Mutex<WakeupState>);

enum WakeupState {
    Polling,
    Waiting {
        event_loop: Py<PyAny>,
        future: Py<PyAny>,
    },
    Woken,
}

impl Wake for Wakeup {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let state = std::mem::replace(&mut *locked(&self.0), WakeupState::Woken);
        let WakeupState::Waiting { event_loop, future } = state else {
            return;
        };
        // Taking the GIL can block, which the runtime's own threads must not do.
        dcex::http::shared_runtime().spawn_blocking(move || {
            Python::try_attach(|py| -> PyResult<()> {
                let resume = wrap_pyfunction!(resume_receive, py)?;
                event_loop.call_method1(
                    py,
                    intern!(py, "call_soon_threadsafe"),
                    (resume, future),
                )?;
                Ok(())
            })
            // An error means the event loop is closed: nobody is waiting any more.
            .and_then(Result::ok)
        });
    }
}

#[pyfunction]
fn resume_receive(future: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = future.py();
    if !future.call_method0(intern!(py, "done"))?.is_truthy()? {
        future.call_method1(intern!(py, "set_result"), PyTuple::new(py, [py.None()])?)?;
    }
    Ok(())
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
