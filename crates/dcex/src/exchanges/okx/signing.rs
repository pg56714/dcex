use serde_json::Value;

use crate::http::{HttpMethod, HttpResponse, api_error_message};
use crate::{DcexError, Result};

/// A query value as it is sent, which is also what OKX signs. Characters that separate
/// parameters, or that the HTTP client would encode by itself, are percent-encoded; symbols,
/// comma-separated lists and times stay as they are.
pub(super) fn encode_query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~,:/@".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// OKX's top-level code for a batch in which some items succeeded and others failed.
const PARTIAL_SUCCESS: &str = "2";

pub(super) fn validate_response(response: &HttpResponse) -> Result<Value> {
    let data = response.json_or_status("OKX")?;
    if !data.is_object() {
        return Err(response.api_error(
            "OKX",
            None,
            &format!("Unexpected response type: {}", data_type_name(&data)),
        ));
    }
    let code = data
        .as_object()
        .and_then(|object| object.get("code"))
        .map(json_value_string)
        .unwrap_or_else(|| "0".to_string());
    if code != "0" {
        let (api_code, message) = okx_error_details(&data);
        if code == PARTIAL_SUCCESS {
            // Keep every item's result: the caller must see which orders went through
            // rather than send the whole batch again.
            let items = data.get("data").cloned().unwrap_or(Value::Null);
            let message = partial_success_message(&message, &items);
            return Err(DcexError::ExchangeResponse {
                status: response.status,
                message: api_error_message("OKX", response.status, Some(&api_code), &message),
                headers: response.header_pairs(),
                data: Box::new(items),
            });
        }
        return Err(response.api_error("OKX", Some(&api_code), &message));
    }
    response.ensure_success("OKX")?;
    Ok(data)
}

/// `message` followed by how many batch items failed, e.g. "(1 of 2 batch items failed)".
fn partial_success_message(message: &str, items: &Value) -> String {
    let items = items.as_array().map(Vec::as_slice).unwrap_or_default();
    let failed = items.iter().filter(|item| !item_succeeded(item)).count();
    format!("{message} ({failed} of {} batch items failed)", items.len())
}

/// Whether one item of a batch response succeeded (`sCode` "0").
fn item_succeeded(item: &Value) -> bool {
    item.get("sCode").map(json_value_string).as_deref() == Some("0")
}

fn okx_error_details(data: &Value) -> (String, String) {
    let Some(object) = data.as_object() else {
        return (String::new(), String::new());
    };
    let mut api_code = object
        .get("code")
        .map(json_value_string)
        .unwrap_or_default();
    let mut error_message = object
        .get("msg")
        .map(json_value_string)
        .unwrap_or_else(|| "".to_string());
    // Each item of a batch carries its own result. The first item that did not succeed
    // explains the error; an earlier one may have succeeded with sCode "0".
    if let Some(row) = object
        .get("data")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| !item_succeeded(row)))
        .and_then(Value::as_object)
    {
        if let Some(code) = row
            .get("sCode")
            .map(json_value_string)
            .filter(|value| !value.is_empty())
        {
            api_code = code;
        }
        if let Some(message) = row
            .get("sMsg")
            .map(json_value_string)
            .filter(|value| !value.is_empty())
        {
            error_message = message;
        }
    }
    (api_code, error_message)
}

fn json_value_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        _ => value.to_string(),
    }
}

fn data_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

pub(super) const fn http_method_name(method: HttpMethod) -> &'static str {
    match method {
        HttpMethod::Delete => "DELETE",
        HttpMethod::Get => "GET",
        HttpMethod::Patch => "PATCH",
        HttpMethod::Post => "POST",
        HttpMethod::Put => "PUT",
    }
}

pub(super) fn iso_timestamp(timestamp_ms: u64) -> String {
    let seconds = timestamp_ms / 1_000;
    let milliseconds = timestamp_ms % 1_000;
    let days = (seconds / 86_400) as i64;
    let seconds_of_day = seconds % 86_400;
    let hour = seconds_of_day / 3_600;
    let minute = seconds_of_day % 3_600 / 60;
    let second = seconds_of_day % 60;

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milliseconds:03}Z")
}
