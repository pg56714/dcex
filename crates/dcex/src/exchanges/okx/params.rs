use serde_json::{Map, Value};

use crate::{DcexError, Result};

pub(super) struct OkxParams(Vec<(String, String)>);

impl OkxParams {
    pub(super) fn from_pairs(params: Vec<(String, String)>) -> Self {
        Self(params)
    }

    pub(super) fn pairs(&self) -> &[(String, String)] {
        &self.0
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

    /// Rejects any parameter outside `keys` instead of silently dropping it.
    pub(super) fn ensure_allowed(&self, keys: &[&str]) -> Result<()> {
        match self.0.iter().find(|(key, _)| !keys.contains(&key.as_str())) {
            Some((key, _)) => Err(DcexError::InvalidInput(format!(
                "unsupported OKX parameter: {key}"
            ))),
            None => Ok(()),
        }
    }

    pub(super) fn only(&self, keys: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(key, _)| keys.contains(&key.as_str()))
            .cloned()
            .collect()
    }

    pub(super) fn required_only(&self, keys: &[&str]) -> Result<Vec<(String, String)>> {
        keys.iter()
            .map(|key| Ok(((*key).to_string(), self.required(key)?.to_string())))
            .collect()
    }

    pub(super) fn without(&self, excluded: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(key, _)| !excluded.contains(&key.as_str()))
            .cloned()
            .collect()
    }

    pub(super) fn body(&self, keys: &[&str]) -> Map<String, Value> {
        keys.iter()
            .filter_map(|key| {
                self.get(key)
                    .map(|value| ((*key).to_string(), Value::String(value.to_string())))
            })
            .collect()
    }

    pub(super) fn required_body(&self, keys: &[&str]) -> Result<Map<String, Value>> {
        keys.iter()
            .map(|key| {
                Ok((
                    (*key).to_string(),
                    Value::String(self.required(key)?.to_string()),
                ))
            })
            .collect()
    }

    pub(super) fn csv(&self, key: &str) -> Result<Option<String>> {
        let Some(value) = self.get(key) else {
            return Ok(None);
        };
        if value.trim_start().starts_with('[') {
            let items = serde_json::from_str::<Vec<String>>(value).map_err(|error| {
                DcexError::InvalidInput(format!("invalid JSON parameter {key}: {error}"))
            })?;
            Ok(Some(items.join(",")))
        } else {
            Ok(Some(value.to_string()))
        }
    }

    pub(super) fn json_required(&self, key: &str) -> Result<Value> {
        serde_json::from_str(self.required(key)?).map_err(|error| {
            DcexError::InvalidInput(format!("invalid JSON parameter {key}: {error}"))
        })
    }

    pub(super) fn json_optional(&self, key: &str) -> Result<Option<Value>> {
        self.get(key)
            .map(|value| {
                serde_json::from_str(value).map_err(|error| {
                    DcexError::InvalidInput(format!("invalid JSON parameter {key}: {error}"))
                })
            })
            .transpose()
    }
}

pub(super) fn exchange_symbol_fallback(product_symbol: &str) -> Result<String> {
    // Delivery instIds are the canonical BASE-QUOTE-YYMMDD without the `-FUTURES` suffix.
    if let Some(inst_id) = product_symbol.strip_suffix("-FUTURES") {
        return Ok(inst_id.to_string());
    }
    if ["-OPTION", "-OPTIONS"]
        .iter()
        .any(|suffix| product_symbol.ends_with(suffix))
    {
        return Err(DcexError::InvalidInput("cannot safely resolve OKX instrument; load the product table or pass the official instId".into()));
    }
    Ok(match product_symbol.strip_suffix("-SPOT") {
        Some(pair) => pair.to_string(),
        None => product_symbol.to_string(),
    })
}

pub(super) fn push_optional(params: &mut Vec<(String, String)>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        params.push((key.to_string(), value.to_string()));
    }
}

pub(super) fn push_optional_owned(
    params: &mut Vec<(String, String)>,
    key: &str,
    value: Option<String>,
) {
    if let Some(value) = value {
        params.push((key.to_string(), value));
    }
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

pub(super) fn require_one(params: &OkxParams, keys: &[&str]) -> Result<()> {
    if keys.iter().any(|key| params.get(key).is_some()) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "one of {} is required",
        keys.join(", ")
    )))
}

/// Rules every OKX REST query shares, checked before any network call: a positive integer
/// `limit`, and `begin`/`beginTs` not after `end`/`endTs` when both are millisecond
/// timestamps. The schema routes add each endpoint's documented `limit` maximum on top.
pub(super) fn validate_common(params: &[(String, String)]) -> Result<()> {
    let get = |key: &str| {
        params
            .iter()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    };
    if let Some(limit) = get("limit")
        && !limit.parse::<u64>().is_ok_and(|n| n > 0)
    {
        return Err(DcexError::InvalidInput(
            "OKX: limit must be a positive integer".to_string(),
        ));
    }
    for (begin, end) in [("begin", "end"), ("beginTs", "endTs")] {
        if let (Some(Ok(first)), Some(Ok(last))) = (
            get(begin).map(str::parse::<u64>),
            get(end).map(str::parse::<u64>),
        ) && first > last
        {
            return Err(DcexError::InvalidInput(format!(
                "OKX: {begin} must not exceed {end}"
            )));
        }
    }
    Ok(())
}

pub(super) fn insert_optional_bool(
    body: &mut Map<String, Value>,
    key: &str,
    value: Option<&str>,
) -> Result<()> {
    if let Some(value) = value {
        let parsed = match value.to_ascii_lowercase().as_str() {
            "true" => true,
            "false" => false,
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "invalid boolean parameter {key}: {value}"
                )));
            }
        };
        body.insert(key.to_string(), Value::Bool(parsed));
    }
    Ok(())
}

/// A boolean flag the API documents as a `"true"`/`"false"` string.
pub(super) fn insert_bool_string(
    body: &mut Map<String, Value>,
    key: &str,
    value: Option<&str>,
) -> Result<()> {
    insert_optional_bool(body, key, value)?;
    if let Some(value) = body.get_mut(key) {
        *value = Value::String(value.to_string());
    }
    Ok(())
}

/// Official transfer account IDs: `6` (funding) or `18` (trading).
pub(super) fn okx_account_id(params: &OkxParams, key: &str) -> Result<String> {
    match params.required(key)? {
        account @ ("6" | "18") => Ok(account.to_string()),
        other => Err(DcexError::InvalidInput(format!(
            "OKX {key} must be 6 (funding) or 18 (trading), got {other}"
        ))),
    }
}

pub(super) fn validate_deposit_withdraw_status(params: &OkxParams) -> Result<()> {
    let has_wd_id = params.get("wdId").is_some();
    let has_tx_id = params.get("txId").is_some();
    if has_wd_id == has_tx_id {
        return Err(DcexError::InvalidInput(
            "Exactly one of wdId or txId is required.".to_string(),
        ));
    }
    if has_tx_id {
        let missing = ["ccy", "to", "chain"]
            .into_iter()
            .filter(|key| params.get(key).is_none())
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(DcexError::InvalidInput(format!(
                "{} required when querying deposit status by txId.",
                missing.join(", ")
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_parameters_require_one_value() {
        let empty = OkxParams::from_pairs(Vec::new());
        assert!(require_one(&empty, &["ordId", "clOrdId"]).is_err());

        let identified =
            OkxParams::from_pairs(vec![("clOrdId".to_string(), "client-order".to_string())]);
        assert!(require_one(&identified, &["ordId", "clOrdId"]).is_ok());
    }
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    crate::exchanges::symbol_tests::check("okx", |symbol, _mode| exchange_symbol_fallback(symbol));
}
