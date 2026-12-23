use crate::exchange::ValidatedResponse;
use crate::{DcexError, Result};

use super::client::BackpackClient;
use super::endpoints::*;
use super::params::BackpackParams;

impl BackpackClient {
    pub async fn public_request(
        &self,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        crate::exchanges::input_contracts::pairs("backpack", method_name, &params)?;
        let params = BackpackParams::from_pairs(params);
        if let Some(response) = self
            .borrow_lend_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .vault_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }

        self.validate_public_params(method_name, &params)?;
        let response = match method_name {
            "get_assets" => self.public_get(ASSETS, params.only(&["country"])).await,
            "get_collateral" => self.public_get(COLLATERAL, Vec::new()).await,
            "get_borrow_lend_markets" => self.public_get(BORROW_LEND_MARKETS, Vec::new()).await,
            "get_borrow_lend_market_history" => {
                self.public_get(
                    BORROW_LEND_MARKET_HISTORY,
                    params.only(&["interval", "symbol"]),
                )
                .await
            }
            "get_borrow_lend_liquidation_price" => {
                self.public_get(
                    BORROW_LEND_LIQUIDATION_PRICE,
                    params.only(&["borrow", "subaccountId"]),
                )
                .await
            }
            "get_borrow_lend_apy" => {
                self.public_get(BORROW_LEND_APY, params.only(&["tierId"]))
                    .await
            }
            "get_markets" => self.public_get(MARKETS, params.only(&["marketType"])).await,
            "get_market" => {
                let mut query = Vec::new();
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(MARKET, query).await
            }
            "get_order_book_depth" => {
                let mut query = params.only(&["limit"]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(DEPTH, query).await
            }
            "get_market_sessions" => self.public_get(MARKET_SESSIONS, Vec::new()).await,
            "get_market_holidays" => self.public_get(MARKET_HOLIDAYS, Vec::new()).await,
            "get_stock_indicative_quote" => {
                self.public_get(
                    STOCK_INDICATIVE_QUOTE,
                    params.only(&["symbol", "side", "quantity"]),
                )
                .await
            }
            "get_securities" => self.public_get(SECURITIES, Vec::new()).await,
            // The `symbol` filter is a stock ticker (`AAPL` or `AAPL.US`), not a market symbol.
            "get_stock_corporate_action_schedule" => {
                self.public_get(STOCK_CORPORATE_ACTIONS, params.only(&["symbol"]))
                    .await
            }
            "get_rfq_constraints" => {
                let selector = params.required_any(&["product_symbol", "symbol"])?;
                let exchange_symbol = self.exchange_symbol(selector)?;
                let asset = exchange_symbol.strip_suffix("_USDC_RFQ").ok_or_else(|| {
                    DcexError::InvalidInput(
                        "Backpack RFQ constraints require an *_USDC_RFQ symbol".to_string(),
                    )
                })?;
                let session_name = params.required("sessionName")?;
                let mut response = self.public_get(SECURITIES, Vec::new()).await?;
                let security = response
                    .data
                    .as_array()
                    .and_then(|items| {
                        items.iter().find(|item| {
                            item.get("asset")
                                .and_then(serde_json::Value::as_str)
                                .is_some_and(|value| value.eq_ignore_ascii_case(asset))
                        })
                    })
                    .ok_or_else(|| {
                        DcexError::InvalidInput(format!("unknown Backpack RFQ security: {asset}"))
                    })?;
                let session = security
                    .get("sessions")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|sessions| {
                        sessions.iter().find(|session| {
                            session
                                .get("name")
                                .and_then(serde_json::Value::as_str)
                                .is_some_and(|value| value.eq_ignore_ascii_case(session_name))
                        })
                    })
                    .cloned()
                    .ok_or_else(|| {
                        DcexError::InvalidInput(format!(
                            "unknown Backpack session {session_name} for {asset}"
                        ))
                    })?;
                response.data = serde_json::json!({
                    "asset": asset,
                    "symbol": exchange_symbol,
                    "session": session,
                });
                Ok(response)
            }
            "get_mark_prices" => {
                let mut query = params.only(&["marketType"]);
                self.push_optional_symbol(&mut query, &params)?;
                self.public_get(MARK_PRICES, query).await
            }
            "get_open_interest" => {
                let mut query = params.only(&["marketType"]);
                self.push_optional_symbol(&mut query, &params)?;
                self.public_get(OPEN_INTEREST, query).await
            }
            "get_funding_rates" => {
                let mut query = params.only(&["limit", "offset"]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(FUNDING_RATES, query).await
            }
            "get_klines" => {
                let mut query = params.only(&[
                    "interval",
                    "startTime",
                    "endTime",
                    "priceType",
                    "source",
                    "fill",
                ]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(KLINES, query).await
            }
            "get_ticker" => {
                let mut query = params.only(&["interval", "source"]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(TICKER, query).await
            }
            "get_tickers" => {
                self.public_get(TICKERS, params.only(&["interval", "source", "marketType"]))
                    .await
            }
            "get_status" => self.public_get(STATUS, Vec::new()).await,
            "ping" => self.public_get(PING, Vec::new()).await,
            "get_time" => self.public_get(TIME, Vec::new()).await,
            "get_wallets" => self.public_get(WALLETS, Vec::new()).await,
            "get_recent_trades" => {
                let mut query = params.only(&["limit"]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(TRADES, query).await
            }
            "get_historical_trades" => {
                let mut query = params.only(&["limit", "offset"]);
                self.push_required_symbol(&mut query, &params)?;
                self.public_get(HISTORICAL_TRADES, query).await
            }
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Backpack public method: {method_name}"
                )));
            }
        }?;
        Ok(response)
    }

    fn validate_public_params(&self, method_name: &str, params: &BackpackParams) -> Result<()> {
        const MARKET_TYPES: &[&str] = &[
            "SPOT",
            "PERP",
            "IPERP",
            "DATED",
            "PREDICTION",
            "RFQ",
            "OPTION",
        ];
        const KLINE_INTERVALS: &[&str] = &[
            "1s", "1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "6h", "8h", "12h", "1d", "3d",
            "1w", "1month",
        ];
        match method_name {
            "get_assets" => params.ensure_allowed(&["country"], &[]),
            "get_collateral"
            | "get_borrow_lend_markets"
            | "get_market_sessions"
            | "get_market_holidays"
            | "get_securities"
            | "get_status"
            | "ping"
            | "get_time"
            | "get_wallets" => params.ensure_allowed(&[], &[]),
            "get_stock_corporate_action_schedule" => {
                // Optional stock ticker (AAPL, AAPL.US); omitted lists every stock.
                params.ensure_allowed(&["symbol"], &[])
            }
            "get_stock_indicative_quote" => {
                // A public stock ticker such as AAPL or AAPL.US, not a market symbol.
                params.ensure_allowed(&["symbol", "side", "quantity"], &[])?;
                for key in ["symbol", "side", "quantity"] {
                    params.required(key)?;
                }
                params.optional_one_of("side", &["Bid", "Ask"])?;
                if !crate::common::is_positive_plain_decimal(params.required("quantity")?) {
                    return Err(DcexError::InvalidInput(
                        "Backpack quantity must be a positive decimal".to_string(),
                    ));
                }
                Ok(())
            }
            "get_rfq_constraints" => {
                params.ensure_allowed(&["product_symbol", "symbol", "sessionName"], &[])?;
                validate_symbol_selector(params, true)?;
                params.required("sessionName")?;
                Ok(())
            }
            "get_borrow_lend_market_history" => {
                params.ensure_allowed(&["interval", "symbol"], &[])?;
                params.required("interval")?;
                params.optional_one_of("interval", &["1d", "1w", "1month", "1year"])
            }
            "get_borrow_lend_apy" => {
                params.ensure_allowed(&["tierId"], &[])?;
                params.optional_i64_range("tierId", i32::MIN.into(), i32::MAX.into())
            }
            "get_borrow_lend_liquidation_price" => {
                use base64::Engine;
                params.ensure_allowed(&["borrow", "subaccountId"], &[])?;
                let encoded = params.required("borrow")?;
                let decoded = base64::engine::general_purpose::STANDARD
                    .decode(encoded)
                    .map_err(|_| {
                        DcexError::InvalidInput("invalid Backpack borrow base64".into())
                    })?;
                let payload: serde_json::Value = serde_json::from_slice(&decoded)
                    .map_err(|_| DcexError::InvalidInput("invalid Backpack borrow JSON".into()))?;
                if !payload.is_object() {
                    return Err(DcexError::InvalidInput(
                        "Backpack borrow payload must be a JSON object".into(),
                    ));
                }
                params.optional_u64_range("subaccountId", 0, u16::MAX.into())
            }
            "get_markets" => {
                params.ensure_allowed(&["marketType"], &["marketType"])?;
                params.values_one_of("marketType", MARKET_TYPES)
            }
            "get_market" => {
                params.ensure_allowed(&["product_symbol", "symbol"], &[])?;
                validate_symbol_selector(params, true)
            }
            "get_order_book_depth" => {
                params.ensure_allowed(&["product_symbol", "symbol", "limit"], &[])?;
                validate_symbol_selector(params, true)?;
                params.optional_one_of("limit", &["5", "10", "20", "50", "100", "500", "1000"])
            }
            "get_mark_prices" => {
                params.ensure_allowed(&["product_symbol", "symbol", "marketType"], &[])?;
                validate_symbol_selector(params, false)?;
                params.optional_one_of("marketType", MARKET_TYPES)
            }
            "get_open_interest" => {
                // marketType (repeatable) picks the market types listed when no symbol is given.
                params
                    .ensure_allowed(&["product_symbol", "symbol", "marketType"], &["marketType"])?;
                validate_symbol_selector(params, false)?;
                params.values_one_of("marketType", MARKET_TYPES)
            }
            "get_funding_rates" => {
                params.ensure_allowed(&["product_symbol", "symbol", "limit", "offset"], &[])?;
                validate_symbol_selector(params, true)?;
                params.optional_u64_range("limit", 1, 10_000)?;
                params.optional_u64_range("offset", 0, u64::MAX)
            }
            "get_klines" => {
                params.ensure_allowed(
                    &[
                        "product_symbol",
                        "symbol",
                        "interval",
                        "startTime",
                        "endTime",
                        "priceType",
                        "source",
                        "fill",
                    ],
                    &[],
                )?;
                validate_symbol_selector(params, true)?;
                params.required("interval")?;
                params.optional_one_of("interval", KLINE_INTERVALS)?;
                params.required("startTime")?;
                params.ensure_time_order("startTime", "endTime")?;
                params.optional_one_of("priceType", &["Last", "Index", "Mark"])?;
                params.optional_one_of("source", &["Venue", "External"])?;
                if params.get("source") == Some("External")
                    && !matches!(params.get("priceType"), None | Some("Last"))
                {
                    return Err(DcexError::InvalidInput(
                        "Backpack External K-line data requires priceType=Last".to_string(),
                    ));
                }
                params.optional_bool("fill")?;
                if params.get("fill").is_some() && params.get("source") != Some("External") {
                    return Err(DcexError::InvalidInput(
                        "Backpack K-line fill requires source=External".to_string(),
                    ));
                }
                Ok(())
            }
            "get_ticker" => {
                params.ensure_allowed(&["product_symbol", "symbol", "interval", "source"], &[])?;
                validate_symbol_selector(params, true)?;
                validate_ticker_params(params)
            }
            "get_tickers" => {
                params.ensure_allowed(&["interval", "source", "marketType"], &["marketType"])?;
                params.values_one_of("marketType", MARKET_TYPES)?;
                validate_ticker_params(params)
            }
            "get_recent_trades" => {
                params.ensure_allowed(&["product_symbol", "symbol", "limit"], &[])?;
                validate_symbol_selector(params, true)?;
                params.optional_u64_range("limit", 1, 1_000)
            }
            "get_historical_trades" => {
                params.ensure_allowed(&["product_symbol", "symbol", "limit", "offset"], &[])?;
                validate_symbol_selector(params, true)?;
                params.optional_u64_range("limit", 1, 1_000)?;
                params.optional_u64_range("offset", 0, u64::MAX)
            }
            _ => Ok(()),
        }
    }

    pub(super) fn push_required_symbol(
        &self,
        query: &mut Vec<(String, String)>,
        params: &BackpackParams,
    ) -> Result<()> {
        let symbol = params.required_any(&["product_symbol", "symbol"])?;
        query.push(("symbol".to_string(), self.exchange_symbol(symbol)?));
        Ok(())
    }

    pub(super) fn push_optional_symbol(
        &self,
        query: &mut Vec<(String, String)>,
        params: &BackpackParams,
    ) -> Result<()> {
        if let Some(symbol) = params.get_any(&["product_symbol", "symbol"]) {
            query.push(("symbol".to_string(), self.exchange_symbol(symbol)?));
        }
        Ok(())
    }
}

pub(super) fn validate_symbol_selector(params: &BackpackParams, required: bool) -> Result<()> {
    let product_symbol = params.get("product_symbol");
    let symbol = params.get("symbol");
    if product_symbol.is_some() && symbol.is_some() {
        return Err(DcexError::InvalidInput(
            "Backpack accepts either product_symbol or symbol, not both".to_string(),
        ));
    }
    if required && product_symbol.is_none() && symbol.is_none() {
        return Err(DcexError::InvalidInput(
            "missing required parameter: product_symbol or symbol".to_string(),
        ));
    }
    if product_symbol.is_some() {
        params.required("product_symbol")?;
    }
    if symbol.is_some() {
        params.required("symbol")?;
    }
    Ok(())
}

fn validate_ticker_params(params: &BackpackParams) -> Result<()> {
    params.optional_one_of("interval", &["1d", "1w"])?;
    params.optional_one_of("source", &["Venue", "External"])?;
    if params.get("source") == Some("External") && params.get("interval") != Some("1d") {
        return Err(DcexError::InvalidInput(
            "Backpack External ticker data requires interval=1d".to_string(),
        ));
    }
    Ok(())
}
