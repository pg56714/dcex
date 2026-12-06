use serde_json::Value;

use crate::common::OrderSide;
use crate::{DcexError, Result};

use super::signing::json_value_string;

const BATCH_NUMERIC_FIELDS: &[&str] = &[
    "quantity",
    "quoteOrderQty",
    "price",
    "stopPrice",
    "priceRate",
    "activationPrice",
];

pub(super) struct BingxParams(Vec<(String, String)>);

impl BingxParams {
    pub(super) fn from_pairs(mut params: Vec<(String, String)>) -> Self {
        params.retain(|(key, value)| {
            !matches!(key.as_str(), "takeProfit" | "stopLoss") || !value.trim().is_empty()
        });
        Self(params)
    }

    pub(super) fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn required(&self, key: &str) -> Result<&str> {
        self.get(key)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| DcexError::InvalidInput(format!("missing required parameter: {key}")))
    }

    pub(super) fn required_any(&self, keys: &[&str]) -> Result<&str> {
        keys.iter()
            .find_map(|key| self.get(key).filter(|value| !value.trim().is_empty()))
            .ok_or_else(|| {
                DcexError::InvalidInput(format!(
                    "missing required parameter: {}",
                    keys.join(" or ")
                ))
            })
    }

    pub(super) fn only(&self, keys: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(key, _)| keys.contains(&key.as_str()))
            .cloned()
            .collect()
    }

    pub(super) fn ensure_allowed(&self, keys: &[&str]) -> Result<()> {
        if let Some((key, _)) = self.0.iter().find(|(key, _)| !keys.contains(&key.as_str())) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported BingX parameter: {key}"
            )));
        }
        Ok(())
    }
}

pub(super) fn exchange_symbol_fallback(product_symbol: &str) -> Result<String> {
    let parts = product_symbol.split('-').collect::<Vec<_>>();
    if parts.len() < 3 {
        return Ok(product_symbol.to_string());
    }
    if parts.iter().any(|part| part.is_empty()) {
        return Err(DcexError::InvalidInput(
            "bingx product symbol must not contain empty components".into(),
        ));
    }
    let symbol = match parts.as_slice() {
        [base, quote, "SPOT"] => format!("{base}-{quote}"),
        _ => return Err(DcexError::InvalidInput(
            "cannot safely resolve bingx product symbol; load the product table or pass the official exchange symbol".into(),
        )),
    };
    Ok(symbol)
}

pub(super) fn coin_swap_symbol_fallback(product_symbol: &str) -> Result<String> {
    match product_symbol.rsplit_once('-') {
        Some((pair, "SWAP")) if pair.ends_with("-USD") => Ok(pair.to_string()),
        _ => exchange_symbol_fallback(product_symbol),
    }
}

pub(super) fn push_optional(query: &mut Vec<(String, String)>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        query.push((key.to_string(), value.to_string()));
    }
}

pub(super) fn push_optional_value<T: ToString>(
    query: &mut Vec<(String, String)>,
    key: &str,
    value: Option<T>,
) {
    if let Some(value) = value {
        query.push((key.to_string(), value.to_string()));
    }
}

pub(super) fn normalize_side(value: &str) -> Result<String> {
    Ok(OrderSide::parse(value)?.to_exchange("bingx")?.to_string())
}

pub(super) fn bool_or_string(value: &str) -> String {
    match value {
        "True" => "true".to_string(),
        "False" => "false".to_string(),
        _ => value.to_string(),
    }
}

pub(super) fn batch_orders_query(value: &str) -> Result<String> {
    let value = serde_json::from_str::<Value>(value).map_err(|error| {
        DcexError::InvalidInput(format!("invalid batch order JSON parameter: {error}"))
    })?;
    let Value::Array(orders) = &value else {
        return Err(DcexError::InvalidInput(
            "BingX batch orders must be a JSON array".to_string(),
        ));
    };
    if orders.is_empty() || orders.len() > 5 {
        return Err(DcexError::InvalidInput(
            "BingX batch orders must contain between 1 and 5 orders".to_string(),
        ));
    }
    for order in orders {
        let Value::Object(order) = order else {
            return Err(DcexError::InvalidInput(
                "each BingX batch order must be a JSON object".to_string(),
            ));
        };
        for key in ["symbol", "side", "type"] {
            if order
                .get(key)
                .and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty())
            {
                return Err(DcexError::InvalidInput(format!(
                    "BingX batch order is missing required field: {key}"
                )));
            }
        }
    }
    let value = normalize_batch_value(value)?;
    serde_json::to_string(&value).map_err(|error| DcexError::Decode(error.to_string()))
}

pub(super) fn require_one_identifier(params: &BingxParams, keys: &[&str]) -> Result<()> {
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

pub(super) fn require_pair_or_identifier(
    params: &BingxParams,
    first: &str,
    second: &str,
    identifier: &str,
) -> Result<()> {
    let has_first = params
        .get(first)
        .is_some_and(|value| !value.trim().is_empty());
    let has_second = params
        .get(second)
        .is_some_and(|value| !value.trim().is_empty());
    let has_identifier = params
        .get(identifier)
        .is_some_and(|value| !value.trim().is_empty());
    if has_identifier || (has_first && has_second) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "BingX requires either {identifier} or both {first} and {second}"
    )))
}

pub(super) fn validate_enum(params: &BingxParams, key: &str, allowed: &[&str]) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    if allowed.contains(&value) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "unsupported BingX {key}: {value}"
    )))
}

pub(super) fn validate_u64_range(
    params: &BingxParams,
    key: &str,
    minimum: u64,
    maximum: u64,
) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    let parsed = value.parse::<u64>().map_err(|_| {
        DcexError::InvalidInput(format!("BingX parameter {key} must be an integer"))
    })?;
    if !(minimum..=maximum).contains(&parsed) {
        return Err(DcexError::InvalidInput(format!(
            "BingX parameter {key} must be between {minimum} and {maximum}"
        )));
    }
    Ok(())
}

pub(super) fn validate_time_range(
    params: &BingxParams,
    start_key: &str,
    end_key: &str,
    maximum_span_ms: Option<u64>,
) -> Result<()> {
    validate_u64_range(params, start_key, 0, u64::MAX)?;
    validate_u64_range(params, end_key, 0, u64::MAX)?;
    let (Some(start), Some(end)) = (params.get(start_key), params.get(end_key)) else {
        return Ok(());
    };
    let start = start.parse::<u64>().map_err(|_| {
        DcexError::InvalidInput(format!("BingX parameter {start_key} must be an integer"))
    })?;
    let end = end.parse::<u64>().map_err(|_| {
        DcexError::InvalidInput(format!("BingX parameter {end_key} must be an integer"))
    })?;
    if end < start {
        return Err(DcexError::InvalidInput(format!(
            "BingX parameter {end_key} must be greater than or equal to {start_key}"
        )));
    }
    if maximum_span_ms.is_some_and(|maximum| end - start > maximum) {
        return Err(DcexError::InvalidInput(format!(
            "BingX time range between {start_key} and {end_key} is too large"
        )));
    }
    Ok(())
}

/// Rules the schema routes share, checked before any network call: `recvWindow` of 1..=5000 ms,
/// `startTime` not after `endTime`, `pageIndex` from 1 and `pageSize` 1..=1000. The catalog
/// routes keep their own documented fields: Wealth's dual-currency asset list pages from 0.
pub(super) fn validate_common(params: &BingxParams) -> Result<()> {
    validate_u64_range(params, "recvWindow", 1, 5000)?;
    validate_time_range(params, "startTime", "endTime", None)?;
    validate_u64_range(params, "pageIndex", 1, u64::MAX)?;
    validate_u64_range(params, "pageSize", 1, 1000)
}

pub(super) fn validate_page_window(
    params: &BingxParams,
    page_key: &str,
    size_key: &str,
    default_page: u64,
    default_size: u64,
    maximum_offset: u64,
) -> Result<()> {
    let page = params
        .get(page_key)
        .map(str::parse::<u64>)
        .transpose()
        .map_err(|_| {
            DcexError::InvalidInput(format!("BingX parameter {page_key} must be an integer"))
        })?
        .unwrap_or(default_page);
    let size = params
        .get(size_key)
        .map(str::parse::<u64>)
        .transpose()
        .map_err(|_| {
            DcexError::InvalidInput(format!("BingX parameter {size_key} must be an integer"))
        })?
        .unwrap_or(default_size);
    if page.saturating_mul(size) > maximum_offset {
        return Err(DcexError::InvalidInput(format!(
            "BingX requires {page_key} * {size_key} <= {maximum_offset}"
        )));
    }
    Ok(())
}

pub(super) fn validate_positive_number(params: &BingxParams, key: &str) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    if value
        .parse::<f64>()
        .is_ok_and(|number| number.is_finite() && number > 0.0)
    {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "BingX parameter {key} must be a positive finite number"
    )))
}

pub(super) fn validate_bool(params: &BingxParams, key: &str) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    if matches!(value, "true" | "True" | "false" | "False") {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "BingX parameter {key} must be true or false"
    )))
}

pub(super) fn validate_client_id(
    params: &BingxParams,
    key: &str,
    restricted_charset: bool,
) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    let valid_charset = !restricted_charset
        || value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_');
    if (1..=40).contains(&value.chars().count()) && valid_charset {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "BingX parameter {key} must be 1-40 characters{}",
        if restricted_charset {
            " using only letters, numbers, and underscore"
        } else {
            ""
        }
    )))
}

pub(super) fn validate_json_object(params: &BingxParams, key: &str) -> Result<()> {
    let Some(value) = params.get(key) else {
        return Ok(());
    };
    if serde_json::from_str::<Value>(value).is_ok_and(|value| value.is_object()) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "BingX parameter {key} must be a JSON object"
    )))
}

fn normalize_batch_value(value: Value) -> Result<Value> {
    let properties: serde_json::Map<String, Value> = BATCH_NUMERIC_FIELDS
        .iter()
        .map(|field| (field.to_string(), serde_json::json!({"type": "number"})))
        .collect();
    let shape = serde_json::json!({
        "type": "array", "items": {"type": "object", "properties": properties}
    });
    let mut orders = crate::exchanges::schema::encode_shape(value, &shape, "batchOrders")?;
    let attached_shape = serde_json::json!({
        "type": "object", "properties": {
            "stopPrice": {"type": "number"}, "price": {"type": "number"}
        }
    });
    if let Some(orders) = orders.as_array_mut() {
        for order in orders {
            for key in ["takeProfit", "stopLoss"] {
                if order.get(key).is_some_and(|attached| {
                    attached.is_null() || attached.as_str().is_some_and(|raw| raw.trim().is_empty())
                }) {
                    order
                        .as_object_mut()
                        .expect("validated order object")
                        .remove(key);
                    continue;
                }
                if let Some(attached) = order.get_mut(key) {
                    let value = if let Some(raw) = attached.as_str() {
                        serde_json::from_str(raw.trim()).map_err(|_| {
                            invalid(format!("parameter {key} must be a JSON object"))
                        })?
                    } else {
                        attached.clone()
                    };
                    if !value.is_object() {
                        return Err(invalid(format!("parameter {key} must be a JSON object")));
                    }
                    if value.as_object().is_some_and(|object| object.is_empty()) {
                        return Err(invalid(format!(
                            "parameter {key} must be a nonempty JSON object"
                        )));
                    }
                    let encoded =
                        crate::exchanges::schema::encode_shape(value, &attached_shape, key)?;
                    *attached = Value::String(
                        serde_json::to_string(&encoded).map_err(|e| invalid(e.to_string()))?,
                    );
                }
            }
        }
    }
    Ok(orders)
}

pub(super) fn comma_list(value: &str) -> String {
    if let Ok(Value::Array(values)) = serde_json::from_str::<Value>(value) {
        return values
            .iter()
            .map(json_value_string)
            .collect::<Vec<_>>()
            .join(",");
    }
    value.to_string()
}

pub(super) fn python_list_string(value: &str) -> String {
    if let Ok(Value::Array(values)) = serde_json::from_str::<Value>(value) {
        let values = values
            .iter()
            .map(json_value_string)
            .collect::<Vec<_>>()
            .join(",");
        return format!("[{values}]");
    }
    value.replace(['\'', ' '], "")
}

/// Position share routes: a positive positionId, an optional templateId of 1 to 64 letters,
/// digits, underscores or hyphens, and recvWindow of at most 60000 ms.
pub(super) fn validate_position_share(params: &BingxParams) -> Result<()> {
    if params
        .get("positionId")
        .is_some_and(|id| id.starts_with('+') || id.parse::<u64>().map_or(true, |id| id == 0))
    {
        return Err(invalid("positionId must be a positive integer"));
    }
    if params.get("templateId").is_some_and(|id| {
        !(1..=64).contains(&id.len())
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    }) {
        return Err(invalid(
            "templateId takes 1 to 64 letters, digits, underscores or hyphens",
        ));
    }
    validate_u64_range(params, "recvWindow", 1, 60_000)
}

pub(in crate::exchanges::bingx) fn invalid(message: impl std::fmt::Display) -> crate::DcexError {
    crate::DcexError::InvalidInput(format!("BingX: {message}"))
}

#[cfg(test)]
mod optional_attached_tests {
    use super::*;

    #[test]
    fn blank_optional_fields_are_absent_in_pairs_and_batches() {
        for blank in ["", "  ", "\t"] {
            let params = BingxParams::from_pairs(vec![
                ("takeProfit".into(), blank.into()),
                ("stopLoss".into(), blank.into()),
                ("quantity".into(), "1".into()),
            ]);
            assert_eq!(params.get("takeProfit"), None);
            assert_eq!(params.get("stopLoss"), None);
            assert_eq!(params.get("quantity"), Some("1"));
            let orders = normalize_batch_value(serde_json::json!([{
                "quantity": "1", "takeProfit": blank, "stopLoss": null,
            }]))
            .unwrap();
            assert_eq!(orders, serde_json::json!([{"quantity": 1}]));
        }
    }
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    crate::exchanges::symbol_tests::check("bingx", |symbol, _mode| {
        exchange_symbol_fallback(symbol)
    });
}
