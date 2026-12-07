use crate::Result;
use crate::exchange::ValidatedResponse;

use super::client::{KrakenAuth, KrakenClient};
use super::endpoints::*;
use super::params::{
    KrakenParams, push_optional, require_cursor_mode, require_limit, require_one_identifier,
};

impl KrakenClient {
    pub(super) async fn trade_private_request(
        &self,
        method_name: &str,
        params: &KrakenParams,
    ) -> Result<Option<ValidatedResponse>> {
        let result = match method_name {
            "place_spot_order" => {
                self.place_spot_order_request(params, None, None, None)
                    .await
            }
            "place_spot_market_order" => {
                self.place_spot_order_request(params, None, Some("market"), None)
                    .await
            }
            "place_spot_market_buy_order" => {
                self.place_spot_order_request(params, Some("buy"), Some("market"), None)
                    .await
            }
            "place_spot_market_sell_order" => {
                self.place_spot_order_request(params, Some("sell"), Some("market"), None)
                    .await
            }
            "place_spot_limit_order" => {
                self.place_spot_order_request(params, None, Some("limit"), None)
                    .await
            }
            "place_spot_limit_buy_order" => {
                self.place_spot_order_request(params, Some("buy"), Some("limit"), None)
                    .await
            }
            "place_spot_limit_sell_order" => {
                self.place_spot_order_request(params, Some("sell"), Some("limit"), None)
                    .await
            }
            "place_spot_post_only_limit_order" => {
                self.place_spot_order_request(params, None, Some("limit"), Some("post"))
                    .await
            }
            "place_spot_post_only_limit_buy_order" => {
                self.place_spot_order_request(params, Some("buy"), Some("limit"), Some("post"))
                    .await
            }
            "place_spot_post_only_limit_sell_order" => {
                self.place_spot_order_request(params, Some("sell"), Some("limit"), Some("post"))
                    .await
            }
            "get_spot_open_orders" => {
                // Change log 2026-12-01 documents the aclass filter.
                const FIELDS: &[&str] = &[
                    "trades",
                    "userref",
                    "cl_ord_id",
                    "aclass",
                    "consolidate_taker",
                    "with_cursor",
                    "cursor",
                    "limit",
                    "rebase_multiplier",
                    "account_id",
                ];
                params.ensure_allowed(FIELDS)?;
                require_cursor_mode(params)?;
                // Cursor pages reject limits above 100; the server caps a plain list at 1000.
                let cursor = params.get("with_cursor") == Some("true");
                require_limit(params, cursor.then_some(100))?;
                self.private_post(KrakenAuth::Spot, SPOT_OPEN_ORDERS, params.only(FIELDS))
                    .await
            }
            "get_spot_closed_orders" => {
                params.ensure_allowed(&[
                    "trades",
                    "userref",
                    "cl_ord_id",
                    "start",
                    "end",
                    "ofs",
                    "closetime",
                    "consolidate_taker",
                    "without_count",
                    "with_cursor",
                    "cursor",
                    "rebase_multiplier",
                    "account_id",
                ])?;
                require_cursor_mode(params)?;
                self.private_post(
                    KrakenAuth::Spot,
                    SPOT_CLOSED_ORDERS,
                    params.only(&[
                        "trades",
                        "userref",
                        "cl_ord_id",
                        "start",
                        "end",
                        "ofs",
                        "closetime",
                        "consolidate_taker",
                        "without_count",
                        "with_cursor",
                        "cursor",
                        "rebase_multiplier",
                        "account_id",
                    ]),
                )
                .await
            }
            "get_spot_orders" => {
                params.ensure_allowed(&[
                    "txid",
                    "trades",
                    "userref",
                    "cl_ord_id",
                    "consolidate_taker",
                    "rebase_multiplier",
                    "account_id",
                ])?;
                self.private_post(
                    KrakenAuth::Spot,
                    SPOT_QUERY_ORDERS,
                    params.only(&[
                        "txid",
                        "trades",
                        "userref",
                        "cl_ord_id",
                        "consolidate_taker",
                        "rebase_multiplier",
                        "account_id",
                    ]),
                )
                .await
            }
            "get_spot_trade_history" => {
                const FIELDS: &[&str] = &[
                    "trades",
                    "start",
                    "end",
                    "ofs",
                    "without_count",
                    "with_cursor",
                    "cursor",
                    "limit",
                    "consolidate_taker",
                    "ledgers",
                    "pair",
                    "aclass",
                    "rebase_multiplier",
                    "account_id",
                ];
                params.ensure_allowed(&[FIELDS, &["type"]].concat())?;
                require_cursor_mode(params)?;
                // The server clamps page sizes above 100 to 100.
                require_limit(params, None)?;
                // ofs is the offset pager; cursor mode requires it absent or 0.
                if params.get("with_cursor") == Some("true")
                    && params.get("ofs").is_some_and(|ofs| ofs != "0")
                {
                    return Err(super::params::invalid(
                        "ofs must be absent or 0 with with_cursor=true",
                    ));
                }
                let mut query = params.only(FIELDS);
                push_optional(&mut query, "type", params.get("type"));
                self.private_post(KrakenAuth::Spot, SPOT_TRADES_HISTORY, query)
                    .await
            }
            "amend_spot_order" => {
                params.ensure_allowed(&[
                    "post_only",
                    "txid",
                    "cl_ord_id",
                    "order_qty",
                    "display_qty",
                    "limit_price",
                    "trigger_price",
                    "pair",
                    "deadline",
                    "product_symbol",
                ])?;
                require_one_identifier(params, &["txid", "cl_ord_id"])?;
                if [
                    "order_qty",
                    "display_qty",
                    "limit_price",
                    "trigger_price",
                    "post_only",
                ]
                .iter()
                .all(|key| params.get(key).is_none())
                {
                    return Err(crate::DcexError::InvalidInput(
                        "Kraken amend requires at least one changed field".into(),
                    ));
                }
                if let Some(post_only) = params.get("post_only")
                    && !matches!(post_only, "true" | "false")
                {
                    return Err(crate::DcexError::InvalidInput(
                        "Kraken post_only must be true or false".into(),
                    ));
                }
                let mut query = params.only(&[
                    "txid",
                    "cl_ord_id",
                    "order_qty",
                    "display_qty",
                    "limit_price",
                    "trigger_price",
                    "pair",
                    "post_only",
                    "deadline",
                ]);
                self.push_product_symbol(&mut query, params, "pair", "")?;
                self.private_post(KrakenAuth::Spot, SPOT_AMEND_ORDER, query)
                    .await
            }
            "cancel_spot_order" => {
                params.ensure_allowed(&["txid", "userref", "cl_ord_id"])?;
                require_one_identifier(params, &["txid", "userref", "cl_ord_id"])?;
                let mut query = params.only(&["txid", "cl_ord_id"]);
                if let Some(userref) = params.get("userref") {
                    query.push(("txid".to_string(), userref.to_string()));
                }
                self.private_post(KrakenAuth::Spot, SPOT_CANCEL_ORDER, query)
                    .await
            }
            "cancel_spot_all_orders" => {
                params.ensure_allowed(&[])?;
                self.private_post(KrakenAuth::Spot, SPOT_CANCEL_ALL, Vec::new())
                    .await
            }
            "cancel_spot_all_orders_after" => {
                params.ensure_allowed(&["timeout"])?;
                params.required("timeout")?;
                self.private_post(
                    KrakenAuth::Spot,
                    SPOT_CANCEL_ALL_AFTER,
                    params.only(&["timeout"]),
                )
                .await
            }
            "get_spot_websocket_token" => {
                params.ensure_allowed(&[])?;
                self.private_post(KrakenAuth::Spot, SPOT_WEBSOCKET_TOKEN, Vec::new())
                    .await
            }
            "place_futures_order" => {
                self.place_futures_order_request(params, None, None, None)
                    .await
            }
            "place_futures_market_order" => {
                self.place_futures_order_request(params, None, Some("mkt"), None)
                    .await
            }
            "place_futures_market_buy_order" => {
                self.place_futures_order_request(params, Some("buy"), Some("mkt"), None)
                    .await
            }
            "place_futures_market_sell_order" => {
                self.place_futures_order_request(params, Some("sell"), Some("mkt"), None)
                    .await
            }
            "place_futures_limit_order" => {
                self.place_futures_order_request(params, None, Some("lmt"), Some("price"))
                    .await
            }
            "place_futures_limit_buy_order" => {
                self.place_futures_order_request(params, Some("buy"), Some("lmt"), Some("price"))
                    .await
            }
            "place_futures_limit_sell_order" => {
                self.place_futures_order_request(params, Some("sell"), Some("lmt"), Some("price"))
                    .await
            }
            "place_futures_post_only_limit_order" => {
                self.place_futures_order_request(params, None, Some("post"), Some("price"))
                    .await
            }
            "place_futures_post_only_limit_buy_order" => {
                self.place_futures_order_request(params, Some("buy"), Some("post"), Some("price"))
                    .await
            }
            "place_futures_post_only_limit_sell_order" => {
                self.place_futures_order_request(params, Some("sell"), Some("post"), Some("price"))
                    .await
            }
            "get_futures_open_orders" => {
                params.ensure_allowed(&[])?;
                self.private_get(KrakenAuth::Futures, FUTURES_OPEN_ORDERS, Vec::new())
                    .await
            }
            "get_futures_order_status" => {
                params.ensure_allowed(&["orderIds", "cliOrdIds"])?;
                self.private_post(
                    KrakenAuth::Futures,
                    FUTURES_ORDER_STATUS,
                    params.only(&["orderIds", "cliOrdIds"]),
                )
                .await
            }
            "edit_futures_order" => {
                params.ensure_allowed(&[
                    "qtyMode",
                    "processBefore",
                    "orderId",
                    "cliOrdId",
                    "size",
                    "limitPrice",
                    "stopPrice",
                    "trailingStopMaxDeviation",
                    "trailingStopDeviationUnit",
                ])?;
                require_one_identifier(params, &["orderId", "cliOrdId"])?;
                if [
                    "size",
                    "limitPrice",
                    "stopPrice",
                    "trailingStopMaxDeviation",
                ]
                .iter()
                .all(|key| params.get(key).is_none())
                {
                    return Err(crate::DcexError::InvalidInput(
                        "Kraken futures edit requires at least one changed field".into(),
                    ));
                }
                if let Some(mode) = params.get("qtyMode")
                    && !matches!(mode, "ABSOLUTE" | "RELATIVE")
                {
                    return Err(crate::DcexError::InvalidInput(
                        "Kraken qtyMode must be ABSOLUTE or RELATIVE".into(),
                    ));
                }
                self.private_post(
                    KrakenAuth::Futures,
                    FUTURES_EDIT_ORDER,
                    params.only(&[
                        "processBefore",
                        "orderId",
                        "cliOrdId",
                        "size",
                        "limitPrice",
                        "stopPrice",
                        "trailingStopMaxDeviation",
                        "trailingStopDeviationUnit",
                        "qtyMode",
                    ]),
                )
                .await
            }
            "cancel_futures_order" => {
                params.ensure_allowed(&["processBefore", "order_id", "cliOrdId"])?;
                require_one_identifier(params, &["order_id", "cliOrdId"])?;
                self.private_post(
                    KrakenAuth::Futures,
                    FUTURES_CANCEL_ORDER,
                    params.only(&["processBefore", "order_id", "cliOrdId"]),
                )
                .await
            }
            "cancel_futures_all_orders" => {
                params.ensure_allowed(&["product_symbol"])?;
                let mut query = Vec::new();
                self.push_product_symbol(&mut query, params, "symbol", "PF_")?;
                self.private_post(KrakenAuth::Futures, FUTURES_CANCEL_ALL, query)
                    .await
            }
            "cancel_futures_all_orders_after" => {
                params.ensure_allowed(&["timeout"])?;
                // Docs: timeout is optional (the Futures OpenAPI marks it required: false).
                let mut query = Vec::new();
                if let Some(timeout) = params.get("timeout") {
                    let timeout = timeout.parse::<u32>().map_err(|_| {
                        crate::DcexError::InvalidInput(
                            "Kraken Futures timeout must be a non-negative 32-bit integer"
                                .to_string(),
                        )
                    })?;
                    query.push(("timeout".to_string(), timeout.to_string()));
                }
                self.private_post(KrakenAuth::Futures, FUTURES_CANCEL_ALL_AFTER, query)
                    .await
            }
            _ => return Ok(None),
        };

        Ok(Some(result?))
    }

    async fn place_spot_order_request(
        &self,
        params: &KrakenParams,
        side: Option<&str>,
        ordertype: Option<&str>,
        oflags: Option<&str>,
    ) -> Result<ValidatedResponse> {
        params.ensure_allowed(SPOT_ORDER_KEYS)?;
        reject_override_conflict(params, "type", side)?;
        reject_override_conflict(params, "ordertype", ordertype)?;
        validate_optional_bool(params, "reduce_only")?;
        validate_optional_bool(params, "validate")?;
        if params.get("userref").is_some() && params.get("cl_ord_id").is_some() {
            return Err(crate::DcexError::InvalidInput(
                "userref and cl_ord_id are mutually exclusive.".to_string(),
            ));
        }
        let effective_side = match side {
            Some(side) => side,
            None => params.required("type")?,
        };
        validate_allowed("Spot order side", effective_side, &["buy", "sell"])?;
        let effective_ordertype = match ordertype {
            Some(ordertype) => ordertype,
            None => params.required("ordertype")?,
        };
        validate_allowed(
            "Spot order type",
            effective_ordertype,
            &[
                "market",
                "limit",
                "iceberg",
                "stop-loss",
                "take-profit",
                "stop-loss-limit",
                "take-profit-limit",
                "trailing-stop",
                "trailing-stop-limit",
                "settle-position",
            ],
        )?;
        if !matches!(effective_ordertype, "market" | "settle-position")
            && params.get("price").is_none()
        {
            return Err(crate::DcexError::InvalidInput(format!(
                "price is required for Kraken Spot {effective_ordertype} orders."
            )));
        }
        if matches!(
            effective_ordertype,
            "stop-loss-limit" | "take-profit-limit" | "trailing-stop-limit"
        ) && params.get("price2").is_none()
        {
            return Err(crate::DcexError::InvalidInput(format!(
                "price2 is required for Kraken Spot {effective_ordertype} orders."
            )));
        }
        if effective_ordertype == "iceberg" && params.get("displayvol").is_none() {
            return Err(crate::DcexError::InvalidInput(
                "displayvol is required for Kraken Spot iceberg orders.".to_string(),
            ));
        }
        if let Some(timeinforce) = params.get("timeinforce") {
            validate_allowed(
                "Spot timeinforce",
                timeinforce,
                &["GTC", "IOC", "GTD", "FOK"],
            )?;
            if timeinforce == "GTD" && params.get("expiretm").is_none() {
                return Err(crate::DcexError::InvalidInput(
                    "expiretm is required when Kraken Spot timeinforce is GTD.".to_string(),
                ));
            }
        }
        if let Some(asset_class) = params.get("asset_class") {
            validate_allowed("Spot asset_class", asset_class, &["tokenized_asset"])?;
        }
        let inferred_asset_class = if params.get("asset_class").is_none() {
            self.spot_asset_class(params.required("product_symbol")?)?
        } else {
            None
        };
        if let Some(trigger) = params.get("trigger") {
            validate_allowed("Spot trigger", trigger, &["index", "last"])?;
        }
        if let Some(stptype) = params.get("stptype") {
            validate_allowed(
                "Spot stptype",
                stptype,
                &["cancel-newest", "cancel-oldest", "cancel-both"],
            )?;
        }
        let mut query = Vec::new();
        self.push_required_product_symbol(&mut query, params, "pair", "")?;
        push_required_or_override(&mut query, "type", side, params, "type")?;
        push_required_or_override(&mut query, "ordertype", ordertype, params, "ordertype")?;
        push_required_param(&mut query, params, "volume")?;
        push_optional(&mut query, "price", params.get("price"));
        push_optional(&mut query, "price2", params.get("price2"));
        push_optional(&mut query, "displayvol", params.get("displayvol"));
        push_optional(&mut query, "leverage", params.get("leverage"));
        let merged_oflags = merge_oflags(params.get("oflags"), oflags);
        push_optional(&mut query, "oflags", merged_oflags.as_deref());
        push_optional(&mut query, "timeinforce", params.get("timeinforce"));
        push_optional(&mut query, "expiretm", params.get("expiretm"));
        push_optional(&mut query, "starttm", params.get("starttm"));
        push_optional(
            &mut query,
            "asset_class",
            params
                .get("asset_class")
                .or(inferred_asset_class.as_deref()),
        );
        push_optional(&mut query, "trigger", params.get("trigger"));
        push_optional(&mut query, "stptype", params.get("stptype"));
        push_optional(&mut query, "reduce_only", params.get("reduce_only"));
        push_optional(&mut query, "userref", params.get("userref"));
        push_optional(&mut query, "cl_ord_id", params.get("cl_ord_id"));
        push_optional(&mut query, "validate", params.get("validate"));
        push_optional(&mut query, "deadline", params.get("deadline"));
        push_optional(&mut query, "broker", params.get("broker"));
        push_optional(
            &mut query,
            "close[ordertype]",
            params.get("close[ordertype]"),
        );
        push_optional(&mut query, "close[price]", params.get("close[price]"));
        push_optional(&mut query, "close[price2]", params.get("close[price2]"));

        self.private_post(KrakenAuth::Spot, SPOT_ADD_ORDER, query)
            .await
    }

    async fn place_futures_order_request(
        &self,
        params: &KrakenParams,
        side: Option<&str>,
        order_type: Option<&str>,
        limit_price_alias: Option<&str>,
    ) -> Result<ValidatedResponse> {
        let mut allowed = FUTURES_ORDER_KEYS.to_vec();
        if let Some(alias) = limit_price_alias {
            allowed.push(alias);
            if params.get("limitPrice").is_some() && params.get(alias).is_some() {
                return Err(crate::DcexError::InvalidInput(format!(
                    "pass either limitPrice or {alias}, not both."
                )));
            }
        }
        params.ensure_allowed(&allowed)?;
        reject_override_conflict(params, "side", side)?;
        reject_override_conflict(params, "orderType", order_type)?;
        validate_optional_bool(params, "reduceOnly")?;
        let mut query = Vec::new();
        self.push_required_product_symbol(&mut query, params, "symbol", "PF_")?;
        push_required_or_override(&mut query, "side", side, params, "side")?;
        push_required_or_override(&mut query, "orderType", order_type, params, "orderType")?;
        push_required_param(&mut query, params, "size")?;

        let effective_order_type = match order_type {
            Some(order_type) => order_type,
            None => params.required("orderType")?,
        };
        let effective_side = match side {
            Some(side) => side,
            None => params.required("side")?,
        };
        validate_allowed("Futures order side", effective_side, &["buy", "sell"])?;
        if !matches!(
            effective_order_type,
            "lmt" | "post" | "mkt" | "stp" | "take_profit" | "ioc" | "trailing_stop" | "fok"
        ) {
            return Err(crate::DcexError::InvalidInput(format!(
                "unsupported Kraken Futures order type: {effective_order_type}"
            )));
        }
        if matches!(effective_order_type, "stp" | "take_profit")
            && params.get("stopPrice").is_none()
        {
            return Err(crate::DcexError::InvalidInput(
                "stopPrice is required for Kraken Futures stop and take-profit orders.".to_string(),
            ));
        }
        if matches!(effective_order_type, "lmt" | "post" | "ioc" | "fok")
            && params.get("limitPrice").is_none()
            && limit_price_alias
                .and_then(|alias| params.get(alias))
                .is_none()
        {
            return Err(crate::DcexError::InvalidInput(format!(
                "limitPrice is required for Kraken Futures {effective_order_type} orders."
            )));
        }
        if effective_order_type == "trailing_stop" {
            for key in ["trailingStopMaxDeviation", "trailingStopDeviationUnit"] {
                params.required(key)?;
            }
            if params.get("stopPrice").is_some() || params.get("limitPrice").is_some() {
                return Err(crate::DcexError::InvalidInput(
                    "Kraken Futures trailing-stop orders must not include stopPrice or limitPrice."
                        .to_string(),
                ));
            }
        }
        if params.get("limitPriceOffsetValue").is_some()
            != params.get("limitPriceOffsetUnit").is_some()
        {
            return Err(crate::DcexError::InvalidInput(
                "limitPriceOffsetValue and limitPriceOffsetUnit must be provided together."
                    .to_string(),
            ));
        }
        if params.get("limitPriceOffsetValue").is_some()
            && !matches!(
                effective_order_type,
                "stp" | "take_profit" | "trailing_stop"
            )
        {
            return Err(crate::DcexError::InvalidInput(
                "Kraken Futures limit-price offsets are only valid for trigger orders.".to_string(),
            ));
        }
        if let Some(trigger_signal) = params.get("triggerSignal") {
            validate_allowed(
                "Futures triggerSignal",
                trigger_signal,
                &["mark", "index", "last"],
            )?;
        }
        if let Some(unit) = params.get("trailingStopDeviationUnit") {
            validate_allowed(
                "Futures trailingStopDeviationUnit",
                unit,
                &["PERCENT", "QUOTE_CURRENCY"],
            )?;
            if unit == "PERCENT" {
                validate_decimal_range(
                    "trailingStopMaxDeviation",
                    params.required("trailingStopMaxDeviation")?,
                    0.1,
                    50.0,
                )?;
            }
        }
        if let Some(unit) = params.get("limitPriceOffsetUnit") {
            validate_allowed(
                "Futures limitPriceOffsetUnit",
                unit,
                &["PERCENT", "QUOTE_CURRENCY"],
            )?;
        }
        if let Some(cli_ord_id) = params.get("cliOrdId")
            && cli_ord_id.len() > 100
        {
            return Err(crate::DcexError::InvalidInput(
                "Kraken Futures cliOrdId must be at most 100 characters.".to_string(),
            ));
        }

        let limit_price = params
            .get("limitPrice")
            .or_else(|| limit_price_alias.and_then(|alias| params.get(alias)));
        push_optional(&mut query, "limitPrice", limit_price);
        push_optional(&mut query, "stopPrice", params.get("stopPrice"));
        push_optional(&mut query, "cliOrdId", params.get("cliOrdId"));
        push_optional(&mut query, "triggerSignal", params.get("triggerSignal"));
        push_optional(&mut query, "reduceOnly", params.get("reduceOnly"));
        push_optional(&mut query, "processBefore", params.get("processBefore"));
        push_optional(
            &mut query,
            "trailingStopMaxDeviation",
            params.get("trailingStopMaxDeviation"),
        );
        push_optional(
            &mut query,
            "trailingStopDeviationUnit",
            params.get("trailingStopDeviationUnit"),
        );
        push_optional(
            &mut query,
            "limitPriceOffsetValue",
            params.get("limitPriceOffsetValue"),
        );
        push_optional(
            &mut query,
            "limitPriceOffsetUnit",
            params.get("limitPriceOffsetUnit"),
        );
        push_optional(&mut query, "broker", params.get("broker"));

        self.private_post(KrakenAuth::Futures, FUTURES_SEND_ORDER, query)
            .await
    }
}

/// Documented AddOrder fields: <https://docs.kraken.com/api/docs/rest-api/add-order>.
const SPOT_ORDER_KEYS: &[&str] = &[
    "product_symbol",
    "type",
    "ordertype",
    "volume",
    "price",
    "price2",
    "displayvol",
    "leverage",
    "oflags",
    "timeinforce",
    "expiretm",
    "starttm",
    "asset_class",
    "trigger",
    "stptype",
    "reduce_only",
    "userref",
    "cl_ord_id",
    "validate",
    "deadline",
    "broker",
    "close[ordertype]",
    "close[price]",
    "close[price2]",
];

/// Documented sendorder fields:
/// <https://docs.kraken.com/api/docs/futures-api/trading/send-order>.
const FUTURES_ORDER_KEYS: &[&str] = &[
    "product_symbol",
    "side",
    "orderType",
    "size",
    "limitPrice",
    "stopPrice",
    "cliOrdId",
    "triggerSignal",
    "reduceOnly",
    "processBefore",
    "trailingStopMaxDeviation",
    "trailingStopDeviationUnit",
    "limitPriceOffsetValue",
    "limitPriceOffsetUnit",
    "broker",
];

/// A convenience method's fixed side/type must not silently replace a different caller value.
fn reject_override_conflict(
    params: &KrakenParams,
    key: &str,
    override_value: Option<&str>,
) -> Result<()> {
    if let (Some(forced), Some(given)) = (override_value, params.get(key))
        && forced != given
    {
        return Err(crate::DcexError::InvalidInput(format!(
            "this Kraken order method sets {key}={forced}; got conflicting {key}={given}"
        )));
    }
    Ok(())
}

fn validate_optional_bool(params: &KrakenParams, key: &str) -> Result<()> {
    match params.get(key) {
        Some("true" | "false") | None => Ok(()),
        Some(value) => Err(crate::DcexError::InvalidInput(format!(
            "Kraken {key} must be true or false, got {value}"
        ))),
    }
}

/// Post-only helpers add `post` to caller flags instead of letting caller flags drop it.
fn merge_oflags(caller: Option<&str>, forced: Option<&str>) -> Option<String> {
    match (caller, forced) {
        (Some(caller), Some(forced)) if caller.split(',').any(|flag| flag.trim() == forced) => {
            Some(caller.to_string())
        }
        (Some(caller), Some(forced)) => Some(format!("{caller},{forced}")),
        (caller, forced) => caller.or(forced).map(str::to_string),
    }
}

fn push_required_or_override(
    query: &mut Vec<(String, String)>,
    key: &str,
    override_value: Option<&str>,
    params: &KrakenParams,
    fallback_key: &str,
) -> Result<()> {
    let value = match override_value {
        Some(value) => value,
        None => params.required(fallback_key)?,
    };
    query.push((key.to_string(), value.to_string()));
    Ok(())
}

fn push_required_param(
    query: &mut Vec<(String, String)>,
    params: &KrakenParams,
    key: &str,
) -> Result<()> {
    query.push((key.to_string(), params.required(key)?.to_string()));
    Ok(())
}

fn validate_allowed(label: &str, value: &str, allowed: &[&str]) -> Result<()> {
    if allowed.contains(&value) {
        return Ok(());
    }
    Err(crate::DcexError::InvalidInput(format!(
        "unsupported Kraken {label}: {value}"
    )))
}

fn validate_decimal_range(label: &str, value: &str, minimum: f64, maximum: f64) -> Result<()> {
    let value = value.parse::<f64>().map_err(|_| {
        crate::DcexError::InvalidInput(format!("Kraken {label} must be numeric: {value}"))
    })?;
    if value.is_finite() && (minimum..=maximum).contains(&value) {
        return Ok(());
    }
    Err(crate::DcexError::InvalidInput(format!(
        "Kraken {label} must be between {minimum} and {maximum}."
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_required_or_override_uses_override_without_fallback_key() {
        let params = KrakenParams::from_pairs(Vec::new());
        let mut query = Vec::new();

        push_required_or_override(&mut query, "side", Some("buy"), &params, "side")
            .expect("override should be enough");

        assert_eq!(query, vec![("side".to_string(), "buy".to_string())]);
    }

    #[test]
    fn order_guards_reject_conflicts_non_bools_and_keep_post_flag() {
        let params = |pairs: &[(&str, &str)]| {
            KrakenParams::from_pairs(
                pairs
                    .iter()
                    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                    .collect(),
            )
        };
        assert!(
            reject_override_conflict(&params(&[("side", "sell")]), "side", Some("buy")).is_err()
        );
        assert!(reject_override_conflict(&params(&[("side", "buy")]), "side", Some("buy")).is_ok());
        assert!(validate_optional_bool(&params(&[("reduceOnly", "yes")]), "reduceOnly").is_err());
        assert!(validate_optional_bool(&params(&[("reduceOnly", "true")]), "reduceOnly").is_ok());
        assert_eq!(
            merge_oflags(Some("fciq"), Some("post")).as_deref(),
            Some("fciq,post")
        );
        assert_eq!(
            merge_oflags(Some("post,fciq"), Some("post")).as_deref(),
            Some("post,fciq")
        );
        assert_eq!(merge_oflags(None, Some("post")).as_deref(), Some("post"));
        assert_eq!(merge_oflags(Some("viqc"), None).as_deref(), Some("viqc"));
        assert!(
            params(&[("product_symbol", "x"), ("speedBump", "1")])
                .ensure_allowed(FUTURES_ORDER_KEYS)
                .is_err()
        );
    }

    #[test]
    fn push_required_or_override_requires_fallback_without_override() {
        let params = KrakenParams::from_pairs(Vec::new());
        let mut query = Vec::new();

        let error = push_required_or_override(&mut query, "side", None, &params, "side")
            .expect_err("fallback should be required");

        assert!(
            error
                .to_string()
                .contains("missing required parameter: side")
        );
    }
}
