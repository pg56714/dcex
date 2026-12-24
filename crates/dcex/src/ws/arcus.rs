//! Arcus WebSocket subscriptions and trading RPC. Account streams are publicly
//! readable by address; API keys authorize writes, not subscriptions.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

pub struct ArcusWebSocket {
    product_table: Option<crate::product_table::SharedProductTable>,
    connection: WebSocketConnection,
}

/// Channels scoped to an address, which take `accountIndex` (subaccount 0-9, default 0).
const ACCOUNT_CHANNELS: &[&str] = &[
    "account",
    "positions",
    "spotPositions",
    "orders",
    "userFills",
    "spotFills",
    "funding",
    "accountTransferUpdates",
    "accountAttributeUpdates",
    "settleLoanResults",
];

/// Optional fields of an Arcus subscription. `account_index`, `market`, `sig_figs` and
/// `round_step` are part of the subscription's identity, so an unsubscribe repeats them;
/// `snapshot`, `n_levels`, `n_recent_closed`, `n_fills` and `throttle_ms` apply to
/// subscribing only.
#[derive(Clone, Debug, Default)]
pub struct ArcusSubscription {
    pub account_index: Option<u8>,
    pub market: Option<String>,
    pub snapshot: Option<bool>,
    pub n_recent_closed: Option<u32>,
    pub n_fills: Option<u32>,
    /// Price levels per side on `l2Orderbook` / `l2OrderbookUpdates`, 1-100.
    pub n_levels: Option<u32>,
    /// `l2Orderbook` aggregation to 2-5 significant figures.
    pub sig_figs: Option<u32>,
    /// `l2Orderbook` finest bucket, 1, 2 or 5; applies only with `sig_figs` 5.
    pub round_step: Option<u32>,
    /// `bbo` / `oraclePrices` cadence: 100, 250, 500, 1000 or 2000 ms.
    pub throttle_ms: Option<u32>,
}

impl ArcusWebSocket {
    pub fn set_product_table(
        &mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) {
        self.product_table = Some(table.into());
    }

    pub fn new(testnet: bool, timeout: Duration) -> Result<Self> {
        Self::with_url(Self::default_url(testnet).to_string(), timeout)
    }

    pub fn default_url(testnet: bool) -> &'static str {
        if testnet {
            "wss://api.testnet.arcus.xyz/v1/ws"
        } else {
            "wss://api.arcus.xyz/v1/ws"
        }
    }

    /// Connect in session mode (`?session=1`), which Arcus recommends for trading.
    ///
    /// The `connected` greeting then carries a `session_id`; sign every trading frame with it
    /// through `ArcusClient::sign_websocket_session_request`. Each connection has its own.
    pub fn with_session(url: String, timeout: Duration) -> Result<Self> {
        let mut url = url::Url::parse(&url)
            .map_err(|_| DcexError::InvalidInput("invalid Arcus WebSocket URL".into()))?;
        url.query_pairs_mut().append_pair("session", "1");
        Self::with_url(url.into(), timeout)
    }

    pub fn with_url(url: String, timeout: Duration) -> Result<Self> {
        Ok(Self {
            product_table: None,
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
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

    pub async fn ping(&mut self) -> Result<()> {
        self.connection.send_ping(Vec::new()).await
    }

    /// Sends a read-only RPC. Responses are correlated by the caller's numeric id.
    pub async fn get_request(&mut self, id: u64, method: &str, payload: Value) -> Result<()> {
        if ![
            "l2orderbook",
            "bbo",
            "mids",
            "account",
            "fills",
            "interest",
            "orders",
            "markets",
            "spotAssets",
            "prices",
            "positions",
            "spotPositions",
            "spotFills",
            "leverages",
            "ratelimit",
        ]
        .contains(&method)
            || !payload.is_object()
        {
            return Err(DcexError::InvalidInput(
                "Arcus invalid read-only RPC method or payload".into(),
            ));
        }
        self.connection
            .send_json(&json!({"type":"get","id":id,"request":{"type":method,"payload":payload}}))
            .await
    }

    /// Sends a frame produced by `ArcusClient::sign_websocket_request` unchanged.
    /// Read the 202 acknowledgement and order/fill updates separately; do not retry blindly.
    pub async fn post_request(&mut self, frame: Value) -> Result<()> {
        validate_signed_frame(&frame)?;
        self.connection.send_json(&frame).await
    }

    pub async fn subscribe(&mut self, channel: &str, id: Option<&str>) -> Result<()> {
        self.subscribe_with(channel, id, &ArcusSubscription::default())
            .await
    }

    pub async fn unsubscribe(&mut self, channel: &str, id: Option<&str>) -> Result<()> {
        self.unsubscribe_with(channel, id, &ArcusSubscription::default())
            .await
    }

    /// Subscribe with optional fields: `account_index` on account channels, `snapshot` on
    /// any channel (Arcus ignores it where there is no initial snapshot), `market` on
    /// positions, orders and userFills, `n_recent_closed` on orders, `n_fills` on userFills,
    /// `n_levels` on the order-book channels, `sig_figs` / `round_step` on l2Orderbook and
    /// `throttle_ms` on bbo and oraclePrices.
    pub async fn subscribe_with(
        &mut self,
        channel: &str,
        id: Option<&str>,
        options: &ArcusSubscription,
    ) -> Result<()> {
        self.send_subscription("subscribe", channel, id, options)
            .await
    }

    /// Unsubscribe; repeat the `account_index`, `market`, `sig_figs` and `round_step` the
    /// subscription used, or Arcus drops only the subaccount-0 (or unfiltered) subscription.
    pub async fn unsubscribe_with(
        &mut self,
        channel: &str,
        id: Option<&str>,
        options: &ArcusSubscription,
    ) -> Result<()> {
        self.send_subscription("unsubscribe", channel, id, options)
            .await
    }

    async fn send_subscription(
        &mut self,
        action: &str,
        channel: &str,
        id: Option<&str>,
        options: &ArcusSubscription,
    ) -> Result<()> {
        let required_id = match channel {
            "l2Orderbook"
            | "l2OrderbookUpdates"
            | "trades"
            | "bbo"
            | "predictedFunding"
            | "candles"
            | "account"
            | "positions"
            | "spotPositions"
            | "orders"
            | "userFills"
            | "spotFills"
            | "funding"
            | "accountAttributeUpdates"
            | "settleLoanResults"
            | "accountTransferUpdates" => true,
            "markets"
            | "oraclePrices"
            | "exchangeAttributeUpdates"
            | "marketAttributes"
            | "marketUpdates"
            | "lendingRates" => false,
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unknown Arcus WS channel: {channel}"
                )));
            }
        };
        if required_id && id.is_none_or(str::is_empty) {
            return Err(DcexError::InvalidInput(format!(
                "Arcus {channel} subscription requires an id"
            )));
        }
        if !required_id && id.is_some() && channel != "oraclePrices" {
            return Err(DcexError::InvalidInput(format!(
                "Arcus {channel} does not use an id"
            )));
        }
        let resolved = match channel {
            "l2Orderbook" | "l2OrderbookUpdates" | "bbo" | "trades" | "predictedFunding"
            | "oraclePrices" => id.map(|symbol| self.market_symbol(symbol)).transpose()?,
            // `<market>/<timeframe>`: only the market part is a product symbol.
            "candles" => id
                .map(|id| match id.rsplit_once('/') {
                    Some((market, timeframe)) => {
                        Ok(format!("{}/{timeframe}", self.market_symbol(market)?))
                    }
                    None => Err(DcexError::InvalidInput(
                        "Arcus candles id is <market>/<timeframe>".into(),
                    )),
                })
                .transpose()?,
            _ => id.map(str::to_string),
        };
        let id = resolved.as_deref();
        let mut payload = json!({"type": action, "channel": channel});
        if let Some(id) = id {
            payload["id"] = Value::String(id.to_string());
        }
        self.add_options(action, channel, options, &mut payload)?;
        self.connection.send_json(&payload).await
    }

    /// A market display name, resolved through the product table when one is loaded.
    fn market_symbol(&self, symbol: &str) -> Result<String> {
        match crate::product_table::current(&self.product_table) {
            Some(table) => table
                .resolve_symbol("arcus", symbol, Some("swap"), None)
                .map(|row| row.exchange_symbol.clone()),
            None => Ok(symbol.to_string()),
        }
    }

    /// The optional fields the channel's page documents; anything else fails before sending.
    fn add_options(
        &self,
        action: &str,
        channel: &str,
        options: &ArcusSubscription,
        payload: &mut Value,
    ) -> Result<()> {
        let unsupported = |field: &str| {
            DcexError::InvalidInput(format!("Arcus {action} {channel} does not take {field}"))
        };
        let account = ACCOUNT_CHANNELS.contains(&channel);
        let subscribing = action == "subscribe";
        if let Some(index) = options.account_index {
            if !account {
                return Err(unsupported("accountIndex"));
            }
            if index > 9 {
                return Err(DcexError::InvalidInput(
                    "Arcus accountIndex must be a subaccount from 0 to 9".into(),
                ));
            }
            payload["accountIndex"] = index.into();
        }
        if let Some(market) = &options.market {
            if !matches!(channel, "positions" | "orders" | "userFills") {
                return Err(unsupported("market"));
            }
            // A ticker or a numeric market ID; only a ticker is a product symbol.
            payload["market"] = if !market.is_empty() && market.bytes().all(|b| b.is_ascii_digit())
            {
                market.clone()
            } else {
                self.market_symbol(market)?
            }
            .into();
        }
        if let Some(snapshot) = options.snapshot {
            // Arcus ignores it on channels without an initial snapshot.
            if !subscribing {
                return Err(unsupported("snapshot"));
            }
            payload["snapshot"] = snapshot.into();
        }
        if let Some(levels) = options.n_levels {
            if !subscribing || !matches!(channel, "l2Orderbook" | "l2OrderbookUpdates") {
                return Err(unsupported("nLevels"));
            }
            if !(1..=100).contains(&levels) {
                return Err(DcexError::InvalidInput(
                    "Arcus nLevels must be 1 to 100".into(),
                ));
            }
            payload["nLevels"] = levels.into();
        }
        if let Some(figures) = options.sig_figs {
            if channel != "l2Orderbook" {
                return Err(unsupported("sigFigs"));
            }
            if !(2..=5).contains(&figures) {
                return Err(DcexError::InvalidInput(
                    "Arcus sigFigs must be 2 to 5".into(),
                ));
            }
            payload["sigFigs"] = figures.into();
        }
        if let Some(step) = options.round_step {
            if channel != "l2Orderbook" {
                return Err(unsupported("roundStep"));
            }
            if ![1, 2, 5].contains(&step) || options.sig_figs != Some(5) {
                return Err(DcexError::InvalidInput(
                    "Arcus roundStep is 1, 2 or 5 and applies only with sigFigs 5".into(),
                ));
            }
            payload["roundStep"] = step.into();
        }
        if let Some(window) = options.throttle_ms {
            if !subscribing || !matches!(channel, "bbo" | "oraclePrices") {
                return Err(unsupported("throttleMs"));
            }
            if ![100, 250, 500, 1000, 2000].contains(&window) {
                return Err(DcexError::InvalidInput(
                    "Arcus throttleMs must be 100, 250, 500, 1000 or 2000".into(),
                ));
            }
            payload["throttleMs"] = window.into();
        }
        if let Some(count) = options.n_recent_closed {
            if !subscribing || channel != "orders" || count == 0 {
                return Err(unsupported("nRecentClosed"));
            }
            payload["nRecentClosed"] = count.into();
        }
        if let Some(count) = options.n_fills {
            if !subscribing || channel != "userFills" {
                return Err(unsupported("nFills"));
            }
            if !(1..=500).contains(&count) {
                return Err(DcexError::InvalidInput(
                    "Arcus userFills nFills must be 1 to 500".into(),
                ));
            }
            payload["nFills"] = count.into();
        }
        Ok(())
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }
}

/// Streams the indicative options book, one underlying and expiry per subscription.
///
/// Mainnet only and unauthenticated. Arcus closes a connection that sends nothing for
/// 60 seconds, so call `ping` about every 30; one connection holds at most 8 subscriptions.
pub struct ArcusOptionsWebSocket {
    connection: WebSocketConnection,
}

impl ArcusOptionsWebSocket {
    pub fn new(timeout: Duration) -> Result<Self> {
        Self::with_url(
            "wss://router.options.arcus.xyz/v1/options/ws".into(),
            timeout,
        )
    }

    pub fn with_url(url: String, timeout: Duration) -> Result<Self> {
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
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

    /// Send the `{"op":"ping"}` keep-alive; Arcus answers `{"type":"pong"}`.
    pub async fn ping(&mut self) -> Result<()> {
        self.connection.send_json(&json!({"op": "ping"})).await
    }

    /// Subscribe to an underlying such as NVDA and an expiry in Unix seconds. A `snapshot`
    /// comes first, then `update` messages whose `seq` rises by one; resubscribe on a gap.
    pub async fn subscribe_book(&mut self, underlying: &str, expiry: u64) -> Result<()> {
        self.send_book("subscribe", underlying, expiry).await
    }

    pub async fn unsubscribe_book(&mut self, underlying: &str, expiry: u64) -> Result<()> {
        self.send_book("unsubscribe", underlying, expiry).await
    }

    async fn send_book(&mut self, op: &str, underlying: &str, expiry: u64) -> Result<()> {
        if underlying.is_empty() || underlying.len() > 32 {
            return Err(DcexError::InvalidInput(
                "Arcus option underlying must be 1 to 32 characters".into(),
            ));
        }
        if !(1..100_000_000_000).contains(&expiry) {
            return Err(DcexError::InvalidInput(
                "Arcus option expiry must be Unix seconds".into(),
            ));
        }
        self.connection
            .send_json(
                &json!({"op": op, "channel": "book", "underlying": underlying, "expiry": expiry}),
            )
            .await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }
}

fn validate_signed_frame(frame: &Value) -> Result<()> {
    let invalid =
        || DcexError::InvalidInput("Arcus requires a complete signed trading RPC frame".into());
    let object = frame.as_object().ok_or_else(invalid)?;
    if object.len() != 3 || frame["type"] != "post" || frame["id"].as_u64().is_none() {
        return Err(invalid());
    }
    let request = frame["request"].as_object().ok_or_else(invalid)?;
    if request
        .keys()
        .any(|k| !["type", "payload", "apiKey", "timestamp", "signature"].contains(&k.as_str()))
    {
        return Err(invalid());
    }
    if !request
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|m| {
            [
                "placeOrder",
                "cancelOrder",
                "cancelAllOrders",
                "scheduleCancel",
                "modifyOrder",
                "batchPlaceOrders",
                "batchCancelOrders",
                "batchModifyOrders",
                "setLeverage",
                "adjustIsolatedMargin",
            ]
            .contains(&m)
        })
    {
        return Err(invalid());
    }
    let payload = request
        .get("payload")
        .and_then(Value::as_object)
        .ok_or_else(invalid)?;
    let address = payload
        .get("address")
        .and_then(Value::as_str)
        .ok_or_else(invalid)?;
    if address.len() != 42
        || !address.starts_with("0x")
        || !address[2..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(invalid());
    }
    for (field, size) in [("apiKey", 64), ("signature", 128)] {
        if !request
            .get(field)
            .and_then(Value::as_str)
            .is_some_and(|s| s.len() == size && s.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(invalid());
        }
    }
    let timestamp = request
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(invalid)?;
    if payload
        .get("timestamp")
        .is_some_and(|t| t.as_u64() != Some(timestamp))
    {
        return Err(DcexError::InvalidInput(
            "Arcus payload timestamp differs from signed envelope".into(),
        ));
    }
    if payload
        .get("clientTime")
        .is_some_and(|t| t.as_str().and_then(|s| s.parse::<u64>().ok()) != Some(timestamp))
    {
        return Err(DcexError::InvalidInput(
            "Arcus clientTime differs from signed envelope".into(),
        ));
    }
    for key in ["orders", "cancels", "modifies"] {
        if let Some(items) = payload.get(key) {
            let items = items
                .as_array()
                .filter(|items| !items.is_empty())
                .ok_or_else(invalid)?;
            for item in items {
                if item.get("timestamp").and_then(Value::as_u64).or_else(|| {
                    item.get("clientTime")
                        .and_then(Value::as_str)
                        .and_then(|v| v.parse::<u64>().ok())
                }) != Some(timestamp)
                    || !item["signature"]
                        .as_str()
                        .is_some_and(|s| s.len() == 128 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    return Err(invalid());
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn options_book_messages_match_the_documented_frames() {
        let mut peer = crate::ws::test_peer::TestPeer::start().await;
        let mut client =
            ArcusOptionsWebSocket::with_url(peer.url.clone(), Duration::from_secs(5)).unwrap();
        client.connect().await.unwrap();
        assert!(client.is_connected());
        client.subscribe_book("BTC", 1_797_494_400).await.unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"op": "subscribe", "channel": "book", "underlying": "BTC",
                   "expiry": 1_797_494_400})
        );
        client.unsubscribe_book("BTC", 1_797_494_400).await.unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"op": "unsubscribe", "channel": "book", "underlying": "BTC",
                   "expiry": 1_797_494_400})
        );
        client.ping().await.unwrap();
        assert_eq!(peer.next_json().await, json!({"op": "ping"}));
        for (underlying, expiry) in [("", 1), ("BTC", 0), ("BTC", 1_797_494_400_000)] {
            assert!(client.subscribe_book(underlying, expiry).await.is_err());
        }
    }

    #[test]
    fn session_mode_extends_the_url_query() {
        let with = |url: &str| {
            ArcusWebSocket::with_session(url.into(), Duration::from_secs(1))
                .map(|client| client.connection.config().url.clone())
        };
        assert_eq!(
            with(ArcusWebSocket::default_url(false)).unwrap(),
            "wss://api.arcus.xyz/v1/ws?session=1"
        );
        assert_eq!(
            with("wss://api.arcus.xyz/v1/ws?compression=1").unwrap(),
            "wss://api.arcus.xyz/v1/ws?compression=1&session=1"
        );
        assert!(with("not a url").is_err());
    }

    #[tokio::test]
    async fn invalid_subscription_is_rejected_without_network() {
        let mut client = ArcusWebSocket::new(false, Duration::from_secs(1)).unwrap();
        assert!(client.subscribe("orders", None).await.is_err());
        assert!(client.subscribe("unknown", Some("BTC-USD")).await.is_err());
        let rejected = [
            (
                "subscribe",
                "orders",
                ArcusSubscription {
                    account_index: Some(10),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "l2Orderbook",
                ArcusSubscription {
                    account_index: Some(1),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "account",
                ArcusSubscription {
                    market: Some("BTC-USD".into()),
                    ..Default::default()
                },
            ),
            (
                "unsubscribe",
                "orders",
                ArcusSubscription {
                    snapshot: Some(false),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "userFills",
                ArcusSubscription {
                    n_fills: Some(501),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "positions",
                ArcusSubscription {
                    n_fills: Some(10),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "orders",
                ArcusSubscription {
                    n_recent_closed: Some(0),
                    ..Default::default()
                },
            ),
        ];
        let book = |options: ArcusSubscription| ("subscribe", "l2Orderbook", options);
        let rejected = rejected.into_iter().chain([
            book(ArcusSubscription {
                n_levels: Some(0),
                ..Default::default()
            }),
            book(ArcusSubscription {
                n_levels: Some(101),
                ..Default::default()
            }),
            book(ArcusSubscription {
                sig_figs: Some(6),
                ..Default::default()
            }),
            // roundStep refines only the five-significant-figure view.
            book(ArcusSubscription {
                sig_figs: Some(4),
                round_step: Some(2),
                ..Default::default()
            }),
            book(ArcusSubscription {
                sig_figs: Some(5),
                round_step: Some(3),
                ..Default::default()
            }),
            book(ArcusSubscription {
                throttle_ms: Some(250),
                ..Default::default()
            }),
            (
                "subscribe",
                "bbo",
                ArcusSubscription {
                    throttle_ms: Some(300),
                    ..Default::default()
                },
            ),
            (
                "unsubscribe",
                "bbo",
                ArcusSubscription {
                    throttle_ms: Some(250),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "bbo",
                ArcusSubscription {
                    n_levels: Some(5),
                    ..Default::default()
                },
            ),
            (
                "subscribe",
                "l2OrderbookUpdates",
                ArcusSubscription {
                    sig_figs: Some(3),
                    ..Default::default()
                },
            ),
        ]);
        for (action, channel, options) in rejected {
            let result = if action == "subscribe" {
                client
                    .subscribe_with(channel, Some("0xabc"), &options)
                    .await
            } else {
                client
                    .unsubscribe_with(channel, Some("0xabc"), &options)
                    .await
            };
            assert!(result.is_err(), "{action} {channel} {options:?}");
        }
        assert!(client.subscribe("candles", Some("BTC-USD")).await.is_err());
        assert!(
            client
                .subscribe("marketUpdates", Some("BTC-USD"))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn market_subscriptions_carry_book_views_and_throttle() {
        let mut peer = crate::ws::test_peer::TestPeer::start().await;
        let mut client =
            ArcusWebSocket::with_url(peer.url.clone(), Duration::from_secs(5)).unwrap();
        client.connect().await.unwrap();
        let view = ArcusSubscription {
            snapshot: Some(false),
            n_levels: Some(50),
            sig_figs: Some(5),
            round_step: Some(2),
            ..Default::default()
        };
        client
            .subscribe_with("l2Orderbook", Some("BTC-USD"), &view)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "l2Orderbook", "id": "BTC-USD",
                   "snapshot": false, "nLevels": 50, "sigFigs": 5, "roundStep": 2})
        );
        let deltas = ArcusSubscription {
            snapshot: Some(false),
            n_levels: Some(100),
            ..Default::default()
        };
        client
            .subscribe_with("l2OrderbookUpdates", Some("BTC-USD"), &deltas)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "l2OrderbookUpdates", "id": "BTC-USD",
                   "snapshot": false, "nLevels": 100})
        );
        let throttled = ArcusSubscription {
            throttle_ms: Some(500),
            ..Default::default()
        };
        client
            .subscribe_with("oraclePrices", None, &throttled)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "oraclePrices", "throttleMs": 500})
        );
        client.subscribe("marketUpdates", None).await.unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "marketUpdates"})
        );
        client
            .subscribe("candles", Some("BTC-USD/1m"))
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "candles", "id": "BTC-USD/1m"})
        );
        // sigFigs and roundStep identify the view; the unsubscribe repeats them.
        let identity = ArcusSubscription {
            sig_figs: Some(5),
            round_step: Some(2),
            ..Default::default()
        };
        client
            .unsubscribe_with("l2Orderbook", Some("BTC-USD"), &identity)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "unsubscribe", "channel": "l2Orderbook", "id": "BTC-USD",
                   "sigFigs": 5, "roundStep": 2})
        );
        // A numeric market ID is sent as given.
        let by_id = ArcusSubscription {
            market: Some("7".into()),
            ..Default::default()
        };
        client
            .subscribe_with("positions", Some("0xabc"), &by_id)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "positions", "id": "0xabc", "market": "7"})
        );
    }

    #[tokio::test]
    async fn account_subscriptions_carry_subaccount_and_filters() {
        let mut peer = crate::ws::test_peer::TestPeer::start().await;
        let mut client =
            ArcusWebSocket::with_url(peer.url.clone(), Duration::from_secs(5)).unwrap();
        client.connect().await.unwrap();
        let orders = ArcusSubscription {
            account_index: Some(3),
            market: Some("BTC-USD".into()),
            snapshot: Some(false),
            n_recent_closed: Some(10),
            ..Default::default()
        };
        client
            .subscribe_with("orders", Some("0xabc"), &orders)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "orders", "id": "0xabc", "accountIndex": 3,
                   "market": "BTC-USD", "snapshot": false, "nRecentClosed": 10})
        );
        let fills = ArcusSubscription {
            n_fills: Some(500),
            ..Default::default()
        };
        client
            .subscribe_with("userFills", Some("0xabc"), &fills)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "subscribe", "channel": "userFills", "id": "0xabc", "nFills": 500})
        );
        // The unsubscribe repeats the subscription's identity: subaccount and market.
        let identity = ArcusSubscription {
            account_index: Some(3),
            market: Some("BTC-USD".into()),
            ..Default::default()
        };
        client
            .unsubscribe_with("orders", Some("0xabc"), &identity)
            .await
            .unwrap();
        assert_eq!(
            peer.next_json().await,
            json!({"type": "unsubscribe", "channel": "orders", "id": "0xabc", "accountIndex": 3,
                   "market": "BTC-USD"})
        );
    }
}
