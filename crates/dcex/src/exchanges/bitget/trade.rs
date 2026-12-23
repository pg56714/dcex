pub(in crate::exchanges::bitget) use serde_json::Value;

pub(in crate::exchanges::bitget) use crate::Result;
pub(in crate::exchanges::bitget) use crate::exchange::ValidatedResponse;

pub(in crate::exchanges::bitget) use super::client::BitgetClient;
pub(in crate::exchanges::bitget) use super::endpoints::*;
pub(in crate::exchanges::bitget) use super::params::{BitgetParams, require_one_identifier};

pub(in crate::exchanges::bitget) const UTA_ORDER_KEYS: &[&str] = &[
    "category",
    "side",
    "orderType",
    "qty",
    "price",
    "timeInForce",
    "posSide",
    "clientOid",
    "reduceOnly",
    "stpMode",
    "marginMode",
    "tpTriggerBy",
    "slTriggerBy",
    "takeProfit",
    "stopLoss",
    "tpOrderType",
    "slOrderType",
    "tpLimitPrice",
    "slLimitPrice",
    "autoBorrow",
    "pxAmendType",
];

/// Fields the single place-order endpoint adds to the shared ones.
pub(in crate::exchanges::bitget) const UTA_PLACE_ORDER_ONLY_KEYS: &[&str] = &[
    "venue",
    "rTokenTimeInForce",
    "bboLevel",
    "slippageTolerance",
    "requestTime",
    "receiveWindow",
];

/// A single UTA place-order: the shared order rules plus the fields only that endpoint
/// documents. `bboLevel` is for limit orders and `slippageTolerance` for market orders;
/// `receiveWindow` has no effect without `requestTime`, so it is rejected alone.
pub(in crate::exchanges::bitget) fn validate_uta_place_order(params: &BitgetParams) -> Result<()> {
    validate_uta_order_fields(params, UTA_PLACE_ORDER_ONLY_KEYS)?;
    let invalid = |message: String| Err(crate::DcexError::InvalidInput(message));
    let order_type = params.get("orderType").unwrap_or_default();
    // Bitget's 2026-11-05 notice: rToken orders route with `internal_market` or
    // `lit_market`; omitting `venue` keeps the default routing.
    if let Some(venue) = params.get("venue")
        && !["internal_market", "lit_market"].contains(&venue)
    {
        return invalid(format!(
            "invalid Bitget venue: {venue}; expected internal_market or lit_market"
        ));
    }
    if let Some(value) = params.get("rTokenTimeInForce")
        && !["gtd", "gtc"].contains(&value)
    {
        return invalid(format!(
            "invalid Bitget rTokenTimeInForce: {value}; expected gtd or gtc"
        ));
    }
    if let Some(level) = params.get("bboLevel") {
        if !["queue1", "queue5", "counterparty1", "counterparty5"].contains(&level) {
            return invalid(format!(
                "invalid Bitget bboLevel: {level}; expected one of queue1, queue5, counterparty1, counterparty5"
            ));
        }
        if !order_type.eq_ignore_ascii_case("limit") {
            return invalid("Bitget bboLevel applies to limit orders only".into());
        }
    }
    if let Some(tolerance) = params.get("slippageTolerance") {
        if !order_type.eq_ignore_ascii_case("market") {
            return invalid("Bitget slippageTolerance applies to market orders only".into());
        }
        if !thousandths(tolerance).is_some_and(|value| (1..=50).contains(&value)) {
            return invalid(format!(
                "invalid Bitget slippageTolerance: {tolerance}; expected 0.001 to 0.05 with at most 3 decimals"
            ));
        }
    }
    validate_request_window(params)
}

/// `requestTime` with `receiveWindow` cancels an order that arrives late; place-order takes
/// them, and so does every place-batch element.
fn validate_request_window(params: &BitgetParams) -> Result<()> {
    let invalid = |message: String| Err(crate::DcexError::InvalidInput(message));
    if let Some(time) = params.get("requestTime")
        && !time.parse::<u64>().is_ok_and(|value| value > 0)
    {
        return invalid(format!(
            "invalid Bitget requestTime: {time}; expected a Unix time in milliseconds"
        ));
    }
    if let Some(window) = params.get("receiveWindow") {
        if params.get("requestTime").is_none() {
            return invalid("Bitget receiveWindow has no effect without requestTime".into());
        }
        if !window
            .parse::<u64>()
            .is_ok_and(|value| (10..=60_000).contains(&value))
        {
            return invalid(format!(
                "invalid Bitget receiveWindow: {window}; expected 10 to 60000 milliseconds"
            ));
        }
    }
    Ok(())
}

/// A plain decimal with at most three decimals, as a whole number of thousandths.
pub(in crate::exchanges::bitget) fn thousandths(value: &str) -> Option<u64> {
    if !crate::decimal::is_positive_plain_decimal(value) {
        return None;
    }
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 {
        return None;
    }
    let whole: u64 = whole.parse().ok()?;
    let fraction: u64 = format!("{fraction:0<3}").parse().ok()?;
    whole.checked_mul(1_000)?.checked_add(fraction)
}

/// Validates the order fields every UTA place route shares against the official contract:
/// <https://www.bitget.com/api-doc/uta/trade/Place-Order>. Unknown keys are rejected rather
/// than dropped, and futures-only `reduceOnly` is rejected on SPOT/MARGIN.
fn validate_uta_order_fields(params: &BitgetParams, extra_keys: &[&str]) -> Result<()> {
    let mut allowed = UTA_ORDER_KEYS.to_vec();
    allowed.push("symbol");
    allowed.extend_from_slice(extra_keys);
    params.ensure_allowed(&allowed, true)?;
    let one_of = |key: &str, allowed: &[&str]| -> Result<()> {
        match params.get(key) {
            Some(value) if !allowed.contains(&value) => {
                Err(crate::DcexError::InvalidInput(format!(
                    "invalid Bitget {key}: {value}; expected one of {}",
                    allowed.join(", ")
                )))
            }
            _ => Ok(()),
        }
    };
    one_of("timeInForce", &["gtc", "ioc", "fok", "post_only", "rpi"])?;
    one_of("reduceOnly", &["yes", "no"])?;
    one_of("autoBorrow", &["yes", "no"])?;
    one_of("pxAmendType", &["yes", "no"])?;
    let category = params.get("category").unwrap_or_default();
    let futures = ["USDT-FUTURES", "COIN-FUTURES", "USDC-FUTURES"]
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(category));
    // Official Place-Order: autoBorrow is for spot orders only. From 2026-12-24 Bitget rejects
    // SPOT with autoBorrow=yes: auto-borrow orders use category=MARGIN, which always borrows.
    if let Some(borrow) = params.get("autoBorrow")
        && (borrow == "yes" || !category.eq_ignore_ascii_case("SPOT"))
    {
        return Err(crate::DcexError::InvalidInput(
            "Bitget UTA autoBorrow takes only no, on SPOT; place auto-borrow orders with \
             category=MARGIN"
                .into(),
        ));
    }
    if !futures {
        for key in ["reduceOnly", "posSide", "marginMode"] {
            if params.get(key).is_some() {
                return Err(crate::DcexError::InvalidInput(format!(
                    "Bitget UTA {key} applies to futures categories only, not {category}"
                )));
            }
        }
    }
    Ok(())
}

/// Fields a single UTA order takes but a batch element does not: Bitget's batch-order
/// documentation lists neither, says reduce-only batch orders are not supported yet, and lists
/// take-profit/stop-loss as upcoming. Rejected so a batch never silently drops a protection.
const UTA_BATCH_UNSUPPORTED_KEYS: &[&str] = &[
    "reduceOnly",
    "marginMode",
    "autoBorrow",
    "takeProfit",
    "stopLoss",
    "tpTriggerBy",
    "slTriggerBy",
    "tpOrderType",
    "slOrderType",
    "tpLimitPrice",
    "slLimitPrice",
];

/// Validates every UTA place-batch element like a single `place_uta_order`, minus the fields
/// the batch endpoint does not support, so one unsupported field rejects the whole batch
/// before any request.
pub(in crate::exchanges::bitget) fn validate_uta_batch_orders(orders: &Value) -> Result<()> {
    let items = orders.as_array().ok_or_else(|| {
        crate::DcexError::InvalidInput("Bitget orderList must be a JSON array".to_string())
    })?;
    for item in items {
        let object = item.as_object().ok_or_else(|| {
            crate::DcexError::InvalidInput("each Bitget batch order must be a JSON object".into())
        })?;
        let params = BitgetParams::from_pairs(
            object
                .iter()
                .map(|(key, value)| {
                    let value = match value {
                        Value::String(text) => text.clone(),
                        other => other.to_string(),
                    };
                    (key.clone(), value)
                })
                .collect(),
        );
        for key in ["category", "side", "orderType", "qty"] {
            params.required(key)?;
        }
        if let Some(key) = UTA_BATCH_UNSUPPORTED_KEYS
            .iter()
            .find(|key| params.get(key).is_some())
        {
            return Err(crate::DcexError::InvalidInput(format!(
                "Bitget batch orders do not support {key}; place the order on its own"
            )));
        }
        require_uta_symbol(&params)?;
        validate_uta_order_fields(&params, &["requestTime", "receiveWindow"])?;
        validate_request_window(&params)?;
    }
    Ok(())
}

impl BitgetClient {
    pub(super) async fn trade_private_request(
        &self,
        method_name: &str,
        params: &BitgetParams,
    ) -> Result<Option<ValidatedResponse>> {
        let result = match method_name {
            "place_uta_order" => self.place_uta_order_from_params(params).await,
            "place_reality_order" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "side",
                        "orderType",
                        "qty",
                        "price",
                        "clientOid",
                        "product_symbol",
                        "symbol",
                        "productType",
                    ],
                    false,
                )?;
                self.place_reality_order_from_params(params).await
            }
            "place_uta_batch_orders" => {
                self.dispatch_place_uta_batch_orders(method_name, params)
                    .await
            }
            "cancel_uta_order" => self.cancel_uta_order_from_params(params).await,
            "cancel_reality_order" => self.cancel_reality_order_from_params(params).await,
            "cancel_uta_batch_orders" => {
                self.dispatch_cancel_uta_batch_orders(method_name, params)
                    .await
            }
            "get_uta_order" => {
                require_one_identifier(params, &["orderId", "clientOid"])?;
                self.get_private(UTA_ORDER_DETAIL, params.only(&["orderId", "clientOid"]))
                    .await
            }
            "get_uta_open_orders" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                        "symbol",
                        "productType",
                        "product_symbol",
                    ],
                    false,
                )?;
                let mut query =
                    params.only(&["category", "startTime", "endTime", "limit", "cursor"]);
                self.push_uta_symbol(&mut query, params)?;
                self.get_private(UTA_PENDING_ORDERS, query).await
            }
            "get_uta_history_orders" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                        "symbol",
                        "productType",
                        "product_symbol",
                    ],
                    false,
                )?;
                params.required("category")?;
                let mut query =
                    params.only(&["category", "startTime", "endTime", "limit", "cursor"]);
                self.push_uta_symbol(&mut query, params)?;
                self.get_private(UTA_HISTORY_ORDERS, query).await
            }
            "get_uta_fills" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "orderId",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                        "execVenue",
                    ],
                    false,
                )?;
                // Change log 2026-11-17: filter Reality (rToken) fills by execution venue.
                if let Some(venue) = params.get("execVenue")
                    && !matches!(venue, "internal_market" | "lit_market")
                {
                    return Err(crate::DcexError::InvalidInput(format!(
                        "invalid Bitget execVenue: {venue}; expected internal_market or lit_market"
                    )));
                }
                self.get_private(
                    UTA_FILLS,
                    params.only(&[
                        "category",
                        "orderId",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                        "execVenue",
                    ]),
                )
                .await
            }
            "get_uta_positions" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "posSide",
                        "symbol",
                        "productType",
                        "product_symbol",
                    ],
                    false,
                )?;
                params.required("category")?;
                let mut query = params.only(&["category", "posSide"]);
                self.push_uta_symbol(&mut query, params)?;
                self.get_private(UTA_POSITIONS, query).await
            }
            "place_uta_strategy_order" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "clientOid",
                        "type",
                        "tpslMode",
                        "qty",
                        "side",
                        "posSide",
                        "reduceOnly",
                        "tpTriggerBy",
                        "slTriggerBy",
                        "takeProfit",
                        "stopLoss",
                        "tpOrderType",
                        "slOrderType",
                        "tpLimitPrice",
                        "slLimitPrice",
                        "triggerBy",
                        "triggerPrice",
                        "triggerOrderType",
                        "triggerOrderPrice",
                        "ocoParams",
                        "trailingStopParams",
                        "icebergParams",
                        "twapParams",
                        "product_symbol",
                        "symbol",
                        "productType",
                        "marginMode",
                    ],
                    false,
                )?;
                let category = params.required("category")?;
                require_uta_symbol(params)?;
                // Strategy docs: marginMode is crossed (default) or isolated, for futures only.
                if let Some(mode) = params.get("marginMode") {
                    if !matches!(mode, "crossed" | "isolated") {
                        return Err(crate::DcexError::InvalidInput(
                            "marginMode must be crossed or isolated".into(),
                        ));
                    }
                    if matches!(category.to_ascii_uppercase().as_str(), "SPOT" | "MARGIN") {
                        return Err(crate::DcexError::InvalidInput(
                            "marginMode applies to futures strategy orders only".into(),
                        ));
                    }
                }
                let mut body = params.body(&[
                    "category",
                    "clientOid",
                    "type",
                    "tpslMode",
                    "marginMode",
                    "qty",
                    "side",
                    "posSide",
                    "reduceOnly",
                    "tpTriggerBy",
                    "slTriggerBy",
                    "takeProfit",
                    "stopLoss",
                    "tpOrderType",
                    "slOrderType",
                    "tpLimitPrice",
                    "slLimitPrice",
                    "triggerBy",
                    "triggerPrice",
                    "triggerOrderType",
                    "triggerOrderPrice",
                ]);
                insert_strategy_params(params, &mut body)?;
                self.insert_required_product_symbol(&mut body, params)?;
                self.post_private(UTA_PLACE_STRATEGY_ORDER, Value::Object(body))
                    .await
            }
            "modify_uta_strategy_order" => {
                params.required("orderId")?;
                params.required("qty")?;
                self.post_private(
                    UTA_MODIFY_STRATEGY_ORDER,
                    Value::Object(params.body(&[
                        "orderId",
                        "clientOid",
                        "qty",
                        "tpTriggerBy",
                        "slTriggerBy",
                        "takeProfit",
                        "stopLoss",
                        "tpOrderType",
                        "slOrderType",
                        "tpLimitPrice",
                        "slLimitPrice",
                        "triggerBy",
                        "triggerPrice",
                        "triggerOrderType",
                        "triggerOrderPrice",
                    ])),
                )
                .await
            }
            "cancel_uta_strategy_order" => {
                params.ensure_allowed(&["orderId", "clientOid"], false)?;
                params.required("orderId")?;
                self.post_private(
                    UTA_CANCEL_STRATEGY_ORDER,
                    Value::Object(params.body(&["orderId", "clientOid"])),
                )
                .await
            }
            "get_uta_unfilled_strategy_orders" => {
                params.ensure_allowed(&["category", "type"], false)?;
                params.required("category")?;
                self.get_private(
                    UTA_UNFILLED_STRATEGY_ORDERS,
                    params.only(&["category", "type"]),
                )
                .await
            }
            "get_uta_history_strategy_orders" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "type",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                    ],
                    false,
                )?;
                params.required("category")?;
                self.get_private(
                    UTA_HISTORY_STRATEGY_ORDERS,
                    params.only(&[
                        "category",
                        "type",
                        "startTime",
                        "endTime",
                        "limit",
                        "cursor",
                    ]),
                )
                .await
            }

            _ => return Ok(None),
        };
        Ok(Some(result?))
    }

    pub(in crate::exchanges::bitget) async fn place_uta_order_from_params(
        &self,
        params: &BitgetParams,
    ) -> Result<ValidatedResponse> {
        for key in ["category", "side", "orderType", "qty"] {
            params.required(key)?;
        }
        validate_uta_place_order(params)?;
        let mut body = params.body(&[UTA_ORDER_KEYS, UTA_PLACE_ORDER_ONLY_KEYS].concat());
        require_uta_symbol(params)?;
        self.insert_uta_symbol(&mut body, params)?;
        self.post_private(UTA_PLACE_ORDER, Value::Object(body))
            .await
    }

    pub(in crate::exchanges::bitget) async fn cancel_uta_order_from_params(
        &self,
        params: &BitgetParams,
    ) -> Result<ValidatedResponse> {
        require_one_identifier(params, &["orderId", "clientOid"])?;
        self.post_private(
            UTA_CANCEL_ORDER,
            Value::Object(params.body(&["orderId", "clientOid", "category"])),
        )
        .await
    }

    pub(in crate::exchanges::bitget) async fn place_reality_order_from_params(
        &self,
        params: &BitgetParams,
    ) -> Result<ValidatedResponse> {
        for key in ["side", "orderType", "qty"] {
            params.required(key)?;
        }
        require_uta_symbol(params)?;
        let mut body = params.body(&["category", "side", "orderType", "qty", "price", "clientOid"]);
        self.insert_uta_symbol(&mut body, params)?;
        self.post_private(REALITY_PLACE_ORDER, Value::Object(body))
            .await
    }

    pub(in crate::exchanges::bitget) async fn cancel_reality_order_from_params(
        &self,
        params: &BitgetParams,
    ) -> Result<ValidatedResponse> {
        require_uta_symbol(params)?;
        require_one_identifier(params, &["orderId", "clientOid"])?;
        let mut body = params.body(&["category", "orderId", "clientOid"]);
        self.insert_uta_symbol(&mut body, params)?;
        self.post_private(REALITY_CANCEL_ORDER, Value::Object(body))
            .await
    }
}

pub(in crate::exchanges::bitget) fn require_uta_symbol(params: &BitgetParams) -> Result<()> {
    require_one_identifier(params, &["product_symbol", "symbol"])
}

/// Strategy types whose settings travel as an array of objects:
/// (type, field, documented item fields, required item fields).
const STRATEGY_PARAMS: &[(&str, &str, &[&str], &[&str])] = &[
    (
        "oco",
        "ocoParams",
        &[
            "ocoLimitPrice",
            "ocoTriggerPrice",
            "ocoOrderType",
            "ocoOrderPrice",
        ],
        &["ocoLimitPrice", "ocoTriggerPrice", "ocoOrderType"],
    ),
    (
        "trailing_stop",
        "trailingStopParams",
        &[
            "activationPrice",
            "activationType",
            "trailType",
            "trailVariance",
            "preOrderType",
            "preOrderPrice",
        ],
        &[
            "activationPrice",
            "activationType",
            "trailType",
            "trailVariance",
            "preOrderType",
        ],
    ),
    (
        "iceberg",
        "icebergParams",
        &[
            "splitMode",
            "qtyPerOrder",
            "splitOrderNumbers",
            "orderPreference",
            "executionStrategy",
            "fixedDistanceType",
            "distance",
            "fixedPrice",
            "priceLimit",
        ],
        &["splitMode", "orderPreference"],
    ),
    (
        "twap",
        "twapParams",
        &[
            "duration",
            "interval",
            "orderType",
            "limitOffsetType",
            "limitOffsetPercentage",
            "limitOffsetSpread",
            "twapTriggerPrice",
            "twapTerminationPrice",
        ],
        &["duration", "interval"],
    ),
];

/// Insert the settings array the strategy `type` requires, rejecting arrays for other types.
fn insert_strategy_params(
    params: &BitgetParams,
    body: &mut serde_json::Map<String, Value>,
) -> Result<()> {
    use super::params::schema_invalid;

    let kind = params.get("type").unwrap_or("tpsl");
    for (strategy, field, documented, required) in STRATEGY_PARAMS {
        let Some(value) = params.json_optional(field)? else {
            if kind == *strategy {
                return Err(schema_invalid(format!(
                    "{field} is required for type={strategy}"
                )));
            }
            continue;
        };
        if kind != *strategy {
            return Err(schema_invalid(format!("{field} requires type={strategy}")));
        }
        let items = value
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or_else(|| schema_invalid(format!("{field} must be a non-empty JSON array")))?;
        for item in items {
            let object = item
                .as_object()
                .ok_or_else(|| schema_invalid(format!("{field} items must be JSON objects")))?;
            if let Some(key) = object
                .keys()
                .find(|key| !documented.contains(&key.as_str()))
            {
                return Err(schema_invalid(format!("unsupported {field} field: {key}")));
            }
            if let Some(key) = required.iter().find(|key| !object.contains_key(**key)) {
                return Err(schema_invalid(format!("{field} items require {key}")));
            }
        }
        body.insert((*field).to_string(), value);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate_uta_order(params: &BitgetParams) -> Result<()> {
        validate_uta_order_fields(params, &[])
    }

    /// A limit order with the given fields; a given field replaces the default of that name.
    fn uta(items: &[(&str, &str)]) -> BitgetParams {
        let mut pairs: Vec<(String, String)> = [
            ("product_symbol", "BTC-USDT-SWAP"),
            ("side", "buy"),
            ("orderType", "limit"),
            ("qty", "1"),
        ]
        .into_iter()
        .filter(|(key, _)| !items.iter().any(|(item, _)| item == key))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
        pairs.extend(
            items
                .iter()
                .map(|(key, value)| ((*key).to_string(), (*value).to_string())),
        );
        BitgetParams::from_pairs(pairs)
    }

    #[test]
    fn strategy_settings_follow_the_strategy_type() {
        let insert = |items: &[(&str, &str)]| {
            let mut body = serde_json::Map::new();
            insert_strategy_params(&uta(items), &mut body).map(|()| body)
        };
        let oco = r#"[{"ocoLimitPrice":"1","ocoTriggerPrice":"2","ocoOrderType":"limit"}]"#;
        let body = insert(&[("type", "oco"), ("ocoParams", oco)]).expect("oco settings");
        assert_eq!(body["ocoParams"][0]["ocoTriggerPrice"], "2");
        assert!(
            insert(&[("ocoParams", oco)]).is_err(),
            "settings need their type"
        );
        assert!(
            insert(&[("type", "twap")]).is_err(),
            "type needs its settings"
        );
        for broken in [
            "[]",
            "{}",
            r#"[{"ocoLimitPrice":"1","ocoTriggerPrice":"2"}]"#,
            r#"[{"ocoLimitPrice":"1","ocoTriggerPrice":"2","ocoOrderType":"limit","x":"1"}]"#,
        ] {
            assert!(
                insert(&[("type", "oco"), ("ocoParams", broken)]).is_err(),
                "{broken}"
            );
        }
        assert!(insert(&[]).expect("plain tpsl").is_empty());
    }

    #[test]
    fn uta_order_accepts_documented_values() {
        for tif in ["gtc", "ioc", "fok", "post_only", "rpi"] {
            validate_uta_order(&uta(&[
                ("category", "USDT-FUTURES"),
                ("timeInForce", tif),
                ("reduceOnly", "yes"),
                ("posSide", "long"),
                ("stpMode", "cancel_both"),
            ]))
            .expect("documented futures values");
        }
        validate_uta_order(&uta(&[
            ("category", "SPOT"),
            ("autoBorrow", "no"),
            ("pxAmendType", "yes"),
            ("clientOid", "c1"),
        ]))
        .expect("documented spot values");
    }

    #[test]
    fn uta_order_rejects_unknown_keys_and_unsupported_values() {
        for items in [
            &[("category", "SPOT"), ("presetTakeProfit", "1")][..],
            &[("category", "SPOT"), ("productType", "SPOT")],
            &[("category", "USDT-FUTURES"), ("timeInForce", "GTC")],
            &[("category", "USDT-FUTURES"), ("timeInForce", "gtd")],
            &[("category", "USDT-FUTURES"), ("reduceOnly", "true")],
            &[("category", "SPOT"), ("reduceOnly", "no")],
            &[("category", "MARGIN"), ("posSide", "long")],
        ] {
            assert!(validate_uta_order(&uta(items)).is_err(), "{items:?}");
        }
    }

    #[test]
    fn uta_place_order_accepts_and_sends_its_own_fields() {
        let limit = uta(&[
            ("category", "USDT-FUTURES"),
            ("orderType", "limit"),
            ("bboLevel", "counterparty5"),
            ("requestTime", "1700000000000"),
            ("receiveWindow", "5000"),
            ("venue", "internal_market"),
        ]);
        validate_uta_place_order(&limit).expect("documented limit fields");
        let body = limit.body(&[UTA_ORDER_KEYS, UTA_PLACE_ORDER_ONLY_KEYS].concat());
        for key in ["bboLevel", "requestTime", "receiveWindow", "venue"] {
            assert!(body.contains_key(key), "{key}");
        }
        validate_uta_place_order(&uta(&[("category", "SPOT"), ("venue", "lit_market")]))
            .expect("documented venue");
        for tolerance in ["0.001", "0.02", "0.05", "0.050", "00.01"] {
            validate_uta_place_order(&uta(&[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("slippageTolerance", tolerance),
            ]))
            .unwrap_or_else(|error| panic!("{tolerance}: {error}"));
        }
    }

    #[test]
    fn uta_place_order_takes_the_rtoken_time_in_force() {
        for value in ["gtd", "gtc"] {
            validate_uta_place_order(&uta(&[("category", "SPOT"), ("rTokenTimeInForce", value)]))
                .expect(value);
        }
    }

    #[test]
    fn uta_place_order_rejects_misplaced_or_out_of_range_fields() {
        for items in [
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("bboLevel", "queue1"),
            ][..],
            &[
                ("category", "SPOT"),
                ("orderType", "limit"),
                ("bboLevel", "queue2"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "limit"),
                ("slippageTolerance", "0.01"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("slippageTolerance", "0"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("slippageTolerance", "0.0005"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("slippageTolerance", "0.051"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("slippageTolerance", "1e-2"),
            ],
            &[
                ("category", "SPOT"),
                ("orderType", "market"),
                ("receiveWindow", "5000"),
            ],
            &[
                ("category", "SPOT"),
                ("requestTime", "1"),
                ("receiveWindow", "9"),
            ],
            &[
                ("category", "SPOT"),
                ("requestTime", "1"),
                ("receiveWindow", "60001"),
            ],
            &[("category", "SPOT"), ("requestTime", "soon")],
            &[("category", "SPOT"), ("venue", " ")],
            &[("category", "SPOT"), ("venue", "internalization")],
            &[("category", "SPOT"), ("rTokenTimeInForce", "ioc")],
            &[("category", "SPOT"), ("autoBorrow", "yes")],
            &[("category", "MARGIN"), ("autoBorrow", "no")],
        ] {
            assert!(validate_uta_place_order(&uta(items)).is_err(), "{items:?}");
        }
        // Batch elements keep the shared contract: the single-order fields are not batch keys.
        assert!(
            validate_uta_order(&uta(&[
                ("category", "SPOT"),
                ("orderType", "limit"),
                ("bboLevel", "queue1"),
            ]))
            .is_err()
        );
    }

    #[test]
    fn uta_batch_elements_are_validated_like_single_orders() {
        let valid = serde_json::json!([
            {"category": "USDT-FUTURES", "symbol": "BTCUSDT", "side": "buy",
             "orderType": "limit", "qty": "1", "price": "100", "timeInForce": "post_only",
             "posSide": "long", "stpMode": "cancel_both", "clientOid": "c1",
             "requestTime": "1766448000000", "receiveWindow": "5000"}
        ]);
        validate_uta_batch_orders(&valid).expect("documented batch element");
        let base = r#""symbol":"BTCUSDT","side":"buy","orderType":"limit","qty":"1""#;
        for extra in [
            r#""category":"SPOT","reduceOnly":"yes""#,
            r#""category":"USDT-FUTURES","timeInForce":"GTC""#,
            r#""category":"SPOT","presetTakeProfit":"1""#,
            r#""side2":"x""#,
            r#""category":"SPOT","autoBorrow":"true""#,
            r#""category":"USDT-FUTURES","autoBorrow":"yes""#,
            r#""category":"MARGIN","autoBorrow":"yes""#,
            r#""category":"SPOT","receiveWindow":"5000""#,
            r#""category":"SPOT","requestTime":"1","receiveWindow":"9""#,
            r#""category":"SPOT","rTokenTimeInForce":"gtc""#,
            r#""category":"SPOT","pxAmendType":"1""#,
            // Documented as unsupported on the batch endpoint.
            r#""category":"USDT-FUTURES","reduceOnly":"yes""#,
            r#""category":"USDT-FUTURES","marginMode":"crossed""#,
            r#""category":"SPOT","autoBorrow":"no""#,
            r#""category":"USDT-FUTURES","takeProfit":"110""#,
            r#""category":"USDT-FUTURES","slLimitPrice":"89""#,
        ] {
            let bad: Value = serde_json::from_str(&format!("[{{{base},{extra}}}]")).unwrap();
            assert!(validate_uta_batch_orders(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    pub(in crate::exchanges::bitget) fn preserves_uta_protection_fields() {
        let params = BitgetParams::from_pairs(vec![
            ("takeProfit".to_string(), "110".to_string()),
            ("stopLoss".to_string(), "90".to_string()),
            ("tpOrderType".to_string(), "limit".to_string()),
            ("slLimitPrice".to_string(), "89".to_string()),
        ]);
        let body = params.body(UTA_ORDER_KEYS);
        assert!(body.contains_key("takeProfit"));
        assert!(body.contains_key("stopLoss"));
        assert!(body.contains_key("tpOrderType"));
        assert!(body.contains_key("slLimitPrice"));
    }
}
