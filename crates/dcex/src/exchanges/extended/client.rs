use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::exchange::ValidatedResponse;
use crate::http::{AsyncHttpClient, HttpMethod, HttpRequest, HttpResponse, RequestBody, block_on};
use crate::product_table::SharedProductTable;
use crate::{DcexError, Result};

use super::endpoints::{BASE_URL, USER_AGENT};
use super::signing::{ExtendedMarket, ExtendedSigningCredentials, StarknetDomain, parse_felt_hex};

#[derive(Clone)]
pub struct ExtendedClient {
    transport: AsyncHttpClient,
    base_url: String,
    api_key: Option<String>,
    signing: Option<ExtendedSigningCredentials>,
    signing_domain: StarknetDomain,
    user_agent: String,
    product_table: Option<SharedProductTable>,
    /// Signing config of the markets orders were placed on, shared by clones.
    markets: Arc<Mutex<HashMap<String, (Instant, ExtendedMarket)>>>,
}

impl ExtendedClient {
    pub(crate) const INPUT_EXCHANGE: &'static str = "extended";

    pub fn new(api_key: Option<String>, timeout: Duration) -> Result<Self> {
        Self::with_base_url(
            api_key,
            timeout,
            BASE_URL.to_string(),
            USER_AGENT.to_string(),
        )
    }

    pub fn public(timeout: Duration) -> Result<Self> {
        Self::new(None, timeout)
    }

    pub fn with_base_url(
        api_key: Option<String>,
        timeout: Duration,
        base_url: String,
        user_agent: String,
    ) -> Result<Self> {
        let (api_key, base_url, user_agent) =
            validate_client_config(api_key, base_url, user_agent)?;
        let signing_domain = signing_domain_for_base_url(&base_url);
        Ok(Self {
            transport: AsyncHttpClient::new(timeout)?,
            base_url,
            api_key,
            signing: None,
            signing_domain,
            user_agent,
            product_table: None,
            markets: Arc::default(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_base_url_and_stark(
        api_key: Option<String>,
        stark_private_key: Option<String>,
        stark_public_key: Option<String>,
        vault_number: Option<u64>,
        timeout: Duration,
        base_url: String,
        user_agent: String,
    ) -> Result<Self> {
        let (api_key, base_url, user_agent) =
            validate_client_config(api_key, base_url, user_agent)?;
        let signing_domain = signing_domain_for_base_url(&base_url);
        let signing = match (stark_private_key, stark_public_key, vault_number) {
            (Some(stark_private_key), Some(stark_public_key), Some(vault_number)) => {
                let private_key = parse_felt_hex(&stark_private_key, "stark_private_key")?;
                let public_key = parse_felt_hex(&stark_public_key, "stark_public_key")?;
                if private_key == crate::stark_crypto::Felt::ZERO
                    || public_key == crate::stark_crypto::Felt::ZERO
                    || vault_number == 0
                {
                    return Err(DcexError::InvalidInput(
                        "Extended Stark keys and vault_number must be non-zero".to_string(),
                    ));
                }
                Some(ExtendedSigningCredentials::new(
                    stark_private_key,
                    stark_public_key,
                    vault_number,
                ))
            }
            (None, None, None) => None,
            _ => {
                return Err(DcexError::InvalidInput(
                    "Extended order signing requires stark_private_key, stark_public_key, and vault_number together.".to_string(),
                ))
            }
        };
        Ok(Self {
            transport: AsyncHttpClient::new(timeout)?,
            base_url,
            api_key,
            signing,
            signing_domain,
            user_agent,
            product_table: None,
            markets: Arc::default(),
        })
    }

    pub fn with_product_table(mut self, product_table: impl Into<SharedProductTable>) -> Self {
        self.product_table = Some(product_table.into());
        self
    }

    pub fn set_product_table(&mut self, product_table: impl Into<SharedProductTable>) {
        self.product_table = Some(product_table.into());
    }

    pub async fn request(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        body: Option<Vec<u8>>,
        signed: bool,
        extra_headers: BTreeMap<String, String>,
    ) -> Result<ValidatedResponse> {
        let response = self
            .request_raw(method, path, params, body, signed, extra_headers)
            .await?;
        response.ensure_success("Extended")?;
        let data = match response.json() {
            Ok(data) => data,
            Err(DcexError::Decode(_)) => Value::String(response.text()?),
            Err(error) => return Err(error),
        };
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    pub async fn request_raw(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        body: Option<Vec<u8>>,
        signed: bool,
        extra_headers: BTreeMap<String, String>,
    ) -> Result<HttpResponse> {
        let request = self.build_request(method, path, params, body, signed, extra_headers)?;
        self.transport.execute(request).await
    }

    pub fn request_raw_blocking(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        body: Option<Vec<u8>>,
        signed: bool,
        extra_headers: BTreeMap<String, String>,
    ) -> Result<HttpResponse> {
        let client = self.clone();
        let path = path.into();
        block_on(async move {
            client
                .request_raw(method, path, params, body, signed, extra_headers)
                .await
        })
    }

    pub(super) async fn public_get(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.request(HttpMethod::Get, path, params, None, false, BTreeMap::new())
            .await
    }

    pub(super) async fn private_get(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.request(HttpMethod::Get, path, params, None, true, BTreeMap::new())
            .await
    }

    /// A private GET that Extended answers with `text/csv`; the CSV comes back as a JSON
    /// string. JSON stays acceptable so error bodies still decode.
    pub(super) async fn private_get_csv(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let accept = BTreeMap::from([(
            "Accept".to_string(),
            "text/csv, application/json".to_string(),
        )]);
        self.request(HttpMethod::Get, path, params, None, true, accept)
            .await
    }

    pub(super) async fn private_post_value(
        &self,
        path: &str,
        body: Value,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.private_body_request(HttpMethod::Post, path, body, params)
            .await
    }

    pub(super) async fn private_patch_value(
        &self,
        path: &str,
        body: Value,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.private_body_request(HttpMethod::Patch, path, body, params)
            .await
    }

    pub(super) async fn private_put_value(
        &self,
        path: &str,
        body: Value,
    ) -> Result<ValidatedResponse> {
        self.private_body_request(HttpMethod::Put, path, body, Vec::new())
            .await
    }

    pub(super) async fn private_delete(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.request(
            HttpMethod::Delete,
            path,
            params,
            None,
            true,
            BTreeMap::new(),
        )
        .await
    }

    async fn private_body_request(
        &self,
        method: HttpMethod,
        path: &str,
        body: Value,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let body = serde_json::to_vec(&body)
            .map_err(|error| DcexError::InvalidInput(format!("invalid JSON body: {error}")))?;
        self.request(method, path, params, Some(body), true, BTreeMap::new())
            .await
    }

    fn build_request(
        &self,
        method: HttpMethod,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        body: Option<Vec<u8>>,
        signed: bool,
        extra_headers: BTreeMap<String, String>,
    ) -> Result<HttpRequest> {
        if signed && self.api_key.is_none() {
            return Err(DcexError::InvalidInput(
                "Signed Extended requests require api_key; order bodies must already include the exchange-required settlement signature.".to_string(),
            ));
        }
        let mut request = HttpRequest::new(method, &self.base_url, path.into())
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("User-Agent", &self.user_agent);
        request.query = params;
        if let Some(api_key) = self.api_key.as_deref() {
            request
                .headers
                .insert("X-Api-Key".to_string(), api_key.to_string());
        }
        request.headers.extend(extra_headers);
        if let Some(body) = body {
            request.body = RequestBody::Raw(body);
        }
        Ok(request)
    }

    pub(super) fn exchange_symbol(&self, product_symbol: &str) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            return Ok(table
                .resolve_symbol("extended", product_symbol, None, None)?
                .exchange_symbol
                .clone());
        }
        if !product_symbol.contains('-') || product_symbol.ends_with("-USD") {
            return Ok(product_symbol.to_string());
        }
        exchange_symbol_fallback(product_symbol)
    }

    /// The market's signing config if it was fetched within the last few minutes.
    pub(super) fn cached_market(&self, market_name: &str) -> Option<ExtendedMarket> {
        const MAX_AGE: Duration = Duration::from_secs(300);
        let cache = self.markets.lock().ok()?;
        let (fetched, market) = cache.get(market_name)?;
        (fetched.elapsed() < MAX_AGE).then(|| market.clone())
    }

    pub(super) fn cache_market(&self, market_name: &str, market: &ExtendedMarket) {
        if let Ok(mut cache) = self.markets.lock() {
            cache.insert(market_name.to_string(), (Instant::now(), market.clone()));
        }
    }

    pub(super) fn signing_credentials(&self) -> Result<&ExtendedSigningCredentials> {
        self.signing.as_ref().ok_or_else(|| {
            DcexError::InvalidInput(
                "Extended automatic order signing requires stark_private_key, stark_public_key, and vault_number.".to_string(),
            )
        })
    }

    pub(super) const fn signing_domain(&self) -> StarknetDomain {
        self.signing_domain
    }
}

pub(super) fn signing_domain_for_base_url(base_url: &str) -> StarknetDomain {
    if base_url.contains("starknet.sepolia.extended.exchange") {
        StarknetDomain::sepolia()
    } else {
        StarknetDomain::mainnet()
    }
}

pub(super) fn exchange_symbol_fallback(product_symbol: &str) -> Result<String> {
    let parts = product_symbol.split('-').collect::<Vec<_>>();
    if parts.len() < 3 {
        return Ok(product_symbol.to_string());
    }
    if parts.iter().any(|part| part.is_empty()) {
        return Err(DcexError::InvalidInput(
            "extended product symbol must not contain empty components".into(),
        ));
    }
    let symbol = match parts.as_slice() {
        [base, "USD", "SPOT"] => format!("{base}SPOT-USD"),
        _ => return Err(DcexError::InvalidInput(
            "cannot safely resolve extended product symbol; load the product table or pass the official exchange symbol".into(),
        )),
    };
    Ok(symbol)
}

fn validate_client_config(
    api_key: Option<String>,
    base_url: String,
    user_agent: String,
) -> Result<(Option<String>, String, String)> {
    let api_key = api_key
        .map(|value| {
            let value = value.trim().to_string();
            if value.is_empty() {
                return Err(DcexError::InvalidInput(
                    "Extended API key must not be empty".to_string(),
                ));
            }
            Ok(value)
        })
        .transpose()?;
    let base_url = base_url.trim().trim_end_matches('/').to_string();
    if base_url.is_empty() || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
    {
        return Err(DcexError::InvalidInput(
            "Extended REST base URL must use http:// or https://".to_string(),
        ));
    }
    let user_agent = user_agent.trim().to_string();
    if user_agent.is_empty() {
        return Err(DcexError::InvalidInput(
            "Extended User-Agent must not be empty".to_string(),
        ));
    }
    Ok((api_key, base_url, user_agent))
}

#[cfg(test)]
#[test]
fn public_market_symbol_samples() {
    crate::exchanges::symbol_tests::check("extended", |symbol, _mode| {
        exchange_symbol_fallback(symbol)
    });
}

#[cfg(test)]
#[test]
fn product_table_resolves_listing_alias() {
    let table = crate::exchanges::symbol_tests::table("extended", "AAPL-USD-SWAP", "AAPL_24_5-USD");
    let client = ExtendedClient::new(None, Duration::from_secs(1))
        .unwrap()
        .with_product_table(table);
    assert_eq!(
        client.exchange_symbol("AAPL-USD-SWAP").unwrap(),
        "AAPL_24_5-USD"
    );
}
