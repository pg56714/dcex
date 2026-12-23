use std::sync::Arc;

use dcex::ws::ondo::{OndoPrivateWebSocket, OndoPublicWebSocket, OndoSubscriptionOptions};

use super::*;

#[pyclass(name = "OndoPublicWebSocketClient")]
struct PythonOndoPublicWebSocketClient {
    client: Arc<WsCell<OndoPublicWebSocket>>,
}

#[pymethods]
impl PythonOndoPublicWebSocketClient {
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
    #[pyo3(signature = (timeout=10.0, base_url=None))]
    fn new(timeout: f64, base_url: Option<String>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match base_url {
            Some(url) => OndoPublicWebSocket::with_url(url, timeout),
            None => OndoPublicWebSocket::new(timeout),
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

    #[pyo3(signature = (channel, markets=None, depth_levels=None, limit=None, num_past_trades=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        markets: Option<Vec<String>>,
        depth_levels: Option<String>,
        limit: Option<u64>,
        num_past_trades: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        let options = OndoSubscriptionOptions {
            depth_levels,
            limit,
            num_past_trades,
        };
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_with_options(&channel, markets.unwrap_or_default(), options)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (channel, markets=None, depth_levels=None, limit=None, num_past_trades=None))]
    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        markets: Option<Vec<String>>,
        depth_levels: Option<String>,
        limit: Option<u64>,
        num_past_trades: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        let options = OndoSubscriptionOptions {
            depth_levels,
            limit,
            num_past_trades,
        };
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_with_options(&channel, markets.unwrap_or_default(), options)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_klines<'py>(
        &self,
        py: Python<'py>,
        market: String,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_klines(market, &resolution)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_klines<'py>(
        &self,
        py: Python<'py>,
        market: String,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_klines(market, &resolution)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_spot_klines<'py>(
        &self,
        py: Python<'py>,
        market: String,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_spot_klines(market, &resolution)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_spot_klines<'py>(
        &self,
        py: Python<'py>,
        market: String,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_spot_klines(market, &resolution)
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

#[pyclass(name = "OndoPrivateWebSocketClient")]
struct PythonOndoPrivateWebSocketClient {
    client: Arc<WsCell<OndoPrivateWebSocket>>,
}

#[pymethods]
impl PythonOndoPrivateWebSocketClient {
    #[new]
    #[pyo3(signature = (api_key_id=None, api_secret=None, timeout=10.0, base_url=None))]
    fn new(
        api_key_id: Option<String>,
        api_secret: Option<String>,
        timeout: f64,
        base_url: Option<String>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match base_url {
            Some(url) => OndoPrivateWebSocket::with_url(api_key_id, api_secret, url, timeout),
            None => OndoPrivateWebSocket::new(api_key_id, api_secret, timeout),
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

    #[pyo3(signature = (channel, markets=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        markets: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(&channel, markets.unwrap_or_default())
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (channel, markets=None))]
    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        markets: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(&channel, markets.unwrap_or_default())
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_cancel_all_orders_after<'py>(
        &self,
        py: Python<'py>,
        timeout_seconds: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_cancel_all_orders_after(timeout_seconds)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_spot_cancel_all_orders_after<'py>(
        &self,
        py: Python<'py>,
        timeout_seconds: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_spot_cancel_all_orders_after(timeout_seconds)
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

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PythonOndoPublicWebSocketClient>()?;
    m.add_class::<PythonOndoPrivateWebSocketClient>()
}
