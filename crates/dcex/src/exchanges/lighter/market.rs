use std::collections::BTreeMap;

use crate::exchange::ValidatedResponse;
use crate::{DcexError, Result};

use super::client::LighterClient;
use super::endpoints::*;
use super::params::{LighterParams, insert_optional_pair};

impl LighterClient {
    pub async fn public_request(
        &self,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        crate::exchanges::input_contracts::pairs("lighter", method_name, &params)?;
        let params = LighterParams::from_pairs(params);
        if let Some(response) = self.explorer_request(method_name, &params, true).await? {
            return Ok(response);
        }
        if let Some(response) = self
            .public_field_schema_request(method_name, &params)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .account_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .explorer_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .deposits_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .leases_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        self.validate_public_params(method_name, &params)?;
        let (path, mut query, mut headers) = match method_name {
            "get_info" => (INFO, Vec::new(), BTreeMap::new()),
            "get_status" => (STATUS, Vec::new(), BTreeMap::new()),
            "get_announcement" => (ANNOUNCEMENT, Vec::new(), BTreeMap::new()),
            "get_order_book_details" => (
                ORDER_BOOK_DETAILS,
                self.market_query(&params, &["market_id", "filter"])?,
                BTreeMap::new(),
            ),
            "get_order_books" => (
                ORDER_BOOKS,
                self.market_query(&params, &["market_id", "filter"])?,
                BTreeMap::new(),
            ),
            "get_order_book_orders" => (
                ORDER_BOOK_ORDERS,
                self.market_query(&params, &["market_id", "limit", "n_sig_figs", "mantissa"])?,
                BTreeMap::new(),
            ),
            "get_recent_trades" => (
                RECENT_TRADES,
                self.market_query(&params, &["market_id", "limit"])?,
                BTreeMap::new(),
            ),
            "get_trades" => (
                TRADES,
                self.market_query_renamed(
                    &params,
                    &[
                        ("market_id", "market_id"),
                        ("market_type", "market_type"),
                        ("account_index", "account_index"),
                        ("order_index", "order_index"),
                        ("sort_by", "sort_by"),
                        ("sort_dir", "sort_dir"),
                        ("cursor", "cursor"),
                        ("from", "from"),
                        ("ask_filter", "ask_filter"),
                        ("role", "role"),
                        ("type", "type"),
                        ("limit", "limit"),
                        ("aggregate", "aggregate"),
                        ("skip_ask_order_id", "skip_ask_order_id"),
                        ("skip_bid_order_id", "skip_bid_order_id"),
                        ("integrator_account_index", "integrator_account_index"),
                        ("order_index_str", "order_index_str"),
                    ],
                )?,
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_binary_options_operator_markets" => (
                OPERATOR_MARKETS,
                params.query(&["operator_account_index", "cursor", "limit"]),
                BTreeMap::new(),
            ),
            "get_aggregated_trades" => (
                AGGREGATED_TRADES,
                self.market_query(&params, AGGREGATED_TRADE_KEYS)?,
                BTreeMap::new(),
            ),
            "get_candles" => (
                CANDLES,
                self.market_query(
                    &params,
                    &[
                        "market_id",
                        "resolution",
                        "start_timestamp",
                        "end_timestamp",
                        "count_back",
                        "set_timestamp_to_end",
                        "merge_mark_price",
                    ],
                )?,
                BTreeMap::new(),
            ),
            "get_mark_price_candles" => (
                MARK_PRICE_CANDLES,
                self.market_query(
                    &params,
                    &[
                        "market_id",
                        "resolution",
                        "start_timestamp",
                        "end_timestamp",
                        "count_back",
                        "connect_opens",
                    ],
                )?,
                BTreeMap::new(),
            ),
            "get_market_price_charts" => (
                MARKET_PRICE_CHARTS,
                params.query(&["market_ids"]),
                BTreeMap::new(),
            ),
            "get_synthetic_spot_info" => (
                SYNTHETIC_SPOT_INFO,
                params.query(&["symbol"]),
                BTreeMap::new(),
            ),
            "get_funding_rates" => (FUNDING_RATES, Vec::new(), BTreeMap::new()),
            "get_fundings" => (
                FUNDINGS,
                self.market_query(
                    &params,
                    &[
                        "market_id",
                        "resolution",
                        "start_timestamp",
                        "end_timestamp",
                        "count_back",
                    ],
                )?,
                BTreeMap::new(),
            ),
            "get_exchange_stats" => (EXCHANGE_STATS, Vec::new(), BTreeMap::new()),
            "get_execute_stats" => (EXECUTE_STATS, params.query(&["period"]), BTreeMap::new()),
            "get_exchange_metrics" => (
                EXCHANGE_METRICS,
                params.query(&["period", "kind", "filter", "value"]),
                BTreeMap::new(),
            ),
            "get_deposit_networks" => (DEPOSIT_NETWORKS, Vec::new(), BTreeMap::new()),
            "get_fastbridge_info" => (FASTBRIDGE_INFO, Vec::new(), BTreeMap::new()),
            "get_layer1_basic_info" => (LAYER1_BASIC_INFO, Vec::new(), BTreeMap::new()),
            "get_lease_options" => (LEASE_OPTIONS, Vec::new(), BTreeMap::new()),
            "get_withdrawal_delay" => (WITHDRAWAL_DELAY, Vec::new(), BTreeMap::new()),
            "get_account" => (
                ACCOUNT,
                params.query(&["by", "value", "active_only", "cursor"]),
                BTreeMap::new(),
            ),
            "get_accounts_by_l1_address" => (
                ACCOUNTS_BY_L1_ADDRESS,
                params.query(&["l1_address", "cursor"]),
                BTreeMap::new(),
            ),
            "get_account_metadata" => (
                ACCOUNT_METADATA,
                params.query(&["by", "value", "cursor"]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            // Auth for the account adds each key's restrictions to the response.
            "get_api_keys" => (
                API_KEYS,
                params.query(&["account_index", "api_key_index"]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_price_oracle_info" => (
                PRICE_ORACLE_INFO,
                params.query(&["symbol"]),
                BTreeMap::new(),
            ),
            "get_binary_options_events" => (EVENTS, params.query(EVENT_FILTERS), BTreeMap::new()),
            "get_fee_tiers" => (FEE_TIERS, params.query(&["filter"]), BTreeMap::new()),
            "get_up_down_candles" => (
                UP_DOWN_CANDLES,
                params.query(UP_DOWN_CANDLE_KEYS),
                BTreeMap::new(),
            ),
            "get_points_leaderboard" => (
                POINTS_LEADERBOARD,
                params.query(&["type", "l1_address", "competition_id"]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_partner_stats_v2" => (
                PARTNER_STATS_V2,
                params.query(PARTNER_STATS_V2_KEYS),
                BTreeMap::new(),
            ),
            "get_public_pools_metadata" => (
                PUBLIC_POOLS_METADATA,
                params.query(&["filter", "index", "limit", "account_index"]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_pnl" => (
                PNL,
                params.query(&[
                    "by",
                    "value",
                    "resolution",
                    "start_timestamp",
                    "end_timestamp",
                    "count_back",
                    "ignore_transfers",
                ]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_asset_details" => (ASSET_DETAILS, params.query(&["asset_id"]), BTreeMap::new()),
            "get_system_config" => (SYSTEM_CONFIG, Vec::new(), BTreeMap::new()),
            "get_tokens" => (
                TOKENS,
                params.query(&["account_index"]),
                auth_header_from_params(&params, self.auto_auth(&params)?)?,
            ),
            "get_token_list" => (TOKENLIST, Vec::new(), BTreeMap::new()),
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Lighter public method: {method_name}"
                )));
            }
        };
        query.retain(|(_, value)| !value.is_empty());
        headers.retain(|_, value| !value.is_empty());
        self.get_path(path, query, headers).await
    }

    pub(super) fn auto_auth(&self, params: &LighterParams) -> Result<Option<String>> {
        if params.get("authorization").is_some() || params.get("auth").is_some() {
            if params.get("authorization").is_some() {
                params.required("authorization")?;
            }
            if params.get("auth").is_some() {
                params.required("auth")?;
            }
            return Ok(None);
        }
        if self.api_private_keys.is_empty() {
            return Ok(None);
        }
        self.create_auth_token().map(Some)
    }

    pub(super) fn market_query(
        &self,
        params: &LighterParams,
        keys: &[&str],
    ) -> Result<Vec<(String, String)>> {
        self.market_query_renamed(
            params,
            &keys.iter().map(|key| (*key, *key)).collect::<Vec<_>>(),
        )
    }

    pub(super) fn market_query_renamed(
        &self,
        params: &LighterParams,
        keys: &[(&str, &str)],
    ) -> Result<Vec<(String, String)>> {
        let mut query = params.query_renamed(keys);
        if let Some(product_symbol) = params.get("product_symbol") {
            upsert(&mut query, "market_id", self.market_id(product_symbol)?);
        }
        if let Some(id) = params.get("market_id") {
            upsert(&mut query, "market_id", self.market_id(id)?);
        }
        Ok(query)
    }

    fn validate_public_params(&self, method_name: &str, params: &LighterParams) -> Result<()> {
        match method_name {
            "get_info"
            | "get_status"
            | "get_announcement"
            | "get_funding_rates"
            | "get_exchange_stats"
            | "get_deposit_networks"
            | "get_fastbridge_info"
            | "get_layer1_basic_info"
            | "get_lease_options"
            | "get_withdrawal_delay"
            | "get_system_config"
            | "get_token_list" => params.ensure_allowed(&[]),
            "get_market_price_charts" => {
                params.ensure_allowed_with_repeated(&["market_ids"], &["market_ids"])?;
                for value in params.values("market_ids") {
                    let id = super::params::parse_i64(value, "market_ids")?;
                    if !(0..=i16::MAX.into()).contains(&id) {
                        return Err(DcexError::InvalidInput(
                            "Lighter market_ids must be non-negative 16-bit integers".into(),
                        ));
                    }
                }
                Ok(())
            }
            "get_synthetic_spot_info" => {
                params.ensure_allowed(&["symbol"])?;
                params.required("symbol")?;
                Ok(())
            }
            "get_order_book_details" | "get_order_books" => {
                params.ensure_allowed(&["market_id", "product_symbol", "filter"])?;
                validate_market_selector(params, false)?;
                params.optional_one_of("filter", &["all", "spot", "perp"])?;
                Ok(())
            }
            "get_order_book_orders" => {
                params.ensure_allowed(&[
                    "market_id",
                    "product_symbol",
                    "limit",
                    "n_sig_figs",
                    "mantissa",
                ])?;
                validate_market_selector(params, true)?;
                params.required_u64_range("limit", 1, 250)?;
                // Price grouping: n_sig_figs 2..6; the mantissa (1, 2 or 5) only with 5 or 6.
                let sig_figs = params.optional_u64_range("n_sig_figs", 2, 6)?;
                params.optional_one_of("mantissa", &["1", "2", "5"])?;
                if params.get("mantissa").is_some() && !matches!(sig_figs, Some(5 | 6)) {
                    return Err(DcexError::InvalidInput(
                        "Lighter mantissa is only allowed when n_sig_figs is 5 or 6".into(),
                    ));
                }
                Ok(())
            }
            "get_recent_trades" => {
                params.ensure_allowed(&["market_id", "product_symbol", "limit"])?;
                validate_market_selector(params, true)?;
                params.required_u64_range("limit", 1, 100)?;
                Ok(())
            }
            "get_trades" => {
                params.ensure_allowed(&[
                    "market_id",
                    "product_symbol",
                    "market_type",
                    "account_index",
                    "order_index",
                    "sort_by",
                    "sort_dir",
                    "cursor",
                    "from",
                    "ask_filter",
                    "role",
                    "type",
                    "limit",
                    "aggregate",
                    "skip_ask_order_id",
                    "skip_bid_order_id",
                    "integrator_account_index",
                    "order_index_str",
                    "authorization",
                ])?;
                validate_market_selector(params, false)?;
                validate_market_types(params, &["perp", "spot", "bo"], true)?;
                params.required_one_of("sort_by", &["block_height", "timestamp", "trade_id"])?;
                params.optional_one_of("sort_dir", &["desc"])?;
                params.optional_one_of("role", &["all", "maker", "taker"])?;
                params.optional_one_of(
                    "type",
                    &[
                        "all",
                        "trade",
                        "liquidation",
                        "deleverage",
                        "market-settlement",
                    ],
                )?;
                params.required_u64_range("limit", 1, 100)?;
                validate_optional_i64(
                    params,
                    &[
                        "account_index",
                        "order_index",
                        "from",
                        "ask_filter",
                        "integrator_account_index",
                    ],
                )?;
                // The string form of order_index, for clients without exact 64-bit integers.
                params.optional_u64("order_index_str")?;
                params.optional_bool("aggregate")?;
                validate_optional_nonempty(
                    params,
                    &[
                        "cursor",
                        "skip_ask_order_id",
                        "skip_bid_order_id",
                        "authorization",
                    ],
                )
            }
            // Slots an operator account runs, paged by slot (limit 1..200).
            "get_binary_options_operator_markets" => {
                params.ensure_allowed(&["operator_account_index", "cursor", "limit"])?;
                params.required_u64("operator_account_index")?;
                params.optional_i64("cursor")?;
                params.optional_u64_range("limit", 1, 200)?;
                Ok(())
            }
            "get_aggregated_trades" => {
                let mut allowed = AGGREGATED_TRADE_KEYS.to_vec();
                allowed.push("product_symbol");
                params.ensure_allowed(&allowed)?;
                params.required_u64("account_index")?;
                validate_market_selector(params, false)?;
                validate_market_types(params, &["spot", "perps", "bo"], false)?;
                if let Some(order) = params.get("order_index_str")
                    && !order.parse::<i64>().is_ok_and(|index| index > 0)
                {
                    return Err(DcexError::InvalidInput(
                        "Lighter order_index_str must be a positive 64-bit integer".into(),
                    ));
                }
                if params
                    .optional_i64("ask_filter")?
                    .is_some_and(|side| !(-1..=1).contains(&side))
                {
                    return Err(DcexError::InvalidInput(
                        "Lighter ask_filter must be -1, 0 or 1".into(),
                    ));
                }
                params.optional_one_of("role", &["maker", "taker"])?;
                params.optional_one_of(
                    "type",
                    &["trade", "liquidation", "deleverage", "market_settlement"],
                )?;
                // Both bounds are ms on or after the exchange start; start must precede end.
                let start =
                    params.optional_u64_range("start_timestamp", 1_737_072_000_000, u64::MAX)?;
                let end =
                    params.optional_u64_range("end_timestamp", 1_737_072_000_000, u64::MAX)?;
                if matches!((start, end), (Some(start), Some(end)) if start >= end) {
                    return Err(DcexError::InvalidInput(
                        "Lighter start_timestamp must be less than end_timestamp".into(),
                    ));
                }
                params.optional_u64_range("limit", 1, 1000)?;
                validate_optional_nonempty(params, &["cursor"])
            }
            "get_candles" => {
                params.ensure_allowed(&[
                    "market_id",
                    "product_symbol",
                    "resolution",
                    "start_timestamp",
                    "end_timestamp",
                    "count_back",
                    "set_timestamp_to_end",
                    "merge_mark_price",
                ])?;
                validate_market_selector(params, true)?;
                params.required_one_of(
                    "resolution",
                    &["1m", "5m", "15m", "30m", "1h", "4h", "12h", "1d", "1w"],
                )?;
                validate_time_series(params)?;
                params.optional_bool("set_timestamp_to_end")?;
                params.optional_bool("merge_mark_price")?;
                Ok(())
            }
            "get_mark_price_candles" => {
                params.ensure_allowed(&[
                    "market_id",
                    "product_symbol",
                    "resolution",
                    "start_timestamp",
                    "end_timestamp",
                    "count_back",
                    "connect_opens",
                ])?;
                validate_market_selector(params, true)?;
                params.required_one_of(
                    "resolution",
                    &["1m", "5m", "15m", "30m", "1h", "4h", "12h", "1d"],
                )?;
                validate_time_series(params)?;
                params.optional_bool("connect_opens")?;
                Ok(())
            }
            "get_fundings" => {
                params.ensure_allowed(&[
                    "market_id",
                    "product_symbol",
                    "resolution",
                    "start_timestamp",
                    "end_timestamp",
                    "count_back",
                ])?;
                validate_market_selector(params, true)?;
                params.required_one_of("resolution", &["1h", "1d"])?;
                validate_time_series(params)
            }
            "get_execute_stats" => {
                params.ensure_allowed(&["period"])?;
                params.required_one_of("period", &["d", "w", "m", "q", "y", "all"])?;
                Ok(())
            }
            "get_exchange_metrics" => {
                params.ensure_allowed(&["period", "kind", "filter", "value"])?;
                params.required_one_of("period", &["h", "d", "w", "m", "q", "y", "all"])?;
                params.required_one_of(
                    "kind",
                    &[
                        "volume",
                        "maker_fee",
                        "taker_fee",
                        "liquidation_fee",
                        "trade_count",
                        "liquidation_count",
                        "liquidation_volume",
                        "inflow",
                        "outflow",
                        "transfer_fee",
                        "withdraw_fee",
                        "open_interest",
                        "account_count",
                        "active_account_count",
                        "tps",
                        "buyback",
                        "buyback_usdc",
                        "attribution_maker_fee",
                        "attribution_taker_fee",
                    ],
                )?;
                params.optional_one_of("filter", &["byMarket"])?;
                validate_optional_nonempty(params, &["value"])
            }
            "get_account" => {
                params.ensure_allowed(&["by", "value", "active_only", "cursor"])?;
                params.required_one_of("by", &["index", "l1_address"])?;
                params.required("value")?;
                params.optional_bool("active_only")?;
                validate_optional_nonempty(params, &["cursor"])
            }
            "get_accounts_by_l1_address" => {
                params.ensure_allowed(&["l1_address", "cursor"])?;
                params.required("l1_address")?;
                validate_optional_nonempty(params, &["cursor"])
            }
            "get_account_metadata" => {
                params.ensure_allowed(&["by", "value", "cursor", "authorization"])?;
                params.required_one_of("by", &["index", "l1_address"])?;
                params.required("value")?;
                validate_optional_nonempty(params, &["cursor", "authorization"])
            }
            "get_api_keys" => {
                params.ensure_allowed(&["account_index", "api_key_index", "authorization"])?;
                params.required_i64("account_index")?;
                params.optional_u64_range("api_key_index", 0, 255)?;
                validate_optional_nonempty(params, &["authorization"])
            }
            "get_price_oracle_info" => {
                params.ensure_allowed(&["symbol"])?;
                validate_optional_nonempty(params, &["symbol"])
            }
            "get_binary_options_events" => {
                params.ensure_allowed(EVENT_FILTERS)?;
                if params.get("event_ids").is_some() && params.get("market_ids").is_some() {
                    return Err(DcexError::InvalidInput(
                        "Lighter event_ids and market_ids are mutually exclusive".into(),
                    ));
                }
                for key in ["event_ids", "market_ids"] {
                    if let Some(ids) = params.get(key) {
                        let ids = ids.split(',').collect::<Vec<_>>();
                        if ids.len() > 50
                            || ids
                                .iter()
                                .any(|id| id.parse::<u64>().is_err() || *id == "0")
                        {
                            return Err(DcexError::InvalidInput(format!(
                                "Lighter {key} takes up to 50 comma-separated positive IDs"
                            )));
                        }
                    }
                }
                validate_optional_i64(
                    params,
                    &[
                        "creator_account_index",
                        "cursor",
                        "start_from",
                        "start_before",
                    ],
                )?;
                params.optional_bool("active")?;
                params.optional_u64_range("limit", 1, 100)?;
                params.optional_one_of("event_kind", &["one_off", "recurrent"])?;
                params.optional_one_of("sort", &["id", "start_at"])?;
                params.optional_one_of("order", &["asc", "desc"])?;
                validate_optional_nonempty(params, &["tag"])
            }
            "get_fee_tiers" => {
                params.ensure_allowed(&["filter"])?;
                params.optional_one_of("filter", &["all", "bo", "perps", "spot"])?;
                Ok(())
            }
            "get_up_down_candles" => {
                params.ensure_allowed(UP_DOWN_CANDLE_KEYS)?;
                params.required("symbol")?;
                params.required("duration")?;
                params.optional_one_of("resolution", &["1s", "30s"])?;
                params.required_u64_range("start_timestamp", 0, 5_000_000_000)?;
                params.required_u64_range("end_timestamp", 0, 5_000_000_000)?;
                params.ensure_time_order("start_timestamp", "end_timestamp")?;
                params.optional_u64_range("limit", 1, 3600)?;
                Ok(())
            }
            "get_points_leaderboard" => {
                params.ensure_allowed(&[
                    "type",
                    "l1_address",
                    "competition_id",
                    "authorization",
                ])?;
                params.required_one_of("type", &["weekly", "all", "competition"])?;
                validate_optional_nonempty(
                    params,
                    &["l1_address", "competition_id", "authorization"],
                )
            }
            "get_partner_stats_v2" => {
                params.ensure_allowed(PARTNER_STATS_V2_KEYS)?;
                // Up to 100 accounts; the server ignores duplicates.
                let indexes = params
                    .required("account_indexes")?
                    .split(',')
                    .collect::<Vec<_>>();
                let distinct = indexes.iter().collect::<std::collections::BTreeSet<_>>();
                if distinct.len() > 100 || indexes.iter().any(|index| index.parse::<u64>().is_err())
                {
                    return Err(DcexError::InvalidInput(
                        "Lighter account_indexes takes up to 100 comma-separated account indexes"
                            .into(),
                    ));
                }
                params.optional_one_of("period", &["7d", "30d"])?;
                if params.get("period").is_some()
                    && (params.get("start_timestamp").is_some()
                        || params.get("end_timestamp").is_some())
                {
                    return Err(DcexError::InvalidInput(
                        "Lighter period cannot be combined with start_timestamp or end_timestamp"
                            .into(),
                    ));
                }
                params.optional_u64("start_timestamp")?;
                params.optional_u64("end_timestamp")?;
                params.ensure_time_order("start_timestamp", "end_timestamp")
            }
            "get_public_pools_metadata" => {
                params.ensure_allowed(&[
                    "filter",
                    "index",
                    "limit",
                    "account_index",
                    "authorization",
                ])?;
                params.optional_one_of(
                    "filter",
                    &["all", "user", "protocol", "account_index", "stake"],
                )?;
                params.required_i64("index")?;
                params.required_u64_range("limit", 1, 100)?;
                validate_optional_i64(params, &["account_index"])?;
                validate_optional_nonempty(params, &["authorization"])
            }
            "get_pnl" => {
                params.ensure_allowed(&[
                    "by",
                    "value",
                    "resolution",
                    "start_timestamp",
                    "end_timestamp",
                    "count_back",
                    "ignore_transfers",
                    "authorization",
                ])?;
                params.required_one_of("by", &["index"])?;
                params.required("value")?;
                params.required_one_of("resolution", &["1m", "5m", "15m", "1h", "4h", "1d"])?;
                validate_time_series(params)?;
                params.optional_bool("ignore_transfers")?;
                validate_optional_nonempty(params, &["authorization"])
            }
            "get_asset_details" => {
                params.ensure_allowed(&["asset_id"])?;
                validate_optional_i64(params, &["asset_id"])
            }
            "get_tokens" => {
                params.ensure_allowed(&["account_index", "authorization"])?;
                params.required_i64("account_index")?;
                validate_optional_nonempty(params, &["authorization"])
            }
            _ => Ok(()),
        }
    }
}

/// `GET /api/v1/aggregatedTrades` query keys (per-order fill groups of one account).
const AGGREGATED_TRADE_KEYS: &[&str] = &[
    "account_index",
    "market_id",
    "market_type",
    "order_index_str",
    "cursor",
    "ask_filter",
    "role",
    "type",
    "start_timestamp",
    "end_timestamp",
    "limit",
];

/// `GET /api/v1/events` filters; event_ids and market_ids are mutually exclusive.
const EVENT_FILTERS: &[&str] = &[
    "event_ids",
    "market_ids",
    "creator_account_index",
    "cursor",
    "active",
    "limit",
    "tag",
    "event_kind",
    "start_from",
    "start_before",
    "sort",
    "order",
];
/// `GET /api/v2/partnerStats`; timestamps are milliseconds, period is 7d or 30d.
const PARTNER_STATS_V2_KEYS: &[&str] = &[
    "account_indexes",
    "start_timestamp",
    "end_timestamp",
    "period",
];
const UP_DOWN_CANDLE_KEYS: &[&str] = &[
    "symbol",
    "duration",
    "resolution",
    "start_timestamp",
    "end_timestamp",
    "limit",
];

pub(super) fn auth_header_from_params(
    params: &LighterParams,
    fallback: Option<String>,
) -> Result<BTreeMap<String, String>> {
    let mut headers = BTreeMap::new();
    let authorization = params
        .get("authorization")
        .map(|_| params.required("authorization").map(str::to_string))
        .transpose()?
        .or(fallback);
    if let Some(authorization) = authorization {
        headers.insert("Authorization".to_string(), authorization);
    }
    Ok(headers)
}

pub(super) fn auth_header_required(
    client: &LighterClient,
    params: &LighterParams,
) -> Result<BTreeMap<String, String>> {
    let authorization = if params.get("authorization").is_some() {
        params.required("authorization")?.to_string()
    } else {
        client.create_auth_token()?
    };
    let mut headers = BTreeMap::new();
    headers.insert("Authorization".to_string(), authorization);
    Ok(headers)
}

pub(super) fn upsert(query: &mut Vec<(String, String)>, key: &str, value: impl ToString) {
    if let Some((_, existing)) = query.iter_mut().find(|(candidate, _)| candidate == key) {
        *existing = value.to_string();
    } else {
        insert_optional_pair(query, key, Some(value));
    }
}

fn validate_market_selector(params: &LighterParams, required: bool) -> Result<()> {
    let market_id = params.get("market_id");
    let product_symbol = params.get("product_symbol");
    if market_id.is_some() && product_symbol.is_some() {
        return Err(DcexError::InvalidInput(
            "Lighter accepts either market_id or product_symbol, not both".to_string(),
        ));
    }
    if required && market_id.is_none() && product_symbol.is_none() {
        return Err(DcexError::InvalidInput(
            "missing required parameter: market_id or product_symbol".to_string(),
        ));
    }
    if let Some(market_id) = market_id {
        super::params::parse_i64(market_id, "market_id")?;
    }
    if product_symbol.is_some() {
        params.required("product_symbol")?;
    }
    Ok(())
}

/// A market type filter: `all` (when allowed) or comma-separated documented types.
pub(super) fn validate_market_types(
    params: &LighterParams,
    types: &[&str],
    all: bool,
) -> Result<()> {
    let Some(value) = params.get("market_type") else {
        return Ok(());
    };
    if all && value == "all" {
        return Ok(());
    }
    if value.split(',').all(|kind| types.contains(&kind)) {
        return Ok(());
    }
    Err(DcexError::InvalidInput(format!(
        "invalid Lighter market_type: {value}; expected {}comma-separated {}",
        if all { "all or " } else { "" },
        types.join(", ")
    )))
}

fn validate_time_series(params: &LighterParams) -> Result<()> {
    params.required_u64_range("start_timestamp", 0, 5_000_000_000_000)?;
    params.required_u64_range("end_timestamp", 0, 5_000_000_000_000)?;
    params.required_i64("count_back")?;
    params.ensure_time_order("start_timestamp", "end_timestamp")
}

fn validate_optional_i64(params: &LighterParams, keys: &[&str]) -> Result<()> {
    for key in keys {
        params.optional_i64(key)?;
    }
    Ok(())
}

fn validate_optional_nonempty(params: &LighterParams, keys: &[&str]) -> Result<()> {
    for key in keys {
        if params.get(key).is_some() {
            params.required(key)?;
        }
    }
    Ok(())
}
