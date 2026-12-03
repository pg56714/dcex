//! Additional V5 endpoints, keyed by reviewed official request schemas.
use crate::exchange::ValidatedResponse;
use crate::exchanges::bybit::params::invalid;
use crate::exchanges::bybit::{client::BybitClient, params::BybitParams};
use crate::http::HttpMethod;
use crate::{DcexError, Result};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::exchanges::schema::{self, Field};

#[derive(Deserialize)]
struct Endpoint {
    name: String,
    method: String,
    path: String,
    public: bool,
    fields: Vec<Field>,
}

fn endpoints() -> &'static HashMap<String, Endpoint> {
    static CACHE: OnceLock<HashMap<String, Endpoint>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let items: Vec<Endpoint> = load_schemas();
        items.into_iter().map(|e| (e.name.clone(), e)).collect()
    })
}

impl BybitClient {
    pub(in crate::exchanges::bybit) async fn field_schema_request(
        &self,
        name: &str,
        params: &BybitParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        match crate::exchanges::schema::fund_domain(name) {
            Some(crate::exchanges::schema::FundDomain::Withdrawals) => {
                self.withdrawals_field_schema_request(name, params, public)
                    .await
            }
            Some(crate::exchanges::schema::FundDomain::Transfers) => {
                self.transfers_field_schema_request(name, params, public)
                    .await
            }
            None => {
                self.field_schema_request_transport(name, params, public)
                    .await
            }
        }
    }

    pub(in crate::exchanges::bybit) async fn field_schema_request_transport(
        &self,
        name: &str,
        params: &BybitParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        let Some(endpoint) = endpoints().get(name).filter(|e| e.public == public) else {
            return Ok(None);
        };
        let pairs = params.without(&[]);
        // POST bodies skip the query check in `request`, so apply the shared rules here.
        crate::exchanges::bybit::params::validate_common(&pairs)?;
        let body = schema::request(&endpoint.fields, &pairs)?;
        validate_conditions(&endpoint.path, &body)?;
        let result = if endpoint.method == "GET" {
            let query = repeated_query(&endpoint.fields, pairs)?;
            self.request(HttpMethod::Get, &endpoint.path, query, None, !public)
                .await?
        } else {
            let bytes = serde_json::to_vec(&body).map_err(|e| DcexError::Decode(e.to_string()))?;
            self.request(
                HttpMethod::Post,
                &endpoint.path,
                vec![],
                Some(bytes),
                !public,
            )
            .await?
        };
        Ok(Some(result))
    }
}

/// GET array fields travel as repeated query parameters (`coins=BTC&coins=ETH`).
fn repeated_query(fields: &[Field], pairs: Vec<(String, String)>) -> Result<Vec<(String, String)>> {
    let mut query = Vec::with_capacity(pairs.len());
    for (key, value) in pairs {
        if !fields.iter().any(|f| f.name == key && f.kind == "array") {
            query.push((key, value));
            continue;
        }
        let items: Vec<String> = serde_json::from_str(&value)
            .map_err(|_| invalid(format!("{key} must be a JSON array of strings")))?;
        if items.is_empty() || items.len() > 50 || items.iter().any(String::is_empty) {
            return Err(invalid(format!("{key} requires 1 to 50 non-empty values")));
        }
        query.extend(items.into_iter().map(|item| (key.clone(), item)));
    }
    Ok(query)
}

fn validate_conditions(path: &str, body: &Map<String, Value>) -> Result<()> {
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let require = |key: &str| {
        if body.contains_key(key) {
            Ok(())
        } else {
            Err(invalid(format!("{key} is required")))
        }
    };
    if path == "/v5/fht/compliance/tax/private/batch_create" {
        let items = body.get("items").and_then(Value::as_array);
        if !items.is_some_and(|items| {
            !items.is_empty()
                && items.iter().all(|item| {
                    item.get("type")
                        .and_then(Value::as_str)
                        .is_some_and(|t| !t.is_empty())
                        && item.get("number").is_some_and(Value::is_string)
                })
        }) {
            return Err(invalid(
                "items requires objects with a type and a number (\"\" when type=ALL)",
            ));
        }
        if let (Some(start), Some(end)) = (
            body.get("startTime").and_then(Value::as_i64),
            body.get("endTime").and_then(Value::as_i64),
        ) && end <= start
        {
            return Err(invalid("endTime must be later than startTime"));
        }
        if text("exportFileType").is_some_and(|kind| !matches!(kind, "orc" | "csv")) {
            return Err(invalid("exportFileType must be orc or csv"));
        }
    }
    if path == "/v5/spot-margin-trade/set-trade-auto-repay"
        && !matches!(text("autoRepay"), Some("0" | "1"))
    {
        return Err(invalid("autoRepay must be 1 (enable) or 0 (disable)"));
    }
    // 0 means the instrument's quoteMaxValidMs, which also caps any other value.
    if path == "/v5/event/quotes"
        && body
            .get("cancelAfterMs")
            .and_then(Value::as_i64)
            .is_some_and(|ms| ms < 0)
    {
        return Err(invalid(
            "cancelAfterMs must be 0 or a positive number of milliseconds",
        ));
    }
    if path == "/v5/asset/withdraw/create" {
        if body.get("forceChain").and_then(Value::as_i64) != Some(2) {
            require("chain")?;
        }
        if !text("amount").is_some_and(crate::common::is_positive_plain_decimal) {
            return Err(invalid("amount requires a positive plain decimal string"));
        }
    }
    if path == "/v5/rwa/stocks/order" {
        if body.contains_key("qty") && body.contains_key("notional") {
            return Err(invalid("qty and notional are mutually exclusive"));
        }
        if text("side") == Some("SELL") || text("type") != Some("MARKET") {
            require("qty")?;
            if body.contains_key("notional") {
                return Err(invalid("notional requires a market buy"));
            }
        } else if !body.contains_key("qty") {
            require("notional")?;
        }
        if matches!(text("type"), Some("LIMIT" | "STOP_LIMIT")) {
            require("limitPrice")?;
        }
        if matches!(text("type"), Some("STOP" | "STOP_LIMIT")) {
            require("stopPrice")?;
        }
        if text("tradingSession") == Some("24H") && text("type") != Some("LIMIT") {
            return Err(invalid("24H trading requires a limit order"));
        }
        if text("side") == Some("SELL") && text("timeInForce") == Some("IOC") {
            return Err(invalid("SELL does not support IOC"));
        }
    }
    Ok(())
}

fn load_schemas() -> Vec<Endpoint> {
    [
        include_str!("../schemas/trading.json"),
        include_str!("../schemas/account.json"),
        include_str!("../schemas/affiliate.json"),
        include_str!("../schemas/alpha.json"),
        include_str!("../schemas/fiat.json"),
        include_str!("../schemas/withdrawals.json"),
        include_str!("../schemas/bots.json"),
        include_str!("../schemas/broker.json"),
        include_str!("../schemas/card.json"),
        include_str!("../schemas/event.json"),
        include_str!("../schemas/file_upload.json"),
        include_str!("../schemas/pwm.json"),
        include_str!("../schemas/loan.json"),
        include_str!("../schemas/convert.json"),
        include_str!("../schemas/stocks.json"),
        include_str!("../schemas/compliance.json"),
        include_str!("../schemas/referral.json"),
        include_str!("../schemas/subaccount.json"),
        include_str!("../schemas/earn.json"),
        include_str!("../schemas/tax.json"),
        include_str!("../schemas/margin.json"),
        include_str!("../schemas/market.json"),
    ]
    .into_iter()
    .flat_map(|raw| serde_json::from_str::<Vec<Endpoint>>(raw).expect("checked endpoint schemas"))
    .collect()
}
