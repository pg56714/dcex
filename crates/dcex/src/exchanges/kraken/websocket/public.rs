use std::time::Duration;

use serde_json::{Value, json};

use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

const PUBLIC_WS_URL: &str = "wss://ws.kraken.com/v2";

pub struct KrakenPublicWebSocket {
    product_table: Option<crate::product_table::SharedProductTable>,
    connection: WebSocketConnection,
    next_request_id: u64,
}

impl KrakenPublicWebSocket {
    fn exchange_symbol(&self, symbol: &str) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            let row = table.resolve_symbol("kraken", symbol, Some("spot"), None)?;
            if row.base_currency.is_empty() || row.quote_currency.is_empty() {
                return Err(DcexError::InvalidInput(
                    "Kraken WS requires base/quote metadata".into(),
                ));
            }
            return Ok(format!("{}/{}", row.base_currency, row.quote_currency));
        }
        normalize_symbol(symbol)
    }

    pub fn set_product_table(
        &mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) {
        self.product_table = Some(table.into());
    }

    pub fn with_product_table(
        mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) -> Self {
        self.set_product_table(table);
        self
    }

    pub fn new(timeout: Duration) -> Result<Self> {
        Self::with_url(PUBLIC_WS_URL.to_string(), timeout)
    }

    pub fn with_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Ok(Self {
            product_table: None,
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            next_request_id: 1,
        })
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    pub async fn connect(&mut self) -> Result<()> {
        self.connection.connect().await
    }

    pub async fn close(&mut self) -> Result<()> {
        self.connection.close().await
    }

    pub async fn ping(&mut self) -> Result<u64> {
        let request_id = self.next_request_id();
        let payload = json!({
            "method": "ping",
            "req_id": request_id,
        });
        self.connection.send_json(&payload).await?;
        Ok(request_id)
    }

    pub async fn subscribe_channel(
        &mut self,
        channel: &str,
        product_symbols: Vec<String>,
    ) -> Result<u64> {
        self.send_subscription("subscribe", channel, product_symbols, None)
            .await
    }

    pub async fn unsubscribe_channel(
        &mut self,
        channel: &str,
        product_symbols: Vec<String>,
    ) -> Result<u64> {
        self.send_subscription("unsubscribe", channel, product_symbols, None)
            .await
    }

    pub async fn subscribe_ticker(&mut self, product_symbol: &str) -> Result<u64> {
        self.subscribe_ticker_with_options(product_symbol, "trades", true)
            .await
    }

    pub async fn subscribe_ticker_with_options(
        &mut self,
        product_symbol: &str,
        event_trigger: &str,
        snapshot: bool,
    ) -> Result<u64> {
        let mut extra = serde_json::Map::new();
        extra.insert(
            "event_trigger".to_string(),
            Value::String(normalize_ticker_trigger(event_trigger)?.to_string()),
        );
        extra.insert("snapshot".to_string(), Value::Bool(snapshot));
        self.send_subscription(
            "subscribe",
            "ticker",
            vec![product_symbol.to_string()],
            Some(extra),
        )
        .await
    }

    pub async fn subscribe_trades(&mut self, product_symbol: &str) -> Result<u64> {
        self.subscribe_trades_with_options(product_symbol, false)
            .await
    }

    pub async fn subscribe_trades_with_options(
        &mut self,
        product_symbol: &str,
        snapshot: bool,
    ) -> Result<u64> {
        let mut extra = serde_json::Map::new();
        extra.insert("snapshot".to_string(), Value::Bool(snapshot));
        self.send_subscription(
            "subscribe",
            "trade",
            vec![product_symbol.to_string()],
            Some(extra),
        )
        .await
    }

    pub async fn subscribe_orderbook(&mut self, product_symbol: &str, depth: u32) -> Result<u64> {
        self.subscribe_orderbook_with_options(product_symbol, depth, true)
            .await
    }

    pub async fn subscribe_orderbook_with_options(
        &mut self,
        product_symbol: &str,
        depth: u32,
        snapshot: bool,
    ) -> Result<u64> {
        let mut extra = serde_json::Map::new();
        extra.insert("depth".to_string(), Value::from(normalize_depth(depth)?));
        extra.insert("snapshot".to_string(), Value::Bool(snapshot));
        self.send_subscription(
            "subscribe",
            "book",
            vec![product_symbol.to_string()],
            Some(extra),
        )
        .await
    }

    pub async fn subscribe_klines(&mut self, product_symbol: &str, interval: u32) -> Result<u64> {
        self.subscribe_klines_with_options(product_symbol, interval, true)
            .await
    }

    pub async fn subscribe_klines_with_options(
        &mut self,
        product_symbol: &str,
        interval: u32,
        snapshot: bool,
    ) -> Result<u64> {
        let mut extra = serde_json::Map::new();
        extra.insert(
            "interval".to_string(),
            Value::from(normalize_interval(interval)?),
        );
        extra.insert("snapshot".to_string(), Value::Bool(snapshot));
        self.send_subscription(
            "subscribe",
            "ohlc",
            vec![product_symbol.to_string()],
            Some(extra),
        )
        .await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }

    async fn send_subscription(
        &mut self,
        method: &str,
        channel: &str,
        product_symbols: Vec<String>,
        extra_params: Option<serde_json::Map<String, Value>>,
    ) -> Result<u64> {
        if product_symbols.is_empty() {
            return Err(DcexError::InvalidInput(
                "at least one Kraken WebSocket symbol is required.".to_string(),
            ));
        }
        let method = normalize_method(method)?;
        let channel = normalize_channel(channel)?;
        let symbols = product_symbols
            .into_iter()
            .map(|symbol| self.exchange_symbol(&symbol))
            .collect::<Result<Vec<_>>>()?;
        let request_id = self.next_request_id();
        let payload = subscription_payload(method, channel, symbols, extra_params, request_id);
        self.connection.send_json(&payload).await?;
        Ok(request_id)
    }

    fn next_request_id(&mut self) -> u64 {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1).max(1);
        id
    }
}

fn subscription_payload(
    method: &str,
    channel: String,
    symbols: Vec<String>,
    extra_params: Option<serde_json::Map<String, Value>>,
    request_id: u64,
) -> Value {
    let mut params = serde_json::Map::new();
    params.insert("channel".to_string(), Value::String(channel));
    params.insert(
        "symbol".to_string(),
        Value::Array(symbols.into_iter().map(Value::String).collect()),
    );
    if let Some(extra_params) = extra_params {
        params.extend(extra_params);
    }
    json!({
        "method": method,
        "params": params,
        "req_id": request_id,
    })
}

fn normalize_method(method: &str) -> Result<&'static str> {
    match method.trim() {
        "subscribe" => Ok("subscribe"),
        "unsubscribe" => Ok("unsubscribe"),
        method => Err(DcexError::InvalidInput(format!(
            "unsupported Kraken WebSocket method: {method}"
        ))),
    }
}

fn normalize_channel(channel: &str) -> Result<String> {
    match channel.trim() {
        channel @ ("ticker" | "trade" | "book" | "ohlc") => Ok(channel.to_string()),
        channel => Err(DcexError::InvalidInput(format!(
            "unsupported Kraken WebSocket channel: {channel}"
        ))),
    }
}

pub(super) fn normalize_symbol(symbol: &str) -> Result<String> {
    let symbol = symbol.trim();
    if symbol.is_empty() {
        return Err(DcexError::InvalidInput(
            "Kraken WebSocket symbol must not be empty.".to_string(),
        ));
    }
    if symbol.contains('/') {
        return validate_symbol(symbol).map(|_| normalize_pair_case(symbol));
    }
    let mut parts = symbol.split('-');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(base), Some(quote), Some(kind), None) => {
            if !kind.eq_ignore_ascii_case("SPOT") {
                return Err(DcexError::InvalidInput(format!(
                    "Kraken Spot WebSocket does not support non-Spot product: {symbol}"
                )));
            }
            let normalized = format!(
                "{}/{}",
                normalize_asset_case(base),
                quote.to_ascii_uppercase()
            );
            validate_symbol(&normalized)?;
            Ok(normalized)
        }
        _ => Err(DcexError::InvalidInput(format!(
            "Kraken WebSocket v2 needs a BASE/QUOTE pair; load the Kraken product table to \
             resolve native symbol {symbol}, or pass a unified product symbol or BASE/QUOTE."
        ))),
    }
}

fn normalize_asset_case(asset: &str) -> String {
    if let Some(base) = asset.strip_suffix('x') {
        format!("{}x", base.to_ascii_uppercase())
    } else {
        asset.to_ascii_uppercase()
    }
}

fn normalize_pair_case(symbol: &str) -> String {
    symbol
        .split('/')
        .map(normalize_asset_case)
        .collect::<Vec<_>>()
        .join("/")
}

fn validate_symbol(symbol: &str) -> Result<()> {
    if !symbol
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '/' | '.'))
    {
        return Err(DcexError::InvalidInput(format!(
            "unsupported Kraken WebSocket symbol: {symbol}"
        )));
    }
    Ok(())
}

fn normalize_depth(depth: u32) -> Result<u32> {
    match depth {
        10 | 25 | 100 | 500 | 1000 => Ok(depth),
        _ => Err(DcexError::InvalidInput(format!(
            "unsupported Kraken orderbook depth: {depth}"
        ))),
    }
}

fn normalize_interval(interval: u32) -> Result<u32> {
    match interval {
        1 | 5 | 15 | 30 | 60 | 240 | 1440 | 10080 | 21600 => Ok(interval),
        _ => Err(DcexError::InvalidInput(format!(
            "unsupported Kraken OHLC interval: {interval}"
        ))),
    }
}

fn normalize_ticker_trigger(event_trigger: &str) -> Result<&'static str> {
    match event_trigger.trim() {
        "bbo" => Ok("bbo"),
        "trades" => Ok("trades"),
        event_trigger => Err(DcexError::InvalidInput(format!(
            "unsupported Kraken ticker event trigger: {event_trigger}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_canonical_symbol_to_ws_pair() {
        assert_eq!(normalize_symbol("BTC-USD-SPOT").expect("symbol"), "BTC/USD");
        assert_eq!(normalize_symbol("eth/usd").expect("symbol"), "ETH/USD");
        assert!(normalize_symbol("bad symbol").is_err());
        assert!(normalize_symbol("BTC-USD-SWAP").is_err());
        let error = normalize_symbol("XBTUSD").expect_err("native symbol without a table");
        assert!(error.to_string().contains("product table"), "{error}");
    }

    #[test]
    fn tokenized_spv_pair_key_is_not_an_alias_and_rest_ws_agree() {
        let tokenized: Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/kraken_tokenized_asset_pairs.json"
        ))
        .expect("fixture");
        let spot = json!({"result": {"XXBTZUSD": {
            "altname": "XBTUSD", "wsname": "XBT/USD", "aclass_base": "currency",
            "base": "XXBT", "quote": "ZUSD", "status": "online"
        }}});
        let rows = crate::product_table::kraken_spot_rows(&spot, &tokenized);
        let xstock: Vec<_> = rows
            .iter()
            .filter(|row| row.base_currency == "AAPLx")
            .collect();
        assert_eq!(xstock.len(), 1);
        assert_eq!(xstock[0].exchange_symbol, "AAPLxUSD");
        assert_eq!(xstock[0].exchange_symbol_alias, "");
        let table = crate::product_table::ProductTable::new(rows);
        let rest = crate::exchanges::kraken::KrakenClient::public(Duration::from_secs(10))
            .expect("client")
            .with_product_table(table.clone());
        let ws = KrakenPublicWebSocket::new(Duration::from_secs(10))
            .expect("ws")
            .with_product_table(table);

        for symbol in ["AAPLx-USD-SPOT", "AAPLxUSD"] {
            assert_eq!(rest.exchange_symbol(symbol, "").expect("rest"), "AAPLxUSD");
            assert_eq!(ws.exchange_symbol(symbol).expect("ws"), "AAPLx/USD");
        }
        assert!(rest.exchange_symbol("AAPLSPVUSD", "").is_err());
        assert!(ws.exchange_symbol("AAPLSPVUSD").is_err());
        assert_eq!(rest.exchange_symbol("XBTUSD", "").expect("alias"), "XBTUSD");
        assert_eq!(ws.exchange_symbol("XBTUSD").expect("alias"), "BTC/USD");
    }

    #[test]
    fn validates_depth_and_interval() {
        assert_eq!(normalize_depth(10).expect("depth"), 10);
        assert!(normalize_depth(50).is_err());
        assert_eq!(normalize_interval(5).expect("interval"), 5);
        assert!(normalize_interval(2).is_err());
        assert_eq!(normalize_ticker_trigger("bbo").expect("trigger"), "bbo");
        assert!(normalize_ticker_trigger("trade").is_err());
    }

    #[test]
    fn subscription_payload_includes_req_id() {
        let payload = subscription_payload(
            "subscribe",
            "trade".to_string(),
            vec!["BTC/USD".to_string()],
            None,
            42,
        );

        assert_eq!(payload["method"], "subscribe");
        assert_eq!(payload["params"]["channel"], "trade");
        assert_eq!(payload["req_id"], 42);
        assert!(payload["params"].get("req_id").is_none());
    }

    #[test]
    fn subscription_payload_includes_channel_options() {
        let mut extra = serde_json::Map::new();
        extra.insert("snapshot".to_string(), Value::Bool(false));
        extra.insert(
            "event_trigger".to_string(),
            Value::String("bbo".to_string()),
        );
        let payload = subscription_payload(
            "subscribe",
            "ticker".to_string(),
            vec!["BTC/USD".to_string()],
            Some(extra),
            7,
        );

        assert_eq!(payload["params"]["snapshot"], false);
        assert_eq!(payload["params"]["event_trigger"], "bbo");
    }
}
