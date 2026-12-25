use std::time::Duration;

use serde_json::{Value, json};

use super::super::signing::{TIMESTAMP_REFUSED, extract_server_time_ms};
use crate::crypto::hmac_sha256_hex;
use crate::http::body_has_error_code;
use crate::server_clock::RestClock;
use crate::ws::{WebSocketConfig, WebSocketConnection};
use crate::{DcexError, Result};

const PRIVATE_WS_URL: &str = "wss://stream.bybit.com/v5/private";
const TRADE_WS_URL: &str = "wss://stream.bybit.com/v5/trade";
const AUTH_PAYLOAD_PREFIX: &str = "GET/realtime";

pub struct BybitPrivateWebSocket {
    connection: WebSocketConnection,
    api_key: String,
    api_secret: String,
    next_request_id: u64,
    authenticated: bool,
    trade_mode: bool,
    timeout: Duration,
    pub(super) clock: RestClock,
}

impl BybitPrivateWebSocket {
    pub fn new(api_key: String, api_secret: String, timeout: Duration) -> Result<Self> {
        Self::with_url(api_key, api_secret, PRIVATE_WS_URL.to_string(), timeout)
    }

    /// Correct the login expiry and trade-order `X-BAPI-TIMESTAMP` headers with this REST time
    /// URL, fetched before the login. The official URLs use Bybit's time endpoint; other URLs
    /// use the local clock unless this is called.
    pub fn with_server_time_url(mut self, url: Option<String>) -> Self {
        self.clock.set_url(url);
        self
    }

    pub fn with_url(
        api_key: String,
        api_secret: String,
        url: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        validate_credential("Bybit API key", &api_key)?;
        validate_credential("Bybit API secret", &api_secret)?;
        let url = url.into();
        let official = [PRIVATE_WS_URL, TRADE_WS_URL].contains(&url.trim_end_matches('/'));
        let official_time_url = official.then(|| {
            use super::super::endpoints::{BASE_URL, TIME_ENDPOINT};
            format!("{BASE_URL}{TIME_ENDPOINT}")
        });
        let trade_mode = url
            .split('?')
            .next()
            .is_some_and(|path| path.ends_with("/v5/trade"));
        Ok(Self {
            connection: WebSocketConnection::new(WebSocketConfig::new(url, timeout)?),
            api_key,
            api_secret,
            next_request_id: 1,
            authenticated: false,
            trade_mode,
            timeout,
            clock: RestClock::new(official_time_url, extract_server_time_ms),
        })
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    /// Whether this connection authenticated; false once it has closed.
    pub fn is_authenticated(&self) -> bool {
        self.authenticated && self.connection.is_connected()
    }

    pub async fn connect(&mut self) -> Result<()> {
        self.connection.connect().await?;
        self.auth().await
    }

    pub async fn auth(&mut self) -> Result<()> {
        self.authenticated = false;
        // The expiry leaves room for a small clock error, so a login still goes out with the
        // local clock when the server time cannot be read.
        let _ = self.clock.sync("Bybit", self.timeout).await;
        let expires = auth_expires_ms(self.clock.now_ms()?);
        let signature = auth_signature(&self.api_secret, expires)?;
        let request_id = self.next_request_id();
        let payload = if self.trade_mode {
            json!({"reqId": request_id, "op": "auth", "args": [self.api_key, expires, signature]})
        } else {
            json!({"req_id": request_id, "op": "auth", "args": [self.api_key, expires, signature]})
        };
        self.connection.send_json(&payload).await?;
        let event = self.connection.recv_json().await?;
        // Bybit does not say when an expired login is the reason, so read its clock again.
        validate_auth_ack(&event).inspect_err(|_| self.clock.refused())?;
        self.authenticated = true;
        Ok(())
    }

    pub async fn close(&mut self) -> Result<()> {
        self.authenticated = false;
        self.connection.close().await
    }

    pub async fn ping(&mut self) -> Result<String> {
        let request_id = self.next_request_id();
        let payload = json!({
            "req_id": request_id,
            "op": "ping",
        });
        self.connection.send_json(&payload).await?;
        Ok(request_id)
    }

    pub async fn subscribe(&mut self, topics: Vec<String>) -> Result<String> {
        if self.trade_mode {
            return Err(DcexError::InvalidInput(
                "Bybit trade WebSocket does not support topic subscriptions; use the private stream for order updates.".to_string(),
            ));
        }
        self.send_topics("subscribe", topics).await
    }

    pub async fn unsubscribe(&mut self, topics: Vec<String>) -> Result<String> {
        if self.trade_mode {
            return Err(DcexError::InvalidInput(
                "Bybit trade WebSocket does not support topic subscriptions.".to_string(),
            ));
        }
        self.send_topics("unsubscribe", topics).await
    }

    pub async fn send_trade_order(&mut self, op: &str, args: Value) -> Result<String> {
        crate::exchanges::input_contracts::validate(
            &args,
            crate::exchanges::input_contracts::endpoint("bybit", op, true),
            "args",
        )?;
        if !self.trade_mode || !self.authenticated {
            return Err(DcexError::InvalidInput(
                "Bybit trade WebSocket must be connected and authenticated.".to_string(),
            ));
        }
        if !matches!(
            op,
            "order.create"
                | "order.amend"
                | "order.cancel"
                | "order.create-batch"
                | "order.amend-batch"
                | "order.cancel-batch"
        ) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Bybit trade operation: {op}"
            )));
        }
        if !args.is_object() {
            return Err(DcexError::InvalidInput(
                "Bybit trade order args must be a JSON object.".to_string(),
            ));
        }
        self.clock.sync("Bybit", self.timeout).await?;
        let request_id = self.next_request_id();
        let payload = json!({
            "reqId": request_id,
            "header": {"X-BAPI-TIMESTAMP": self.clock.now_ms()?.to_string()},
            "op": op,
            "args": [args],
        });
        self.connection.send_json(&payload).await?;
        Ok(request_id)
    }

    pub async fn subscribe_orders(&mut self) -> Result<String> {
        self.subscribe(vec!["order".to_string()]).await
    }

    pub async fn subscribe_executions(&mut self) -> Result<String> {
        self.subscribe(vec!["execution".to_string()]).await
    }

    pub async fn subscribe_positions(&mut self) -> Result<String> {
        self.subscribe(vec!["position".to_string()]).await
    }

    pub async fn subscribe_wallet(&mut self) -> Result<String> {
        self.subscribe(vec!["wallet".to_string()]).await
    }

    pub async fn recv(&mut self) -> Result<Value> {
        serde_json::from_slice(&self.recv_bytes().await?)
            .map_err(|error| DcexError::Decode(format!("failed to decode WebSocket JSON: {error}")))
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        let message = self.connection.recv_bytes().await?;
        if self.trade_mode && body_has_error_code(&message, TIMESTAMP_REFUSED) {
            self.clock.refused();
        }
        Ok(message)
    }

    async fn send_topics(&mut self, op: &str, topics: Vec<String>) -> Result<String> {
        if topics.is_empty() {
            return Err(DcexError::InvalidInput(
                "at least one Bybit private WebSocket topic is required.".to_string(),
            ));
        }
        let op = match op {
            "subscribe" | "unsubscribe" => op,
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Bybit WebSocket operation: {op}"
                )));
            }
        };
        let topics = topics
            .into_iter()
            .map(|topic| normalize_topic(&topic))
            .collect::<Result<Vec<_>>>()?;
        let request_id = self.next_request_id();
        let payload = json!({
            "req_id": request_id,
            "op": op,
            "args": topics,
        });
        self.connection.send_json(&payload).await?;
        Ok(request_id)
    }

    fn next_request_id(&mut self) -> String {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1).max(1);
        id.to_string()
    }
}

/// When a login stops being valid. Bybit refuses one that has expired on arrival.
fn auth_expires_ms(timestamp_ms: u64) -> u64 {
    timestamp_ms + 10_000
}

fn auth_signature(api_secret: &str, expires_ms: u64) -> Result<String> {
    let payload = format!("{AUTH_PAYLOAD_PREFIX}{expires_ms}");
    hmac_sha256_hex(api_secret.as_bytes(), payload.as_bytes())
}

fn normalize_topic(topic: &str) -> Result<String> {
    let topic = topic.trim();
    if topic.is_empty() {
        return Err(DcexError::InvalidInput(
            "Bybit private WebSocket topic must not be empty.".to_string(),
        ));
    }
    // Topics are dotted names such as order.linear, and the P2P streams are
    // p2p_order_open_api and p2p_chat_open_api.
    if !topic
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_'))
    {
        return Err(DcexError::InvalidInput(format!(
            "unsupported Bybit private WebSocket topic: {topic}"
        )));
    }
    Ok(topic.to_string())
}

fn validate_credential(label: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(DcexError::InvalidInput(format!(
            "{label} must not be empty."
        )));
    }
    Ok(())
}

fn validate_auth_ack(event: &Value) -> Result<()> {
    let op = event.get("op").and_then(Value::as_str);
    let success = event.get("success").and_then(Value::as_bool);
    let code = event
        .get("retCode")
        .or_else(|| event.get("ret_code"))
        .or_else(|| event.get("code"))
        .and_then(value_as_string);
    let code_success = code.as_deref().is_some_and(|code| code == "0");
    if op == Some("auth") && (success == Some(true) || (success.is_none() && code_success)) {
        Ok(())
    } else {
        Err(DcexError::Runtime(format!(
            "Bybit WebSocket auth rejected: {event}"
        )))
    }
}

fn value_as_string(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn auth_expires_adds_ten_seconds() {
        assert_eq!(auth_expires_ms(1_700_000_000_000), 1_700_000_010_000);
    }

    #[test]
    fn auth_signature_matches_known_payload() {
        assert_eq!(
            auth_signature("secret", 1_700_000_001_000).expect("signature"),
            "23eb87122b2f700b742777602b09bfd81decc9559bac752cc879747252c1544c"
        );
    }

    #[test]
    fn rejects_invalid_topic() {
        assert!(normalize_topic("order").is_ok());
        assert!(normalize_topic("execution.fast.linear").is_ok());
        assert_eq!(
            normalize_topic(" p2p_order_open_api ").expect("P2P order stream"),
            "p2p_order_open_api"
        );
        assert_eq!(
            normalize_topic("p2p_chat_open_api").expect("P2P chat stream"),
            "p2p_chat_open_api"
        );
        assert_eq!(
            normalize_topic("fiat.compliance.appeal").expect("appeal status stream"),
            "fiat.compliance.appeal"
        );
        assert!(normalize_topic("bad/topic").is_err());
        assert!(normalize_topic("bad topic").is_err());
    }

    #[test]
    fn validates_auth_ack() {
        assert!(validate_auth_ack(&json!({"op": "auth", "success": true})).is_ok());
        assert!(validate_auth_ack(&json!({"op": "auth", "retCode": 0})).is_ok());
        assert!(validate_auth_ack(&json!({"op": "auth", "success": false})).is_err());
        assert!(validate_auth_ack(&json!({"op": "subscribe", "success": true})).is_err());
    }
}
