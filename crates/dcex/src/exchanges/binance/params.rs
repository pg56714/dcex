use super::client::BinanceMarket;
use crate::{DcexError, Result};

#[derive(Clone, Debug, Default)]
pub struct BinanceAccountTradesParams<'a> {
    pub order_id: Option<&'a str>,
    pub start_time: Option<&'a str>,
    pub end_time: Option<&'a str>,
    pub from_id: Option<&'a str>,
    pub limit: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceAlgoOrderLookupParams<'a> {
    pub algo_id: Option<&'a str>,
    pub client_algo_id: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceAllFuturesAlgoOrdersParams<'a> {
    pub algo_id: Option<&'a str>,
    pub start_time: Option<&'a str>,
    pub end_time: Option<&'a str>,
    pub limit: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceAllOpenOrdersParams<'a> {
    pub product_symbol: Option<&'a str>,
    pub market_type: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceAllOrdersParams<'a> {
    pub order_id: Option<&'a str>,
    pub start_time: Option<&'a str>,
    pub end_time: Option<&'a str>,
    pub limit: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceFundingRateParams<'a> {
    pub product_symbol: Option<&'a str>,
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceFundingWalletParams<'a> {
    pub asset: Option<&'a str>,
    pub need_btc_valuation: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceFuturesBasisParams {
    pub limit: Option<u64>,
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceFuturesPeriodParams {
    pub limit: Option<u64>,
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceIncomeHistoryParams<'a> {
    pub product_symbol: Option<&'a str>,
    pub income_type: Option<&'a str>,
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceKlinesParams {
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
    pub time_zone: Option<String>,
    pub limit: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceLimitParams {
    pub limit: Option<u64>,
    pub symbol_status: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceLimitOrderParams<'a> {
    pub position_side: Option<&'a str>,
    pub reduce_only: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceMarketOrderParams<'a> {
    pub position_side: Option<&'a str>,
    pub reduce_only: Option<&'a str>,
    pub new_order_resp_type: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceOpenFuturesAlgoOrdersParams<'a> {
    pub product_symbol: Option<&'a str>,
    pub algo_type: Option<&'a str>,
    pub algo_id: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceOptionalSymbolParams<'a> {
    pub product_symbol: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceOrderLookupParams<'a> {
    pub order_id: Option<&'a str>,
    pub orig_client_order_id: Option<&'a str>,
    pub new_client_order_id: Option<&'a str>,
    pub cancel_restrictions: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinancePostOnlyOrderParams<'a> {
    pub position_side: Option<&'a str>,
    pub reduce_only: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceSymbolListParams<'a> {
    pub product_symbol: Option<&'a str>,
    pub product_symbols: Option<Vec<String>>,
    pub permissions: Option<Vec<String>>,
    pub show_permission_sets: Option<&'a str>,
    pub symbol_status: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceUniversalTransferHistoryParams<'a> {
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
    pub current: Option<u64>,
    pub size: Option<u64>,
    pub from_symbol: Option<&'a str>,
    pub to_symbol: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceUniversalTransferParams<'a> {
    pub from_symbol: Option<&'a str>,
    pub to_symbol: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub struct BinanceWalletBalanceParams<'a> {
    pub quote_asset: Option<&'a str>,
    /// Return the per-asset detail of each wallet.
    pub need_balance_detail: Option<&'a str>,
}

pub(super) struct PublicParams(pub(super) Vec<(String, String)>);

impl PublicParams {
    pub(super) fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn values(&self, key: &str) -> Option<Vec<String>> {
        let values = self
            .0
            .iter()
            .filter(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.clone())
            .collect::<Vec<_>>();
        if values.is_empty() {
            None
        } else {
            Some(values)
        }
    }

    pub(super) fn required(&self, key: &str) -> Result<&str> {
        self.get(key)
            .ok_or_else(|| DcexError::InvalidInput(format!("missing required parameter: {key}")))
    }

    pub(super) fn u64(&self, key: &str) -> Result<Option<u64>> {
        self.get(key)
            .map(|value| {
                value.parse::<u64>().map_err(|error| {
                    DcexError::InvalidInput(format!("invalid integer parameter {key}: {error}"))
                })
            })
            .transpose()
    }

    pub(super) fn without(&self, excluded: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(key, _)| !excluded.contains(&key.as_str()))
            .cloned()
            .collect()
    }

    pub(super) fn ensure_allowed(&self, allowed: &[&str]) -> Result<()> {
        for (key, value) in &self.0 {
            if !allowed.contains(&key.as_str()) {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Binance parameter: {key}"
                )));
            }
            if value.trim().is_empty() {
                return Err(DcexError::InvalidInput(format!(
                    "Binance parameter {key} must not be empty"
                )));
            }
        }
        Ok(())
    }

    pub(super) fn optional_one_of(&self, key: &str, allowed: &[&str]) -> Result<()> {
        if let Some(value) = self.get(key)
            && !allowed.contains(&value)
        {
            return Err(DcexError::InvalidInput(format!(
                "invalid Binance {key}: {value}; expected one of {}",
                allowed.join(", ")
            )));
        }
        Ok(())
    }

    pub(super) fn optional_bool(&self, key: &str) -> Result<()> {
        if let Some(value) = self.get(key)
            && !matches!(value, "true" | "false" | "True" | "False" | "1" | "0")
        {
            return Err(DcexError::InvalidInput(format!(
                "invalid Binance boolean {key}: {value}"
            )));
        }
        Ok(())
    }

    pub(super) fn optional_u64_range(&self, key: &str, min: u64, max: u64) -> Result<()> {
        if let Some(value) = self.u64(key)?
            && (value < min || value > max)
        {
            return Err(DcexError::InvalidInput(format!(
                "Binance parameter {key} must be between {min} and {max}"
            )));
        }
        Ok(())
    }

    pub(super) fn ensure_time_order(&self, start_key: &str, end_key: &str) -> Result<()> {
        let start = self.u64(start_key)?;
        let end = self.u64(end_key)?;
        if let (Some(start), Some(end)) = (start, end)
            && start > end
        {
            return Err(DcexError::InvalidInput(format!(
                "Binance {start_key} must not be after {end_key}"
            )));
        }
        Ok(())
    }
}

/// Rules every Binance REST request shares, checked before any network call: `startTime` not
/// after `endTime`, positive paging (`limit`, `size`, `current`, `page`) and a `recvWindow` of
/// at most 60000 ms with up to three decimals.
pub(in crate::exchanges::binance) fn validate_common(p: &PublicParams) -> Result<()> {
    p.ensure_time_order("startTime", "endTime")?;
    for key in [
        "limit",
        "size",
        "current",
        "page",
        "pageIndex",
        "pageSize",
        "rows",
    ] {
        if p.u64(key)? == Some(0) {
            return Err(invalid(format!("{key} must be positive")));
        }
    }
    // Offsets start at 0.
    p.u64("offset")?;
    if let Some(value) = p.get("recvWindow")
        && (!value
            .parse::<f64>()
            .is_ok_and(|n| n.is_finite() && n > 0.0 && n <= 60_000.0)
            || value
                .split_once('.')
                .is_some_and(|(_, fraction)| fraction.len() > 3))
    {
        return Err(invalid(
            "recvWindow must be at most 60000 milliseconds with up to three decimals",
        ));
    }
    Ok(())
}

pub(super) fn exchange_symbol_fallback(product_symbol: &str) -> Result<String> {
    let parts = product_symbol.split('-').collect::<Vec<_>>();
    if parts.len() < 3 || matches!(parts.last(), Some(&"C" | &"P")) {
        return Ok(product_symbol.to_string());
    }
    if parts.iter().any(|part| part.is_empty()) {
        return Err(DcexError::InvalidInput(
            "binance product symbol must not contain empty components".into(),
        ));
    }
    let symbol = match parts.as_slice() {
        [base, "USDC", "EQUITY"] => (*base).to_string(),
        [base, quote, "SPOT"] => format!("{base}{quote}"),
        [base, quote @ ("USDT" | "USDC"), "SWAP"] => format!("{base}{quote}"),
        _ => return Err(DcexError::InvalidInput(
            "cannot safely resolve binance product symbol; load the product table or pass the official exchange symbol".into(),
        )),
    };
    Ok(symbol)
}

pub(super) fn is_canonical_product_symbol(product_symbol: &str) -> bool {
    product_symbol.contains('-')
}

pub(super) fn is_spot_product_symbol(product_symbol: &str) -> bool {
    product_symbol.ends_with("-SPOT")
}

pub(super) fn is_equity_product_symbol(product_symbol: &str) -> bool {
    product_symbol.ends_with("-EQUITY")
}

pub(super) fn is_options_product_symbol(product_symbol: &str) -> bool {
    product_symbol.ends_with("-OPTION") || product_symbol.ends_with("-OPTIONS")
}

pub(super) fn market_for_product_symbol_fallback(product_symbol: &str) -> BinanceMarket {
    if is_equity_product_symbol(product_symbol) {
        BinanceMarket::Equity
    } else if is_options_product_symbol(product_symbol) {
        BinanceMarket::Options
    } else if is_spot_product_symbol(product_symbol) {
        BinanceMarket::Spot
    } else {
        BinanceMarket::Futures
    }
}

/// The library's market_type selector; an unknown value is an error, never a default market.
pub(super) fn market_from_type(market_type: &str) -> Result<BinanceMarket> {
    Ok(match market_type {
        "spot" => BinanceMarket::Spot,
        "swap" => BinanceMarket::Futures,
        "options" => BinanceMarket::Options,
        "coin_futures" => BinanceMarket::CoinFutures,
        "equity" => BinanceMarket::Equity,
        _ => {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Binance market_type: {market_type}; expected spot, swap, options, coin_futures or equity"
            )));
        }
    })
}

pub(super) fn normalize_order_side(side: &str) -> Result<String> {
    if side.eq_ignore_ascii_case("buy") {
        Ok("BUY".to_string())
    } else if side.eq_ignore_ascii_case("sell") {
        Ok("SELL".to_string())
    } else {
        Err(DcexError::InvalidInput(format!(
            "unsupported Binance order side: {side}"
        )))
    }
}

pub(super) fn push_optional(params: &mut Vec<(String, String)>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        params.push((key.to_string(), value.to_string()));
    }
}

pub(super) fn push_optional_display<T: ToString>(
    params: &mut Vec<(String, String)>,
    key: &str,
    value: Option<T>,
) {
    if let Some(value) = value {
        params.push((key.to_string(), value.to_string()));
    }
}

pub(in crate::exchanges::binance) fn invalid(message: impl std::fmt::Display) -> crate::DcexError {
    crate::DcexError::InvalidInput(format!("Binance: {message}"))
}

pub(in crate::exchanges::binance) fn invalid_ws(message: &str) -> crate::DcexError {
    crate::DcexError::InvalidInput(format!("Binance WebSocket API: {message}"))
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    crate::exchanges::symbol_tests::check("binance", |symbol, _mode| {
        exchange_symbol_fallback(symbol)
    });
}
