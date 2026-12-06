use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::lighter::{
    api_public_key, auth_token, sign_transaction_payload, validate_api_private_key,
};
use crate::{DcexError, Result};

const DEFAULT_TX_EXPIRY_MS: u64 = 590_000;
const DEFAULT_ORDER_EXPIRY_MS: u64 = 28 * 24 * 60 * 60 * 1000;

/// A 32-byte ECDSA or 40-byte Schnorr API private key from hex, with or without `0x`.
pub(super) fn normalize_private_key(private_key: &str) -> Result<Vec<u8>> {
    let normalized = private_key.strip_prefix("0x").unwrap_or(private_key);
    let bytes = hex::decode(normalized).map_err(|error| {
        DcexError::InvalidInput(format!(
            "Lighter API private key must be hexadecimal: {error}"
        ))
    })?;
    validate_api_private_key(&bytes)?;
    Ok(bytes)
}

pub(super) fn private_key_for(keys: &BTreeMap<u64, Vec<u8>>, api_key_index: u64) -> Result<&[u8]> {
    if api_key_index == 255 {
        if keys.len() != 1 {
            return Err(DcexError::InvalidInput(
                "Lighter API key index is ambiguous.".to_string(),
            ));
        }
        return keys.values().next().map(Vec::as_slice).ok_or_else(|| {
            DcexError::InvalidInput("missing Lighter API private key.".to_string())
        });
    }
    keys.get(&api_key_index).map(Vec::as_slice).ok_or_else(|| {
        DcexError::InvalidInput(format!(
            "Lighter API key index {api_key_index} is not configured."
        ))
    })
}

pub(super) fn public_key_hex(private_key: &[u8]) -> Result<String> {
    Ok(hex::encode(api_public_key(private_key)?))
}

pub(super) fn create_auth_token(
    account_index: u64,
    api_key_index: u64,
    private_key: &[u8],
    deadline: Option<u64>,
) -> Result<String> {
    let deadline = deadline.unwrap_or(600);
    let timestamp = unix_timestamp_secs()?;
    let expiry = deadline + timestamp;
    auth_token(
        expiry,
        account_index,
        api_key_index,
        private_key,
        &schnorr_nonce(private_key)?,
    )
}

pub(super) fn expiry_ms() -> Result<u64> {
    Ok(unix_timestamp_ms()? + DEFAULT_TX_EXPIRY_MS)
}

pub(super) fn order_expiry_ms() -> Result<u64> {
    Ok(unix_timestamp_ms()? + DEFAULT_ORDER_EXPIRY_MS)
}

pub(super) fn attributes(
    integrator_account_index: u64,
    integrator_taker_fee: u64,
    integrator_maker_fee: u64,
    skip_nonce: u64,
    cancel_all_market_index: u64,
    self_trade_behavior_mode: u64,
    self_trade_equality_mode: u64,
) -> Result<Vec<(u64, u64)>> {
    const MAX_ACCOUNT_INDEX: u64 = (1 << 48) - 2;
    const FEE_TICK: u64 = 1_000_000;
    if integrator_account_index > MAX_ACCOUNT_INDEX {
        return Err(DcexError::InvalidInput(
            "Lighter integrator_account_index is outside the valid range".to_string(),
        ));
    }
    if integrator_taker_fee > FEE_TICK || integrator_maker_fee > FEE_TICK {
        return Err(DcexError::InvalidInput(
            "Lighter integrator fees must be between 0 and 1000000".to_string(),
        ));
    }
    if (integrator_taker_fee != 0 || integrator_maker_fee != 0) && integrator_account_index == 0 {
        return Err(DcexError::InvalidInput(
            "Lighter integrator_account_index is required for non-zero integrator fees".to_string(),
        ));
    }
    if skip_nonce > 1 {
        return Err(DcexError::InvalidInput(
            "Lighter skip_nonce must be 0 or 1".to_string(),
        ));
    }
    // lighter-go tx_attributes: CancelAllMarketIndex spans 0..=MaxMarketIndex, nil 255.
    if cancel_all_market_index > (1 << 15) - 1 {
        return Err(DcexError::InvalidInput(
            "Lighter cancel_all_market_index must be between 0 and 32767".to_string(),
        ));
    }
    if self_trade_behavior_mode > 3 {
        return Err(DcexError::InvalidInput(
            "Lighter self_trade_behavior_mode must be between 0 and 3".to_string(),
        ));
    }
    if self_trade_equality_mode > 1 {
        return Err(DcexError::InvalidInput(
            "Lighter self_trade_equality_mode must be 0 or 1".to_string(),
        ));
    }
    let has_self_trade_spec = self_trade_behavior_mode != 0 || self_trade_equality_mode != 0;
    let has_fees = integrator_taker_fee != 0 || integrator_maker_fee != 0;
    if has_self_trade_spec && has_fees {
        return Err(DcexError::InvalidInput(
            "Lighter self-trade settings cannot be combined with non-zero integrator fees"
                .to_string(),
        ));
    }
    if self_trade_behavior_mode == 3 && self_trade_equality_mode == 1 {
        return Err(DcexError::InvalidInput(
            "Lighter self-trade reduce mode cannot use master-account equality".to_string(),
        ));
    }
    let mut result = Vec::new();
    if integrator_account_index != 0 {
        result.push((1, integrator_account_index));
    }
    if integrator_taker_fee != 0 {
        result.push((2, integrator_taker_fee));
    }
    if integrator_maker_fee != 0 {
        result.push((3, integrator_maker_fee));
    }
    if skip_nonce == 1 {
        result.push((4, 1));
    }
    if cancel_all_market_index != 255 {
        result.push((5, cancel_all_market_index));
    }
    if self_trade_behavior_mode != 0 {
        result.push((6, self_trade_behavior_mode));
    }
    if self_trade_equality_mode != 0 {
        result.push((7, self_trade_equality_mode));
    }
    Ok(result)
}

pub(super) fn sign_payload(
    tx_type: u64,
    values: Vec<i128>,
    payload: Value,
    attributes: Vec<(u64, u64)>,
    private_key: &[u8],
) -> Result<(u64, String, String)> {
    let payload_json =
        serde_json::to_vec(&payload).map_err(|error| DcexError::Decode(error.to_string()))?;
    let (tx_info, tx_hash) = sign_transaction_payload(
        &values,
        &attributes,
        &payload_json,
        private_key,
        &schnorr_nonce(private_key)?,
    )?;
    let tx_info =
        String::from_utf8(tx_info).map_err(|error| DcexError::Decode(error.to_string()))?;
    Ok((tx_type, tx_info, hex::encode(tx_hash)))
}

pub(super) fn encode_params(params: &[(String, String)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(
            params
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        )
        .finish()
}

pub(super) const fn http_method_name(method: crate::http::HttpMethod) -> &'static str {
    match method {
        crate::http::HttpMethod::Delete => "DELETE",
        crate::http::HttpMethod::Get => "GET",
        crate::http::HttpMethod::Patch => "PATCH",
        crate::http::HttpMethod::Post => "POST",
        crate::http::HttpMethod::Put => "PUT",
    }
}

pub(super) fn json_value_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        _ => value.to_string(),
    }
}

/// A fresh Schnorr nonce scalar for a 40-byte key; ECDSA keys need none (RFC 6979).
fn schnorr_nonce(private_key: &[u8]) -> Result<Vec<u8>> {
    if private_key.len() == 40 {
        Ok(random_scalar_bytes()?.to_vec())
    } else {
        Ok(Vec::new())
    }
}

fn random_scalar_bytes() -> Result<[u8; 40]> {
    for _ in 0..8 {
        let mut bytes = [0u8; 40];
        getrandom::getrandom(&mut bytes).map_err(|error| DcexError::Runtime(error.to_string()))?;
        if crate::lighter::scalar_from_bytes(&bytes, "Lighter nonce scalar").is_ok() {
            return Ok(bytes);
        }
    }
    Err(DcexError::Runtime(
        "failed to generate a valid Lighter nonce scalar".to_string(),
    ))
}

fn unix_timestamp_ms() -> Result<u64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| DcexError::Runtime(error.to_string()))?;
    u64::try_from(duration.as_millis()).map_err(|error| DcexError::Runtime(error.to_string()))
}

fn unix_timestamp_secs() -> Result<u64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| DcexError::Runtime(error.to_string()))?;
    Ok(duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_current_transaction_attributes() {
        assert_eq!(
            attributes(12, 0, 0, 1, 255, 2, 1).expect("attributes"),
            vec![(1, 12), (4, 1), (6, 2), (7, 1)]
        );
        assert_eq!(
            attributes(0, 0, 0, 1, 42, 0, 0).expect("cancel attributes"),
            vec![(4, 1), (5, 42)]
        );
        assert!(attributes(12, 1, 0, 0, 255, 2, 0).is_err());
        assert!(attributes(0, 0, 0, 0, 255, 3, 1).is_err());
    }
}
