use serde_json::{Map, Number, Value};

use crate::{DcexError, Result};

pub(super) struct MexcParams(Vec<(String, String)>);

impl MexcParams {
    pub(super) fn from_pairs(params: Vec<(String, String)>) -> Self {
        Self(params)
    }

    pub(super) fn into_inner(self) -> Vec<(String, String)> {
        self.0
    }

    pub(super) fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn required(&self, key: &str) -> Result<&str> {
        self.get(key)
            .ok_or_else(|| DcexError::InvalidInput(format!("missing required parameter: {key}")))
    }

    pub(super) fn only(&self, keys: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(key, _)| keys.contains(&key.as_str()))
            .cloned()
            .collect()
    }

    pub(super) fn body(
        &self,
        keys: &[&str],
        number_keys: &[&str],
        bool_keys: &[&str],
    ) -> Result<Map<String, Value>> {
        keys.iter()
            .filter_map(|key| {
                self.get(key).map(|value| {
                    let value =
                        body_value(value, number_keys.contains(key), bool_keys.contains(key));
                    if bool_keys.contains(key) && !value.is_boolean() {
                        // Never forward a boolean field as a JSON string the exchange may
                        // misread; reject it before any request.
                        return Err(DcexError::InvalidInput(format!(
                            "MEXC parameter {key} must be a boolean (true or false)"
                        )));
                    }
                    Ok(((*key).to_string(), value))
                })
            })
            .collect()
    }

    pub(super) fn json_required(&self, key: &str) -> Result<Value> {
        serde_json::from_str(self.required(key)?).map_err(|error| {
            DcexError::InvalidInput(format!("invalid JSON parameter {key}: {error}"))
        })
    }

    pub(super) fn ensure_allowed(&self, keys: &[&str]) -> Result<()> {
        if let Some((key, _)) = self.0.iter().find(|(key, _)| !keys.contains(&key.as_str())) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported MEXC parameter: {key}"
            )));
        }
        Ok(())
    }
}

pub(super) fn exchange_symbol_fallback(product_symbol: &str, separator: &str) -> Result<String> {
    let parts = product_symbol.split('-').collect::<Vec<_>>();
    if parts.len() < 3 {
        return Ok(product_symbol.to_string());
    }
    if parts.iter().any(|part| part.is_empty()) {
        return Err(DcexError::InvalidInput(
            "mexc product symbol must not contain empty components".into(),
        ));
    }
    let symbol = match parts.as_slice() {
        [base, quote, "SPOT"] if separator.is_empty() => format!("{base}{quote}"),
        _ => return Err(DcexError::InvalidInput(
            "cannot safely resolve mexc product symbol; load the product table or pass the official exchange symbol".into(),
        )),
    };
    Ok(symbol)
}

pub(super) fn insert_optional_string(
    body: &mut Map<String, Value>,
    key: &str,
    value: Option<&str>,
) {
    if let Some(value) = value {
        body.insert(key.to_string(), Value::String(value.to_string()));
    }
}

pub(super) fn insert_number(body: &mut Map<String, Value>, key: &str, value: i64) {
    body.insert(key.to_string(), Value::Number(Number::from(value)));
}

pub(super) fn require_one_identifier(params: &MexcParams, keys: &[&str]) -> Result<()> {
    if keys.iter().any(|key| {
        params
            .get(key)
            .is_some_and(|value| !value.trim().is_empty())
    }) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "one of {} is required",
        keys.join(", ")
    )))
}

pub(super) fn require_paired(params: &MexcParams, first: &str, second: &str) -> Result<()> {
    if params.get(first).is_some() == params.get(second).is_some() {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "MEXC parameters {first} and {second} must be provided together"
    )))
}

pub(super) fn validate_u64_range(
    params: &MexcParams,
    key: &str,
    minimum: u64,
    maximum: u64,
) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    let parsed = value
        .parse::<u64>()
        .map_err(|_| DcexError::InvalidInput(format!("MEXC parameter {key} must be an integer")))?;
    if !(minimum..=maximum).contains(&parsed) {
        return Err(DcexError::InvalidInput(format!(
            "MEXC parameter {key} must be between {minimum} and {maximum}"
        )));
    }
    Ok(())
}

pub(super) fn validate_enum(params: &MexcParams, key: &str, allowed: &[&str]) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    if allowed.contains(&value) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "unsupported MEXC {key}: {value}"
    )))
}

/// `clientTranId` is a 32-character alphanumeric string.
pub(super) fn validate_client_tran_id(params: &MexcParams) -> Result<()> {
    match params.get("clientTranId") {
        Some(id) if id.len() != 32 || !id.chars().all(|c| c.is_ascii_alphanumeric()) => Err(
            DcexError::InvalidInput("MEXC clientTranId must be 32 ASCII letters or digits".into()),
        ),
        _ => Ok(()),
    }
}

pub(super) fn add_pagination_defaults(query: &mut Vec<(String, String)>) {
    if !query.iter().any(|(key, _)| key == "page_num") {
        query.push(("page_num".to_string(), "1".to_string()));
    }
    if !query.iter().any(|(key, _)| key == "page_size") {
        query.push(("page_size".to_string(), "20".to_string()));
    }
}

pub(super) fn body_value(value: &str, number: bool, boolean: bool) -> Value {
    if boolean {
        return match value {
            "true" | "True" | "TRUE" | "1" => Value::Bool(true),
            "false" | "False" | "FALSE" | "0" => Value::Bool(false),
            _ => Value::String(value.to_string()),
        };
    }
    if number {
        if let Ok(value) = value.parse::<i64>() {
            return Value::Number(Number::from(value));
        }
        if let Ok(value) = value.parse::<f64>()
            && let Some(number) = Number::from_f64(value)
        {
            return Value::Number(number);
        }
    }
    Value::String(value.to_string())
}

pub(in crate::exchanges::mexc) fn invalid(message: impl std::fmt::Display) -> crate::DcexError {
    crate::DcexError::InvalidInput(format!("MEXC: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_body_fields_reject_non_booleans() {
        let params = |value: &str| {
            MexcParams::from_pairs(vec![("reduceOnly".to_string(), value.to_string())])
        };
        let body = params("true")
            .body(&["reduceOnly"], &[], &["reduceOnly"])
            .expect("bool");
        assert_eq!(body["reduceOnly"], Value::Bool(true));
        for invalid in ["yes", "2", ""] {
            assert!(
                params(invalid)
                    .body(&["reduceOnly"], &[], &["reduceOnly"])
                    .is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn requires_one_cancel_identifier() {
        let empty = MexcParams::from_pairs(Vec::new());
        assert!(require_one_identifier(&empty, &["orderId", "origClientOrderId"]).is_err());

        let order_id = MexcParams::from_pairs(vec![("orderId".to_string(), "1".to_string())]);
        assert!(require_one_identifier(&order_id, &["orderId", "origClientOrderId"]).is_ok());

        let blank = MexcParams::from_pairs(vec![("orderId".to_string(), " ".to_string())]);
        assert!(require_one_identifier(&blank, &["orderId", "origClientOrderId"]).is_err());
    }
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    crate::exchanges::symbol_tests::check("mexc", |symbol, mode| {
        exchange_symbol_fallback(symbol, if mode == "spot" { "" } else { "_" })
    });
}
