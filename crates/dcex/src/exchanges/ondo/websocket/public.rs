use std::time::Duration;

use serde_json::{Value, json};

use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

use super::super::endpoints::WS_URL;

/// Optional fields of a public subscription. `depth_levels` (price grouping) and `limit`
/// (levels to return, 0 for unlimited) belong to the depth channels, `num_past_trades` to
/// the trade channels.
#[derive(Clone, Debug, Default)]
pub struct OndoSubscriptionOptions {
    pub depth_levels: Option<String>,
    pub limit: Option<u64>,
    pub num_past_trades: Option<u64>,
}

impl OndoSubscriptionOptions {
    fn add_to(&self, channel: &str, message: &mut Value) -> Result<()> {
        let depth = matches!(channel, "depthBooksPerps" | "depthBooksSpot");
        let trades = matches!(channel, "tradesPerps" | "tradesSpot");
        if (!depth && (self.depth_levels.is_some() || self.limit.is_some()))
            || (!trades && self.num_past_trades.is_some())
        {
            return Err(DcexError::InvalidInput(format!(
                "option not supported by the Ondo {channel} channel"
            )));
        }
        if let Some(levels) = &self.depth_levels {
            if !levels
                .parse::<f64>()
                .is_ok_and(|value| value.is_finite() && value > 0.0)
            {
                return Err(DcexError::InvalidInput(format!(
                    "Ondo depthLevels must be a positive number: {levels}"
                )));
            }
            message["depthLevels"] = json!(levels);
        }
        if let Some(limit) = self.limit {
            message["limit"] = json!(limit);
        }
        if let Some(count) = self.num_past_trades {
            message["numPastTrades"] = json!(count);
        }
        Ok(())
    }
}

pub struct OndoPublicWebSocket {
    product_table: Option<crate::product_table::SharedProductTable>,
    connection: WebSocketConnection,
}

impl OndoPublicWebSocket {
    fn exchange_symbol(&self, symbol: &str, spot: bool) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            return Ok(table
                .resolve_symbol(
                    "ondo",
                    symbol,
                    Some(if spot { "spot" } else { "swap" }),
                    None,
                )?
                .exchange_symbol
                .clone());
        }
        if spot {
            Ok(symbol.strip_suffix("-SPOT").unwrap_or(symbol).to_string())
        } else {
            super::super::client::perp_symbol_fallback(symbol)
        }
    }

    pub fn set_product_table(
        &mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) {
        self.product_table = Some(table.into());
    }

    pub fn new(timeout: Duration) -> Result<Self> {
        Self::with_url(WS_URL, timeout)
    }

    pub fn with_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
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
        self.connection.send_json(&json!({"op": "ping"})).await
    }

    pub async fn subscribe(&mut self, channel: &str, markets: Vec<String>) -> Result<()> {
        self.subscribe_with_options(channel, markets, OndoSubscriptionOptions::default())
            .await
    }

    pub async fn subscribe_with_options(
        &mut self,
        channel: &str,
        markets: Vec<String>,
        options: OndoSubscriptionOptions,
    ) -> Result<()> {
        self.subscription("subscribe", channel, markets, &options)
            .await
    }

    pub async fn unsubscribe(&mut self, channel: &str, markets: Vec<String>) -> Result<()> {
        self.unsubscribe_with_options(channel, markets, OndoSubscriptionOptions::default())
            .await
    }

    pub async fn unsubscribe_with_options(
        &mut self,
        channel: &str,
        markets: Vec<String>,
        options: OndoSubscriptionOptions,
    ) -> Result<()> {
        self.subscription("unsubscribe", channel, markets, &options)
            .await
    }

    pub async fn subscribe_top_of_book(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("topOfBooksPerps", markets).await
    }

    pub async fn subscribe_depth(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("depthBooksPerps", markets).await
    }

    pub async fn subscribe_trades(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("tradesPerps", markets).await
    }

    pub async fn subscribe_spot_top_of_book(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("topOfBooksSpot", markets).await
    }

    pub async fn subscribe_spot_depth(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("depthBooksSpot", markets).await
    }

    pub async fn subscribe_spot_trades(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("tradesSpot", markets).await
    }

    pub async fn subscribe_funding_rates(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("fundingRatesPerps", markets).await
    }

    pub async fn subscribe_mark_prices(&mut self, markets: Vec<String>) -> Result<()> {
        self.subscribe("markPricesPerps", markets).await
    }

    pub async fn subscribe_klines(&mut self, market: String, resolution: &str) -> Result<()> {
        self.kline("subscribe", false, &market, resolution).await
    }

    pub async fn unsubscribe_klines(&mut self, market: String, resolution: &str) -> Result<()> {
        self.kline("unsubscribe", false, &market, resolution).await
    }

    pub async fn subscribe_spot_klines(&mut self, market: String, resolution: &str) -> Result<()> {
        self.kline("subscribe", true, &market, resolution).await
    }

    pub async fn unsubscribe_spot_klines(
        &mut self,
        market: String,
        resolution: &str,
    ) -> Result<()> {
        self.kline("unsubscribe", true, &market, resolution).await
    }

    /// `kLinePerps` / `kLineSpot`: exactly one market and a documented resolution.
    async fn kline(&mut self, op: &str, spot: bool, market: &str, resolution: &str) -> Result<()> {
        let market = self.exchange_symbol(market, spot)?;
        if !matches!(resolution, "1" | "5" | "15" | "1H" | "4H" | "1D" | "1W") {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Ondo kline resolution: {resolution}"
            )));
        }
        self.connection
            .send_json(&json!({
                "op": op,
                "channel": if spot { "kLineSpot" } else { "kLinePerps" },
                "markets": [market],
                "resolution": resolution,
            }))
            .await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }

    async fn subscription(
        &mut self,
        op: &str,
        channel: &str,
        markets: Vec<String>,
        options: &OndoSubscriptionOptions,
    ) -> Result<()> {
        if !matches!(
            channel,
            "topOfBooksPerps"
                | "depthBooksPerps"
                | "tradesPerps"
                | "fundingRatesPerps"
                | "markPricesPerps"
                | "topOfBooksSpot"
                | "depthBooksSpot"
                | "tradesSpot"
        ) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Ondo public channel: {channel}"
            )));
        }
        let markets = markets
            .into_iter()
            .map(|market| self.exchange_symbol(&market, channel.ends_with("Spot")))
            .collect::<Result<Vec<_>>>()?;
        let mut message = json!({"op": op, "channel": channel});
        if !markets.is_empty() {
            message["markets"] = json!(markets);
        }
        options.add_to(channel, &mut message)?;
        self.connection.send_json(&message).await
    }
}
