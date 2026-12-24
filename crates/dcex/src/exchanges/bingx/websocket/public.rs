use std::time::Duration;

use serde_json::{Value, json};

use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

use super::{
    decode_event, decode_event_bytes, is_application_ping, is_application_ping_text,
    normalize_data_type,
};

const SPOT_WS_URL: &str = "wss://open-api-ws.bingx.com/market";
const SWAP_WS_URL: &str = "wss://open-api-swap.bingx.com/swap-market";
const COIN_SWAP_WS_URL: &str = "wss://open-api-cswap-ws.bingx.com/market";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BingxPublicMarket {
    Spot,
    Swap,
    CoinSwap,
}

pub struct BingxPublicWebSocket {
    product_table: Option<crate::product_table::SharedProductTable>,
    connection: WebSocketConnection,
    next_request_id: u64,
    market: BingxPublicMarket,
}

impl BingxPublicWebSocket {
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

    pub fn new_coin_swap(timeout: Duration) -> Result<Self> {
        Self::with_coin_swap_url(COIN_SWAP_WS_URL, timeout)
    }

    pub fn with_coin_swap_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Self::with_url_and_market(url.into(), timeout, BingxPublicMarket::CoinSwap)
    }
    pub fn new(timeout: Duration) -> Result<Self> {
        Self::with_spot_url(SPOT_WS_URL.to_string(), timeout)
    }

    pub fn new_swap(timeout: Duration) -> Result<Self> {
        Self::with_swap_url(SWAP_WS_URL.to_string(), timeout)
    }

    pub fn with_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        let url = url.into();
        let market = market_for_url(&url);
        Self::with_url_and_market(url, timeout, market)
    }

    pub fn with_spot_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Self::with_url_and_market(url.into(), timeout, BingxPublicMarket::Spot)
    }

    pub fn with_swap_url(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        Self::with_url_and_market(url.into(), timeout, BingxPublicMarket::Swap)
    }

    fn with_url_and_market(
        url: String,
        timeout: Duration,
        market: BingxPublicMarket,
    ) -> Result<Self> {
        Ok(Self {
            product_table: None,
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            next_request_id: 1,
            market,
        })
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    pub async fn connect(&mut self) -> Result<()> {
        self.connection
            .connect_with_headers(vec![("Accept-Encoding".to_string(), "gzip".to_string())])
            .await
    }

    pub async fn close(&mut self) -> Result<()> {
        self.connection.close().await
    }

    pub async fn ping(&mut self) -> Result<()> {
        self.connection.send_text("Ping").await
    }

    pub async fn subscribe(&mut self, data_type: &str) -> Result<String> {
        self.send_subscription("sub", data_type).await
    }

    pub async fn unsubscribe(&mut self, data_type: &str) -> Result<String> {
        self.send_subscription("unsub", data_type).await
    }

    pub async fn subscribe_book_ticker(&mut self, product_symbol: &str) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        self.subscribe(&format!("{symbol}@bookTicker")).await
    }

    pub async fn subscribe_mark_price(&mut self, product_symbol: &str) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        self.subscribe(&format!("{symbol}@markPrice")).await
    }

    pub async fn subscribe_last_price(&mut self, product_symbol: &str) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        self.subscribe(&format!("{symbol}@lastPrice")).await
    }

    pub async fn subscribe_ticker(&mut self, product_symbol: &str) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        self.subscribe(&format!("{symbol}@ticker")).await
    }

    pub async fn subscribe_trades(&mut self, product_symbol: &str) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        self.subscribe(&format!("{symbol}@trade")).await
    }

    pub async fn subscribe_orderbook(
        &mut self,
        product_symbol: &str,
        depth: u32,
        speed: &str,
    ) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        let depth = normalize_orderbook_depth(self.market, depth)?;
        match self.market {
            BingxPublicMarket::Spot => self.subscribe(&format!("{symbol}@depth{depth}")).await,
            BingxPublicMarket::CoinSwap => {
                if speed != "500ms" {
                    return Err(DcexError::InvalidInput(
                        "Coin-M depth has no configurable speed; use the default".into(),
                    ));
                }
                self.subscribe(&format!("{symbol}@depth{depth}")).await
            }
            BingxPublicMarket::Swap => {
                let speed = normalize_orderbook_speed(speed)?;
                if speed == "200ms" && !matches!(symbol.as_str(), "BTC-USDT" | "ETH-USDT") {
                    return Err(DcexError::InvalidInput(
                        "BingX 200ms swap depth is only available for BTC-USDT and ETH-USDT"
                            .to_string(),
                    ));
                }
                self.subscribe(&format!("{symbol}@depth{depth}@{speed}"))
                    .await
            }
        }
    }

    pub async fn subscribe_klines(
        &mut self,
        product_symbol: &str,
        interval: &str,
    ) -> Result<String> {
        let symbol = self.symbol_for_connection(product_symbol)?;
        let interval = normalize_interval(interval, self.market)?;
        self.subscribe(&format!("{symbol}@kline_{interval}")).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        loop {
            let payload = self.connection.recv_bytes().await?;
            let event = decode_event(payload)?;
            if is_application_ping(&event) {
                self.connection.send_text("Pong").await?;
                continue;
            }
            return Ok(event);
        }
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        loop {
            let payload = self.connection.recv_bytes().await?;
            let body = decode_event_bytes(payload)?;
            if let Ok(text) = std::str::from_utf8(&body)
                && is_application_ping_text(text)
            {
                self.connection.send_text("Pong").await?;
                continue;
            }
            return Ok(body);
        }
    }

    async fn send_subscription(&mut self, req_type: &str, data_type: &str) -> Result<String> {
        let req_type = match req_type {
            "sub" | "unsub" => req_type,
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported BingX WebSocket reqType: {req_type}"
                )));
            }
        };
        let id = self.next_id();
        let data_type = normalize_data_type(data_type)?;
        self.connection
            .send_json(&json!({
                "id": id,
                "reqType": req_type,
                "dataType": data_type,
            }))
            .await?;
        Ok(id)
    }

    fn next_id(&mut self) -> String {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1).max(1);
        format!("dcex-{id}")
    }

    fn symbol_for_connection(&self, product_symbol: &str) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            // Coin-M rows live in the separate `bingx_coinm` namespace.
            if self.market == BingxPublicMarket::CoinSwap {
                return Ok(table
                    .resolve_symbol_in("bingx_coinm", product_symbol, |_| true)?
                    .exchange_symbol
                    .clone());
            }
            let kind = if self.market == BingxPublicMarket::Spot {
                "spot"
            } else {
                "swap"
            };
            return Ok(table
                .resolve_symbol("bingx", product_symbol, Some(kind), None)?
                .exchange_symbol
                .clone());
        }
        let product_symbol = match product_symbol.trim().rsplit_once('-') {
            Some((pair, kind))
                if self.market == BingxPublicMarket::CoinSwap
                    && kind.eq_ignore_ascii_case("SWAP")
                    && pair.to_ascii_uppercase().ends_with("-USD") =>
            {
                pair
            }
            _ => product_symbol,
        };
        let (symbol, market) = normalize_product_symbol(product_symbol)?;
        if self.market == BingxPublicMarket::CoinSwap && !symbol.ends_with("-USD") {
            return Err(DcexError::InvalidInput(
                "BingX Coin-M requires a BASE-USD symbol".into(),
            ));
        }
        if let Some(market) = market
            && market != self.market
        {
            return Err(DcexError::InvalidInput(format!(
                "BingX {market:?} WebSocket symbol requires the matching public WebSocket URL"
            )));
        }
        Ok(symbol)
    }
}

fn normalize_orderbook_depth(market: BingxPublicMarket, depth: u32) -> Result<u32> {
    match depth {
        5 | 10 | 20 | 50 | 100 => Ok(depth),
        500 | 1000 if market == BingxPublicMarket::Spot => Ok(depth),
        _ => Err(DcexError::InvalidInput(format!(
            "unsupported BingX orderbook depth: {depth}"
        ))),
    }
}

fn normalize_orderbook_speed(speed: &str) -> Result<&'static str> {
    match speed.trim() {
        "200ms" => Ok("200ms"),
        "500ms" => Ok("500ms"),
        value => Err(DcexError::InvalidInput(format!(
            "unsupported BingX orderbook speed: {value}"
        ))),
    }
}

fn normalize_interval(interval: &str, market: BingxPublicMarket) -> Result<String> {
    let interval = interval.trim();
    if interval.is_empty() {
        return Err(DcexError::InvalidInput(
            "BingX kline interval must not be empty.".to_string(),
        ));
    }
    let normalized = match (market, interval) {
        (BingxPublicMarket::Spot, "1m") => "1min".to_string(),
        (BingxPublicMarket::Spot, "3m") => "3min".to_string(),
        (BingxPublicMarket::Spot, "5m") => "5min".to_string(),
        (BingxPublicMarket::Spot, "15m") => "15min".to_string(),
        (BingxPublicMarket::Spot, "30m") => "30min".to_string(),
        _ => interval.to_string(),
    };
    let supported = match market {
        BingxPublicMarket::Spot => [
            "1min", "3min", "5min", "15min", "30min", "1h", "2h", "4h", "6h", "8h", "12h", "1d",
            "3d", "1w", "1M",
        ]
        .contains(&normalized.as_str()),
        BingxPublicMarket::Swap | BingxPublicMarket::CoinSwap => [
            "1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "6h", "8h", "12h", "1d", "3d", "1w",
            "1M",
        ]
        .contains(&normalized.as_str()),
    };
    if !supported {
        return Err(DcexError::InvalidInput(format!(
            "unsupported BingX kline interval: {interval}"
        )));
    }
    Ok(normalized)
}

fn normalize_product_symbol(product_symbol: &str) -> Result<(String, Option<BingxPublicMarket>)> {
    let product_symbol = product_symbol.trim().to_ascii_uppercase();
    if product_symbol.is_empty() {
        return Err(DcexError::InvalidInput(
            "BingX WebSocket symbol must not be empty.".to_string(),
        ));
    }
    let parts = product_symbol.split('-').collect::<Vec<_>>();
    if product_symbol.ends_with("-SWAP") {
        return Err(DcexError::InvalidInput(
            "BingX swap display names require a product table; pass the official exchange symbol to WebSocket".into(),
        ));
    }
    let market = match parts.as_slice() {
        [base, quote] if !base.is_empty() && !quote.is_empty() => None,
        [base, quote, kind]
            if !base.is_empty() && !quote.is_empty() && kind.eq_ignore_ascii_case("SPOT") =>
        {
            Some(BingxPublicMarket::Spot)
        }
        _ => {
            return Err(DcexError::InvalidInput(format!(
                "unsupported BingX WebSocket symbol: {product_symbol}"
            )));
        }
    };
    if !parts[0]
        .chars()
        .all(|character| character.is_ascii_alphanumeric())
        || !parts[1]
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        return Err(DcexError::InvalidInput(format!(
            "unsupported BingX WebSocket symbol: {product_symbol}"
        )));
    }
    Ok((
        format!(
            "{}-{}",
            parts[0].to_ascii_uppercase(),
            parts[1].to_ascii_uppercase()
        ),
        market,
    ))
}

fn market_for_url(url: &str) -> BingxPublicMarket {
    if url.contains("open-api-cswap-ws.bingx.com") {
        BingxPublicMarket::CoinSwap
    } else if url.contains("swap-market") {
        BingxPublicMarket::Swap
    } else {
        BingxPublicMarket::Spot
    }
}

#[cfg(test)]
mod tests {
    use crate::http::block_on;

    use super::*;

    #[test]
    fn maps_public_data_types() {
        assert!(normalize_product_symbol("neiro-usdt-swap").is_err());
        assert!(normalize_product_symbol("NEIRO-USDT-SWAP").is_err());
        for depth in [5, 100] {
            assert_eq!(
                normalize_orderbook_depth(BingxPublicMarket::Swap, depth).expect("depth"),
                depth
            );
        }
        assert_eq!(
            normalize_orderbook_depth(BingxPublicMarket::Spot, 1000).expect("depth"),
            1000
        );
        for market in [BingxPublicMarket::Swap, BingxPublicMarket::CoinSwap] {
            assert!(normalize_orderbook_depth(market, 500).is_err());
        }
        assert_eq!(normalize_orderbook_speed("500ms").expect("speed"), "500ms");
        assert_eq!(normalize_orderbook_speed("200ms").expect("speed"), "200ms");
        assert!(normalize_orderbook_speed("100ms").is_err());
        assert_eq!(
            normalize_interval("1m", BingxPublicMarket::Spot).expect("interval"),
            "1min"
        );
        assert_eq!(
            normalize_interval("1m", BingxPublicMarket::Swap).expect("interval"),
            "1m"
        );
        assert!(normalize_interval("1 m", BingxPublicMarket::Spot).is_err());
        assert!(normalize_interval("2m", BingxPublicMarket::Swap).is_err());
        assert!(normalize_product_symbol("BTCUSDT").is_err());
        assert!(normalize_product_symbol("NEIRO-USDT-SWAP").is_err());
        assert_eq!(
            normalize_product_symbol("BTC-USDT").expect("symbol"),
            ("BTC-USDT".to_string(), None)
        );
    }

    #[test]
    fn coin_swap_symbols_resolve_in_the_coin_m_namespace() {
        let row = |exchange: &str, product: &str, native: &str, kind: &str| {
            crate::product_table::MarketInfo {
                exchange: exchange.into(),
                product_symbol: product.into(),
                exchange_symbol: native.into(),
                product_type: kind.into(),
                exchange_type: kind.into(),
                ..Default::default()
            }
        };
        let table = crate::product_table::ProductTable::new(vec![
            row("bingx", "BTC-USDT-SPOT", "BTC-USDT", "spot"),
            row("bingx", "BTC-USDT-SWAP", "BTC-USDT", "swap"),
            row("bingx_coinm", "BTC-USD-SWAP", "BTC-USD", "swap"),
        ]);
        let coin = BingxPublicWebSocket::new_coin_swap(Duration::from_secs(1))
            .expect("client")
            .with_product_table(table.clone());
        assert_eq!(
            coin.symbol_for_connection("BTC-USD-SWAP").unwrap(),
            "BTC-USD"
        );
        assert_eq!(coin.symbol_for_connection("BTC-USD").unwrap(), "BTC-USD");
        assert!(coin.symbol_for_connection("BTC-USDT-SWAP").is_err());
        let swap = BingxPublicWebSocket::new(Duration::from_secs(1))
            .expect("client")
            .with_product_table(table);
        assert!(swap.symbol_for_connection("BTC-USD-SWAP").is_err());
        let untabled = BingxPublicWebSocket::new_coin_swap(Duration::from_secs(1)).expect("client");
        assert_eq!(
            untabled.symbol_for_connection("ETH-USD-SWAP").unwrap(),
            "ETH-USD"
        );
        assert!(untabled.symbol_for_connection("ETH-USDT-SWAP").is_err());
    }

    #[test]
    fn explicit_swap_market_survives_custom_url() {
        let mut websocket = BingxPublicWebSocket::with_swap_url(
            "wss://proxy.example.test/ws",
            Duration::from_secs(1),
        )
        .expect("client");
        let error =
            block_on(async move { websocket.subscribe_orderbook("SOL-USDT", 20, "200ms").await })
                .expect_err("SOL swap should reject the BTC/ETH-only 200ms speed");
        assert_eq!(
            error.to_string(),
            "BingX 200ms swap depth is only available for BTC-USDT and ETH-USDT"
        );
    }
}
