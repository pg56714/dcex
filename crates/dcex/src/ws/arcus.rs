//! Arcus WebSocket subscriptions and trading RPC. Account streams are publicly
//! readable by address; API keys authorize writes, not subscriptions.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

pub struct ArcusWebSocket {
    product_table: Option<std::sync::Arc<crate::product_table::ProductTable>>,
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

/// Optional fields of an Arcus subscription. `account_index` and `market` are part of the
/// subscription's identity, so an unsubscribe repeats them; `snapshot`, `n_recent_closed`
/// (orders) and `n_fills` (userFills, 1-500) apply to subscribing only.
#[derive(Clone, Debug, Default)]
pub struct ArcusSubscription {
    pub account_index: Option<u8>,
    pub market: Option<String>,
    pub snapshot: Option<bool>,
    pub n_recent_closed: Option<u32>,
    pub n_fills: Option<u32>,
}

impl ArcusWebSocket {
    pub fn set_product_table(
        &mut self,
        table: impl Into<std::sync::Arc<crate::product_table::ProductTable>>,
    ) {
        self.product_table = Some(table.into());
    }

    pub fn new(testnet: bool, timeout: Duration) -> Result<Self> {
        let url = if testnet {
            "wss://api.testnet.arcus.xyz/v1/ws"
        } else {
            "wss://api.arcus.xyz/v1/ws"
        };
        Self::with_url(url.to_string(), timeout)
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

    /// Subscribe with optional fields: `account_index` and `snapshot` on account channels,
    /// `market` on positions, orders and userFills, `n_recent_closed` on orders and
    /// `n_fills` on userFills.
    pub async fn subscribe_with(
        &mut self,
        channel: &str,
        id: Option<&str>,
        options: &ArcusSubscription,
    ) -> Result<()> {
        self.send_subscription("subscribe", channel, id, options)
            .await
    }

    /// Unsubscribe; repeat the `account_index` and `market` the subscription used, or Arcus
    /// drops only the subaccount-0 (or unfiltered) subscription.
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
        let resolved = if matches!(channel, "l2Orderbook" | "bbo" | "trades") {
            id.map(|symbol| self.market_symbol(symbol)).transpose()?
        } else {
            id.map(str::to_string)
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
        match &self.product_table {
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
            payload["market"] = self.market_symbol(market)?.into();
        }
        if let Some(snapshot) = options.snapshot {
            if !subscribing || !account || channel == "settleLoanResults" {
                return Err(unsupported("snapshot"));
            }
            payload["snapshot"] = snapshot.into();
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
                "subscribe",
                "settleLoanResults",
                ArcusSubscription {
                    snapshot: Some(false),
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
            n_fills: None,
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
