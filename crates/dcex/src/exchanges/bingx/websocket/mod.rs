use std::io::Read;

use flate2::read::GzDecoder;
use serde_json::Value;

use crate::{DcexError, Result};

mod private;
#[cfg(test)]
mod private_tests;
mod public;
#[cfg(test)]
mod public_tests;

pub use private::BingxPrivateWebSocket;
pub use public::BingxPublicWebSocket;

pub(super) fn decode_event(payload: Vec<u8>) -> Result<Value> {
    let text = decode_event_text(&payload)?;
    parse_event_text(&text)
}

pub(super) fn decode_event_bytes(payload: Vec<u8>) -> Result<Vec<u8>> {
    let text = decode_event_text(&payload)?;
    let trimmed = text.trim();
    if matches!(trimmed, "Pong" | "pong") {
        serde_json::to_vec(trimmed)
            .map_err(|error| DcexError::Decode(format!("failed to encode BingX pong: {error}")))
    } else {
        Ok(text.into_bytes())
    }
}

/// BingX's heartbeat: Swap sends the text `Ping`, Spot sends `{"ping": "<id>", "time":
/// "<time>"}`. The official demos answer either with the text `Pong`.
pub(super) fn is_application_ping(value: &Value) -> bool {
    match value {
        Value::String(text) => text.eq_ignore_ascii_case("ping"),
        Value::Object(object) => is_json_ping(object),
        _ => false,
    }
}

pub(super) fn is_application_ping_text(text: &str) -> bool {
    let text = text.trim();
    text.eq_ignore_ascii_case("ping")
        || (text.starts_with('{')
            && text.contains("\"ping\"")
            && serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|value| value.as_object().map(is_json_ping))
                .unwrap_or(false))
}

fn is_json_ping(object: &serde_json::Map<String, Value>) -> bool {
    object.get("ping").is_some_and(Value::is_string)
        && object
            .keys()
            .all(|key| matches!(key.as_str(), "ping" | "time"))
}

fn decode_event_text(payload: &[u8]) -> Result<String> {
    // gzip frames report their own inflate or UTF-8 failure instead of a text error.
    if payload.starts_with(&[0x1f, 0x8b]) {
        return gunzip(payload);
    }
    std::str::from_utf8(payload)
        .map(str::to_string)
        .map_err(|error| {
            DcexError::Decode(format!(
                "failed to decode BingX WebSocket text payload: {error}"
            ))
        })
}

fn parse_event_text(text: &str) -> Result<Value> {
    let text = text.trim();
    if matches!(text, "Ping" | "ping" | "Pong" | "pong") {
        return Ok(Value::String(text.to_string()));
    }
    serde_json::from_str(text).map_err(|error| {
        DcexError::Decode(format!("failed to decode BingX WebSocket JSON: {error}"))
    })
}

fn gunzip(payload: &[u8]) -> Result<String> {
    let mut decoder = GzDecoder::new(payload);
    let mut output = Vec::new();
    decoder.read_to_end(&mut output).map_err(|error| {
        DcexError::Decode(format!(
            "failed to inflate BingX WebSocket payload: {error}"
        ))
    })?;
    String::from_utf8(output).map_err(|error| {
        DcexError::Decode(format!(
            "failed to decode BingX WebSocket inflated payload: {error}"
        ))
    })
}

pub(super) fn normalize_data_type(data_type: &str) -> Result<String> {
    let data_type = data_type.trim();
    if data_type.is_empty() {
        return Err(DcexError::InvalidInput(
            "BingX WebSocket dataType must not be empty.".to_string(),
        ));
    }
    if !data_type.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '@' | '.')
    }) {
        return Err(DcexError::InvalidInput(format!(
            "unsupported BingX WebSocket dataType: {data_type}"
        )));
    }
    Ok(data_type.to_string())
}

pub(super) fn validate_credential(label: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(DcexError::InvalidInput(format!(
            "{label} must not be empty."
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::GzEncoder;
    use serde_json::json;

    use super::*;

    #[test]
    fn decodes_text_gzip_and_ping() {
        assert_eq!(
            decode_event(br#"{"code":0,"dataType":"BTC-USDT@trade"}"#.to_vec()).expect("json"),
            json!({"code": 0, "dataType": "BTC-USDT@trade"})
        );
        assert_eq!(
            decode_event(b"Ping".to_vec()).expect("ping"),
            Value::String("Ping".to_string())
        );

        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(br#"{"code":0,"dataType":"BTC-USDT@kline_1m"}"#)
            .expect("write");
        let compressed = encoder.finish().expect("finish");
        assert_eq!(
            decode_event(compressed).expect("gzip"),
            json!({"code": 0, "dataType": "BTC-USDT@kline_1m"})
        );
    }

    #[test]
    fn recognizes_text_and_spot_json_heartbeats() {
        let spot =
            r#"{"ping":"6003cd65d1db4b959f750f1e7bef0ef7","time":"2026-11-24T21:52:44.378+0800"}"#;
        assert!(is_application_ping_text(spot));
        assert!(is_application_ping(&serde_json::from_str(spot).unwrap()));
        assert!(is_application_ping_text(" Ping "));
        assert!(is_application_ping(&json!("ping")));
        // Events that merely mention ping stay events.
        for event in [
            json!({"ping": "abc", "data": {}}),
            json!({"ping": 1, "time": "t"}),
            json!({"dataType": "BTC-USDT@trade", "data": {"ping": "x"}}),
        ] {
            assert!(!is_application_ping(&event), "{event}");
            assert!(!is_application_ping_text(&event.to_string()), "{event}");
        }
    }

    #[test]
    fn normalizes_symbols_and_data_types() {
        assert!(normalize_data_type("BTC-USDT@kline_1m").is_ok());
        assert!(normalize_data_type("BTC USDT@trade").is_err());
    }
}
