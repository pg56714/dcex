use std::collections::BTreeMap;

use serde_json::Value;

use super::client::ArcusClient;
use super::endpoints::public_path;
use super::params::required;
use crate::exchange::ValidatedResponse;
use crate::http::{HttpMethod, HttpRequest};
use crate::{DcexError, Result};

impl ArcusClient {
    pub async fn public_request(
        &self,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        crate::exchanges::input_contracts::pairs("arcus", method_name, &params)?;
        if super::schema_requests::field_schemas::handles(method_name, true) {
            return self.field_schema_request(method_name, params).await;
        }
        if method_name == "get_api_keys" {
            return self.api_keys_request(method_name, params).await;
        }
        let mut collected: BTreeMap<String, String> = BTreeMap::new();
        for (key, value) in params {
            if let Some(previous) = collected.get_mut(&key) {
                if method_name == "get_order_history" && key == "status" {
                    previous.push(',');
                    previous.push_str(&value);
                } else {
                    return Err(DcexError::InvalidInput(format!(
                        "duplicate Arcus parameter: {key}"
                    )));
                }
            } else {
                collected.insert(key, value);
            }
        }
        let mut params = collected;
        // Spot candles take the underlying's ticker (AAPL), not a perpetual market.
        if method_name != "get_spot_candles"
            && let Some(market) = params.get_mut("market")
        {
            *market = self.exchange_symbol(market)?;
        }
        super::query_validation::validate(method_name, &params)?;
        let path = public_path(method_name)?;
        let path = if matches!(
            method_name,
            "get_bbo" | "get_l2_orderbook" | "get_market_corporate_actions"
        ) {
            let market = required(&params, "market")?;
            if market.is_empty()
                || !market
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return Err(DcexError::InvalidInput(
                    "Arcus market path must be a market display name".into(),
                ));
            }
            format!("{path}/{market}")
        } else if method_name == "get_order_status" {
            let order_id = required(&params, "order_id")?;
            if order_id.is_empty()
                || !order_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return Err(DcexError::InvalidInput("invalid Arcus order ID".into()));
            }
            format!("{path}/{order_id}")
        } else if matches!(method_name, "get_trade" | "get_fill") {
            let trade_id = required(&params, "trade_id")?;
            if trade_id.is_empty()
                || !trade_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return Err(DcexError::InvalidInput("invalid Arcus trade ID".into()));
            }
            format!("{path}/{trade_id}")
        } else {
            path.to_string()
        };
        if matches!(
            method_name,
            "get_bbo" | "get_l2_orderbook" | "get_market_corporate_actions"
        ) {
            params.remove("market");
        } else if method_name == "get_order_status" {
            params.remove("order_id");
        } else if matches!(method_name, "get_trade" | "get_fill") {
            params.remove("trade_id");
        }
        let mut request = HttpRequest::new(HttpMethod::Get, &self.base_url, path);
        request.query = params.into_iter().collect();
        if let Some(api_key) = &self.api_key {
            request = request.header("X-API-Key", api_key);
        }
        self.execute(request).await
    }

    /// Market metadata for signing and local order checks. The market list is cached for
    /// a few minutes and refetched at once when a symbol is not in it (a new listing).
    pub(super) async fn market_info(&self, product_symbol: &str) -> Result<Value> {
        let resolved = self.exchange_symbol(product_symbol)?;
        let product_symbol = resolved.as_str();
        let find = |markets: &[Value]| {
            markets
                .iter()
                .find(|market| {
                    let id_match = market["marketId"]
                        .as_u64()
                        .is_some_and(|id| id.to_string() == product_symbol);
                    let symbol_match = market["marketDisplayName"].as_str().is_some_and(|symbol| {
                        symbol == product_symbol
                            || (self.product_table.is_none()
                                && format!("{symbol}-SWAP") == product_symbol)
                    });
                    id_match || symbol_match
                })
                .cloned()
        };
        if let Some(market) = self.cached_markets().and_then(|markets| find(&markets)) {
            return Ok(market);
        }
        let response = self.public_request("get_markets", vec![]).await?;
        let markets = std::sync::Arc::new(
            response.data["markets"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
        );
        if let Ok(mut cache) = self.markets.lock() {
            *cache = Some((std::time::Instant::now(), markets.clone()));
        }
        find(&markets).ok_or_else(|| {
            DcexError::InvalidInput(format!("unknown Arcus market: {product_symbol}"))
        })
    }

    fn cached_markets(&self) -> Option<std::sync::Arc<Vec<Value>>> {
        const MAX_AGE: std::time::Duration = std::time::Duration::from_secs(300);
        let cache = self.markets.lock().ok()?;
        let (fetched, markets) = cache.as_ref()?;
        (fetched.elapsed() < MAX_AGE).then(|| markets.clone())
    }
}
