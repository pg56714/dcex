use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{Map, Number, Value};

use crate::exchange::{ValidatedResponse, unix_timestamp_ms};
use crate::http::{
    AsyncHttpClient, HttpMethod, HttpRequest, HttpResponse, RequestBody, api_error_message,
    block_on,
};
use crate::product_table::SharedProductTable;
use crate::{DcexError, Result};

use super::endpoints::{EXCHANGE, INFO, MAINNET_URL, TESTNET_URL};
use super::msgpack::{OrderedValue, encode_msgpack};
use super::params::{fallback_coin, is_canonical_product_symbol, normalize_address};
use super::signing::{http_method_name, hyperliquid_signature, parse_private_key};

#[derive(Clone)]
pub struct HyperliquidClient {
    transport: AsyncHttpClient,
    endpoint: String,
    testnet: bool,
    pub(super) wallet_address: Option<String>,
    private_key: Option<[u8; 32]>,
    product_table: Option<SharedProductTable>,
}

impl HyperliquidClient {
    pub(crate) const INPUT_EXCHANGE: &'static str = "hyperliquid";

    pub fn new(
        testnet: bool,
        wallet_address: Option<String>,
        private_key: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_endpoint(
            testnet,
            wallet_address,
            private_key,
            timeout,
            if testnet { TESTNET_URL } else { MAINNET_URL }.to_string(),
        )
    }

    pub fn public(testnet: bool, timeout: Duration) -> Result<Self> {
        Self::new(testnet, None, None, timeout)
    }

    pub fn with_endpoint(
        testnet: bool,
        wallet_address: Option<String>,
        private_key: Option<String>,
        timeout: Duration,
        endpoint: String,
    ) -> Result<Self> {
        let wallet_address = wallet_address
            .map(|address| normalize_address(&address, "wallet_address"))
            .transpose()?;
        Ok(Self {
            transport: AsyncHttpClient::new(timeout)?,
            endpoint,
            testnet,
            wallet_address,
            private_key: private_key.map(|key| parse_private_key(&key)).transpose()?,
            product_table: None,
        })
    }

    pub(super) fn is_testnet(&self) -> bool {
        self.testnet
    }

    pub fn with_product_table(mut self, product_table: impl Into<SharedProductTable>) -> Self {
        self.product_table = Some(product_table.into());
        self
    }

    pub fn set_product_table(&mut self, product_table: impl Into<SharedProductTable>) {
        self.product_table = Some(product_table.into());
    }

    pub async fn request(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        query_json: Vec<u8>,
        action_msgpack: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<ValidatedResponse> {
        let response = self
            .request_raw(method, path, query_json, action_msgpack, signed)
            .await?;
        response.ensure_success("Hyperliquid")?;
        let mut data = response.json()?;
        if signed {
            data = exchange_result(&response, data)?;
        }
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    pub async fn request_raw(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        query_json: Vec<u8>,
        action_msgpack: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<HttpResponse> {
        // Only a signed action uses its nonce; reading data takes none.
        let nonce = if signed { next_nonce()? } else { 0 };
        let request = self.build_request(
            method,
            path,
            query_json,
            action_msgpack.as_deref(),
            signed,
            nonce,
        )?;
        self.transport.execute(request).await
    }

    pub fn request_raw_blocking(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        query_json: Vec<u8>,
        action_msgpack: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let client = self.clone();
        let path = path.into();
        block_on(async move {
            client
                .request_raw(method, path, query_json, action_msgpack, signed)
                .await
        })
    }

    pub(super) async fn info_json_request(&self, query_json: Vec<u8>) -> Result<ValidatedResponse> {
        self.request(HttpMethod::Post, INFO, query_json, None, false)
            .await
    }

    pub(super) async fn info_payload(&self, payload: Value) -> Result<ValidatedResponse> {
        self.info_json_request(json_bytes(&payload)?).await
    }

    pub(super) async fn exchange_payload(
        &self,
        payload: Value,
        action_msgpack: Vec<u8>,
    ) -> Result<ValidatedResponse> {
        self.request(
            HttpMethod::Post,
            EXCHANGE,
            json_bytes(&payload)?,
            Some(action_msgpack),
            true,
        )
        .await
    }

    pub(super) async fn exchange_payload_at_nonce(
        &self,
        payload: Value,
        action_msgpack: Vec<u8>,
        nonce: u64,
    ) -> Result<ValidatedResponse> {
        let request = self.build_request(
            HttpMethod::Post,
            EXCHANGE,
            json_bytes(&payload)?,
            Some(&action_msgpack),
            true,
            nonce,
        )?;
        let response = self.transport.execute(request).await?;
        response.ensure_success("Hyperliquid")?;
        let data = exchange_result(&response, response.json()?)?;
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    fn build_request(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        query_json: Vec<u8>,
        action_msgpack: Option<&[u8]>,
        signed: bool,
        timestamp: u64,
    ) -> Result<HttpRequest> {
        // Every Hyperliquid REST endpoint (`/info`, `/exchange`) is a JSON POST.
        if method != HttpMethod::Post {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Hyperliquid HTTP method: {}",
                http_method_name(method)
            )));
        }
        let mut query: Value = if query_json.is_empty() {
            Value::Object(Map::new())
        } else {
            serde_json::from_slice(&query_json)
                .map_err(|error| DcexError::Decode(error.to_string()))?
        };
        let query_object = query.as_object_mut().ok_or_else(|| {
            DcexError::InvalidInput("Hyperliquid query must be a JSON object.".to_string())
        })?;

        if signed {
            if self.wallet_address.is_none() || self.private_key.is_none() {
                return Err(DcexError::InvalidInput(
                    "Signed request requires Address and Private Key of wallet.".to_string(),
                ));
            }
            let action_msgpack_owned;
            let action_msgpack = if let Some(action_msgpack) = action_msgpack {
                action_msgpack
            } else {
                let ordered_query: OrderedValue = serde_json::from_slice(&query_json)
                    .map_err(|error| DcexError::Decode(error.to_string()))?;
                let OrderedValue::Object(fields) = ordered_query else {
                    return Err(DcexError::InvalidInput(
                        "Hyperliquid signed query must be a JSON object.".to_string(),
                    ));
                };
                let action = fields
                    .iter()
                    .find_map(|(key, value)| (key == "action").then_some(value))
                    .ok_or_else(|| {
                        DcexError::InvalidInput(
                            "Signed Hyperliquid requests require an action payload.".to_string(),
                        )
                    })?;
                action_msgpack_owned = encode_msgpack(action);
                action_msgpack_owned.as_slice()
            };
            let vault_address = query_object
                .get("vaultAddress")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty());
            let expires_after = query_object.get("expiresAfter").and_then(Value::as_u64);
            let signature = hyperliquid_signature(
                action_msgpack,
                timestamp,
                vault_address,
                expires_after,
                self.testnet,
                self.private_key.as_ref().expect("checked private key"),
            )?;
            query_object.insert("nonce".to_string(), Value::Number(Number::from(timestamp)));
            query_object.insert(
                "signature".to_string(),
                serde_json::json!({
                    "r": signature.r,
                    "s": signature.s,
                    "v": signature.v,
                }),
            );
        }

        let path = path.into();
        let mut request = HttpRequest::new(method, &self.endpoint, &path)
            .header("Content-Type", "application/json");
        request.body = RequestBody::Raw(
            serde_json::to_vec(&query).map_err(|error| DcexError::Decode(error.to_string()))?,
        );
        Ok(request)
    }

    pub(super) fn symbol_parts(&self, product_symbol: &str) -> Result<(String, u64)> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            let row = table.resolve_symbol("hyperliquid", product_symbol, None, None)?;
            return parse_exchange_symbol(&row.exchange_symbol);
        }
        if let Ok(parts) = parse_exchange_symbol(product_symbol) {
            return Ok(parts);
        }
        Err(DcexError::InvalidInput(format!(
            "cannot safely resolve Hyperliquid asset id for {product_symbol}; load the product table or pass an exchange symbol JSON pair"
        )))
    }

    pub(super) fn coin(&self, product_symbol: &str) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            let row = table.resolve_symbol("hyperliquid", product_symbol, None, None)?;
            return Ok(parse_exchange_symbol(&row.exchange_symbol)?.0);
        }
        if let Ok((coin, _)) = parse_exchange_symbol(product_symbol) {
            return Ok(coin);
        }
        if is_canonical_product_symbol(product_symbol)
            && product_symbol.to_ascii_uppercase().ends_with("-SPOT")
        {
            return Err(DcexError::InvalidInput(format!(
                "cannot safely resolve Hyperliquid spot coin for {product_symbol}; load the product table or pass the official raw coin"
            )));
        }
        let coin = fallback_coin(product_symbol)?;
        if coin.trim().is_empty() {
            return Err(DcexError::InvalidInput(
                "Hyperliquid product_symbol must not be empty".to_string(),
            ));
        }
        Ok(coin)
    }

    pub(super) fn asset_id(&self, product_symbol: &str) -> Result<u64> {
        Ok(self.symbol_parts(product_symbol)?.1)
    }
}

/// The last nonce handed out, shared by every client in the process.
static LAST_NONCE: AtomicU64 = AtomicU64::new(0);

/// A nonce for a signed action: the current time in milliseconds, moved past the last
/// one handed out. Hyperliquid rejects a nonce it has already seen, so two actions signed
/// in the same millisecond must not share one.
pub(super) fn next_nonce() -> Result<u64> {
    let now = unix_timestamp_ms()?;
    let after = |last: u64| now.max(last.saturating_add(1));
    Ok(LAST_NONCE
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
            Some(after(last))
        })
        .map_or(now, after))
}

fn json_bytes(value: &Value) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|error| DcexError::Decode(error.to_string()))
}

fn parse_exchange_symbol(exchange_symbol: &str) -> Result<(String, u64)> {
    let value = serde_json::from_str::<Value>(exchange_symbol).map_err(|error| {
        DcexError::InvalidInput(format!("invalid Hyperliquid exchange symbol: {error}"))
    })?;
    let values = value.as_array().ok_or_else(|| {
        DcexError::InvalidInput("Hyperliquid exchange symbol must be a JSON array.".to_string())
    })?;
    if values.len() < 2 {
        return Err(DcexError::InvalidInput(
            "Hyperliquid exchange symbol must contain coin and asset id.".to_string(),
        ));
    }
    let coin = values[0]
        .as_str()
        .ok_or_else(|| DcexError::InvalidInput("Hyperliquid coin must be a string.".to_string()))?;
    let asset_id = values[1].as_u64().ok_or_else(|| {
        DcexError::InvalidInput("Hyperliquid asset id must be an integer.".to_string())
    })?;
    Ok((coin.to_string(), asset_id))
}

/// Hyperliquid answers every `/exchange` action with HTTP 200. A rejected action is
/// `{"status":"err","response":"<reason>"}`; an accepted order, cancel or modify action can
/// still reject single items, which then carry `{"error":"<reason>"}` in
/// `response.data.statuses`. Both become errors; a partly rejected action keeps every item's
/// result in the error's data, so a caller can see which orders went through.
fn exchange_result(response: &HttpResponse, data: Value) -> Result<Value> {
    if data.get("status").and_then(Value::as_str) == Some("err") {
        let reason = match data.get("response") {
            Some(Value::String(reason)) => reason.clone(),
            Some(other) => other.to_string(),
            None => String::new(),
        };
        return Err(DcexError::ExchangeResponse {
            status: response.status,
            message: api_error_message("Hyperliquid", response.status, None, &reason),
            headers: response.header_pairs(),
            data: Box::new(data),
        });
    }
    let Some(statuses) = data
        .pointer("/response/data/statuses")
        .and_then(Value::as_array)
    else {
        return Ok(data);
    };
    let errors: Vec<&str> = statuses
        .iter()
        .filter_map(|status| status.get("error").and_then(Value::as_str))
        .collect();
    let Some(first) = errors.first() else {
        return Ok(data);
    };
    let message = format!(
        "{first} ({} of {} items failed)",
        errors.len(),
        statuses.len()
    );
    Err(DcexError::ExchangeResponse {
        status: response.status,
        message: api_error_message("Hyperliquid", response.status, None, &message),
        headers: response.header_pairs(),
        data: Box::new(data),
    })
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    let client = HyperliquidClient::public(false, Duration::from_secs(1)).expect("client");
    crate::exchanges::symbol_tests::check("hyperliquid", |symbol, mode| {
        if mode == "asset_id" {
            client.symbol_parts(symbol).map(|parts| parts.0)
        } else {
            client.coin(symbol)
        }
    });
}
