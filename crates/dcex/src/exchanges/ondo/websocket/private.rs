use std::time::Duration;

use serde_json::{Value, json};

use crate::exchange::unix_timestamp_ms;
use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

use super::super::endpoints::WS_URL;
use super::super::signing::{adjusted_timestamp_ms, server_clock_offset_ms, websocket_signature};

/// Account channels on the shared `/ws` connection (perps and Spot).
const PRIVATE_CHANNELS: &[&str] = &[
    "ordersPerps",
    "orderAmendsPerps",
    "fillsPerps",
    "builderFills",
    "positionsPerps",
    "balancePerps",
    "liquidationAnnouncementsPerps",
    "liquidationPerps",
    "marginTransfersPerps",
    "ordersSummariesPerps",
    "fundingPaymentsPerps",
    "deposits",
    "withdrawals",
    "ordersSpot",
    "orderAmendsSpot",
    "fillsSpot",
    "balanceSpot",
];
/// Channels that document no `markets` filter: builder-code fills cover every market and
/// account trading with the code, and `balanceSpot` is a full balance snapshot.
const UNFILTERED_CHANNELS: &[&str] = &["builderFills", "balanceSpot"];

pub struct OndoPrivateWebSocket {
    connection: WebSocketConnection,
    api_key_id: Option<String>,
    api_secret: Option<String>,
    timestamp_offset_ms: i64,
    authenticated: bool,
}

impl OndoPrivateWebSocket {
    pub fn new(
        api_key_id: Option<String>,
        api_secret: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_url(api_key_id, api_secret, WS_URL, timeout)
    }

    pub fn with_url(
        api_key_id: Option<String>,
        api_secret: Option<String>,
        url: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        if api_key_id.is_some() != api_secret.is_some() {
            return Err(DcexError::InvalidInput(
                "Ondo private WebSocket requires API key ID and secret together".to_string(),
            ));
        }
        if api_key_id.is_none() {
            return Err(DcexError::InvalidInput(
                "Ondo private WebSocket requires API key credentials".to_string(),
            ));
        }
        if [api_key_id.as_deref(), api_secret.as_deref()]
            .iter()
            .flatten()
            .any(|value| value.trim().is_empty())
        {
            return Err(DcexError::InvalidInput(
                "Ondo private WebSocket credentials must not be empty".to_string(),
            ));
        }
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            api_key_id,
            api_secret,
            timestamp_offset_ms: 0,
            authenticated: false,
        })
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    pub async fn connect(&mut self) -> Result<()> {
        if self.authenticated && self.connection.is_connected() {
            return Ok(());
        }
        self.connection.connect().await?;
        let key = self.api_key_id.as_deref().expect("validated API key ID");
        let secret = self.api_secret.as_deref().expect("validated API secret");
        for attempt in 0..2 {
            let time = adjusted_timestamp_ms(self.timestamp_offset_ms)?;
            let sign = websocket_signature(secret, &time)?;
            let login = json!({"op": "login", "args": {"key": key, "time": time, "sign": sign}});
            self.connection.send_json(&login).await?;
            let response = self.connection.recv_json().await?;
            if response.get("type").and_then(Value::as_str) == Some("loggedIn") {
                self.authenticated = true;
                return Ok(());
            }
            if attempt == 0
                && response.get("type").and_then(Value::as_str) == Some("error")
                && let Some(offset) = response
                    .get("msg")
                    .and_then(Value::as_str)
                    .and_then(|message| server_clock_offset_ms(message, unix_timestamp_ms().ok()?))
            {
                self.timestamp_offset_ms = offset;
                self.connection.close().await?;
                self.connection.connect().await?;
                continue;
            }
            self.connection.close().await?;
            return Err(DcexError::Runtime(format!(
                "Ondo WebSocket login failed: {response}"
            )));
        }
        Err(DcexError::Runtime(
            "Ondo WebSocket login failed after timestamp retry".to_string(),
        ))
    }

    pub async fn close(&mut self) -> Result<()> {
        self.authenticated = false;
        self.connection.close().await
    }

    pub async fn ping(&mut self) -> Result<()> {
        self.connection.send_json(&json!({"op": "ping"})).await
    }

    pub async fn subscribe(&mut self, channel: &str, markets: Vec<String>) -> Result<()> {
        self.subscription("subscribe", channel, markets).await
    }

    /// Ends a private channel subscription. Unsubscribing `cancelAllOrdersAfterSpot` (with no
    /// markets) removes the Spot dead man's switch.
    pub async fn unsubscribe(&mut self, channel: &str, markets: Vec<String>) -> Result<()> {
        self.subscription("unsubscribe", channel, markets).await
    }

    fn ensure_authenticated(&self) -> Result<()> {
        if self.authenticated {
            return Ok(());
        }
        Err(DcexError::InvalidInput(
            "Ondo private WebSocket is not authenticated; call connect first".to_string(),
        ))
    }

    async fn subscription(&mut self, op: &str, channel: &str, markets: Vec<String>) -> Result<()> {
        self.ensure_authenticated()?;
        let switch = op == "unsubscribe" && channel == "cancelAllOrdersAfterSpot";
        if !switch && !PRIVATE_CHANNELS.contains(&channel) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Ondo private channel: {channel}"
            )));
        }
        if (switch || UNFILTERED_CHANNELS.contains(&channel)) && !markets.is_empty() {
            return Err(DcexError::InvalidInput(format!(
                "Ondo {channel} has no markets filter"
            )));
        }
        if op == "subscribe" && channel == "ordersSummariesPerps" && markets.is_empty() {
            return Err(DcexError::InvalidInput(
                "Ondo ordersSummariesPerps requires at least one market".to_string(),
            ));
        }
        // Perps channels take the same market names as REST (`BTC-USD-SWAP` or `BTC-USD.P`);
        // Spot channels take the native Spot name, so a `-SPOT` suffix is dropped.
        let markets = if channel.ends_with("Perps") {
            markets
                .iter()
                .map(|market| super::super::client::perp_symbol_fallback(market))
                .collect::<Result<Vec<_>>>()?
        } else if channel.ends_with("Spot") {
            markets
                .iter()
                .map(|market| market.strip_suffix("-SPOT").unwrap_or(market).to_string())
                .collect()
        } else {
            markets
        };
        if markets.is_empty() {
            self.connection
                .send_json(&json!({"op": op, "channel": channel}))
                .await
        } else {
            self.connection
                .send_json(&json!({"op": op, "channel": channel, "markets": markets}))
                .await
        }
    }

    /// Arm or refresh Ondo's Spot cancel-all deadline; `0` disarms it. Call again before
    /// expiry to keep the switch armed.
    pub async fn subscribe_spot_cancel_all_orders_after(
        &mut self,
        timeout_seconds: u64,
    ) -> Result<()> {
        self.ensure_authenticated()?;
        self.connection
            .send_json(&json!({
                "op": "subscribe",
                "channel": "cancelAllOrdersAfterSpot",
                "timeout_seconds": timeout_seconds,
            }))
            .await
    }

    /// Arm or refresh Ondo's authenticated perps cancel-all deadline.
    /// Call again before expiry to keep the switch armed.
    pub async fn subscribe_cancel_all_orders_after(&mut self, timeout_seconds: u64) -> Result<()> {
        self.ensure_authenticated()?;
        if timeout_seconds == 0 {
            return Err(DcexError::InvalidInput(
                "Ondo dead-man timeout_seconds must be positive".to_string(),
            ));
        }
        self.connection
            .send_json(&json!({
                "op": "subscribe",
                "channel": "cancelAllOrdersAfterPerps",
                "timeout_seconds": timeout_seconds,
            }))
            .await
    }

    pub async fn subscribe_orders(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("ordersPerps", markets).await
    }

    pub async fn subscribe_fills(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("fillsPerps", markets).await
    }

    pub async fn subscribe_positions(&mut self) -> Result<()> {
        self.subscribe("positionsPerps", Vec::new()).await
    }

    pub async fn subscribe_balance(&mut self) -> Result<()> {
        self.subscribe("balancePerps", Vec::new()).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }
}
