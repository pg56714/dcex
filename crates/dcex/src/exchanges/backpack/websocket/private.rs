use std::time::Duration;

use serde_json::Value;

use crate::Result;
use crate::exchange::unix_timestamp_ms;
use crate::product_table::ProductTable;
use crate::ws::{WebSocketConfig, WebSocketConnection};

use super::super::client::BackpackClient;
use super::{WS_URL, stream_symbol, subscription_payload};

pub struct BackpackPrivateWebSocket {
    connection: WebSocketConnection,
    client: BackpackClient,
}

impl BackpackPrivateWebSocket {
    pub fn new(
        api_key: String,
        api_secret: String,
        window: u64,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_url(api_key, api_secret, window, WS_URL.to_string(), timeout)
    }

    pub fn with_url(
        api_key: String,
        api_secret: String,
        window: u64,
        url: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            client: BackpackClient::new(Some(api_key), Some(api_secret), window, timeout)?,
        })
    }

    /// Connects with `includeVerifyingKey=true` (to `url`, or the default endpoint), so each
    /// account message carries the `verifyingKey` of the API key that made its subscription
    /// and one connection can tell subaccounts apart.
    pub fn with_verifying_key(
        api_key: String,
        api_secret: String,
        window: u64,
        url: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        let url = verifying_key_url(url.as_deref().unwrap_or(WS_URL))?;
        Self::with_url(api_key, api_secret, window, url, timeout)
    }

    pub fn set_product_table(&mut self, product_table: impl Into<std::sync::Arc<ProductTable>>) {
        self.client.set_product_table(product_table);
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

    pub async fn subscribe(&mut self, streams: Vec<String>) -> Result<()> {
        let timestamp = unix_timestamp_ms()?.to_string();
        let signature = self.client.websocket_signature(&timestamp)?;
        let payload = subscription_payload("SUBSCRIBE", streams, Some(signature))?;
        self.connection.send_json(&payload).await
    }

    pub async fn unsubscribe(&mut self, streams: Vec<String>) -> Result<()> {
        let payload = subscription_payload("UNSUBSCRIBE", streams, None)?;
        self.connection.send_json(&payload).await
    }

    pub async fn subscribe_orders(&mut self) -> Result<()> {
        self.subscribe_account_stream("orderUpdate", None).await
    }

    pub async fn subscribe_orders_for_symbol(&mut self, product_symbol: &str) -> Result<()> {
        self.subscribe_account_stream("orderUpdate", Some(product_symbol))
            .await
    }

    pub async fn subscribe_positions(&mut self) -> Result<()> {
        self.subscribe_account_stream("positionUpdate", None).await
    }

    pub async fn subscribe_positions_for_symbol(&mut self, product_symbol: &str) -> Result<()> {
        self.subscribe_account_stream("positionUpdate", Some(product_symbol))
            .await
    }

    pub async fn subscribe_rfq(&mut self) -> Result<()> {
        self.subscribe_account_stream("rfqUpdate", None).await
    }

    pub async fn subscribe_rfq_for_symbol(&mut self, product_symbol: &str) -> Result<()> {
        self.subscribe_account_stream("rfqUpdate", Some(product_symbol))
            .await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }

    fn stream_symbol(&self, product_symbol: &str) -> Result<String> {
        stream_symbol(self.client.exchange_symbol(product_symbol)?)
    }

    async fn subscribe_account_stream(
        &mut self,
        suffix: &str,
        product_symbol: Option<&str>,
    ) -> Result<()> {
        let stream = if let Some(product_symbol) = product_symbol {
            format!("account.{suffix}.{}", self.stream_symbol(product_symbol)?)
        } else {
            format!("account.{suffix}")
        };
        self.subscribe(vec![stream]).await
    }
}

/// `url` with `includeVerifyingKey=true`; any other value for it is replaced, since only
/// `true` turns it on.
fn verifying_key_url(url: &str) -> Result<String> {
    let mut url = url::Url::parse(url).map_err(|_| {
        crate::DcexError::InvalidInput("invalid Backpack WebSocket URL".to_string())
    })?;
    let pairs: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(key, _)| key != "includeVerifyingKey")
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(pairs)
        .append_pair("includeVerifyingKey", "true");
    Ok(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::verifying_key_url;

    #[test]
    fn verifying_key_option_is_added_to_the_connect_url() {
        assert_eq!(
            verifying_key_url("wss://ws.backpack.exchange").unwrap(),
            "wss://ws.backpack.exchange/?includeVerifyingKey=true"
        );
        assert_eq!(
            verifying_key_url("wss://example.test/ws?a=1&includeVerifyingKey=false").unwrap(),
            "wss://example.test/ws?a=1&includeVerifyingKey=true"
        );
        assert!(verifying_key_url("not a url").is_err());
    }
}
