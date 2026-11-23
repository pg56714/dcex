use std::sync::Arc;

use dcex::ws::kraken::{
    KrakenFuturesWebSocket, KrakenPrivateWebSocket, KrakenPublicWebSocket,
    KrakenUnifiedPrivateWebSocket, KrakenUnifiedPublicWebSocket,
};

use super::*;

#[pyclass(name = "KrakenPublicWebSocketClient")]
struct PythonKrakenPublicWebSocketClient {
    client: Arc<WsCell<KrakenPublicWebSocket>>,
}

#[pyclass(name = "KrakenPrivateWebSocketClient")]
struct PythonKrakenPrivateWebSocketClient {
    client: Arc<WsCell<KrakenPrivateWebSocket>>,
}

#[pymethods]
impl PythonKrakenPublicWebSocketClient {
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
            KrakenPublicWebSocket::with_url(base_url, timeout)
        } else {
            KrakenPublicWebSocket::new(timeout)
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

    fn subscribe_channel<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        product_symbols: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_channel(&channel, product_symbols)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_channel<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        product_symbols: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_channel(&channel, product_symbols)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, event_trigger=None, snapshot=true))]
    fn subscribe_ticker<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        event_trigger: Option<String>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let event_trigger = event_trigger.as_deref().unwrap_or("trades");
            client
                .lock()
                .await
                .subscribe_ticker_with_options(&product_symbol, event_trigger, snapshot)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, snapshot=false))]
    fn subscribe_trades<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_trades_with_options(&product_symbol, snapshot)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, depth=10, snapshot=true))]
    fn subscribe_orderbook<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        depth: u32,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_orderbook_with_options(&product_symbol, depth, snapshot)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (product_symbol, interval=1, snapshot=true))]
    fn subscribe_klines<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        interval: u32,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_klines_with_options(&product_symbol, interval, snapshot)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

#[pymethods]
impl PythonKrakenPrivateWebSocketClient {
    #[pyo3(signature = (product_symbols, depth=10, snapshot=true))]
    fn subscribe_level3<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_level3(product_symbols, depth, snapshot)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    #[pyo3(signature = (product_symbols, depth=10))]
    fn unsubscribe_level3<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_level3(product_symbols, depth)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    #[new]
    #[pyo3(signature = (
        api_key,
        api_secret,
        timeout=10.0,
        spot_http_base_url=None,
        ws_base_url=None
    ))]
    fn new(
        api_key: String,
        api_secret: String,
        timeout: f64,
        spot_http_base_url: Option<String>,
        ws_base_url: Option<String>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match (spot_http_base_url, ws_base_url) {
            (None, None) => KrakenPrivateWebSocket::new(api_key, api_secret, timeout),
            (spot_http_base_url, ws_base_url) => KrakenPrivateWebSocket::with_urls(
                api_key,
                api_secret,
                timeout,
                spot_http_base_url.unwrap_or_else(|| "https://api.kraken.com".to_string()),
                ws_base_url.unwrap_or_else(|| "wss://ws-auth.kraken.com/v2".to_string()),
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

    fn fetch_token<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .fetch_token()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn trade_request<'py>(
        &self,
        py: Python<'py>,
        method: String,
        params: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let params: serde_json::Value = serde_json::from_str(&params)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .trade_request(&method, params)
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

    #[pyo3(signature = (snapshot=true, rebased=true, users=None))]
    fn subscribe_balances<'py>(
        &self,
        py: Python<'py>,
        snapshot: bool,
        rebased: bool,
        users: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_balances(snapshot, rebased, users)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_balances<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_balances()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (
        snap_orders=true,
        snap_trades=false,
        order_status=true,
        rebased=true,
        ratecounter=false,
        users=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn subscribe_executions<'py>(
        &self,
        py: Python<'py>,
        snap_orders: bool,
        snap_trades: bool,
        order_status: bool,
        rebased: bool,
        ratecounter: bool,
        users: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_executions(
                    snap_orders,
                    snap_trades,
                    order_status,
                    rebased,
                    ratecounter,
                    users,
                )
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe_executions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe_executions()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn token(&self, py: Python<'_>) -> PyResult<Option<String>> {
        let client = self.client.lock_sync(py)?;
        Ok(client.token().map(ToString::to_string))
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

/// Derivatives WebSocket v1, deprecated by Kraken and stopping on 2027-03-01; the Unified
/// clients replace it.
#[pyclass(name = "KrakenFuturesWebSocketClient")]
struct PythonKrakenFuturesWebSocketClient {
    client: Arc<WsCell<KrakenFuturesWebSocket>>,
}

#[pymethods]
impl PythonKrakenFuturesWebSocketClient {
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
            KrakenFuturesWebSocket::with_url(url, timeout)
        } else {
            KrakenFuturesWebSocket::new(timeout)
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
    #[pyo3(signature=(feed,product_ids=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        feed: String,
        product_ids: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(&feed, product_ids)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    #[pyo3(signature=(feed,product_ids=None))]
    fn unsubscribe<'py>(
        &self,
        py: Python<'py>,
        feed: String,
        product_ids: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(&feed, product_ids)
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

/// Run one call on the shared client as a Python awaitable.
macro_rules! unified_call {
    ($self:ident, $py:ident, |$client:ident| $call:expr) => {{
        let cell = $self.client.clone();
        future_into_py($py, async move {
            let mut $client = cell.lock().await;
            $call.await.map_err(to_py_runtime_error)
        })
    }};
}

/// Kraken Unified WebSocket market data for Derivatives.
#[pyclass(name = "KrakenUnifiedPublicWebSocketClient")]
struct PythonKrakenUnifiedPublicWebSocketClient {
    client: Arc<WsCell<KrakenUnifiedPublicWebSocket>>,
}

#[pymethods]
impl PythonKrakenUnifiedPublicWebSocketClient {
    #[new]
    #[pyo3(signature = (timeout=10.0, base_url=None))]
    fn new(timeout: f64, base_url: Option<String>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match base_url {
            Some(url) => KrakenUnifiedPublicWebSocket::with_url(url, timeout),
            None => KrakenUnifiedPublicWebSocket::new(timeout),
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }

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

    fn url(&self, py: Python<'_>) -> PyResult<String> {
        Ok(self.client.lock_sync(py)?.url().to_string())
    }

    fn is_connected(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(self.client.lock_sync(py)?.is_connected())
    }

    fn connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.connect())
    }

    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.close())
    }

    fn ping<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.ping())
    }

    #[pyo3(signature = (product_symbols, snapshot=true))]
    fn subscribe_ticker<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .subscribe_ticker(product_symbols, snapshot))
    }

    fn unsubscribe_ticker<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .unsubscribe_ticker(product_symbols))
    }

    #[pyo3(signature = (product_symbols, depth=10, snapshot=true))]
    fn subscribe_orderbook<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_orderbook(
            product_symbols,
            depth,
            snapshot
        ))
    }

    #[pyo3(signature = (product_symbols, depth=10))]
    fn unsubscribe_orderbook<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .unsubscribe_orderbook(product_symbols, depth))
    }

    #[pyo3(signature = (product_symbols, snapshot=false))]
    fn subscribe_trades<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .subscribe_trades(product_symbols, snapshot))
    }

    fn unsubscribe_trades<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .unsubscribe_trades(product_symbols))
    }

    #[pyo3(signature = (product_symbols, interval=1, tick_type=None, snapshot=true))]
    fn subscribe_klines<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        interval: u32,
        tick_type: Option<String>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let tick_type = tick_type.unwrap_or_else(|| "trade".to_string());
        unified_call!(self, py, |client| client.subscribe_klines(
            product_symbols,
            interval,
            &tick_type,
            snapshot
        ))
    }

    #[pyo3(signature = (product_symbols, interval=1))]
    fn unsubscribe_klines<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        interval: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .unsubscribe_klines(product_symbols, interval))
    }

    #[pyo3(signature = (snapshot=true))]
    fn subscribe_instruments<'py>(
        &self,
        py: Python<'py>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_instruments(snapshot))
    }

    fn unsubscribe_instruments<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_instruments())
    }

    #[pyo3(signature = (snapshot=true))]
    fn subscribe_rfqs<'py>(&self, py: Python<'py>, snapshot: bool) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_rfqs(snapshot))
    }

    fn unsubscribe_rfqs<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_rfqs())
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

/// Kraken Unified WebSocket account channels and order entry for Derivatives.
#[pyclass(name = "KrakenUnifiedPrivateWebSocketClient")]
struct PythonKrakenUnifiedPrivateWebSocketClient {
    client: Arc<WsCell<KrakenUnifiedPrivateWebSocket>>,
}

#[pymethods]
impl PythonKrakenUnifiedPrivateWebSocketClient {
    #[new]
    #[pyo3(signature = (
        api_key,
        api_secret,
        timeout=10.0,
        spot_http_base_url=None,
        ws_base_url=None
    ))]
    fn new(
        api_key: String,
        api_secret: String,
        timeout: f64,
        spot_http_base_url: Option<String>,
        ws_base_url: Option<String>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = match (spot_http_base_url, ws_base_url) {
            (None, None) => KrakenUnifiedPrivateWebSocket::new(api_key, api_secret, timeout),
            (spot_http_base_url, ws_base_url) => KrakenUnifiedPrivateWebSocket::with_urls(
                api_key,
                api_secret,
                timeout,
                spot_http_base_url.unwrap_or_else(|| "https://api.kraken.com".to_string()),
                ws_base_url.unwrap_or_else(|| "wss://uws.kraken.com/v2/private".to_string()),
            ),
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }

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

    fn url(&self, py: Python<'_>) -> PyResult<String> {
        Ok(self.client.lock_sync(py)?.url().to_string())
    }

    fn is_connected(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(self.client.lock_sync(py)?.is_connected())
    }

    fn token(&self, py: Python<'_>) -> PyResult<Option<String>> {
        Ok(self.client.lock_sync(py)?.token().map(ToString::to_string))
    }

    fn connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.connect())
    }

    fn fetch_token<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.fetch_token())
    }

    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.close())
    }

    fn ping<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.ping())
    }

    #[pyo3(signature = (snap_orders=true, snap_trades=false, order_status=true, ratecounter=false))]
    fn subscribe_executions<'py>(
        &self,
        py: Python<'py>,
        snap_orders: bool,
        snap_trades: bool,
        order_status: bool,
        ratecounter: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_executions(
            snap_orders,
            snap_trades,
            order_status,
            ratecounter
        ))
    }

    fn unsubscribe_executions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_executions())
    }

    #[pyo3(signature = (snapshot=true))]
    fn subscribe_balances<'py>(
        &self,
        py: Python<'py>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_balances(snapshot))
    }

    fn unsubscribe_balances<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_balances())
    }

    fn subscribe_ledgers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_ledgers())
    }

    fn unsubscribe_ledgers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_ledgers())
    }

    fn subscribe_margin<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_margin())
    }

    fn unsubscribe_margin<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_margin())
    }

    #[pyo3(signature = (snapshot=None, with_margin=false))]
    fn subscribe_positions<'py>(
        &self,
        py: Python<'py>,
        snapshot: Option<bool>,
        with_margin: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .subscribe_positions(snapshot, with_margin))
    }

    fn unsubscribe_positions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_positions())
    }

    fn subscribe_preferences<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_preferences())
    }

    fn unsubscribe_preferences<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_preferences())
    }

    #[pyo3(signature = (snapshot=true))]
    fn subscribe_quotes<'py>(
        &self,
        py: Python<'py>,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_quotes(snapshot))
    }

    fn unsubscribe_quotes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.unsubscribe_quotes())
    }

    #[pyo3(signature = (product_symbols, depth=10, snapshot=true))]
    fn subscribe_level3<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
        snapshot: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.subscribe_level3(
            product_symbols,
            depth,
            snapshot
        ))
    }

    #[pyo3(signature = (product_symbols, depth=10))]
    fn unsubscribe_level3<'py>(
        &self,
        py: Python<'py>,
        product_symbols: Vec<String>,
        depth: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .unsubscribe_level3(product_symbols, depth))
    }

    fn trade_request<'py>(
        &self,
        py: Python<'py>,
        method: String,
        params: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let params: serde_json::Value = serde_json::from_str(&params)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        unified_call!(self, py, |client| client.trade_request(&method, params))
    }

    fn cancel_all<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.cancel_all())
    }

    fn cancel_after<'py>(&self, py: Python<'py>, timeout: u64) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client.cancel_after(timeout))
    }

    #[pyo3(signature = (product_symbol, max_leverage))]
    fn set_leverage_preference<'py>(
        &self,
        py: Python<'py>,
        product_symbol: String,
        max_leverage: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        unified_call!(self, py, |client| client
            .set_leverage_preference(&product_symbol, max_leverage))
    }

    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let body = client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &body).unbind()))
        })
    }
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PythonKrakenV1WebSocketClient>()?;
    m.add_class::<PythonKrakenFuturesWebSocketClient>()?;
    m.add_class::<PythonKrakenUnifiedPublicWebSocketClient>()?;
    m.add_class::<PythonKrakenUnifiedPrivateWebSocketClient>()?;
    m.add_class::<PythonKrakenPublicWebSocketClient>()?;
    m.add_class::<PythonKrakenPrivateWebSocketClient>()
}

#[pyclass(name = "KrakenV1WebSocketClient")]
struct PythonKrakenV1WebSocketClient {
    client: Arc<WsCell<dcex::ws::kraken::KrakenV1WebSocket>>,
}
#[pymethods]
impl PythonKrakenV1WebSocketClient {
    #[new]
    #[pyo3(signature = (token=None, timeout=10.0, base_url=None))]
    fn new(token: Option<String>, timeout: f64, base_url: Option<String>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client = dcex::ws::kraken::KrakenV1WebSocket::new(token, base_url, timeout)
            .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }
    fn is_connected(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(self.client.lock_sync(py)?.is_connected())
    }
    fn url(&self, py: Python<'_>) -> PyResult<String> {
        Ok(self.client.lock_sync(py)?.url().into())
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
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let bytes = client
                .receive(|client| Box::pin(client.recv_bytes()))
                .await
                .map_err(to_py_runtime_error)?;
            Python::attach(|py| Ok(PyBytes::new(py, &bytes).unbind()))
        })
    }
    #[pyo3(signature = (message, all_symbols=false))]
    fn send_message<'py>(
        &self,
        py: Python<'py>,
        message: String,
        all_symbols: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let message = serde_json::from_str(&message)
            .map_err(|e| PyValueError::new_err(format!("Invalid JSON: {e}")))?;
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .send_message(message, all_symbols)
                .await
                .map_err(to_py_runtime_error)
        })
    }
}
