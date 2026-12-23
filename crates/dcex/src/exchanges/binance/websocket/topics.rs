//! Signed topic streams at `wss://api.binance.com/sapi/wss`: Binance announcements
//! (`com_announcement_en`) and prediction trading (`web3_prediction_*`).

use std::time::Duration;

use serde_json::{Value, json};

use crate::crypto::hmac_sha256_hex;
use crate::exchange::unix_timestamp_ms;
use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

const TOPIC_WS_URL: &str = "wss://api.binance.com/sapi/wss";
/// Binance accepts at most 60000.
const RECV_WINDOW_MS: u64 = 30_000;

/// Binance closes the connection when it gets no ping for a minute, so call [`Self::ping`]
/// every 30 seconds. It also closes one that sends more than 5 messages a second, and any
/// connection after 24 hours. `connect` signs a new URL each time; subscriptions belong to
/// the connection, so subscribe again after reconnecting.
pub struct BinanceTopicWebSocket {
    api_key: String,
    api_secret: String,
    url: String,
    timeout: Duration,
    connection: Option<WebSocketConnection>,
}

impl BinanceTopicWebSocket {
    pub fn new(api_key: String, api_secret: String, timeout: Duration) -> Result<Self> {
        Self::with_url(api_key, api_secret, TOPIC_WS_URL, timeout)
    }

    pub fn with_url(
        api_key: String,
        api_secret: String,
        url: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        for (label, value) in [("key", &api_key), ("secret", &api_secret)] {
            if value.trim().is_empty() {
                return Err(DcexError::InvalidInput(format!(
                    "Binance API {label} must not be empty."
                )));
            }
        }
        let url = url.into().trim().trim_end_matches('/').to_string();
        // Validates the URL and the timeout before the first connection.
        WebSocketConfig::new(url.clone(), timeout)?;
        Ok(Self {
            api_key,
            api_secret,
            url,
            timeout,
            connection: None,
        })
    }

    /// The endpoint, without the signed query.
    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn is_connected(&self) -> bool {
        self.connection
            .as_ref()
            .is_some_and(WebSocketConnection::is_connected)
    }

    pub async fn connect(&mut self) -> Result<()> {
        if self.is_connected() {
            return Ok(());
        }
        let mut nonce = [0_u8; 16];
        getrandom::getrandom(&mut nonce).map_err(|error| DcexError::Runtime(error.to_string()))?;
        let query = signed_query(&self.api_secret, &hex::encode(nonce), unix_timestamp_ms()?)?;
        let mut connection = WebSocketConnection::new(WebSocketConfig::new(
            format!("{}?{query}", self.url),
            self.timeout,
        )?);
        connection
            .connect_with_headers(vec![("X-MBX-APIKEY".to_string(), self.api_key.clone())])
            .await?;
        self.connection = Some(connection);
        Ok(())
    }

    pub async fn close(&mut self) -> Result<()> {
        match self.connection.take() {
            Some(mut connection) => connection.close().await,
            None => Ok(()),
        }
    }

    pub async fn ping(&mut self) -> Result<()> {
        self.connection_mut()?.send_ping(Vec::new()).await
    }

    /// Topics: `com_announcement_en`, `web3_prediction_orderbook_<marketId>` and the
    /// `web3_prediction_pm_*` account notifications. The reply is a `COMMAND` message.
    pub async fn subscribe(&mut self, topics: Vec<String>) -> Result<()> {
        self.send_command("SUBSCRIBE", &topics).await
    }

    pub async fn unsubscribe(&mut self, topics: Vec<String>) -> Result<()> {
        self.send_command("UNSUBSCRIBE", &topics).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        self.connection_mut()?.recv_json().await
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        self.connection_mut()?.recv_bytes().await
    }

    async fn send_command(&mut self, command: &str, topics: &[String]) -> Result<()> {
        let value = join_topics(topics)?;
        self.connection_mut()?
            .send_json(&json!({"command": command, "value": value}))
            .await
    }

    fn connection_mut(&mut self) -> Result<&mut WebSocketConnection> {
        self.connection.as_mut().ok_or_else(|| {
            DcexError::InvalidInput("WebSocket is not connected; call connect first.".to_string())
        })
    }
}

/// The parameters are in alphabetical order, which is also the order they are sent in: the
/// docs describe the signed payload both ways, and this query satisfies both.
fn signed_query(api_secret: &str, random: &str, timestamp_ms: u64) -> Result<String> {
    let query = format!("random={random}&recvWindow={RECV_WINDOW_MS}&timestamp={timestamp_ms}");
    let signature = hmac_sha256_hex(api_secret.as_bytes(), query.as_bytes())?;
    Ok(format!("{query}&signature={signature}"))
}

fn join_topics(topics: &[String]) -> Result<String> {
    if topics.is_empty() {
        return Err(DcexError::InvalidInput(
            "at least one topic is required.".to_string(),
        ));
    }
    for topic in topics {
        if topic.is_empty()
            || !topic
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Err(DcexError::InvalidInput(format!(
                "invalid Binance topic: {topic:?}"
            )));
        }
    }
    Ok(topics.join("|"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ws::test_peer::TestPeer;

    #[test]
    fn signs_the_query_it_sends() {
        let query = signed_query("secret", "abc", 1_753_244_327_210).expect("query");
        let (payload, signature) = query.split_once("&signature=").expect("signature");
        assert_eq!(
            payload,
            "random=abc&recvWindow=30000&timestamp=1753244327210"
        );
        assert_eq!(
            signature,
            hmac_sha256_hex(b"secret", payload.as_bytes()).expect("hmac")
        );
    }

    #[test]
    fn rejects_unusable_input() {
        let timeout = Duration::from_secs(1);
        assert!(BinanceTopicWebSocket::new(" ".into(), "s".into(), timeout).is_err());
        assert!(BinanceTopicWebSocket::new("k".into(), String::new(), timeout).is_err());
        for topics in [vec![], vec![""], vec!["a|b"], vec!["a b"]] {
            let topics: Vec<String> = topics.into_iter().map(String::from).collect();
            assert!(join_topics(&topics).is_err(), "{topics:?}");
        }
    }

    #[tokio::test]
    async fn connects_signed_and_subscribes_by_command() {
        let mut peer = TestPeer::start().await;
        let mut client = BinanceTopicWebSocket::with_url(
            "key".into(),
            "secret".into(),
            format!("{}/sapi/wss", peer.url),
            Duration::from_secs(5),
        )
        .expect("client");
        assert!(
            client
                .subscribe(vec!["com_announcement_en".into()])
                .await
                .is_err()
        );

        client.connect().await.expect("connect");
        let handshake = peer.next_handshake().await;
        assert_eq!(handshake.header("x-mbx-apikey"), Some("key"));
        let (path, query) = handshake.path.split_once('?').expect("query");
        assert_eq!(path, "/sapi/wss");
        let (payload, signature) = query.split_once("&signature=").expect("signature");
        assert_eq!(
            signature,
            hmac_sha256_hex(b"secret", payload.as_bytes()).expect("hmac")
        );

        client
            .subscribe(vec![
                "com_announcement_en".into(),
                "web3_prediction_orderbook_8859231".into(),
            ])
            .await
            .expect("subscribe");
        assert_eq!(
            peer.next_json().await,
            json!({
                "command": "SUBSCRIBE",
                "value": "com_announcement_en|web3_prediction_orderbook_8859231",
            })
        );
        client
            .unsubscribe(vec!["com_announcement_en".into()])
            .await
            .expect("unsubscribe");
        assert_eq!(
            peer.next_json().await,
            json!({"command": "UNSUBSCRIBE", "value": "com_announcement_en"})
        );

        let reply = json!({"type": "COMMAND", "data": "SUCCESS", "subType": "SUBSCRIBE"});
        peer.push_json(&reply);
        assert_eq!(client.recv().await.expect("reply"), reply);

        // A new connection signs a new query instead of replaying the old one.
        client.close().await.expect("close");
        client.connect().await.expect("reconnect");
        assert_ne!(peer.next_handshake().await.path, handshake.path);
    }
}
