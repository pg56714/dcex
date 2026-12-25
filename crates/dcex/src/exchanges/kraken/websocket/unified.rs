//! Kraken Unified WebSocket for Derivatives (`asset_class: derivatives`).
//!
//! It uses the v2 `method`/`params`/`req_id` format and includes order entry.
//! Market channels take native derivatives symbols such as `PF_XBTUSD`; without a product table
//! `BASE-QUOTE-SWAP` maps to `PF_`. Private channels and order entry carry a token from the Spot
//! REST `GetWebSocketsToken` endpoint, requested with a Kraken API key: Derivatives API keys and
//! the v1 signed challenge are not used. Spot on this socket is planned for Q1 2027, so every
//! market request selects `derivatives`.

use std::time::Duration;

use serde_json::{Map, Value, json};

use super::private::{SPOT_HTTP_BASE_URL, TOKEN_PATH, extract_token, validate_credential};
use crate::exchanges::kraken::{KrakenAuth, KrakenClient};
use crate::http::HttpMethod;
use crate::product_table::SharedProductTable;
use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

pub(super) const PUBLIC_URL: &str = "wss://uws.kraken.com/v2/public";
pub(super) const PRIVATE_URL: &str = "wss://uws.kraken.com/v2/private";
const FUTURES_HTTP_BASE_URL: &str = "https://futures.kraken.com";
const ASSET_CLASS: &str = "derivatives";

/// The connection, request ids and symbol mapping both Unified clients share.
struct Socket {
    connection: WebSocketConnection,
    product_table: Option<SharedProductTable>,
    next_request_id: u64,
}

impl Socket {
    fn new(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            product_table: None,
            next_request_id: 1,
        })
    }

    fn symbol(&self, symbol: &str) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            return Ok(table
                .resolve_symbol_in("kraken", symbol, |row| {
                    matches!(row.product_type.as_str(), "swap" | "futures")
                })?
                .exchange_symbol
                .clone());
        }
        native_symbol(symbol).ok_or_else(|| {
            invalid(&format!(
                "{symbol} is not a derivatives symbol; use a native id such as PF_XBTUSD or \
                 BASE-QUOTE-SWAP, or load the Kraken product table"
            ))
        })
    }

    /// The `channel`, `asset_class` and resolved `symbol` list of a market subscription.
    fn market(&self, channel: &str, symbols: &[String]) -> Result<Map<String, Value>> {
        if symbols.is_empty() {
            return Err(invalid("at least one symbol is required"));
        }
        let symbols = symbols
            .iter()
            .map(|symbol| self.symbol(symbol))
            .collect::<Result<Vec<_>>>()?;
        let mut params = channel_params(channel, true);
        params.insert("symbol".into(), json!(symbols));
        Ok(params)
    }

    /// Send one request and return its `req_id`; read the outcome with `recv`.
    async fn send(&mut self, method: &str, params: Option<Map<String, Value>>) -> Result<u64> {
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1).max(1);
        let mut request = json!({"method": method, "req_id": request_id});
        if let Some(params) = params {
            request["params"] = Value::Object(params);
        }
        self.connection.send_json(&request).await?;
        Ok(request_id)
    }
}

/// Unified WebSocket market data for Derivatives at `wss://uws.kraken.com/v2/public`.
///
/// Each subscribe returns its `req_id`; Kraken acknowledges every symbol separately, so read
/// the acknowledgements and data with `recv`. Once any channel is subscribed, Kraken sends a
/// heartbeat about once a second when nothing else arrives; `ping` is optional. Resubscribe
/// after reconnecting.
pub struct KrakenUnifiedPublicWebSocket {
    socket: Socket,
}

impl KrakenUnifiedPublicWebSocket {
    pub fn new(timeout: Duration) -> Result<Self> {
        Self::with_url(PUBLIC_URL, timeout)
    }

    pub fn with_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Ok(Self {
            socket: Socket::new(url, timeout)?,
        })
    }

    pub fn set_product_table(&mut self, table: impl Into<SharedProductTable>) {
        self.socket.product_table = Some(table.into());
    }

    pub fn with_product_table(mut self, table: impl Into<SharedProductTable>) -> Self {
        self.set_product_table(table);
        self
    }

    pub fn url(&self) -> &str {
        &self.socket.connection.config().url
    }

    pub fn is_connected(&self) -> bool {
        self.socket.connection.is_connected()
    }

    pub async fn connect(&mut self) -> Result<()> {
        self.socket.connection.connect().await
    }

    pub async fn close(&mut self) -> Result<()> {
        self.socket.connection.close().await
    }

    /// Send the application `ping`; Kraken answers with `pong` and the same `req_id`.
    pub async fn ping(&mut self) -> Result<u64> {
        self.socket.send("ping", None).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.socket.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.socket.connection.recv_bytes().await
    }

    /// Level 1 data (best bid/offer and the last trade), updated on trades.
    pub async fn subscribe_ticker(
        &mut self,
        product_symbols: Vec<String>,
        snapshot: bool,
    ) -> Result<u64> {
        let mut params = self.socket.market("ticker", &product_symbols)?;
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_ticker(&mut self, product_symbols: Vec<String>) -> Result<u64> {
        let params = self.socket.market("ticker", &product_symbols)?;
        self.socket.send("unsubscribe", Some(params)).await
    }

    /// The `book` channel: aggregated levels with a CRC32 checksum of the top ten.
    pub async fn subscribe_orderbook(
        &mut self,
        product_symbols: Vec<String>,
        depth: u32,
        snapshot: bool,
    ) -> Result<u64> {
        let mut params = self.socket.market("book", &product_symbols)?;
        params.insert("depth".into(), book_depth(depth)?.into());
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_orderbook(
        &mut self,
        product_symbols: Vec<String>,
        depth: u32,
    ) -> Result<u64> {
        let mut params = self.socket.market("book", &product_symbols)?;
        params.insert("depth".into(), book_depth(depth)?.into());
        self.socket.send("unsubscribe", Some(params)).await
    }

    /// The `trade` channel; Kraken sends no snapshot unless `snapshot` is true.
    pub async fn subscribe_trades(
        &mut self,
        product_symbols: Vec<String>,
        snapshot: bool,
    ) -> Result<u64> {
        let mut params = self.socket.market("trade", &product_symbols)?;
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_trades(&mut self, product_symbols: Vec<String>) -> Result<u64> {
        let params = self.socket.market("trade", &product_symbols)?;
        self.socket.send("unsubscribe", Some(params)).await
    }

    /// The `ohlc` channel. `tick_type` selects `trade`, `mark` or `spot` (index) candles.
    pub async fn subscribe_klines(
        &mut self,
        product_symbols: Vec<String>,
        interval: u32,
        tick_type: &str,
        snapshot: bool,
    ) -> Result<u64> {
        let mut params = self.socket.market("ohlc", &product_symbols)?;
        params.insert("interval".into(), ohlc_interval(interval)?.into());
        params.insert("tick_type".into(), tick(tick_type)?.into());
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_klines(
        &mut self,
        product_symbols: Vec<String>,
        interval: u32,
    ) -> Result<u64> {
        let mut params = self.socket.market("ohlc", &product_symbols)?;
        params.insert("interval".into(), ohlc_interval(interval)?.into());
        self.socket.send("unsubscribe", Some(params)).await
    }

    /// Reference data for every derivatives instrument, the source of valid symbols.
    pub async fn subscribe_instruments(&mut self, snapshot: bool) -> Result<u64> {
        let mut params = channel_params("instrument", true);
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_instruments(&mut self) -> Result<u64> {
        let params = channel_params("instrument", true);
        self.socket.send("unsubscribe", Some(params)).await
    }

    /// Every open options request for quote (read-only, for options market makers).
    pub async fn subscribe_rfqs(&mut self, snapshot: bool) -> Result<u64> {
        let mut params = channel_params("rfqs", true);
        params.insert("snapshot".into(), snapshot.into());
        self.socket.send("subscribe", Some(params)).await
    }

    pub async fn unsubscribe_rfqs(&mut self) -> Result<u64> {
        let params = channel_params("rfqs", true);
        self.socket.send("unsubscribe", Some(params)).await
    }
}

/// Unified WebSocket account channels and order entry for Derivatives at
/// `wss://uws.kraken.com/v2/private`.
///
/// `connect` requests a fresh token from `GetWebSocketsToken` with a Kraken API key that has
/// the "Access WebSocket API" permission, then opens the socket; every request carries the
/// token. Requests return their `req_id`: a successful send does not mean Kraken accepted an
/// order, so read the response and the `executions` stream with `recv`.
pub struct KrakenUnifiedPrivateWebSocket {
    socket: Socket,
    client: KrakenClient,
    token: Option<String>,
}

impl KrakenUnifiedPrivateWebSocket {
    pub fn new(api_key: String, api_secret: String, timeout: Duration) -> Result<Self> {
        Self::with_urls(
            api_key,
            api_secret,
            timeout,
            SPOT_HTTP_BASE_URL,
            PRIVATE_URL,
        )
    }

    /// A connection for the token-authenticated `level3` channel, which Kraken documents on
    /// the public endpoint `wss://uws.kraken.com/v2/public`.
    pub fn new_level3(api_key: String, api_secret: String, timeout: Duration) -> Result<Self> {
        Self::with_urls(api_key, api_secret, timeout, SPOT_HTTP_BASE_URL, PUBLIC_URL)
    }

    pub fn with_urls(
        api_key: String,
        api_secret: String,
        timeout: Duration,
        spot_http_base_url: impl Into<String>,
        ws_base_url: impl Into<String>,
    ) -> Result<Self> {
        validate_credential("Kraken API key", &api_key)?;
        validate_credential("Kraken API secret", &api_secret)?;
        let client = KrakenClient::with_base_urls(
            Some(api_key),
            Some(api_secret),
            None,
            None,
            timeout,
            spot_http_base_url.into(),
            FUTURES_HTTP_BASE_URL.to_string(),
        )?;
        Ok(Self {
            socket: Socket::new(ws_base_url, timeout)?,
            client,
            token: None,
        })
    }

    pub fn set_product_table(&mut self, table: impl Into<SharedProductTable>) {
        self.socket.product_table = Some(table.into());
    }

    pub fn with_product_table(mut self, table: impl Into<SharedProductTable>) -> Self {
        self.set_product_table(table);
        self
    }

    pub fn url(&self) -> &str {
        &self.socket.connection.config().url
    }

    pub fn is_connected(&self) -> bool {
        self.socket.connection.is_connected()
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Fetch a fresh token, then open the socket; returns the token.
    pub async fn connect(&mut self) -> Result<String> {
        let token = self.fetch_token().await?;
        self.socket.connection.connect().await?;
        Ok(token)
    }

    pub async fn fetch_token(&mut self) -> Result<String> {
        let response = self
            .client
            .request(
                HttpMethod::Post,
                KrakenAuth::Spot,
                TOKEN_PATH,
                Vec::new(),
                None,
                true,
            )
            .await?;
        let token = extract_token(&response.data)?;
        self.token = Some(token.clone());
        Ok(token)
    }

    pub async fn close(&mut self) -> Result<()> {
        self.socket.connection.close().await
    }

    /// Send the application `ping`; Kraken answers with `pong` and the same `req_id`.
    pub async fn ping(&mut self) -> Result<u64> {
        self.socket.send("ping", None).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.socket.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.socket.connection.recv_bytes().await
    }

    /// Order acknowledgements, fills and amends: the order-state stream that replaces the
    /// v1 `open_orders` and `fills` feeds. `order_status` and `ratecounter` are sent only when
    /// set: Kraken documents both but refuses the subscription when derivatives send either.
    pub async fn subscribe_executions(
        &mut self,
        snap_orders: bool,
        snap_trades: bool,
        order_status: Option<bool>,
        ratecounter: Option<bool>,
    ) -> Result<u64> {
        let mut params = channel_params("executions", true);
        params.insert("snap_orders".into(), snap_orders.into());
        params.insert("snap_trades".into(), snap_trades.into());
        for (key, value) in [("order_status", order_status), ("ratecounter", ratecounter)] {
            if let Some(value) = value {
                params.insert(key.into(), value.into());
            }
        }
        self.account("subscribe", params).await
    }

    pub async fn unsubscribe_executions(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("executions", true))
            .await
    }

    /// Asset balances and ledger transactions across every asset class; Kraken rejects
    /// `asset_class` here, so none is sent.
    pub async fn subscribe_balances(&mut self, snapshot: bool) -> Result<u64> {
        let mut params = channel_params("balances", false);
        params.insert("snapshot".into(), snapshot.into());
        self.account("subscribe", params).await
    }

    pub async fn unsubscribe_balances(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("balances", false))
            .await
    }

    /// Each account ledger entry as it is written, with derivatives position and realized
    /// profit detail. No snapshot; recover gaps in `sequence` with the REST Ledgers endpoint.
    pub async fn subscribe_ledgers(&mut self) -> Result<u64> {
        self.account("subscribe", channel_params("ledgers", false))
            .await
    }

    pub async fn unsubscribe_ledgers(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("ledgers", false))
            .await
    }

    /// Margin state of the multi-collateral and single-collateral derivatives wallets.
    pub async fn subscribe_margin(&mut self) -> Result<u64> {
        self.account("subscribe", channel_params("margin", true))
            .await
    }

    pub async fn unsubscribe_margin(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("margin", true))
            .await
    }

    /// Open futures and options positions. `with_margin` streams full margin and risk
    /// figures in every message and cannot be combined with `snapshot`; leave `snapshot` as
    /// `None` for Kraken's default (a snapshot first).
    pub async fn subscribe_positions(
        &mut self,
        snapshot: Option<bool>,
        with_margin: bool,
    ) -> Result<u64> {
        let mut params = channel_params("positions", true);
        match (snapshot, with_margin) {
            (Some(_), true) => {
                return Err(invalid(
                    "positions with_margin cannot be combined with snapshot",
                ));
            }
            (Some(snapshot), false) => {
                params.insert("snapshot".into(), snapshot.into());
            }
            (None, true) => {
                params.insert("with_margin".into(), true.into());
            }
            (None, false) => {}
        }
        self.account("subscribe", params).await
    }

    pub async fn unsubscribe_positions(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("positions", true))
            .await
    }

    /// Account preferences, including whether the account may trade futures. A subscribe
    /// made before Kraken has them fails with an error to retry after a short delay.
    pub async fn subscribe_preferences(&mut self) -> Result<u64> {
        self.account("subscribe", channel_params("preferences", false))
            .await
    }

    pub async fn unsubscribe_preferences(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("preferences", false))
            .await
    }

    /// Your options requests for quote with their best quotes, and the offers you placed.
    pub async fn subscribe_quotes(&mut self, snapshot: bool) -> Result<u64> {
        let mut params = channel_params("quotes", true);
        params.insert("snapshot".into(), snapshot.into());
        self.account("subscribe", params).await
    }

    pub async fn unsubscribe_quotes(&mut self) -> Result<u64> {
        self.account("unsubscribe", channel_params("quotes", true))
            .await
    }

    /// Individual orders in the book at depth 10, 100 or 1000, for 1..=200 distinct symbols
    /// per connection. Kraken documents `level3` on the public endpoint; see
    /// [`Self::new_level3`].
    pub async fn subscribe_level3(
        &mut self,
        product_symbols: Vec<String>,
        depth: u32,
        snapshot: bool,
    ) -> Result<u64> {
        let mut params = self.level3(&product_symbols, depth)?;
        params.insert("snapshot".into(), snapshot.into());
        self.account("subscribe", params).await
    }

    pub async fn unsubscribe_level3(
        &mut self,
        product_symbols: Vec<String>,
        depth: u32,
    ) -> Result<u64> {
        let params = self.level3(&product_symbols, depth)?;
        self.account("unsubscribe", params).await
    }

    /// Send a derivatives order-entry request by its wire method: `add_order`,
    /// `amend_order`, `cancel_order`, `cancel_all`, `cancel_all_orders_after`, `batch_add`,
    /// `batch_cancel` or `set_preference`. Fields Kraken marks unavailable for derivatives
    /// are rejected before sending; `asset_class` and `token` are added here. Numbers must
    /// be JSON numbers.
    pub async fn trade_request(&mut self, method: &str, params: Value) -> Result<u64> {
        super::unified_trading::validate(method, &params)?;
        let Value::Object(mut params) = params else {
            return Err(invalid("params must be a JSON object"));
        };
        self.resolve_order_symbols(method, &mut params)?;
        let token = self.current_token()?;
        params.insert("asset_class".into(), ASSET_CLASS.into());
        params.insert("token".into(), token.into());
        self.socket.send(method, Some(params)).await
    }

    pub async fn add_order(&mut self, params: Value) -> Result<u64> {
        self.trade_request("add_order", params).await
    }

    pub async fn amend_order(&mut self, params: Value) -> Result<u64> {
        self.trade_request("amend_order", params).await
    }

    pub async fn cancel_order(&mut self, params: Value) -> Result<u64> {
        self.trade_request("cancel_order", params).await
    }

    pub async fn batch_add(&mut self, params: Value) -> Result<u64> {
        self.trade_request("batch_add", params).await
    }

    pub async fn batch_cancel(&mut self, params: Value) -> Result<u64> {
        self.trade_request("batch_cancel", params).await
    }

    /// Cancel every open derivatives order.
    pub async fn cancel_all(&mut self) -> Result<u64> {
        self.trade_request("cancel_all", json!({})).await
    }

    /// Dead man's switch (`cancel_all_orders_after`): Kraken cancels every derivatives order
    /// once `timeout` seconds (0..=86400) pass without a refresh; 0 disables it.
    pub async fn cancel_after(&mut self, timeout: u64) -> Result<u64> {
        self.trade_request("cancel_all_orders_after", json!({"timeout": timeout}))
            .await
    }

    /// Fix the leverage of one derivatives market, or restore cross margin with `None`.
    pub async fn set_leverage_preference(
        &mut self,
        product_symbol: &str,
        max_leverage: Option<f64>,
    ) -> Result<u64> {
        let params = json!({
            "leverage_mode": {"symbol": product_symbol, "max_leverage": max_leverage},
        });
        self.trade_request("set_preference", params).await
    }

    fn current_token(&self) -> Result<String> {
        self.token
            .clone()
            .ok_or_else(|| invalid("token is missing; connect or fetch_token first"))
    }

    async fn account(&mut self, method: &str, mut params: Map<String, Value>) -> Result<u64> {
        params.insert("token".into(), self.current_token()?.into());
        self.socket.send(method, Some(params)).await
    }

    fn level3(&self, product_symbols: &[String], depth: u32) -> Result<Map<String, Value>> {
        if ![10, 100, 1000].contains(&depth) || !(1..=200).contains(&product_symbols.len()) {
            return Err(invalid(
                "level3 takes 1 to 200 symbols and depth 10, 100 or 1000",
            ));
        }
        let symbols = product_symbols
            .iter()
            .map(|symbol| self.socket.symbol(symbol))
            .collect::<Result<Vec<_>>>()?;
        let distinct = symbols.iter().collect::<std::collections::BTreeSet<_>>();
        if distinct.len() != symbols.len() {
            return Err(invalid("level3 symbols must be distinct"));
        }
        let mut params = channel_params("level3", true);
        params.insert("symbol".into(), json!(symbols));
        params.insert("depth".into(), depth.into());
        Ok(params)
    }

    /// Map the order symbols to native ids, as subscriptions do.
    fn resolve_order_symbols(&self, method: &str, params: &mut Map<String, Value>) -> Result<()> {
        let target = match method {
            "add_order" | "amend_order" | "batch_add" => params.get_mut("symbol"),
            "set_preference" => params
                .get_mut("leverage_mode")
                .and_then(|mode| mode.get_mut("symbol")),
            _ => None,
        };
        if let Some(symbol) = target {
            let native = self.socket.symbol(symbol.as_str().unwrap_or_default())?;
            *symbol = native.into();
        }
        Ok(())
    }
}

/// A request's `channel`, and `asset_class` where the channel takes one.
fn channel_params(channel: &str, asset_class: bool) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("channel".into(), channel.into());
    if asset_class {
        params.insert("asset_class".into(), ASSET_CLASS.into());
    }
    params
}

/// A native derivatives id (`PF_`, `PI_`, `FI_` or `FF_`), or `BASE-QUOTE-SWAP` as its `PF_`
/// perpetual (BTC is XBT). Options (`OF_`) are not in the Kraken product table and are not
/// accepted.
pub(super) fn native_symbol(product: &str) -> Option<String> {
    let parts = product.split('-').collect::<Vec<_>>();
    let value = if parts.len() == 3 && parts[2] == "SWAP" {
        format!(
            "PF_{}{}",
            if parts[0] == "BTC" { "XBT" } else { parts[0] },
            parts[1]
        )
    } else {
        product.to_string()
    };
    let native = ["PF_", "PI_", "FI_", "FF_"]
        .iter()
        .any(|prefix| value.starts_with(prefix))
        && value
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_');
    native.then_some(value)
}

fn book_depth(depth: u32) -> Result<u32> {
    if [10, 25, 100, 500, 1000].contains(&depth) {
        Ok(depth)
    } else {
        Err(invalid("book depth must be 10, 25, 100, 500 or 1000"))
    }
}

fn ohlc_interval(interval: u32) -> Result<u32> {
    if [1, 5, 15, 30, 60, 240, 1440, 10080, 21600].contains(&interval) {
        Ok(interval)
    } else {
        Err(invalid(
            "ohlc interval must be 1, 5, 15, 30, 60, 240, 1440, 10080 or 21600 minutes",
        ))
    }
}

fn tick(tick_type: &str) -> Result<&str> {
    if ["trade", "mark", "spot"].contains(&tick_type) {
        Ok(tick_type)
    } else {
        Err(invalid("ohlc tick_type must be trade, mark or spot"))
    }
}

pub(super) fn invalid(message: &str) -> DcexError {
    DcexError::InvalidInput(format!("Kraken Unified WebSocket: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_symbols_and_swap_products_map_to_derivatives_ids() {
        assert_eq!(native_symbol("BTC-USD-SWAP").unwrap(), "PF_XBTUSD");
        assert_eq!(native_symbol("ETH-USD-SWAP").unwrap(), "PF_ETHUSD");
        for native in [
            "PF_XBTUSD",
            "PI_XBTUSD",
            "FI_XRPUSD_260626",
            "FF_ETHUSD_260925",
        ] {
            assert_eq!(native_symbol(native).unwrap(), native);
        }
        for rejected in [
            "BTC/USD",
            "BTC-USD-SPOT",
            "pf_xbtusd",
            "OF_XBTUSD_260925_106000_C",
            "PF_XBT-USD",
            "",
        ] {
            assert!(native_symbol(rejected).is_none(), "{rejected}");
        }
    }

    #[test]
    fn options_are_checked_against_the_documented_values() {
        assert!(book_depth(25).is_ok() && book_depth(50).is_err());
        assert!(ohlc_interval(21600).is_ok() && ohlc_interval(2).is_err());
        assert!(tick("mark").is_ok() && tick("index").is_err());
    }
}
