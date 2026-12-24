use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

use crate::exchange::{ExchangeHttpClient, ValidatedResponse};
use crate::http::{HttpMethod, HttpRequest, HttpResponse, block_on};
use crate::product_table::SharedProductTable;
use crate::server_clock::ServerClock;
use crate::{DcexError, Result};

use super::endpoints::*;
use super::params::{exchange_symbol_fallback, market_for_product_symbol_fallback};
use super::signing::{
    BinanceResponseValidator, BinanceSigner, TIMESTAMP_REFUSED, extract_server_time_ms,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinanceMarket {
    CoinFutures,
    Equity,
    Futures,
    Options,
    PortfolioMargin,
    Spot,
}

impl BinanceMarket {
    pub(super) fn table_exchange(self) -> &'static str {
        if self == Self::CoinFutures {
            "binance_coinm"
        } else {
            "binance"
        }
    }

    pub(super) fn accepts(self, row: &crate::product_table::MarketInfo) -> bool {
        match self {
            Self::Spot => row.product_type == "spot",
            Self::Equity => matches!(row.product_type.as_str(), "equity" | "stock"),
            Self::Options => matches!(row.product_type.as_str(), "option" | "options"),
            Self::Futures | Self::CoinFutures => {
                matches!(row.product_type.as_str(), "swap" | "futures")
            }
            Self::PortfolioMargin => false,
        }
    }

    pub const fn base_url(self) -> &'static str {
        match self {
            Self::CoinFutures => COIN_FUTURES_BASE_URL,
            Self::Equity => SPOT_BASE_URL,
            Self::Futures => FUTURES_BASE_URL,
            Self::Options => OPTIONS_BASE_URL,
            Self::PortfolioMargin => PORTFOLIO_MARGIN_BASE_URL,
            Self::Spot => SPOT_BASE_URL,
        }
    }

    pub fn from_path(path: &str) -> Result<Self> {
        if path.starts_with("/papi/") {
            return Ok(Self::PortfolioMargin);
        }
        if path.starts_with("/dapi/") {
            return Ok(Self::CoinFutures);
        }
        if path.starts_with("/sapi/v1/equity/") {
            return Ok(Self::Equity);
        }
        if path.starts_with("/fapi/") || path.starts_with("/futures/") {
            return Ok(Self::Futures);
        }
        if path.starts_with("/eapi/") {
            return Ok(Self::Options);
        }
        if path.starts_with("/api/") || path.starts_with("/sapi/") {
            return Ok(Self::Spot);
        }
        Err(DcexError::InvalidInput(format!(
            "unsupported Binance API path: {path}"
        )))
    }
}

#[derive(Clone)]
pub struct BinanceClient {
    inner: ExchangeHttpClient,
    coin_futures_base_url: String,
    futures_base_url: String,
    options_base_url: String,
    portfolio_margin_base_url: String,
    spot_base_url: String,
    alpha_base_url: String,
    api_key: Option<String>,
    clock: ServerClock,
    pub(super) product_table: Option<SharedProductTable>,
}

impl BinanceClient {
    pub(super) fn has_product_table(&self) -> bool {
        self.product_table.is_some()
    }
    pub(crate) const INPUT_EXCHANGE: &'static str = "binance";

    pub fn new(
        api_key: Option<String>,
        api_secret: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_all_base_urls(
            api_key,
            api_secret,
            timeout,
            SPOT_BASE_URL.to_string(),
            FUTURES_BASE_URL.to_string(),
            OPTIONS_BASE_URL.to_string(),
        )
    }

    pub fn public(timeout: Duration) -> Result<Self> {
        Self::new(None, None, timeout)
    }

    pub fn with_base_urls(
        api_key: Option<String>,
        api_secret: Option<String>,
        timeout: Duration,
        spot_base_url: String,
        futures_base_url: String,
    ) -> Result<Self> {
        Self::with_all_base_urls(
            api_key,
            api_secret,
            timeout,
            spot_base_url,
            futures_base_url,
            OPTIONS_BASE_URL.to_string(),
        )
    }

    pub fn with_all_base_urls(
        api_key: Option<String>,
        api_secret: Option<String>,
        timeout: Duration,
        spot_base_url: String,
        futures_base_url: String,
        options_base_url: String,
    ) -> Result<Self> {
        let clock = ServerClock::default();
        let mut inner = ExchangeHttpClient::new(timeout, Arc::new(BinanceResponseValidator))?;
        let api_key_header = api_key.clone();
        if let (Some(api_key), Some(api_secret)) = (api_key, api_secret) {
            inner = inner.with_signer(Arc::new(BinanceSigner {
                api_key,
                api_secret,
                clock: clock.clone(),
            }));
        }
        Ok(Self {
            inner,
            coin_futures_base_url: COIN_FUTURES_BASE_URL.to_string(),
            futures_base_url,
            options_base_url,
            portfolio_margin_base_url: PORTFOLIO_MARGIN_BASE_URL.to_string(),
            spot_base_url,
            alpha_base_url: "https://www.binance.com".into(),
            api_key: api_key_header,
            clock,
            product_table: None,
        })
    }

    pub fn with_product_table(mut self, product_table: impl Into<SharedProductTable>) -> Self {
        self.product_table = Some(product_table.into());
        self
    }

    pub fn with_alpha_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.alpha_base_url = base_url.into();
        self
    }

    pub(super) async fn inventory_transport(
        &self,
        method: HttpMethod,
        path: &str,
        query: Vec<(String, String)>,
        body: Option<Value>,
        signed: bool,
        api_key: bool,
    ) -> Result<ValidatedResponse> {
        if signed {
            self.sync_server_time(BinanceMarket::Spot).await?;
        }
        let mut request = self.build_request(method, BinanceMarket::Spot, path, query.clone());
        if api_key && !signed {
            let key = self.api_key.as_deref().ok_or_else(|| {
                DcexError::InvalidInput("Binance API key is required for this request.".to_string())
            })?;
            request
                .headers
                .insert("X-MBX-APIKEY".to_string(), key.to_string());
        }
        if path.starts_with("/bapi/") {
            request.base_url = self.alpha_base_url.clone();
        }
        if let Some(body) = body {
            request = request.json(body);
            request.query = query;
        }
        let response = self.inner.execute_raw(request, signed).await?;
        response.ensure_success("Binance")?;
        let data = response.json()?;
        let failed = data.get("success") == Some(&Value::Bool(false))
            || data.get("code").is_some_and(|code| {
                !super::signing::is_success_code(&super::signing::json_value_string(code))
            });
        if failed {
            let (code, message) = crate::http::error_parts(&response.body);
            return Err(DcexError::ExchangeResponse {
                status: response.status,
                message: crate::http::api_error_message(
                    "Binance",
                    response.status,
                    code.as_deref(),
                    &message,
                ),
                headers: response.headers.into_iter().collect(),
                data: Box::new(data),
            });
        }
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    pub fn with_portfolio_margin_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.portfolio_margin_base_url = base_url.into();
        self
    }

    pub fn with_coin_futures_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.coin_futures_base_url = base_url.into();
        self
    }

    pub fn set_product_table(&mut self, product_table: impl Into<SharedProductTable>) {
        self.product_table = Some(product_table.into());
    }

    pub async fn request(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        signed: bool,
    ) -> Result<ValidatedResponse> {
        let path = path.into();
        let params = ensure_request_rules(method, &path, params)?;
        if signed {
            self.sync_server_time(market).await?;
        }
        let request = self.build_request(method, market, path, params);
        self.inner.execute(request, signed).await
    }

    pub async fn request_raw(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        signed: bool,
    ) -> Result<HttpResponse> {
        if signed {
            self.sync_server_time(market).await?;
        }
        let request = self.build_request(method, market, path, params);
        self.inner.execute_raw(request, signed).await
    }

    pub async fn request_raw_auto(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let path = path.into();
        let market = BinanceMarket::from_path(&path)?;
        self.request_raw(method, market, path, params, signed).await
    }

    async fn sync_server_time(&self, market: BinanceMarket) -> Result<()> {
        self.clock
            .sync(|| {
                let (market, path) = match market {
                    BinanceMarket::CoinFutures => (market, COIN_FUTURES_SERVER_TIME),
                    BinanceMarket::Futures => (market, FUTURES_SERVER_TIME),
                    BinanceMarket::Options => (market, OPTIONS_SERVER_TIME),
                    BinanceMarket::Equity
                    | BinanceMarket::PortfolioMargin
                    | BinanceMarket::Spot => (BinanceMarket::Spot, SPOT_SERVER_TIME),
                };
                let request = self.build_request(HttpMethod::Get, market, path, Vec::new());
                let inner = self.inner.clone();
                async move {
                    let response = inner.execute(request, false).await?;
                    extract_server_time_ms(&response.data).ok_or_else(|| {
                        DcexError::Decode(format!(
                            "Binance server time response did not include serverTime: {response:?}"
                        ))
                    })
                }
            })
            .await
    }

    fn build_request(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: impl Into<String>,
        params: Vec<(String, String)>,
    ) -> HttpRequest {
        let base_url = match market {
            BinanceMarket::CoinFutures => &self.coin_futures_base_url,
            BinanceMarket::Equity => &self.spot_base_url,
            BinanceMarket::Futures => &self.futures_base_url,
            BinanceMarket::Options => &self.options_base_url,
            BinanceMarket::PortfolioMargin => &self.portfolio_margin_base_url,
            BinanceMarket::Spot => &self.spot_base_url,
        };
        match method {
            HttpMethod::Get | HttpMethod::Delete => {
                let mut request = HttpRequest::new(method, base_url, path);
                request.query = params;
                request
            }
            HttpMethod::Post | HttpMethod::Put | HttpMethod::Patch => {
                HttpRequest::new(method, base_url, path).form(params)
            }
        }
    }

    pub(super) async fn api_key_request(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let params = ensure_request_rules(method, path, params)?;
        let api_key = self.api_key.as_deref().ok_or_else(|| {
            DcexError::InvalidInput("Binance API key is required for this request.".to_string())
        })?;
        let mut request = self.build_request(method, market, path, params);
        request
            .headers
            .insert("X-MBX-APIKEY".to_string(), api_key.to_string());
        self.inner.execute(request, false).await
    }

    /// Signs `query` and sends `body` as a JSON object the signature does not cover, for the
    /// routes whose docs sign the query string only (the signer's JSON allowlist). `body_pairs`
    /// are the body fields as given, checked with the query against the official fields.
    pub(super) async fn json_body_request(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: &str,
        query: Vec<(String, String)>,
        body_pairs: Vec<(String, String)>,
        body: Value,
    ) -> Result<ValidatedResponse> {
        let mut checked = query.clone();
        checked.extend(body_pairs);
        ensure_request_rules(method, path, checked)?;
        self.sync_server_time(market).await?;
        let mut request = self
            .build_request(method, market, path, Vec::new())
            .json(body);
        request.query = query;
        self.inner.execute(request, true).await
    }

    pub(super) async fn timed_api_key_request(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let mut params = ensure_request_rules(method, path, params)?;
        self.sync_server_time(market).await?;
        if !params.iter().any(|(key, _)| key == "timestamp") {
            params.push(("timestamp".to_string(), self.clock.now_ms()?.to_string()));
        }
        if !params.iter().any(|(key, _)| key == "recvWindow") {
            params.push(("recvWindow".to_string(), "5000".to_string()));
        }
        let result = self.api_key_request(method, market, path, params).await;
        if matches!(&result, Err(DcexError::HttpStatus { message, .. })
            if message.contains(&format!("[{TIMESTAMP_REFUSED}]")))
        {
            self.clock.refused();
        }
        result
    }

    pub fn request_raw_blocking(
        &self,
        method: HttpMethod,
        market: BinanceMarket,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let client = self.clone();
        let path = path.into();
        block_on(async move {
            client
                .request_raw(method, market, path, params, signed)
                .await
        })
    }

    pub fn request_raw_auto_blocking(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let client = self.clone();
        let path = path.into();
        block_on(async move { client.request_raw_auto(method, path, params, signed).await })
    }

    pub(super) fn loaded_symbol_for(
        &self,
        symbol: &str,
        market: BinanceMarket,
    ) -> Result<Option<String>> {
        crate::product_table::current(&self.product_table)
            .map(|table| {
                table
                    .resolve_symbol_in(market.table_exchange(), symbol, |row| market.accepts(row))
                    .map(|row| row.exchange_symbol.clone())
            })
            .transpose()
    }

    pub(super) fn normalize_loaded_symbols(
        &self,
        params: Vec<(String, String)>,
        market: BinanceMarket,
    ) -> Result<Vec<(String, String)>> {
        params
            .into_iter()
            .map(|(key, value)| {
                let value = if key == "symbol" {
                    self.loaded_symbol_for(&value, market)?.unwrap_or(value)
                } else {
                    value
                };
                Ok((key, value))
            })
            .collect()
    }

    pub(super) fn exchange_symbol_for(
        &self,
        symbol: &str,
        market: BinanceMarket,
    ) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            return Ok(table
                .resolve_symbol_in(market.table_exchange(), symbol, |row| market.accepts(row))?
                .exchange_symbol
                .clone());
        }
        exchange_symbol_fallback(symbol)
    }

    pub(super) fn exchange_symbol(&self, product_symbol: &str) -> Result<String> {
        self.exchange_symbol_for(
            product_symbol,
            self.market_for_product_symbol(product_symbol)?,
        )
    }

    pub(super) fn market_for_product_symbol(&self, product_symbol: &str) -> Result<BinanceMarket> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            // Without an explicit market, a symbol must be unique across every Binance market.
            let row = table
                .resolve_symbol_across(&["binance", "binance_coinm"], product_symbol, |_| true)
                .map_err(|error| match error {
                    DcexError::InvalidInput(message) => DcexError::InvalidInput(format!(
                        "{message}; pass the unified product symbol (e.g. BTC-USDT-SWAP or BTC-USDT-SPOT) to select the market"
                    )),
                    error => error,
                })?;
            if row.exchange == "binance_coinm" {
                return Ok(BinanceMarket::CoinFutures);
            }
            return Ok(match row.product_type.as_str() {
                "equity" | "stock" => BinanceMarket::Equity,
                "option" | "options" => BinanceMarket::Options,
                "spot" => BinanceMarket::Spot,
                _ => BinanceMarket::Futures,
            });
        }
        Ok(market_for_product_symbol_fallback(product_symbol))
    }

    /// Market for the generic order and kline helpers, which cover Spot, USD-M, Options and
    /// Equity; COIN-M products must use the dedicated coin-futures methods.
    pub(super) fn generic_market(&self, product_symbol: &str) -> Result<BinanceMarket> {
        match self.market_for_product_symbol(product_symbol)? {
            BinanceMarket::CoinFutures => Err(DcexError::InvalidInput(format!(
                "Binance COIN-M product {product_symbol:?} requires the coin-futures methods (get_coin_futures_order, cancel_coin_futures_order, get_coin_futures_open_orders, cancel_all_coin_futures_orders)"
            ))),
            market => Ok(market),
        }
    }
}

/// The checks every REST request passes before any network call (the time sync included):
/// documented fields only, then the shared time, paging and `recvWindow` rules.
fn ensure_request_rules(
    method: HttpMethod,
    path: &str,
    params: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    ensure_official_fields(method, path, &params)?;
    let params = super::params::PublicParams(params);
    super::params::validate_common(&params)?;
    Ok(params.0)
}

/// Rejects a field the official SDK inventory does not document for this endpoint, before
/// any network call. `timestamp`, `recvWindow` and `signature` are request plumbing.
fn ensure_official_fields(
    method: HttpMethod,
    path: &str,
    params: &[(String, String)],
) -> Result<()> {
    let method = match method {
        HttpMethod::Get => "GET",
        HttpMethod::Post => "POST",
        HttpMethod::Put => "PUT",
        HttpMethod::Delete => "DELETE",
        HttpMethod::Patch => "PATCH",
    };
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    let Some(fields) = super::official_fields::official_fields(method, path) else {
        return Ok(());
    };
    // Indexed list fields (`orderArgs[0].symbol`) belong to their list field.
    let comparable = |key: &str| {
        key.split('[')
            .next()
            .unwrap_or(key)
            .replace('_', "")
            .to_ascii_lowercase()
    };
    match params.iter().find(|(key, _)| {
        !matches!(key.as_str(), "timestamp" | "recvWindow" | "signature")
            && !fields.contains(&comparable(key).as_str())
    }) {
        Some((key, _)) => Err(DcexError::InvalidInput(format!(
            "unsupported Binance parameter for {method} {path}: {key}"
        ))),
        None => Ok(()),
    }
}
