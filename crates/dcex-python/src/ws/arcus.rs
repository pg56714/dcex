use std::sync::Arc;

use dcex::ws::arcus::{ArcusOptionsWebSocket, ArcusSubscription, ArcusWebSocket};

use super::*;

#[pyclass(name = "ArcusWebSocketClient")]
struct PythonArcusWebSocketClient {
    client: Arc<WsCell<ArcusWebSocket>>,
}

#[pymethods]
impl PythonArcusWebSocketClient {
    fn set_product_table(
        &self,
        py: Python<'_>,
        table: PyRef<'_, PythonProductTable>,
    ) -> PyResult<()> {
        self.client
            .lock_sync(py)?
            .set_product_table(table.table.clone());
        Ok(())
    }

    #[new]
    #[pyo3(signature = (testnet=false, timeout=10.0, base_url=None, session=false))]
    fn new(testnet: bool, timeout: f64, base_url: Option<String>, session: bool) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let url = base_url.unwrap_or_else(|| ArcusWebSocket::default_url(testnet).to_string());
        let client = if session {
            ArcusWebSocket::with_session(url, timeout)
        } else {
            ArcusWebSocket::with_url(url, timeout)
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }

    fn is_connected(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(self.client.lock_sync(py)?.is_connected())
    }

    fn connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .connect()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn get_request<'py>(
        &self,
        py: Python<'py>,
        id: u64,
        method: String,
        payload: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let payload: serde_json::Value = serde_json::from_str(&payload)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .get_request(id, &method, payload)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    fn post_request<'py>(&self, py: Python<'py>, frame: String) -> PyResult<Bound<'py, PyAny>> {
        let frame: serde_json::Value = serde_json::from_str(&frame)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .post_request(frame)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .close()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn ping<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .ping()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (
        channel, id=None, account_index=None, market=None, snapshot=None,
        n_recent_closed=None, n_fills=None, n_levels=None, sig_figs=None, round_step=None,
        throttle_ms=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        id: Option<String>,
        account_index: Option<u8>,
        market: Option<String>,
        snapshot: Option<bool>,
        n_recent_closed: Option<u32>,
        n_fills: Option<u32>,
        n_levels: Option<u32>,
        sig_figs: Option<u32>,
        round_step: Option<u32>,
        throttle_ms: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let options = ArcusSubscription {
            account_index,
            market,
            snapshot,
            n_recent_closed,
            n_fills,
            n_levels,
            sig_figs,
            round_step,
            throttle_ms,
        };
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_with(&channel, id.as_deref(), &options)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (
        channel, id=None, account_index=None, market=None, sig_figs=None, round_step=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        id: Option<String>,
        account_index: Option<u8>,
        market: Option<String>,
        sig_figs: Option<u32>,
        round_step: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let options = ArcusSubscription {
            account_index,
            market,
            sig_figs,
            round_step,
            ..ArcusSubscription::default()
        };
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_with(&channel, id.as_deref(), &options)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)
        })
    }
}

#[pyclass(name = "ArcusOptionsWebSocketClient")]
struct PythonArcusOptionsWebSocketClient {
    client: Arc<WsCell<ArcusOptionsWebSocket>>,
}

#[pymethods]
impl PythonArcusOptionsWebSocketClient {
    #[new]
    #[pyo3(signature = (timeout=10.0, base_url=None))]
    fn new(timeout: f64, base_url: Option<String>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        Ok(Self {
            client: Arc::new(WsCell::new(
                match base_url {
                    Some(url) => ArcusOptionsWebSocket::with_url(url, timeout),
                    None => ArcusOptionsWebSocket::new(timeout),
                }
                .map_err(to_py_runtime_error)?,
                timeout,
            )),
        })
    }

    fn is_connected(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(self.client.lock_sync(py)?.is_connected())
    }

    fn connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            client.connect().await.map_err(to_py_runtime_error)
        })
    }

    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            client.close().await.map_err(to_py_runtime_error)
        })
    }

    fn ping<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            client.ping().await.map_err(to_py_runtime_error)
        })
    }

    fn subscribe_book<'py>(
        &self,
        py: Python<'py>,
        underlying: String,
        expiry: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            client
                .subscribe_book(&underlying, expiry)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_book<'py>(
        &self,
        py: Python<'py>,
        underlying: String,
        expiry: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            client
                .unsubscribe_book(&underlying, expiry)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)
        })
    }
}

pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PythonArcusOptionsWebSocketClient>()?;
    module.add_class::<PythonArcusWebSocketClient>()
}
