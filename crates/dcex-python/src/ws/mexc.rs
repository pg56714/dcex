use std::sync::Arc;

use dcex::ws::mexc::{MexcFuturesWebSocket, MexcPrivateWebSocket, MexcPublicWebSocket};

use super::*;

#[pyclass(name = "MexcPublicWebSocketClient")]
struct PythonMexcPublicWebSocketClient {
    client: Arc<WsCell<MexcPublicWebSocket>>,
}

#[pyclass(name = "MexcPrivateWebSocketClient")]
struct PythonMexcPrivateWebSocketClient {
    client: Arc<WsCell<MexcPrivateWebSocket>>,
}

#[pymethods]
impl PythonMexcPublicWebSocketClient {
    fn set_product_table(
        &self,
        py: Python<'_>,
        table: PyRef<'_, PythonProductTable>,
    ) -> PyResult<()> {
        let mut client = self.client.lock_sync(py)?;
        client.set_product_table(table.table.clone());
        Ok(())
    }

    #[new]
    #[pyo3(signature = (timeout=10.0, base_url=None))]
    fn new(timeout: f64, base_url: Option<String>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = if let Some(base_url) = base_url {
            MexcPublicWebSocket::with_url(base_url, timeout)
        } else {
            MexcPublicWebSocket::new(timeout)
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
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

    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channels: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(channels)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channels: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(channels)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, speed=None))]
    fn subscribe_trades<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        speed: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let speed = speed.unwrap_or_else(|| "100ms".to_string());
            client
                .lock()
                .await
                .subscribe_trades(&product_symbol, &speed)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, speed=None))]
    fn subscribe_orderbook<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        speed: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let speed = speed.unwrap_or_else(|| "100ms".to_string());
            client
                .lock()
                .await
                .subscribe_orderbook(&product_symbol, &speed)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, levels=5))]
    fn subscribe_partial_orderbook<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        levels: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_partial_orderbook(&product_symbol, levels)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, speed=None))]
    fn subscribe_book_ticker<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        speed: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let speed = speed.unwrap_or_else(|| "100ms".to_string());
            client
                .lock()
                .await
                .subscribe_book_ticker(&product_symbol, &speed)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_klines<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        interval: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_klines(&product_symbol, &interval)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

#[pymethods]
impl PythonMexcPrivateWebSocketClient {
    #[new]
    #[pyo3(signature = (api_key, api_secret, timeout=10.0, spot_http_base_url=None, ws_base_url=None))]
    fn new(
        api_key: String,
        api_secret: String,
        timeout: f64,
        spot_http_base_url: Option<String>,
        ws_base_url: Option<String>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match (spot_http_base_url, ws_base_url) {
            (None, None) => MexcPrivateWebSocket::new(api_key, api_secret, timeout),
            (spot_http_base_url, ws_base_url) => MexcPrivateWebSocket::with_urls(
                api_key,
                api_secret,
                timeout,
                spot_http_base_url.unwrap_or_else(|| "https://api.mexc.com".to_string()),
                ws_base_url.unwrap_or_else(|| "wss://wbs-api.mexc.com/ws".to_string()),
            ),
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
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

    fn keep_alive<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .keep_alive()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn close_listen_key<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .close_listen_key()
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

    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channels: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(channels)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channels: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(channels)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_deals<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_deals()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_orders<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_orders()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn listen_key(&self, py: Python<'_>) -> PyResult<Option<String>> {
        let client = self.client.lock_sync(py)?;
        Ok(client.listen_key().map(ToString::to_string))
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

#[pyclass(name = "MexcFuturesWebSocketClient")]
struct PythonMexcFuturesWebSocketClient {
    client: Arc<WsCell<MexcFuturesWebSocket>>,
}

#[pymethods]
impl PythonMexcFuturesWebSocketClient {
    fn set_product_table(
        &self,
        py: Python<'_>,
        table: PyRef<'_, PythonProductTable>,
    ) -> PyResult<()> {
        let mut client = self.client.lock_sync(py)?;
        client.set_product_table(table.table.clone());
        Ok(())
    }

    #[new]
    #[pyo3(signature=(timeout=10.0, base_url=None, api_key=None, api_secret=None))]
    fn new(
        timeout: f64,
        base_url: Option<String>,
        api_key: Option<String>,
        api_secret: Option<String>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = if let Some(url) = base_url {
            MexcFuturesWebSocket::with_url(url, timeout)
        } else {
            MexcFuturesWebSocket::new(timeout)
        }
        .map_err(to_py_runtime_error)?;
        let client = match (api_key, api_secret) {
            (None, None) => client,
            (Some(key), Some(secret)) => client
                .with_credentials(key, secret)
                .map_err(to_py_runtime_error)?,
            _ => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "provide both api_key and api_secret",
                ));
            }
        };
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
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
    #[pyo3(signature=(channel, product_symbol=None, interval=None, step=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        product_symbol: Option<String>,
        interval: Option<String>,
        step: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(
                    &channel,
                    product_symbol.as_deref(),
                    interval.as_deref(),
                    step.as_deref(),
                )
                .await
                .map_err(to_py_runtime_error)
        })
    }
    #[pyo3(signature=(channel, product_symbol=None, interval=None, step=None))]
    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        product_symbol: Option<String>,
        interval: Option<String>,
        step: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(
                    &channel,
                    product_symbol.as_deref(),
                    interval.as_deref(),
                    step.as_deref(),
                )
                .await
                .map_err(to_py_runtime_error)
        })
    }
    #[pyo3(signature=(product_symbol, compress=None))]
    fn subscribe_trades<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        compress: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            match compress {
                Some(compress) => {
                    client
                        .subscribe_trades_with_options(&product_symbol, compress)
                        .await
                }
                None => client.subscribe_trades(&product_symbol).await,
            }
            .map_err(to_py_runtime_error)
        })
    }
    fn set_private_filters<'py>(
        &self,
        py: Python<'py>,
        filters: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let filters: serde_json::Value = serde_json::from_str(&filters)
            .map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))?;
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .set_private_filters(filters)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PythonMexcFuturesWebSocketClient>()?;
    m.add_class::<PythonMexcPublicWebSocketClient>()?;
    m.add_class::<PythonMexcPrivateWebSocketClient>()
}
