use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::error::{Error as WsError, ProtocolError};
use tokio_tungstenite::tungstenite::http::header::{HeaderName, HeaderValue};
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::{DcexError, Result};

type TungsteniteStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Clone, Debug, PartialEq)]
pub struct WebSocketConfig {
    pub url: String,
    pub timeout: Duration,
}

impl WebSocketConfig {
    pub fn new(url: impl Into<String>, timeout: Duration) -> Result<Self> {
        let url = url.into();
        if url.trim().is_empty() {
            return Err(DcexError::InvalidInput(
                "WebSocket URL must not be empty.".to_string(),
            ));
        }
        if timeout.is_zero() {
            return Err(DcexError::InvalidInput(
                "WebSocket timeout must be greater than zero.".to_string(),
            ));
        }
        Ok(Self { url, timeout })
    }
}

pub struct WebSocketConnection {
    config: WebSocketConfig,
    stream: Option<TungsteniteStream>,
}

impl WebSocketConnection {
    pub fn new(config: WebSocketConfig) -> Self {
        Self {
            config,
            stream: None,
        }
    }

    pub fn config(&self) -> &WebSocketConfig {
        &self.config
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    pub async fn connect(&mut self) -> Result<()> {
        self.connect_with_headers(Vec::new()).await
    }

    pub async fn connect_with_headers(&mut self, headers: Vec<(String, String)>) -> Result<()> {
        if self.stream.is_some() {
            return Ok(());
        }
        let url = self.config.url.clone();
        let mut request = url.as_str().into_client_request().map_err(|error| {
            DcexError::InvalidInput(format!("invalid WebSocket request: {error}"))
        })?;
        for (name, value) in headers {
            let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|error| {
                DcexError::InvalidInput(format!("invalid WebSocket header name {name}: {error}"))
            })?;
            let header_value = HeaderValue::from_str(&value).map_err(|error| {
                DcexError::InvalidInput(format!(
                    "invalid WebSocket header value for {name}: {error}"
                ))
            })?;
            request.headers_mut().insert(header_name, header_value);
        }
        let connect_result = timeout(self.config.timeout, connect_async(request))
            .await
            .map_err(|_| DcexError::Transport(format!("WebSocket connect timed out: {url}")))?;
        let (stream, _) = connect_result
            .map_err(|error| DcexError::Transport(format!("WebSocket connect failed: {error}")))?;
        self.stream = Some(stream);
        Ok(())
    }

    pub async fn send_json(&mut self, value: &Value) -> Result<()> {
        let payload = serde_json::to_string(value).map_err(|error| {
            DcexError::Decode(format!("failed to encode WebSocket JSON: {error}"))
        })?;
        self.send_text(payload).await
    }

    pub async fn send_text(&mut self, payload: impl Into<String>) -> Result<()> {
        self.send(Message::Text(payload.into().into()), "send")
            .await
    }

    pub async fn send_ping(&mut self, payload: impl Into<Vec<u8>>) -> Result<()> {
        self.send(Message::Ping(payload.into().into()), "ping send")
            .await
    }

    /// Send one frame. A failed send leaves the connection closed, so `connect` dials
    /// again; a send that times out keeps it.
    async fn send(&mut self, message: Message, action: &str) -> Result<()> {
        let timeout_duration = self.config.timeout;
        let stream = self.stream_mut()?;
        let sent = timeout(timeout_duration, stream.send(message))
            .await
            .map_err(|_| DcexError::Transport(format!("WebSocket {action} timed out.")))?;
        sent.map_err(|error| {
            self.stream = None;
            DcexError::Transport(format!("WebSocket {action} failed: {error}"))
        })
    }

    pub async fn recv_json(&mut self) -> Result<Value> {
        let payload = self.recv_text().await?;
        serde_json::from_str(&payload)
            .map_err(|error| DcexError::Decode(format!("failed to decode WebSocket JSON: {error}")))
    }

    /// The next JSON message, skipping bare text heartbeats such as the `pong` some exchanges
    /// send in reply to an application-level `ping`.
    pub async fn recv_json_skipping(&mut self, heartbeats: &[&str]) -> Result<Value> {
        loop {
            let payload = self.recv_text().await?;
            if heartbeats.contains(&payload.trim()) {
                continue;
            }
            return serde_json::from_str(&payload).map_err(|error| {
                DcexError::Decode(format!("failed to decode WebSocket JSON: {error}"))
            });
        }
    }

    pub async fn recv_bytes(&mut self) -> Result<Vec<u8>> {
        Ok(self.recv_data().await?.into_data().to_vec())
    }

    pub async fn recv_text(&mut self) -> Result<String> {
        match self.recv_data().await? {
            Message::Text(payload) => Ok(payload.to_string()),
            message => String::from_utf8(message.into_data().to_vec()).map_err(|error| {
                DcexError::Decode(format!("failed to decode WebSocket binary text: {error}"))
            }),
        }
    }

    /// The next text or binary frame, answering pings on the way. A connection the peer
    /// ended, cleanly or not, is left closed so `connect` dials again; a receive that
    /// times out keeps it open.
    async fn recv_data(&mut self) -> Result<Message> {
        loop {
            let timeout_duration = self.config.timeout;
            let stream = self.stream_mut()?;
            let next = timeout(timeout_duration, stream.next())
                .await
                .map_err(|_| DcexError::Transport("WebSocket receive timed out.".to_string()))?;
            let message = match next {
                Some(Ok(message)) => message,
                Some(Err(error)) => {
                    self.stream = None;
                    return Err(DcexError::Transport(format!(
                        "WebSocket receive failed: {error}"
                    )));
                }
                None => {
                    self.stream = None;
                    return Err(DcexError::Transport(
                        "WebSocket connection closed.".to_string(),
                    ));
                }
            };

            match message {
                Message::Text(_) | Message::Binary(_) => return Ok(message),
                Message::Ping(payload) => self.send(Message::Pong(payload), "pong send").await?,
                Message::Pong(_) | Message::Frame(_) => {}
                Message::Close(_) => {
                    self.stream = None;
                    return Err(DcexError::Transport(
                        "WebSocket connection closed.".to_string(),
                    ));
                }
            }
        }
    }

    pub async fn close(&mut self) -> Result<()> {
        if let Some(mut stream) = self.stream.take() {
            let closed = timeout(self.config.timeout, stream.close(None))
                .await
                .map_err(|_| DcexError::Transport("WebSocket close timed out.".to_string()))?;
            match closed {
                // The peer or the network already ended the connection: it is closed.
                Ok(())
                | Err(
                    WsError::ConnectionClosed
                    | WsError::AlreadyClosed
                    | WsError::Io(_)
                    | WsError::Protocol(ProtocolError::ResetWithoutClosingHandshake),
                ) => {}
                Err(error) => {
                    return Err(DcexError::Transport(format!(
                        "WebSocket close failed: {error}"
                    )));
                }
            }
        }
        Ok(())
    }

    fn stream_mut(&mut self) -> Result<&mut TungsteniteStream> {
        self.stream.as_mut().ok_or_else(|| {
            DcexError::InvalidInput("WebSocket is not connected; call connect first.".to_string())
        })
    }
}
