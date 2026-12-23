use std::time::Duration;

use serde_json::{Value, json};

use crate::Result;
use crate::ws::{WebSocketConfig, WebSocketConnection};

use super::super::chains::LighterNetwork;
use super::super::client::LighterClient;
use super::super::credentials::LighterCredentials;
use super::{account_channel, normalize_auth, subscription_payload};

pub struct LighterPrivateWebSocket {
    connection: WebSocketConnection,
    client: LighterClient,
    account_index: u64,
}

impl LighterPrivateWebSocket {
    pub fn with_network(
        account_index: u64,
        api_key_index: u64,
        api_private_key: String,
        network: LighterNetwork,
        timeout: Duration,
    ) -> Result<Self> {
        let profile = network.profile();
        let client = LighterClient::with_network_and_credentials(
            timeout,
            network,
            Some(account_index),
            Some(api_key_index),
            Some(api_private_key),
        )?;
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(
                profile.ws_url.to_string(),
                timeout,
            )?),
            client,
            account_index,
        })
    }

    pub fn with_credentials(
        credentials: LighterCredentials,
        network: LighterNetwork,
        timeout: Duration,
    ) -> Result<Self> {
        let (account_index, api_key_index, api_private_key) = credentials.into_parts();
        Self::with_network(
            account_index,
            api_key_index,
            api_private_key,
            network,
            timeout,
        )
    }

    pub fn with_env_credentials(network: LighterNetwork, timeout: Duration) -> Result<Self> {
        Self::with_credentials(LighterCredentials::from_env(network)?, network, timeout)
    }

    pub fn with_urls(
        account_index: u64,
        api_key_index: u64,
        api_private_key: String,
        websocket_url: impl Into<String>,
        http_base_url: String,
        timeout: Duration,
    ) -> Result<Self> {
        let client = LighterClient::with_base_url_and_credentials(
            timeout,
            http_base_url,
            Some(account_index),
            Some(api_key_index),
            Some(api_private_key),
        )?;
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(websocket_url, timeout)?),
            client,
            account_index,
        })
    }

    pub fn account_index(&self) -> u64 {
        self.account_index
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

    /// Sends a signed transaction. Receive the acknowledgement separately.
    pub async fn send_tx(&mut self, id: &str, tx_type: u64, tx_info: &str) -> Result<()> {
        let frame = super::trading::single(id, tx_type, tx_info, self.account_index)?;
        self.connection.send_json(&frame).await
    }

    /// Sends up to 15 signed transactions without changing their nonces or signatures.
    pub async fn send_tx_batch(
        &mut self,
        id: &str,
        tx_types: Vec<u64>,
        tx_infos: Vec<String>,
    ) -> Result<()> {
        let frame = super::trading::batch(id, &tx_types, &tx_infos, self.account_index)?;
        self.connection.send_json(&frame).await
    }

    pub fn create_auth_token(&self) -> Result<String> {
        self.client.create_auth_token()
    }

    pub fn create_auth_token_with_deadline(&self, deadline: u64) -> Result<String> {
        self.client.create_auth_token_with_deadline(deadline)
    }

    pub fn create_auth_token_with_api_key_index(&self, api_key_index: u64) -> Result<String> {
        self.client
            .create_auth_token_with_api_key_index(api_key_index)
    }

    pub fn create_auth_token_with_deadline_and_api_key_index(
        &self,
        deadline: u64,
        api_key_index: u64,
    ) -> Result<String> {
        self.client
            .create_auth_token_with_deadline_and_api_key_index(deadline, api_key_index)
    }

    /// Authenticate the open connection, so it counts against the account's WebSocket limits
    /// instead of the public ones (Lighter mainnet only). Lighter replies `authenticated`.
    ///
    /// Private channels still carry their own token. Uses a generated token when `auth` is
    /// `None`; a read-only token works too.
    pub async fn authenticate(&mut self, auth: Option<String>) -> Result<()> {
        let auth = match auth {
            Some(auth) => normalize_auth(&auth)?,
            None => self.create_auth_token()?,
        };
        self.connection
            .send_json(&json!({"type": "auth", "auth": auth}))
            .await
    }

    pub async fn subscribe(&mut self, channel: &str) -> Result<()> {
        let payload = subscription_payload("subscribe", channel, None)?;
        self.connection.send_json(&payload).await
    }

    pub async fn subscribe_with_auth(&mut self, channel: &str, auth: String) -> Result<()> {
        let payload = subscription_payload("subscribe", channel, Some(auth))?;
        self.connection.send_json(&payload).await
    }

    pub async fn unsubscribe(&mut self, channel: &str) -> Result<()> {
        let payload = subscription_payload("unsubscribe", channel, None)?;
        self.connection.send_json(&payload).await
    }

    pub async fn subscribe_authenticated(&mut self, channel: &str) -> Result<()> {
        let auth = self.create_auth_token()?;
        self.subscribe_with_auth(channel, auth).await
    }

    pub async fn subscribe_account_all(&mut self) -> Result<()> {
        self.subscribe(&account_channel("account_all", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_market(&mut self, market_id: u64) -> Result<()> {
        self.subscribe_authenticated(&format!(
            "account_market/{market_id}/{}",
            self.account_index
        ))
        .await
    }

    pub async fn subscribe_user_stats(&mut self) -> Result<()> {
        self.subscribe(&account_channel("user_stats", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_tx(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("account_tx", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_all_orders(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("account_all_orders", self.account_index)?)
            .await
    }

    pub async fn subscribe_pool_data(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("pool_data", self.account_index)?)
            .await
    }

    pub async fn subscribe_pool_info(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("pool_info", self.account_index)?)
            .await
    }

    pub async fn subscribe_notifications(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("notification", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_orders(&mut self, market_id: u64) -> Result<()> {
        self.subscribe_authenticated(&format!(
            "account_orders/{market_id}/{}",
            self.account_index
        ))
        .await
    }

    pub async fn subscribe_account_all_trades(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("account_all_trades", self.account_index)?)
            .await
    }

    /// Fills grouped by order, trade type and role; entries are cumulative, not deltas.
    pub async fn subscribe_account_aggregated_trades(&mut self) -> Result<()> {
        self.subscribe(&account_channel(
            "account_aggregated_trades",
            self.account_index,
        )?)
        .await
    }

    /// Total live points of the account (Lighter on Robinhood Chain only).
    pub async fn subscribe_live_points(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("live_points", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_all_positions(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel(
            "account_all_positions",
            self.account_index,
        )?)
        .await
    }

    pub async fn subscribe_account_all_assets(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel("account_all_assets", self.account_index)?)
            .await
    }

    pub async fn subscribe_account_spot_avg_entry_prices(&mut self) -> Result<()> {
        self.subscribe_authenticated(&account_channel(
            "account_spot_avg_entry_prices",
            self.account_index,
        )?)
        .await
    }

    pub async fn subscribe_rfq(&mut self) -> Result<()> {
        self.subscribe_authenticated("rfq").await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection.recv_bytes().await
    }
}
