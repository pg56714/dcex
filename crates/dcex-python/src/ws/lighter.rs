use std::sync::Arc;

use dcex::ws::lighter::{LighterPrivateWebSocket, LighterPublicWebSocket};

use super::*;

#[pyclass(name = "LighterPublicWebSocketClient")]
struct PythonLighterPublicWebSocketClient {
    client: Arc<WsCell<LighterPublicWebSocket>>,
}

#[pyclass(name = "LighterPrivateWebSocketClient")]
struct PythonLighterPrivateWebSocketClient {
    client: Arc<WsCell<LighterPrivateWebSocket>>,
}

#[pymethods]
impl PythonLighterPublicWebSocketClient {
    fn resolve_market_symbol(&self, py: Python<'_>, symbol: &str) -> PyResult<u64> {
        self.client
            .lock_sync(py)?
            .resolve_market_symbol(symbol)
            .map_err(to_py_runtime_error)
    }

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
    #[pyo3(signature = (timeout=10.0, base_url=None, network=None))]
    fn new(timeout: f64, base_url: Option<String>, network: Option<&str>) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let network = network.map(lighter_network).transpose()?;
        let client = match (base_url, network) {
            (Some(base_url), Some(network)) => {
                LighterPublicWebSocket::with_network_and_url(network, base_url, timeout)
            }
            (Some(base_url), None) => LighterPublicWebSocket::with_url(base_url, timeout),
            (None, Some(network)) => LighterPublicWebSocket::with_network(network, timeout),
            (None, None) => LighterPublicWebSocket::with_network(LighterNetwork::Mainnet, timeout),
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

    fn subscribe<'py>(&self, py: Python<'py>, channel: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe(&channel)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe<'py>(&self, py: Python<'py>, channel: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(&channel)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_orderbook<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_orderbook(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_ticker<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_ticker(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_market_stats<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_market_stats(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (operation, channel, market_ids=None, partial=false))]
    fn request_market_stats<'py>(
        &self,
        py: Python<'py>,
        operation: String,
        channel: String,
        market_ids: Option<Vec<String>>,
        partial: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .request_market_stats(&operation, &channel, market_ids.as_deref(), partial)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_trades<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_trades(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_klines<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_klines(market_id, &resolution)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_mark_price_klines<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
        resolution: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_mark_price_klines(market_id, &resolution)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_spot_market_stats<'py>(
        &self,
        py: Python<'py>,
        market_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let market_id = market_id.str()?.to_str()?.to_string();
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_spot_market_stats(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_height<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_height()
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
impl PythonLighterPrivateWebSocketClient {
    #[new]
    #[pyo3(signature = (
        account_index,
        api_key_index,
        api_private_key,
        timeout=10.0,
        ws_base_url=None,
        http_base_url=None,
        network=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        account_index: u64,
        api_key_index: u64,
        api_private_key: String,
        timeout: f64,
        ws_base_url: Option<String>,
        http_base_url: Option<String>,
        network: Option<&str>,
    ) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let network = network
            .map(lighter_network)
            .transpose()?
            .unwrap_or(LighterNetwork::Mainnet);
        let client = match (ws_base_url, http_base_url) {
            (None, None) => LighterPrivateWebSocket::with_network(
                account_index,
                api_key_index,
                api_private_key,
                network,
                timeout,
            ),
            (ws_base_url, http_base_url) => LighterPrivateWebSocket::with_urls(
                account_index,
                api_key_index,
                api_private_key,
                ws_base_url.unwrap_or_else(|| network.profile().ws_url.to_string()),
                http_base_url.unwrap_or_else(|| network.profile().api_url.to_string()),
                timeout,
            ),
        }
        .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }

    #[staticmethod]
    #[pyo3(signature = (network="mainnet", timeout=10.0))]
    fn from_env(network: &str, timeout: f64) -> PyResult<Self> {
        let timeout = websocket_timeout(timeout)?;
        let client =
            LighterPrivateWebSocket::with_env_credentials(lighter_network(network)?, timeout)
                .map_err(to_py_runtime_error)?;
        Ok(Self {
            client: Arc::new(WsCell::new(client, timeout)),
        })
    }

    fn account_index(&self, py: Python<'_>) -> PyResult<u64> {
        let client = self.client.lock_sync(py)?;
        Ok(client.account_index())
    }

    #[pyo3(signature = (deadline=None, api_key_index=None))]
    fn create_auth_token(
        &self,
        py: Python<'_>,
        deadline: Option<u64>,
        api_key_index: Option<u64>,
    ) -> PyResult<String> {
        let client = self.client.lock_sync(py)?;
        match (deadline, api_key_index) {
            (None, None) => client.create_auth_token(),
            (Some(deadline), None) => client.create_auth_token_with_deadline(deadline),
            (None, Some(api_key_index)) => {
                client.create_auth_token_with_api_key_index(api_key_index)
            }
            (Some(deadline), Some(api_key_index)) => {
                client.create_auth_token_with_deadline_and_api_key_index(deadline, api_key_index)
            }
        }
        .map_err(to_py_runtime_error)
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

    fn send_tx<'py>(
        &self,
        py: Python<'py>,
        id: String,
        tx_type: u64,
        tx_info: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .send_tx(&id, tx_type, &tx_info)
                .await
                .map_err(to_py_runtime_error)
        })
    }
    fn send_tx_batch<'py>(
        &self,
        py: Python<'py>,
        id: String,
        tx_types: Vec<u64>,
        tx_infos: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .send_tx_batch(&id, tx_types, tx_infos)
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

    #[pyo3(signature = (channel, auth=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        channel: String,
        auth: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            let mut client = client.lock().await;
            if let Some(auth) = auth {
                client.subscribe_with_auth(&channel, auth).await
            } else {
                client.subscribe(&channel).await
            }
            .map_err(to_py_runtime_error)
        })
    }

    fn unsubscribe<'py>(&self, py: Python<'py>, channel: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .unsubscribe(&channel)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_authenticated<'py>(
        &self,
        py: Python<'py>,
        channel: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_authenticated(&channel)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_all<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_all()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_market<'py>(
        &self,
        py: Python<'py>,
        market_id: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_market(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_user_stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_user_stats()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_tx<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_tx()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_all_orders<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_all_orders()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_pool_data<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_pool_data()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_pool_info<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_pool_info()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_notifications<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_notifications()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_orders<'py>(
        &self,
        py: Python<'py>,
        market_id: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_orders(market_id)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_all_trades<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_all_trades()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    #[pyo3(signature = (auth=None))]
    fn authenticate<'py>(
        &self,
        py: Python<'py>,
        auth: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .authenticate(auth)
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_aggregated_trades<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_aggregated_trades()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_live_points<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_live_points()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_all_positions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_all_positions()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_all_assets<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_all_assets()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_account_spot_avg_entry_prices<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_account_spot_avg_entry_prices()
                .await
                .map_err(to_py_runtime_error)
        })
    }

    fn subscribe_rfq<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_into_py(py, async move {
            client
                .lock()
                .await
                .subscribe_rfq()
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

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PythonLighterPublicWebSocketClient>()?;
    m.add_class::<PythonLighterPrivateWebSocketClient>()?;
    Ok(())
}
