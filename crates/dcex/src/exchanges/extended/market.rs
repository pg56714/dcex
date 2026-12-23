use crate::exchange::ValidatedResponse;
use crate::{DcexError, Result};

use super::client::ExtendedClient;
use super::endpoints::*;
use super::params::ExtendedParams;

impl ExtendedClient {
    pub async fn public_request(
        &self,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        crate::exchanges::input_contracts::pairs("extended", method_name, &params)?;
        let params = ExtendedParams::from_pairs(params);
        if let Some(response) = self
            .portfolio_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        if let Some(response) = self
            .interest_schema_request(method_name, &params, true)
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
        if let Some(response) = self
            .rewards_schema_request(method_name, &params, true)
            .await?
        {
            return Ok(response);
        }
        let response = match method_name {
            "get_markets" => {
                const FILTERS: &[&str] =
                    &["market", "type", "category", "status", "limit", "cursor"];
                params.ensure_allowed(&[FILTERS, &["product_symbol"]].concat(), &["market"])?;
                params.optional_one_of("type", &["PERPETUAL", "SPOT"])?;
                params.optional_one_of(
                    "status",
                    &[
                        "ACTIVE",
                        "REDUCE_ONLY",
                        "DELISTED",
                        "PRELISTED",
                        "DISABLED",
                        "REDUCE_ONLY_OI",
                        "PAUSED",
                    ],
                )?;
                params.optional_u64_range("limit", 1, u64::MAX)?;
                params.optional_u64_range("cursor", 0, u64::MAX)?;
                let mut query = params.only(FILTERS);
                if let Some(product_symbol) = params.get("product_symbol") {
                    query.push(("market".to_string(), self.exchange_symbol(product_symbol)?));
                }
                self.public_get(MARKETS, query).await
            }
            "get_assets" => {
                params.ensure_allowed(&["asset", "type", "collateral"], &["asset"])?;
                params.optional_one_of("type", &["SPOT", "PERPETUAL"])?;
                params.optional_bool("collateral")?;
                self.public_get(ASSETS, params.only(&["asset", "type", "collateral"]))
                    .await
            }
            "get_market_statistics" => {
                self.validate_market_params(&params, &[])?;
                let market = self.required_market(&params)?;
                self.public_get(&format!("/api/v1/info/markets/{market}/stats"), Vec::new())
                    .await
            }
            "get_order_book" => {
                self.validate_market_params(&params, &[])?;
                let market = self.required_market(&params)?;
                self.public_get(
                    &format!("/api/v1/info/markets/{market}/orderbook"),
                    Vec::new(),
                )
                .await
            }
            "get_trades" => {
                self.validate_market_params(&params, &[])?;
                let market = self.required_market(&params)?;
                self.public_get(&format!("/api/v1/info/markets/{market}/trades"), Vec::new())
                    .await
            }
            "get_candles" => {
                self.validate_market_params(
                    &params,
                    &["candleType", "interval", "limit", "endTime"],
                )?;
                let market = self.required_market(&params)?;
                let candle_type = params.get("candleType").unwrap_or("trades");
                if !matches!(candle_type, "trades" | "mark-prices" | "index-prices") {
                    return Err(DcexError::InvalidInput(format!(
                        "unsupported Extended candle type: {candle_type}"
                    )));
                }
                let interval = params.required("interval")?;
                // The documented intervals; the API also serves P1D, the same as PT24H.
                if !matches!(
                    interval,
                    "PT1M"
                        | "PT5M"
                        | "PT15M"
                        | "PT30M"
                        | "PT1H"
                        | "PT2H"
                        | "PT4H"
                        | "PT8H"
                        | "PT12H"
                        | "PT24H"
                        | "P7D"
                        | "P30D"
                        | "P1D"
                ) {
                    return Err(DcexError::InvalidInput(format!(
                        "unsupported Extended candle interval: {interval}"
                    )));
                }
                params.required_u64_range("limit", 1, u64::MAX)?;
                params.u64("endTime")?;
                let limit = params.required("limit")?;
                let mut query = vec![
                    ("interval".to_string(), interval.to_string()),
                    ("limit".to_string(), limit.to_string()),
                ];
                if let Some(end_time) = params.get("endTime") {
                    query.push(("endTime".to_string(), end_time.to_string()));
                }
                self.public_get(
                    &format!("/api/v1/info/candles/{market}/{candle_type}"),
                    query,
                )
                .await
            }
            "get_funding" => {
                self.validate_market_params(&params, &["startTime", "endTime", "cursor", "limit"])?;
                params.required_u64_range("startTime", 0, u64::MAX)?;
                params.required_u64_range("endTime", 0, u64::MAX)?;
                params.ensure_time_order("startTime", "endTime")?;
                params.optional_u64_range("cursor", 0, u64::MAX)?;
                params.optional_u64_range("limit", 1, u64::MAX)?;
                let market = self.required_market(&params)?;
                self.public_get(
                    &format!("/api/v1/info/{market}/funding"),
                    params.only(&["startTime", "endTime", "cursor", "limit"]),
                )
                .await
            }
            "get_open_interest" => {
                self.validate_market_params(
                    &params,
                    &["interval", "startTime", "endTime", "limit"],
                )?;
                // Extended documents P1H and P1D, but answers P1H with HTTP 500 and serves the
                // ISO 8601 hour PT1H, so both hourly spellings are sent as PT1H.
                params.required_one_of("interval", &["P1H", "PT1H", "P1D"])?;
                params.optional_u64_range("startTime", 0, u64::MAX)?;
                params.optional_u64_range("endTime", 0, u64::MAX)?;
                params.ensure_time_order("startTime", "endTime")?;
                params.optional_u64_range("limit", 1, u64::MAX)?;
                let market = self.required_market(&params)?;
                let mut query = params.only(&["interval", "startTime", "endTime", "limit"]);
                for (key, value) in &mut query {
                    if key == "interval" && value == "P1H" {
                        *value = "PT1H".to_string();
                    }
                }
                self.public_get(&format!("/api/v1/info/{market}/open-interests"), query)
                    .await
            }
            "get_asset_index_price" => {
                params.ensure_allowed(&["asset"], &[])?;
                let asset = params.path_segment("asset")?;
                self.public_get(&format!("/api/v1/info/assets/{asset}/price"), Vec::new())
                    .await
            }
            "get_referral_link_info" => {
                params.ensure_allowed(&["id"], &[])?;
                params.required("id")?;
                self.public_get(REFERRAL_LINK_INFO, params.only(&["id"]))
                    .await
            }
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Extended public method: {method_name}"
                )));
            }
        }?;
        Ok(response)
    }

    fn required_market(&self, params: &ExtendedParams) -> Result<String> {
        if let Some(product_symbol) = params.get("product_symbol") {
            let market = self.exchange_symbol(product_symbol)?;
            validate_market_path(&market)?;
            return Ok(market);
        }
        let market = params.required("market")?;
        let market = self.exchange_symbol(market)?;
        validate_market_path(&market)?;
        Ok(market)
    }

    fn validate_market_params(&self, params: &ExtendedParams, extra: &[&str]) -> Result<()> {
        let mut allowed = vec!["market", "product_symbol"];
        allowed.extend_from_slice(extra);
        params.ensure_allowed(&allowed, &[])?;
        params.ensure_exactly_one(&["market", "product_symbol"])
    }
}

fn validate_market_path(market: &str) -> Result<()> {
    if market.trim().is_empty()
        || !market.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || character == '-'
                || character == '_'
                || character == '.'
        })
    {
        return Err(DcexError::InvalidInput(format!(
            "invalid Extended market path: {market}"
        )));
    }
    Ok(())
}
