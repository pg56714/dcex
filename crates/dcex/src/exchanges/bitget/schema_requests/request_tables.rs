//! Additional operations extracted from Bitget's published OpenAPI documentation.
use crate::exchanges::bitget::{client::BitgetClient, params::BitgetParams};
use crate::{Result, exchange::ValidatedResponse, http::HttpMethod};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::sync::OnceLock;

use crate::exchanges::schema::Field;
#[derive(Deserialize)]
struct Endpoint {
    name: String,
    method: String,
    path: String,
    public: bool,
    confirm: bool,
    fields: Vec<Field>,
}

use crate::exchanges::bitget::params::schema_invalid as invalid;

impl BitgetClient {
    pub(in crate::exchanges::bitget) async fn catalog_request(
        &self,
        name: &str,
        p: &BitgetParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        match crate::exchanges::schema::fund_domain(name) {
            Some(crate::exchanges::schema::FundDomain::Withdrawals) => {
                self.withdrawals_catalog_request(name, p, public).await
            }
            Some(crate::exchanges::schema::FundDomain::Transfers) => {
                self.transfers_catalog_request(name, p, public).await
            }
            None => self.catalog_request_transport(name, p, public).await,
        }
    }

    pub(in crate::exchanges::bitget) async fn catalog_request_transport(
        &self,
        name: &str,
        p: &BitgetParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        static ENDPOINTS: OnceLock<Vec<Endpoint>> = OnceLock::new();
        let endpoints = ENDPOINTS.get_or_init(load_schemas);
        let Some(endpoint) = endpoints
            .iter()
            .find(|e| e.name == name && e.public == public)
        else {
            return Ok(None);
        };
        let mut allowed: Vec<&str> = endpoint.fields.iter().map(|f| f.name.as_str()).collect();
        if endpoint.confirm {
            allowed.push("confirm");
            if p.get("confirm") != Some("true") {
                return Err(invalid("confirm=true is required"));
            }
        }
        p.ensure_allowed(&allowed, false)?;
        // POST bodies skip the query check in `request`, so apply the shared rules here.
        crate::exchanges::bitget::params::validate_common(&p.only(&allowed))?;
        documented_rules(name, p)?;
        let mut query = Vec::new();
        let mut body = Map::new();
        for field in &endpoint.fields {
            let Some(raw) = p.get(&field.name) else {
                if field.required {
                    return Err(invalid(format!("missing {}", field.name)));
                }
                continue;
            };
            let value = field.encode(raw)?;
            if field.location == "query" {
                query.push((field.name.clone(), raw.into()));
            } else {
                body.insert(field.name.clone(), value);
            }
        }
        let response = if endpoint.method == "GET" {
            if public {
                self.public_get(&endpoint.path, query).await?
            } else {
                self.get_private(&endpoint.path, query).await?
            }
        } else {
            let path = if query.is_empty() {
                endpoint.path.clone()
            } else {
                format!(
                    "{}?{}",
                    endpoint.path,
                    crate::exchanges::bitget::signing::encode_params(&query)
                )
            };
            let body = if endpoint.fields.iter().any(|f| f.location == "body") {
                Some(serde_json::to_vec(&Value::Object(body)).map_err(|e| invalid(e.to_string()))?)
            } else {
                None
            };
            self.request(HttpMethod::Post, path, vec![], body, !public)
                .await?
        };
        Ok(Some(response))
    }
}

/// Rules a catalog operation's docs state in prose, which its field schemas cannot carry.
fn documented_rules(name: &str, p: &BitgetParams) -> Result<()> {
    let one_of = |key: &str, values: &[&str]| match p.get(key) {
        Some(value) if !values.contains(&value) => Err(invalid(format!(
            "{key} must be one of {}",
            values.join(", ")
        ))),
        _ => Ok(()),
    };
    if name == "institutional_loan_get_max_transferable" {
        one_of("inAccountType", &["spot", "uta", "p2p"])?;
    }
    let limited = |max: u64| match p.get("limit").and_then(|value| value.parse::<u64>().ok()) {
        Some(limit) if limit > max => Err(invalid(format!("limit must be at most {max}"))),
        _ => Ok(()),
    };
    let range = |key: &str, max: u64| match p.get(key) {
        Some(value)
            if !value
                .parse::<u64>()
                .is_ok_and(|number| (1..=max).contains(&number)) =>
        {
            Err(invalid(format!("{key} must be an integer from 1 to {max}")))
        }
        _ => Ok(()),
    };
    let within_days = |days: u64| {
        let time = |key: &str| p.get(key).and_then(|value| value.parse::<u64>().ok());
        match (time("startTime"), time("endTime")) {
            (Some(start), Some(end)) if end.saturating_sub(start) > days * 86_400_000 => {
                Err(invalid(format!(
                    "startTime and endTime may span at most {days} days"
                )))
            }
            _ => Ok(()),
        }
    };
    match name {
        // Fixed-rate loans (2026-12-17).
        "margin_borrow_fixed_loan_borrow" => one_of("autoToFloating", &["yes", "no"])?,
        "margin_borrow_fixed_loan_get_orders" => one_of("status", &["active", "partiallyRepaid"])?,
        "margin_borrow_fixed_loan_get_history_orders" => {
            if p.get("status").is_some_and(|value| {
                value
                    .split(',')
                    .any(|item| !["repaid", "convertedToFloating"].contains(&item.trim()))
            }) {
                return Err(invalid(
                    "status must list repaid or convertedToFloating, separated by commas",
                ));
            }
            limited(100)?;
            within_days(90)?;
        }
        "stock_plus_stock_quotes_get_candlestick"
        | "stock_plus_stock_quotes_get_history_candlestick"
        | "stock_plus_stock_quotes_get_trade_detail" => range("count", 1000)?,
        "stock_plus_assets_get_cash_flow" => {
            range("page", u64::MAX)?;
            range("size", 10_000)?;
        }
        // P2P order chat (2026-12-23).
        "p2p_order_management_get_chat_list" => {
            limited(50)?;
            within_days(30)?;
        }
        "p2p_order_management_get_chat_messages" => limited(50)?,
        "p2p_order_management_download_file"
            if p.get("msgId").is_none() && p.get("paymentUrl").is_none() =>
        {
            return Err(invalid("msgId or paymentUrl is required"));
        }
        "p2p_order_management_send_chat_message" => {
            let content = p.get("content").unwrap_or_default();
            if content.is_empty() {
                return Err(invalid(
                    "content is required: the text, or an uploaded filePath",
                ));
            }
            if p.get("msgType") == Some("text") && content.chars().count() > 1000 {
                return Err(invalid(
                    "content must be 1 to 1000 characters for msgType=text",
                ));
            }
        }
        _ => {}
    }
    if !name.starts_with("custody_") {
        return Ok(());
    }
    // Custody (2026-12-02): virtual sub-accounts cannot be created on Fireblocks.
    if name == "custody_create_custody_sub" {
        one_of("custodyChannel", &["copper", "oasis", "sinohope", "osl"])?;
        let username = p.get("username").unwrap_or_default();
        if username.len() > 20 || !username.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(invalid("username must contain 1..20 lowercase letters"));
        }
    } else {
        one_of(
            "custodyChannel",
            &["copper", "oasis", "sinohope", "fireblocks", "osl"],
        )?;
    }
    one_of("type", &["in", "out"])?;
    one_of("permissionType", &["read_only", "read_write"])?;
    let max = if name == "custody_get_settlement_records" {
        20
    } else {
        100
    };
    limited(max)?;
    if p.get("startTime").is_some() != p.get("endTime").is_some() {
        return Err(invalid("startTime and endTime go together"));
    }
    if p.get("note").is_some_and(|note| note.chars().count() > 50) {
        return Err(invalid("note must not exceed 50 characters"));
    }
    if let Some(value) = p.get("passphrase") {
        super::validate_passphrase(value)?;
    }
    if let Some(value) = p.get("permissions") {
        let value: Value = serde_json::from_str(value).map_err(|_| invalid("invalid list JSON"))?;
        super::validate_string_list(&value, "permissions", 2, &["uta_mgt", "uta_trade"])?;
    }
    Ok(())
}

fn load_schemas() -> Vec<Endpoint> {
    [
        include_str!("../schemas/broker.json"),
        include_str!("../schemas/cfd.json"),
        include_str!("../schemas/market.json"),
        include_str!("../schemas/loan.json"),
        include_str!("../schemas/margin.json"),
        include_str!("../schemas/announcements.json"),
        include_str!("../schemas/copy_trading.json"),
        include_str!("../schemas/institutional_loan.json"),
        include_str!("../schemas/p2p.json"),
        include_str!("../schemas/tax.json"),
        include_str!("../schemas/stocks.json"),
        include_str!("../schemas/affiliate.json"),
        include_str!("../schemas/earn.json"),
        include_str!("../schemas/stp.json"),
        include_str!("../schemas/custody.json"),
    ]
    .into_iter()
    .flat_map(|raw| serde_json::from_str::<Vec<Endpoint>>(raw).expect("checked endpoint schemas"))
    .collect()
}
