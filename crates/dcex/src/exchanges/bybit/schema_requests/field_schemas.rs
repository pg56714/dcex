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
        validate_paging(&endpoint.path, &body)?;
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

/// Page numbers start at 1 and page sizes are positive, whether the docs type them as strings
/// or integers. The referral lists document 0 as "use the default", so 0 stays valid there.
fn validate_paging(path: &str, body: &Map<String, Value>) -> Result<()> {
    let range = |key: &str, minimum: i64, maximum: i64| {
        let value = match body.get(key) {
            None => return Ok(()),
            Some(Value::String(value)) => value.parse::<i64>().ok(),
            Some(value) => value.as_i64(),
        };
        if value.is_some_and(|value| (minimum..=maximum).contains(&value)) {
            Ok(())
        } else if maximum == i64::MAX {
            Err(invalid(format!("{key} must be an integer from {minimum}")))
        } else {
            Err(invalid(format!("{key} must be {minimum} to {maximum}")))
        }
    };
    let first = i64::from(!path.starts_with("/v5/referral/"));
    for key in ["page", "pageIndex", "pageNo", "pageSize"] {
        range(key, first, i64::MAX)?;
    }
    match path {
        "/v5/compliance/appeal/list" => range("pageSize", 1, 100),
        "/v5/user/invitation/referrals" => range("size", 1, 100),
        "/v5/p2p/chat/session/list_v1" => range("size", 1, i64::MAX),
        _ => Ok(()),
    }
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
    if path == "/fht/compliance/tax/v3/private/create" {
        // Tax API V3 enum page: each report type has its own numbered reports.
        let reports = match text("type") {
            Some("TRADE") => 4,
            Some("P&L" | "AIRDROP") => 1,
            Some("EARN") => 8,
            Some("DEPOSIT&WITHDRAWAL") => 7,
            Some("BONUS") => 2,
            _ => {
                return Err(invalid(
                    "type must be TRADE, P&L, EARN, DEPOSIT&WITHDRAWAL, BONUS or AIRDROP",
                ));
            }
        };
        if !text("number")
            .filter(|n| n.len() == 1 && n.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (1..=reports).contains(&n))
        {
            return Err(invalid(format!(
                "number must be 1 to {reports} for this report type"
            )));
        }
        // UNIX seconds as strings, read as 00:00 UTC of their day; one request covers at most
        // 60 days from startTime, and endTime is excluded. Ten digits rule out milliseconds.
        let seconds = |key: &str| {
            text(key)
                .filter(|value| {
                    (1..=10).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit())
                })
                .and_then(|value| value.parse::<u64>().ok())
        };
        let (Some(start), Some(end)) = (seconds("startTime"), seconds("endTime")) else {
            return Err(invalid("startTime and endTime require UNIX seconds"));
        };
        if end <= start {
            return Err(invalid("endTime must be later than startTime"));
        }
        if end / 86_400 - start / 86_400 > 60 {
            return Err(invalid("endTime may be at most 60 days after startTime"));
        }
    }
    if path.starts_with("/v5/p2p/") {
        validate_p2p(path, body)?;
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
        if text("questionnaire").is_some_and(|questionnaire| {
            questionnaire.len() > 16_384
                || !serde_json::from_str::<Value>(questionnaire).is_ok_and(|v| v.is_object())
        }) {
            return Err(invalid(
                "questionnaire must be a JSON object string of at most 16384 bytes",
            ));
        }
    }
    if path == "/v5/crypto-loan-common/loan-position" {
        // An empty alias clears the stored one, so only the position ID must not be blank.
        if text("positionId").is_some_and(|id| id.trim().is_empty()) {
            return Err(invalid("positionId must not be empty"));
        }
        if !body.contains_key("positionId") {
            require("mode")?;
        }
        if body
            .get("mode")
            .is_some_and(|mode| mode.as_i64() != Some(0))
        {
            return Err(invalid("mode must be 0 (normal position)"));
        }
    }
    if path == "/v5/ins/liquidity/performance"
        && !text("dateHour").is_some_and(|hour| {
            hour.len() == 19
                && hour.ends_with(":00:00")
                && hour
                    .bytes()
                    .zip(*b"0000-00-00T00:00:00")
                    .all(|(have, want)| {
                        if want == b'0' {
                            have.is_ascii_digit()
                        } else {
                            have == want
                        }
                    })
        })
    {
        return Err(invalid("dateHour must be a UTC hour, YYYY-MM-DDTHH:00:00"));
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

/// Documented P2P values (bybit-exchange/docs 5486abf0). P2P numbers are strings on the ad
/// routes and JSON integers on the order and chat routes, as each request table types them.
fn validate_p2p(path: &str, body: &Map<String, Value>) -> Result<()> {
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let integer = |key: &str| body.get(key).and_then(Value::as_i64);
    // An optional value must be one of `allowed`; a missing one is left to the server default.
    let one_of = |value: Option<&str>, allowed: &[&str], message: &str| match value {
        Some(value) if !allowed.contains(&value) => Err(invalid(message.to_string())),
        _ => Ok(()),
    };
    // Page sizes given as strings (ad routes) or integers (order routes) must be 1..=max.
    let page_size = |key: &str, max: i64| {
        let size = match body.get(key) {
            None => return Ok(()),
            Some(Value::String(size)) => size.parse::<i64>().ok(),
            Some(size) => size.as_i64(),
        };
        if size.is_some_and(|size| (1..=max).contains(&size)) {
            Ok(())
        } else {
            Err(invalid(format!("{key} must be 1 to {max}")))
        }
    };
    match path {
        "/v5/p2p/item/create" | "/v5/p2p/item/update" => {
            match text("priceType") {
                // The official examples send an empty premium for a fixed-rate ad.
                Some("0") => {}
                Some("1") => {
                    if text("premium").is_none_or(|premium| premium.trim().is_empty()) {
                        return Err(invalid("premium is required for a variable-rate ad"));
                    }
                }
                _ => {
                    return Err(invalid(
                        "priceType must be 0 (fixed rate) or 1 (variable rate)",
                    ));
                }
            }
            if text("remark").is_some_and(|remark| remark.chars().count() > 900) {
                return Err(invalid("remark may be at most 900 characters"));
            }
            let ids = body.get("paymentIds").and_then(Value::as_array);
            if !ids.is_some_and(|ids| {
                ids.len() <= 5
                    && ids
                        .iter()
                        .all(|id| id.as_str().is_some_and(|id| !id.trim().is_empty()))
            }) {
                return Err(invalid(
                    "paymentIds takes at most 5 payment method IDs as strings",
                ));
            }
            if path == "/v5/p2p/item/create" {
                one_of(
                    text("side"),
                    &["0", "1"],
                    "side must be 0 (buy) or 1 (sell)",
                )?;
                one_of(
                    text("itemType"),
                    &["ORIGIN", "BULK"],
                    "itemType must be ORIGIN or BULK",
                )?;
            } else {
                one_of(
                    text("actionType"),
                    &["MODIFY", "ACTIVE"],
                    "actionType must be MODIFY or ACTIVE",
                )?;
            }
        }
        "/v5/p2p/item/personal/list" => {
            one_of(
                text("side"),
                &["0", "1"],
                "side must be 0 (buy) or 1 (sell)",
            )?;
            one_of(
                text("status"),
                &["1", "2"],
                "status must be 1 (sold out) or 2 (available)",
            )?;
            page_size("size", 30)?;
        }
        "/v5/p2p/item/online" => {
            one_of(
                text("side"),
                &["0", "1"],
                "side must be 0 (buy) or 1 (sell)",
            )?;
            page_size("size", 300)?;
        }
        "/v5/p2p/order/simplifyList" | "/v5/p2p/order/pending/simplifyList" => {
            if integer("side").is_some_and(|side| !matches!(side, 0 | 1)) {
                return Err(invalid("side must be 0 (buy) or 1 (sell)"));
            }
            page_size("size", 30)?;
        }
        "/v5/p2p/chat/session/list_v1" => {
            if !integer("readStatus").is_some_and(|status| matches!(status, 0..=2)) {
                return Err(invalid(
                    "readStatus must be 0 (unread), 1 (read) or 2 (all)",
                ));
            }
            one_of(
                text("type"),
                &["GROUP", "SINGLE"],
                "type must be GROUP or SINGLE",
            )?;
        }
        "/v5/p2p/chat/message/listpage_v1" => page_size("limit", 30)?,
        "/v5/p2p/chat/message/send_v1" => {
            if text("message").is_some_and(|message| message.chars().count() > 1000) {
                return Err(invalid("message may be at most 1000 characters"));
            }
            // The table lists lowercase types; the upload page calls them PIC, PDF and VIDEO.
            if !text("contentType").is_some_and(|kind| {
                ["str", "pic", "pdf", "video"]
                    .iter()
                    .any(|allowed| kind.eq_ignore_ascii_case(allowed))
            }) {
                return Err(invalid("contentType must be str, pic, pdf or video"));
            }
        }
        "/v5/p2p/order/buyer/examine/sellerCancelOrderApply" => match text("examineResult") {
            Some("PASS") => {}
            Some("REJECT") => {
                for key in ["rejectReason", "rejectProofs"] {
                    if text(key).is_none_or(|value| value.trim().is_empty()) {
                        return Err(invalid(format!("{key} is required to reject")));
                    }
                }
            }
            _ => return Err(invalid("examineResult must be PASS or REJECT")),
        },
        _ => {}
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
        include_str!("../schemas/p2p.json"),
        include_str!("../schemas/margin.json"),
        include_str!("../schemas/market.json"),
    ]
    .into_iter()
    .flat_map(|raw| serde_json::from_str::<Vec<Endpoint>>(raw).expect("checked endpoint schemas"))
    .collect()
}
