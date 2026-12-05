//! Schema-driven request validation, encoding and dispatch.
use super::client::{BinanceClient, BinanceMarket};
use super::params::PublicParams;
#[path = "generated/schema_tables.rs"]
mod endpoints;
use crate::Result;
use crate::exchange::ValidatedResponse;
use crate::http::HttpMethod;
use endpoints::ENDPOINTS;

/// `min` and `max` bound an integer field (kind `i`) where the docs state a range, `max_len` caps
/// the characters of a value where the docs state a maximum length, and `max_items` caps the
/// values of an array field (kinds `r` and `z`). `location` is `Some("body")` for a field the docs
/// send in the JSON body.
pub(super) struct Field {
    pub key: &'static str,
    pub kind: char,
    pub required: bool,
    pub choices: &'static [&'static str],
    pub min: Option<u64>,
    pub max: Option<u64>,
    pub max_len: Option<u64>,
    pub max_items: Option<u64>,
    pub location: Option<&'static str>,
}
/// `symbols` is `Some("native")` where the docs name symbols in their own form (for example the
/// block matching pair `BTC/USDT`): `symbol` is then sent as written, never resolved through the
/// product table. `auth` is `Some("timed")` where the docs ask for the API key, timestamp and
/// recvWindow but no signature. `body` is `Some("json")` where the docs send the body fields as a
/// JSON object that the signature does not cover.
pub(super) struct Endpoint {
    pub name: &'static str,
    pub market: BinanceMarket,
    pub symbol_market: BinanceMarket,
    pub method: HttpMethod,
    pub path: &'static str,
    pub public: bool,
    pub api_key: bool,
    pub allowed: &'static [&'static str],
    pub fields: &'static [Field],
    pub symbols: Option<&'static str>,
    pub auth: Option<&'static str>,
    pub body: Option<&'static str>,
}
use crate::exchanges::binance::params::invalid;

impl BinanceClient {
    pub(super) async fn table_request(
        &self,
        name: &str,
        params: &PublicParams,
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

    pub(in crate::exchanges::binance) async fn table_request_transport(
        &self,
        name: &str,
        params: &PublicParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        let Some(endpoint) = ENDPOINTS
            .iter()
            .find(|e| e.name == name && e.public == public)
        else {
            return Ok(None);
        };
        params.ensure_allowed(endpoint.allowed)?;
        crate::exchanges::input_contracts::pairs("binance", name, &params.0)?;
        let repeated = |key: &str| {
            endpoint
                .fields
                .iter()
                .any(|field| field.key == key && matches!(field.kind, 'q' | 'r'))
        };
        let singleton_keys: Vec<_> = params
            .0
            .iter()
            .filter(|(k, _)| !(name == "wallet_dust_transfer" && k == "asset") && !repeated(k))
            .map(|(k, _)| k)
            .collect();
        let keys: std::collections::BTreeSet<_> = singleton_keys.iter().collect();
        if keys.len() != singleton_keys.len() {
            return Err(invalid("duplicate parameter"));
        }
        if params.get("product_symbol").is_some() && params.get("symbol").is_some() {
            return Err(invalid("use product_symbol or symbol, exclusively"));
        }
        let mut query = Vec::new();
        for field in endpoint.fields {
            if name == "wallet_dust_transfer" && field.key == "asset" {
                let assets: Vec<_> = params.0.iter().filter(|(key, _)| key == "asset").collect();
                if assets.is_empty() || assets.iter().any(|(_, value)| value.trim().is_empty()) {
                    return Err(invalid("asset must contain at least one nonempty asset"));
                }
                query.push((
                    "asset".into(),
                    assets
                        .into_iter()
                        .map(|(_, value)| value.as_str())
                        .collect::<Vec<_>>()
                        .join(","),
                ));
                continue;
            }
            // Kinds `q` and `r`: an array the docs send exploded, one key=value pair per value;
            // `r` values are integers.
            if matches!(field.kind, 'q' | 'r') {
                let values: Vec<_> = params
                    .0
                    .iter()
                    .filter(|(key, _)| key == field.key)
                    .map(|(_, value)| (field.key.to_string(), value.clone()))
                    .collect();
                if values.is_empty() && field.required {
                    return Err(invalid(format!("{} is required", field.key)));
                }
                if field.kind == 'r'
                    && values
                        .iter()
                        .any(|(_, value)| value.parse::<u64>().is_err())
                {
                    return Err(invalid(format!("{} takes nonnegative integers", field.key)));
                }
                if let Some(most) = field.max_items
                    && values.len() > usize::try_from(most).unwrap_or(usize::MAX)
                {
                    return Err(invalid(format!(
                        "{} takes at most {most} values",
                        field.key
                    )));
                }
                query.extend(values);
                continue;
            }
            let canonical = if field.key == "symbol" {
                params.get("product_symbol")
            } else {
                None
            };
            let Some(value) = canonical.or_else(|| params.get(field.key)) else {
                if field.required {
                    return Err(invalid(format!("{} is required", field.key)));
                }
                continue;
            };
            if value.trim().is_empty() {
                return Err(invalid(format!("{} cannot be empty", field.key)));
            }
            if let Some(most) = field.max_len
                && value.chars().count() > usize::try_from(most).unwrap_or(usize::MAX)
            {
                return Err(invalid(format!(
                    "{} must be at most {most} characters",
                    field.key
                )));
            }
            if !field.choices.is_empty() && !field.choices.contains(&value) {
                return Err(invalid(format!("invalid {}", field.key)));
            }
            if field.kind == 'd' {
                crate::exchanges::schema::encode(field.key, value, "decimal")?;
            }
            match field.kind {
                'i' => {
                    let number = value.parse::<u64>().map_err(|_| {
                        invalid(format!("{} must be a nonnegative integer", field.key))
                    })?;
                    let low = field.min.unwrap_or(0);
                    if number < low || field.max.is_some_and(|high| number > high) {
                        return Err(invalid(match field.max {
                            Some(high) => format!("{} must be between {low} and {high}", field.key),
                            None => format!("{} must be at least {low}", field.key),
                        }));
                    }
                }
                'd' => {
                    if !crate::common::is_positive_plain_decimal(value) {
                        return Err(invalid(format!("{} must be positive", field.key)));
                    }
                }
                // A plain decimal that may be zero, where the docs allow 0.
                'n' => {
                    let (whole, fraction) = value.split_once('.').unwrap_or((value, "0"));
                    if whole.is_empty()
                        || fraction.is_empty()
                        || !whole
                            .bytes()
                            .chain(fraction.bytes())
                            .all(|b| b.is_ascii_digit())
                    {
                        return Err(invalid(format!(
                            "{} must be a plain decimal of at least 0",
                            field.key
                        )));
                    }
                }
                'b' => {
                    value
                        .parse::<bool>()
                        .map_err(|_| invalid(format!("{} must be true or false", field.key)))?;
                }
                'j' => {
                    let items: Vec<serde_json::Value> = serde_json::from_str(value)
                        .map_err(|_| invalid("orderArgs must be a JSON array"))?;
                    if items.is_empty() || items.len() > 10 {
                        return Err(invalid("orderArgs must contain 1..10 positions"));
                    }
                    for (index, item) in items.iter().enumerate() {
                        let object = item
                            .as_object()
                            .ok_or_else(|| invalid("position must be an object"))?;
                        if object.len() != 3
                            || !object.keys().all(|k| {
                                matches!(k.as_str(), "symbol" | "quantity" | "positionSide")
                            })
                        {
                            return Err(invalid(
                                "position requires symbol, quantity and positionSide",
                            ));
                        }
                        let symbol = item["symbol"]
                            .as_str()
                            .filter(|s| {
                                !s.is_empty()
                                    && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                            })
                            .ok_or_else(|| invalid("invalid position symbol"))?;
                        let quantity = item["quantity"]
                            .as_str()
                            .filter(|s| crate::common::is_positive_plain_decimal(s))
                            .ok_or_else(|| invalid("quantity must be a positive decimal string"))?;
                        let side = item["positionSide"]
                            .as_str()
                            .filter(|s| ["BOTH", "LONG", "SHORT"].contains(s))
                            .ok_or_else(|| invalid("invalid positionSide"))?;
                        for (key, value) in [
                            ("symbol", symbol),
                            ("quantity", quantity),
                            ("positionSide", side),
                        ] {
                            query.push((format!("orderArgs[{index}].{key}"), value.to_string()));
                        }
                    }
                    continue;
                }
                'a' => {
                    let values: Vec<String> = serde_json::from_str(value)
                        .map_err(|_| invalid("symbols must be a JSON string array"))?;
                    if values.is_empty() || values.iter().any(|s| s.trim().is_empty()) {
                        return Err(invalid("symbols must not be empty"));
                    }
                }
                // A JSON array of integers, sent as written.
                'z' => {
                    let items: Vec<u64> = serde_json::from_str(value).map_err(|_| {
                        invalid(format!("{} must be a JSON array of integers", field.key))
                    })?;
                    if let Some(most) = field.max_items
                        && items.len() > usize::try_from(most).unwrap_or(usize::MAX)
                    {
                        return Err(invalid(format!(
                            "{} takes at most {most} values",
                            field.key
                        )));
                    }
                }
                _ => {}
            }
            let value = if let Some(canonical) = canonical {
                self.exchange_symbol_for(canonical, endpoint.symbol_market)?
            } else if field.key == "symbol" && endpoint.symbols != Some("native") {
                self.exchange_symbol_for(value, endpoint.symbol_market)?
            } else {
                value.to_string()
            };
            if field.key == "symbol"
                && endpoint.symbol_market == BinanceMarket::CoinFutures
                && !value
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            {
                return Err(invalid(
                    "COIN-M requires a native symbol such as BTCUSD_PERP",
                ));
            }
            query.push((field.key.to_string(), value));
        }
        validate(endpoint, params)?;
        let response = if endpoint.body == Some("json") {
            self.json_body_transport(endpoint, query).await?
        } else if endpoint.auth == Some("timed") {
            self.timed_api_key_request(endpoint.method, endpoint.market, endpoint.path, query)
                .await?
        } else if endpoint.api_key {
            self.api_key_request(endpoint.method, endpoint.market, endpoint.path, query)
                .await?
        } else {
            self.request(
                endpoint.method,
                endpoint.market,
                endpoint.path,
                query,
                !public,
            )
            .await?
        };
        Ok(Some(response))
    }

    /// Sends the body fields of `query` as a JSON object, typed as the docs give them, and the
    /// rest as the signed query string.
    async fn json_body_transport(
        &self,
        endpoint: &Endpoint,
        query: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let field = |key: &str| endpoint.fields.iter().find(|field| field.key == key);
        let (body, query): (Vec<_>, Vec<_>) = query
            .into_iter()
            .partition(|(key, _)| field(key).is_some_and(|field| field.location == Some("body")));
        let mut object = serde_json::Map::new();
        for (key, value) in &body {
            let json = match field(key).map(|field| field.kind) {
                Some('d' | 'n' | 'i' | 'z') => serde_json::from_str(value)
                    .map_err(|_| invalid(format!("{key} is not a JSON value")))?,
                Some('b') => serde_json::Value::Bool(value == "true"),
                _ => serde_json::Value::String(value.clone()),
            };
            object.insert(key.clone(), json);
        }
        self.json_body_request(
            endpoint.method,
            endpoint.market,
            endpoint.path,
            query,
            body,
            serde_json::Value::Object(object),
        )
        .await
    }
}

fn validate(endpoint: &Endpoint, p: &PublicParams) -> Result<()> {
    super::order_lists::validate(endpoint.path, p)?;
    super::equity_rules::validate(endpoint.path, p)?;
    super::params::validate_common(p)?;
    if endpoint.name == "set_options_cancel_countdown" {
        let countdown = p
            .u64("countdownTime")?
            .ok_or_else(|| invalid("countdownTime is required"))?;
        if countdown != 0 && countdown < 5000 {
            return Err(invalid(
                "countdownTime must be 0 or at least 5000 milliseconds",
            ));
        }
    }
    if endpoint.name == "send_options_cancel_heartbeat" {
        let value = p.required("underlyings")?;
        if value.split(',').any(|s| {
            s.is_empty()
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        }) {
            return Err(invalid(
                "underlyings must be comma-separated native asset symbols",
            ));
        }
    }
    if endpoint.name == "set_options_mmp_config" {
        p.optional_u64_range("windowTimeInMilliseconds", 0, 5000)?;
        for key in ["qtyLimit", "deltaLimit"] {
            if !crate::common::is_positive_plain_decimal(p.required(key)?) {
                return Err(invalid(format!(
                    "{key} must be a positive plain decimal string"
                )));
            }
        }
    }
    let path = endpoint.path;
    if path.ends_with("/capital/deposit/subAddress")
        && p.get("network") == Some("LIGHTNING")
        && p.get("amount").is_none()
    {
        return Err(invalid("amount is required for LIGHTNING deposits"));
    }
    if path.ends_with("/sub-account/subAccountApi") && endpoint.method == HttpMethod::Post {
        match p.get("status") {
            Some("1") => {}
            Some("2") if p.get("ipAddress").is_some() => {}
            Some("3") if p.get("thirdPartyName").is_some() => {}
            _ => {
                return Err(invalid(
                    "status must be 1, 2 with ipAddress, or 3 with thirdPartyName",
                ));
            }
        }
    }

    if path.starts_with("/sapi/v1/algo/") {
        if endpoint.method == HttpMethod::Delete
            && p.get("algoId").is_none()
            && p.get("clientAlgoId").is_none()
        {
            return Err(invalid("algoId or clientAlgoId is required"));
        }
        if let Some(duration) = p.u64("duration")?
            && path.contains("/futures/")
            && !(300..=86_400).contains(&duration)
        {
            return Err(invalid("futures TWAP duration must be 300..86400 seconds"));
        }
        // Spot VP: the order runs at most vpTimeLimit seconds (300..86400, default 86400).
        if let Some(limit) = p.u64("vpTimeLimit")?
            && !(300..=86_400).contains(&limit)
        {
            return Err(invalid("vpTimeLimit must be 300..86400 seconds"));
        }
        if p.get("positionSide")
            .is_some_and(|s| matches!(s, "LONG" | "SHORT"))
            && p.get("reduceOnly").is_some()
        {
            return Err(invalid("reduceOnly cannot be supplied in hedge mode"));
        }
        if p.u64("pageSize")? == Some(0) {
            return Err(invalid("pageSize must be positive"));
        }
    }
    if (path.ends_with("/openOrder") || path.ends_with("/orderAmendment"))
        && p.get("orderId").is_none()
        && p.get("origClientOrderId").is_none()
    {
        return Err(invalid("orderId or origClientOrderId is required"));
    }
    if path.ends_with("/convert/getQuote") {
        if p.get("fromAmount").is_some() == p.get("toAmount").is_some() {
            return Err(invalid(
                "exactly one of fromAmount and toAmount is required",
            ));
        }
        p.optional_one_of("validTime", &["10s"])?;
        if p.get("fromAsset") == p.get("toAsset") {
            return Err(invalid("conversion assets must differ"));
        }
    }
    if path.ends_with("/convert/orderStatus")
        && p.get("orderId").is_none()
        && p.get("quoteId").is_none()
    {
        return Err(invalid("orderId or quoteId is required"));
    }
    if path.ends_with("/manual-liquidation") && p.get("type") == Some("ISOLATED") {
        p.required("symbol")?;
    }
    if path.ends_with("/max-leverage") {
        p.optional_one_of("maxLeverage", &["3", "5", "10", "20"])?;
    }
    if path == "/sapi/v1/margin/myPreventedMatches" {
        if p.get("orderId").is_some() == p.get("preventedMatchId").is_some() {
            return Err(invalid(
                "exactly one of orderId and preventedMatchId is required",
            ));
        }
        if p.get("fromPreventedMatchId").is_some() && p.get("orderId").is_none() {
            return Err(invalid("fromPreventedMatchId requires orderId"));
        }
    }
    if path.ends_with("/feeBurn") {
        p.optional_one_of("feeBurn", &["true", "false"])?;
    }
    if path == "/sapi/v1/bnbBurn" && endpoint.method == HttpMethod::Post {
        if p.get("spotBNBBurn").is_none() && p.get("interestBNBBurn").is_none() {
            return Err(invalid("spotBNBBurn or interestBNBBurn is required"));
        }
        p.optional_one_of("spotBNBBurn", &["true", "false"])?;
        p.optional_one_of("interestBNBBurn", &["true", "false"])?;
    }
    if path == "/sapi/v1/capital/deposit/credit-apply"
        && p.get("depositId").is_none()
        && p.get("txId").is_none()
    {
        return Err(invalid("depositId or txId is required"));
    }
    // OMS Toolkit: the client customization reads take customerId or email, never both.
    if path.ends_with("/v1/apiReferral/customization")
        && endpoint.method == HttpMethod::Get
        && p.get("customerId").is_some()
        && p.get("email").is_some()
    {
        return Err(invalid("customerId and email cannot be sent together"));
    }
    // CAAS: the summaries need size without subAccountId, the transfer histories need fromId or
    // toId, and each sub-account commission is 0.001..0.002 inclusive (Binance answers -9000).
    if matches!(
        path,
        "/sapi/v1/broker/subAccount/marginSummary" | "/sapi/v1/broker/subAccount/spotSummary"
    ) && p.get("subAccountId").is_none()
        && p.get("size").is_none()
    {
        return Err(invalid("size is required without subAccountId"));
    }
    if matches!(
        path,
        "/sapi/v1/broker/transfer" | "/sapi/v1/broker/universalTransfer"
    ) && endpoint.method == HttpMethod::Get
        && p.get("fromId").is_none()
        && p.get("toId").is_none()
    {
        return Err(invalid("fromId or toId is required"));
    }
    if path == "/sapi/v1/broker/subAccountApi/commission" {
        use crate::exchanges::input_contracts::decimal_order;
        for key in [
            "makerCommission",
            "takerCommission",
            "marginMakerCommission",
            "marginTakerCommission",
        ] {
            if let Some(value) = p.get(key)
                && (decimal_order(value, "0.001").is_lt() || decimal_order(value, "0.002").is_gt())
            {
                return Err(invalid(format!("{key} must be between 0.001 and 0.002")));
            }
        }
    }
    // FPSL: an enrollment without any declaration is answered with error 420001.
    if path == "/sapi/v1/equity/fpsl/enroll"
        && [
            "q1BalanceDeclared",
            "q2IncomeDeclared",
            "q3LiquidAssetsDeclared",
            "q4ExperienceDeclared",
        ]
        .iter()
        .all(|key| p.get(key).is_none())
    {
        return Err(invalid(
            "enrolling requires at least one of the four declarations",
        ));
    }
    if path.starts_with("/sapi/v1/asset/dust") {
        p.optional_one_of("accountType", &["SPOT", "MARGIN"])?;
    }
    // Derivatives change log 2026-10-15: amount and futureType route a collection to one
    // wallet, and Binance takes them only together.
    if matches!(
        path,
        "/papi/v1/asset-collection" | "/sapi/v1/portfolio/asset-collection"
    ) && p.get("amount").is_some() != p.get("futureType").is_some()
    {
        return Err(invalid("amount and futureType must be sent together"));
    }
    if path.starts_with("/api/v3/sor/order") {
        if p.get("type") == Some("LIMIT") {
            p.required("price")?;
            p.required("timeInForce")?;
        }
        if p.get("icebergQty").is_some() && p.get("timeInForce") != Some("GTC") {
            return Err(invalid("icebergQty requires GTC"));
        }
        if p.u64("strategyType")?.is_some_and(|n| n < 1_000_000) {
            return Err(invalid("strategyType must be at least 1000000"));
        }
    }
    let symbol = p.get("product_symbol").or_else(|| p.get("symbol"));
    if symbol.is_some() && (p.get("symbols").is_some() || p.get("pair").is_some()) {
        return Err(invalid("symbol cannot be combined with symbols or pair"));
    }
    if path.ends_with("/multiAssetsMargin") {
        p.optional_one_of("multiAssetsMargin", &["true", "false"])?;
    }
    if path.ends_with("/positionMargin") {
        p.optional_one_of("type", &["1", "2"])?;
        p.optional_one_of("positionSide", &["BOTH", "LONG", "SHORT"])?;
    }
    if path.ends_with("/aggTrades") && endpoint.market != BinanceMarket::Spot {
        if p.get("fromId").is_some() && (p.get("startTime").is_some() || p.get("endTime").is_some())
        {
            return Err(invalid(
                "aggregate trades require fromId or time filters, exclusively",
            ));
        }
        if let (Some(start), Some(end)) = (p.u64("startTime")?, p.u64("endTime")?)
            && end - start >= 3_600_000
        {
            return Err(invalid(
                "aggregate trade time range must be less than one hour",
            ));
        }
    }
    let max_days = match path {
        "/papi/v1/cm/income"
        | "/dapi/v1/continuousKlines"
        | "/dapi/v1/indexPriceKlines"
        | "/dapi/v1/markPriceKlines" => Some(200),
        "/papi/v1/margin/marginInterestHistory"
        | "/papi/v1/margin/marginLoan"
        | "/papi/v1/margin/repayLoan" => Some(30),
        "/sapi/v1/margin/capital-flow"
        | "/sapi/v2/margin/capital-flow"
        | "/sapi/v1/apiReferral/rebate/recentRecord" => Some(7),
        // Institutional Loan: a window over 100 days is an error, not a truncation.
        "/sapi/v1/margin/loan-group/borrow-repay"
        | "/sapi/v1/margin/loan-group/interest-history"
        | "/sapi/v1/margin/loan-group/force-liquidation"
        | "/sapi/v1/margin/loan-group/liquidation-transfer-record" => Some(100),
        _ => None,
    };
    if let (Some(days), Some(start), Some(end)) = (max_days, p.u64("startTime")?, p.u64("endTime")?)
        && end - start > days * 86_400_000
    {
        return Err(invalid(
            "time range exceeds this endpoint's documented limit",
        ));
    }
    if path == "/sapi/v1/capital/deposit/hisrec"
        && let (Some(start), Some(end)) = (p.u64("startTime")?, p.u64("endTime")?)
        && end - start >= 90 * 86_400_000
    {
        return Err(invalid("deposit history range must be less than 90 days"));
    }
    // CAAS: the sub-account deposit history and spot rebate windows must be under 7 days.
    if matches!(
        path,
        "/sapi/v1/broker/subAccount/depositHist" | "/sapi/v1/broker/rebate/recentRecord"
    ) && let (Some(start), Some(end)) = (p.u64("startTime")?, p.u64("endTime")?)
        && end - start >= 7 * 86_400_000
    {
        return Err(invalid("the time window must be less than 7 days"));
    }
    if path == "/sapi/v1/capital/deposit/address" && p.get("network") == Some("LIGHTNING") {
        p.required("amount")?;
    }
    if matches!(
        path,
        "/papi/v1/margin/marginLoan" | "/papi/v1/margin/repayLoan"
    ) && p.get("txId").is_none()
        && p.get("startTime").is_none()
    {
        return Err(invalid("txId or startTime is required"));
    }
    if matches!(
        path,
        "/sapi/v1/margin/orderList"
            | "/sapi/v1/margin/allOrderList"
            | "/sapi/v1/margin/openOrderList"
    ) && p.get("isIsolated") == Some("TRUE")
        && symbol.is_none()
    {
        return Err(invalid("isolated order-list requests require symbol"));
    }
    if path == "/sapi/v1/margin/orderList" {
        let client_key = if endpoint.method == HttpMethod::Delete {
            "listClientOrderId"
        } else {
            "origClientOrderId"
        };
        if p.get("orderListId").is_none() && p.get(client_key).is_none() {
            return Err(invalid(format!("orderListId or {client_key} is required")));
        }
    }
    if path == "/sapi/v1/margin/allOrderList"
        && p.get("fromId").is_some()
        && (p.get("startTime").is_some() || p.get("endTime").is_some())
    {
        return Err(invalid("fromId cannot be combined with time filters"));
    }
    Ok(())
}

mod field_schemas;

mod request_tables;
