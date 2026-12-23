//! Schema-driven request validation, encoding and dispatch.
use serde_json::Value;

use super::client::BitgetClient;
use super::params::BitgetParams;
use crate::Result;
use crate::exchange::ValidatedResponse;

#[path = "generated/schema_tables.rs"]
mod endpoints;

pub(super) struct Endpoint {
    path: &'static str,
    post: bool,
    public: bool,
    fields: &'static [&'static str],
    required: &'static [&'static str],
    arrays: &'static [&'static str],
    limit: Option<u64>,
    days: Option<u64>,
}

impl BitgetClient {
    pub(super) async fn table_request(
        &self,
        name: &str,
        params: &BitgetParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        match crate::exchanges::schema::fund_domain(name) {
            Some(crate::exchanges::schema::FundDomain::Withdrawals) => {
                self.withdrawals_table_request(name, params, public).await
            }
            Some(crate::exchanges::schema::FundDomain::Transfers) => {
                self.transfers_table_request(name, params, public).await
            }
            None => self.table_request_transport(name, params, public).await,
        }
    }

    pub(in crate::exchanges::bitget) async fn table_request_transport(
        &self,
        name: &str,
        params: &BitgetParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        let Some(endpoint) = endpoints::endpoint(name) else {
            return Ok(None);
        };
        if endpoint.public != public {
            return Ok(None);
        }
        params.ensure_allowed(endpoint.fields, endpoint.fields.contains(&"symbol"))?;
        crate::exchanges::input_contracts::pairs("bitget", name, &params.only(endpoint.fields))?;
        if params.get("symbol").is_some() && params.get("product_symbol").is_some() {
            return Err(invalid("symbol and product_symbol are mutually exclusive"));
        }
        for key in endpoint.required {
            if *key == "symbol" {
                symbol(params)?;
            } else {
                required(params, key)?;
            }
        }
        for key in endpoint.fields {
            if params.get(key).is_some() {
                required(params, key)?;
            }
        }
        if endpoint.path.contains("/grid/") {
            for key in ["minPrice", "maxPrice", "size", "leverage", "reservedMargin"] {
                if params
                    .get(key)
                    .is_some_and(|s| !crate::common::is_positive_plain_decimal(s))
                {
                    return Err(invalid("grid prices and amounts must be positive decimals"));
                }
            }
            if let (Some(min), Some(max)) = (params.get("minPrice"), params.get("maxPrice"))
                && min.parse::<f64>().unwrap_or_default() >= max.parse::<f64>().unwrap_or_default()
            {
                return Err(invalid("grid minPrice must be below maxPrice"));
            }
            if params
                .get("gridNum")
                .is_some_and(|s| !s.parse::<u64>().is_ok_and(|n| n > 0))
            {
                return Err(invalid("gridNum must be positive"));
            }
            if params
                .get("gridOrderMode")
                .is_some_and(|s| !["arithmetic", "geometric"].contains(&s))
            {
                return Err(invalid("invalid gridOrderMode"));
            }
            if endpoint.path.ends_with("/create-bot")
                && params.get("category") != Some("SPOT")
                && params.get("gridType").is_none()
            {
                return Err(invalid("gridType is required for futures"));
            }
        }
        validate(name, params, endpoint)?;
        let mut pairs = params.only(endpoint.fields);
        if let Some(value) = params.get("product_symbol").or(params.get("symbol")) {
            pairs.retain(|(key, _)| key != "symbol");
            pairs.push((
                "symbol".into(),
                self.exchange_symbol_category(
                    value,
                    params.get("category").or(params.get("productType")),
                )?,
            ));
        }
        if !endpoint.post {
            return Ok(Some(if public {
                self.public_get(endpoint.path, pairs).await?
            } else {
                self.get_private(endpoint.path, pairs).await?
            }));
        }
        let mut body = serde_json::Map::new();
        for (key, value) in pairs {
            if name == "move_uta_positions" && key == "positionList" {
                let value: Value = serde_json::from_str(&value)
                    .map_err(|_| invalid("invalid positionList JSON"))?;
                let items = value
                    .as_array()
                    .ok_or_else(|| invalid("positionList must be an array"))?;
                if items.is_empty() || items.len() > 10 {
                    return Err(invalid("positionList must contain 1..10 entries"));
                }
                for item in items {
                    let object = item
                        .as_object()
                        .ok_or_else(|| invalid("position must be an object"))?;
                    if object.len() != 3
                        || object
                            .keys()
                            .any(|k| !["symbol", "side", "qty"].contains(&k.as_str()))
                        || item["symbol"].as_str().is_none_or(|v| v.is_empty())
                        || !matches!(item["side"].as_str(), Some("buy" | "sell"))
                        || !item["qty"]
                            .as_str()
                            .is_some_and(crate::common::is_positive_plain_decimal)
                    {
                        return Err(invalid(
                            "position requires native symbol, buy/sell side and positive decimal qty",
                        ));
                    }
                }
                body.insert(key, value);
            } else if endpoint.path.contains("/grid/")
                && ["investmentAmount", "triggerParams", "terminationParams"]
                    .contains(&key.as_str())
            {
                let value: Value =
                    serde_json::from_str(&value).map_err(|_| invalid("invalid grid array JSON"))?;
                let items = value
                    .as_array()
                    .filter(|a| !a.is_empty())
                    .ok_or_else(|| invalid("grid array cannot be empty"))?;
                for item in items {
                    let object = item
                        .as_object()
                        .ok_or_else(|| invalid("grid array entries must be objects"))?;
                    let fields: &[&str] = if key == "investmentAmount" {
                        &["coin", "amount"]
                    } else {
                        &["indicatorLength", "threshold", "multiplier", "interval"]
                    };
                    if object.keys().any(|k| !fields.contains(&k.as_str()))
                        || object
                            .values()
                            .any(|v| v.as_str().is_none_or(|s| s.is_empty()))
                    {
                        return Err(invalid("invalid grid object fields"));
                    }
                    if key == "investmentAmount"
                        && (object.len() != 2
                            || !item["amount"]
                                .as_str()
                                .is_some_and(crate::common::is_positive_plain_decimal))
                    {
                        return Err(invalid(
                            "investment requires coin and positive decimal amount",
                        ));
                    }
                }
                body.insert(key, value);
            } else if endpoint.arrays.contains(&key.as_str()) {
                let value: Value =
                    serde_json::from_str(&value).map_err(|_| invalid("expected a JSON array"))?;
                let items = value
                    .as_array()
                    .ok_or_else(|| invalid("expected a JSON array"))?;
                if items.is_empty() || items.len() > 100 {
                    return Err(invalid("list must contain 1 to 100 entries"));
                }
                let items = items
                    .iter()
                    .map(|item| {
                        let text = item
                            .as_str()
                            .filter(|text| !text.trim().is_empty())
                            .ok_or_else(|| invalid("list entries must be nonempty strings"))?;
                        Ok(Value::String(if key == "symbolList" {
                            self.exchange_symbol_category(
                                text,
                                params.get("category").or(params.get("productType")),
                            )?
                        } else {
                            text.to_string()
                        }))
                    })
                    .collect::<Result<Vec<_>>>()?;
                body.insert(key, Value::Array(items));
            } else {
                body.insert(key, Value::String(value));
            }
        }
        Ok(Some(
            self.post_private(endpoint.path, Value::Object(body))
                .await?,
        ))
    }
}

use crate::exchanges::bitget::params::schema_invalid as invalid;
fn validate_passphrase(value: &str) -> Result<()> {
    if !(8..=32).contains(&value.len())
        || !value.bytes().all(|b| b.is_ascii_alphanumeric())
        || !value.bytes().any(|b| b.is_ascii_alphabetic())
        || !value.bytes().any(|b| b.is_ascii_digit())
    {
        return Err(invalid("passphrase requires 8..32 letters and digits"));
    }
    Ok(())
}
fn validate_string_list(value: &Value, key: &str, max: usize, choices: &[&str]) -> Result<()> {
    let items = value
        .as_array()
        .ok_or_else(|| invalid(format!("{key} must be an array")))?;
    let mut seen = std::collections::HashSet::new();
    if items.is_empty() || items.len() > max {
        return Err(invalid(format!("invalid {key} list length")));
    }
    for item in items {
        let text = item
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| invalid("list entries must be nonempty strings"))?;
        if !seen.insert(text) || (!choices.is_empty() && !choices.contains(&text)) {
            return Err(invalid(format!("duplicate or unsupported {key}")));
        }
    }
    Ok(())
}
use crate::exchanges::bitget::params::schema_required as required;
fn symbol(params: &BitgetParams) -> Result<&str> {
    params
        .get("product_symbol")
        .or_else(|| params.get("symbol"))
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| invalid("product_symbol or symbol is required"))
}
fn choices(params: &BitgetParams, key: &str, choices: &[&str]) -> Result<()> {
    if params
        .get(key)
        .is_some_and(|value| !choices.contains(&value))
    {
        return Err(invalid(format!("unsupported {key}")));
    }
    Ok(())
}
fn integer(params: &BitgetParams, key: &str) -> Result<Option<u64>> {
    params
        .get(key)
        .map(|value| {
            value
                .parse()
                .map_err(|_| invalid(format!("{key} must be an unsigned integer")))
        })
        .transpose()
}
fn positive(params: &BitgetParams, key: &str) -> Result<()> {
    if let Some(value) = params.get(key) {
        crate::exchanges::schema::encode(key, value, "decimal")?;
    }
    Ok(())
}

fn validate(name: &str, params: &BitgetParams, endpoint: &Endpoint) -> Result<()> {
    if endpoint.path.contains("rate-limit-quota") {
        choices(params, "category", &["spot", "futures"])?;
        if params
            .get("quota")
            .is_some_and(|v| !v.parse::<u64>().is_ok_and(|n| n > 0))
        {
            return Err(invalid("quota must be a positive integer"));
        }
    }
    // Change log 2026-11-19: the small-asset conversion runs on the uta or funding account.
    if matches!(
        name,
        "get_uta_small_assets" | "convert_uta_small_assets" | "get_uta_small_assets_history"
    ) {
        choices(params, "accountType", &["uta", "funding"])?;
    }
    if name == "move_uta_positions" {
        choices(
            params,
            "category",
            &["USDT-FUTURES", "COIN-FUTURES", "USDC-FUTURES"],
        )?;
        if params.get("fromUid") == params.get("toUid") {
            return Err(invalid("source and target accounts must differ"));
        }
    }
    if endpoint.path.ends_with("/quoted-price")
        && params.get("fromCoinSize").is_some() == params.get("toCoinSize").is_some()
    {
        return Err(invalid("provide exactly one conversion amount"));
    }
    if endpoint.path.contains("/convert/") {
        for key in ["fromCoinSize", "toCoinSize", "cnvtPrice"] {
            positive(params, key)?;
        }
        if params.get("fromCoin").is_some() && params.get("fromCoin") == params.get("toCoin") {
            return Err(invalid("conversion coins must differ"));
        }
    }
    if name.starts_with("uta_") || name.starts_with("classic_") {
        if let Some(value) = params.get("passphrase") {
            validate_passphrase(value)?;
        }
        if name == "uta_freeze_sub" {
            choices(params, "operation", &["freeze", "unfreeze"])?;
        }
        if name.contains("sub_api") {
            choices(params, "type", &["read_only", "read_write"])?;
        }
        if name.contains("virtual_subaccount") {
            choices(params, "status", &["normal", "freeze"])?;
        }
    }
    for (key, max, choices) in [
        ("permissions", 2, &["uta_mgt", "uta_trade"][..]),
        (
            "permList",
            4,
            &["read", "spot_trade", "margin_trade", "contract_trade"][..],
        ),
        ("ips", 60, &[][..]),
        ("ipList", 60, &[][..]),
        ("uids", 50, &[][..]),
    ] {
        if endpoint.arrays.contains(&key)
            && let Some(value) = params.get(key)
        {
            let value: Value =
                serde_json::from_str(value).map_err(|_| invalid("invalid list JSON"))?;
            validate_string_list(&value, key, max, choices)?;
        }
    }
    choices(params, "deduct", &["on", "off"])?;
    if name == "create_uta_sub_account" {
        let username = required(params, "username")?;
        if username.chars().count() > 20 {
            return Err(invalid("username must not exceed 20 characters"));
        }
        if params.get("note").is_some_and(|s| s.chars().count() > 50) {
            return Err(invalid("note must not exceed 50 characters"));
        }
        choices(params, "accountMode", &["classic", "unified"])?;
    }
    if name == "set_uta_deposit_account" {
        choices(params, "accountType", &["funding", "unified", "otc"])?;
    }
    if name == "get_uta_cash_dividend_records" {
        choices(params, "type", &["pending", "paid"])?;
    }
    if name == "get_uta_futures_long_short_ratio" {
        choices(
            params,
            "period",
            &["5m", "15m", "30m", "1h", "2h", "4h", "6h", "12h", "1d"],
        )?;
    }
    if name.contains("risk_reserve") {
        choices(
            params,
            "category",
            &["USDT-FUTURES", "USDC-FUTURES", "COIN-FUTURES"],
        )?;
        if endpoint.fields.contains(&"marginCoin") && params.get("category") == Some("COIN-FUTURES")
        {
            required(params, "marginCoin")?;
        }
    }
    if name.ends_with("margin_liquidation_orders") {
        choices(params, "type", &["swap", "place_order"])?;
    }
    // Market maker score weights and institution fee groups split by business line only.
    let business_line = matches!(name, "get_uta_score_weights" | "get_uta_fee_group");
    if business_line {
        choices(params, "category", &["SPOT", "FUTURES"])?;
    }
    for (key, values) in [
        (
            "productType",
            &["USDT-FUTURES", "USDC-FUTURES", "COIN-FUTURES"][..],
        ),
        (
            "category",
            &[
                "SPOT",
                "MARGIN",
                "USDT-FUTURES",
                "USDC-FUTURES",
                "COIN-FUTURES",
            ][..],
        ),
        ("orderType", &["limit", "market"][..]),
        ("side", &["buy", "sell"][..]),
        ("posSide", &["long", "short"][..]),
        ("holdSide", &["long", "short"][..]),
        ("autoMargin", &["on", "off"][..]),
        ("assetMode", &["single", "union"][..]),
        (
            "loanType",
            &["normal", "autoLoan", "autoRepay", "autoLoanAndRepay"][..],
        ),
        ("force", &["gtc", "post_only", "fok", "ioc"][..]),
        (
            "stpMode",
            &["none", "cancel_taker", "cancel_maker", "cancel_both"][..],
        ),
        ("collateralType", &["mainstream", "all", "custom"][..]),
        ("allowCashPlus", &["yes", "no"][..]),
        ("autoBorrow", &["yes", "no"][..]),
        ("allowBorrow", &["yes", "no"][..]),
        ("role", &["initiator", "receiver"][..]),
        ("repayMode", &["auto", "manual"][..]),
    ] {
        if key != "category" || !(business_line || endpoint.path.contains("rate-limit-quota")) {
            choices(params, key, values)?;
        }
    }
    for key in [
        "price",
        "size",
        "openAmount",
        "openPrice",
        "leverage",
        "amount",
        "borrowAmount",
        "repayAmount",
        "baseSize",
        "quoteSize",
    ] {
        positive(params, key)?;
    }
    for key in ["limit", "pageSize", "pageNum"] {
        if let Some(value) = integer(params, key)?
            && (value == 0
                || (key != "pageNum" && endpoint.limit.is_some_and(|maximum| value > maximum)))
        {
            return Err(invalid(format!("{key} is outside the documented range")));
        }
    }
    let start = integer(params, "startTime")?;
    let end = integer(params, "endTime")?;
    if let (Some(start), Some(end)) = (start, end)
        && (end < start
            || endpoint
                .days
                .is_some_and(|days| end - start > days * 86_400_000))
    {
        return Err(invalid("time range exceeds the documented bounds"));
    }
    if name == "get_uta_max_open_available" {
        if params.get("orderType") == Some("limit") {
            required(params, "price")?;
        }
        // UTA change log 2026-10-15: crossed (default) or isolated.
        choices(params, "marginMode", &["crossed", "isolated"])?;
    }
    if name == "set_uta_collateral_type" && params.get("collateralType") == Some("custom") {
        required(params, "collateralCoins")?;
    }
    if name == "set_uta_account_mode" {
        choices(params, "mode", &["basic", "advanced", "isolated"])?;
        choices(params, "deltaSwitch", &["yes", "no"])?;
        if params.get("deltaSwitch").is_some() && params.get("mode") != Some("advanced") {
            return Err(invalid("deltaSwitch requires advanced mode"));
        }
    }
    if name.starts_with("transfer_uta_") || name == "get_uta_transferable_coins" {
        for key in ["fromType", "toType"] {
            let types: &[&str] = if name == "transfer_uta_sub_to_master" {
                if key == "fromType" {
                    &["spot", "uta"]
                } else {
                    &["spot", "p2p", "uta"]
                }
            } else if name == "transfer_uta_sub_account" {
                &[
                    "spot",
                    "p2p",
                    "coin_futures",
                    "usdt_futures",
                    "usdc_futures",
                    "crossed_margin",
                    "uta",
                ]
            } else {
                &[
                    "spot",
                    "p2p",
                    "coin_futures",
                    "usdt_futures",
                    "usdc_futures",
                    "crossed_margin",
                    "isolated_margin",
                    "uta",
                ]
            };
            choices(params, key, types)?;
            if name == "transfer_uta_account" && params.get(key) == Some("isolated_margin") {
                symbol(params)?;
            }
        }
        // Change log 2026-11-03: sub-transfer takes at most 50 characters, the others 64.
        let max = if name == "transfer_uta_sub_account" {
            50
        } else {
            64
        };
        if params
            .get("clientOid")
            .is_some_and(|value| value.len() > max)
        {
            return Err(invalid(format!(
                "clientOid allows at most {max} characters"
            )));
        }
    }
    if name.contains("_margin_") {
        for key in ["borrowAmount", "repayAmount"] {
            if let Some(value) = params.get(key)
                && (value.matches('.').count() > 1
                    || !value.chars().all(|c| c.is_ascii_digit() || c == '.')
                    || value
                        .split_once('.')
                        .is_some_and(|(_, decimals)| decimals.len() > 8))
            {
                return Err(invalid(
                    "borrowAmount and repayAmount allow at most 8 decimal places",
                ));
            }
        }
        if name.starts_with("place_") && name.ends_with("_order") {
            if params.get("orderType") == Some("limit") {
                required(params, "price")?;
                required(params, "baseSize")?;
            } else if params.get("side") == Some("buy") {
                required(params, "quoteSize")?;
            } else {
                required(params, "baseSize")?;
            }
        }
        if name.starts_with("cancel_")
            && !["orderId", "clientOid"]
                .iter()
                .any(|key| params.get(key).is_some_and(|v| !v.is_empty()))
        {
            return Err(invalid("orderId or clientOid is required"));
        }
    }
    Ok(())
}

mod request_tables;
