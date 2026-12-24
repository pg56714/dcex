use std::time::Duration;

use crate::exchange::ValidatedResponse;
use crate::http::{AsyncHttpClient, HttpMethod, HttpRequest, HttpResponse, RequestBody, block_on};
use crate::product_table::SharedProductTable;
use crate::{DcexError, Result};

use super::endpoints::{FUTURES_BASE_URL, SPOT_BASE_URL};
use super::params::{KrakenParams, exchange_symbol_fallback, is_canonical_product_symbol};
use super::signing::{
    encode_params, futures_signature, http_method_name, spot_signature, validate_response,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KrakenAuth {
    Futures,
    Spot,
}

#[derive(Clone)]
pub struct KrakenClient {
    transport: AsyncHttpClient,
    spot_base_url: String,
    futures_base_url: String,
    spot_api_key: Option<String>,
    spot_api_secret: Option<String>,
    futures_api_key: Option<String>,
    futures_api_secret: Option<String>,
    product_table: Option<SharedProductTable>,
}

impl KrakenClient {
    pub(crate) const INPUT_EXCHANGE: &'static str = "kraken";

    /// Header-nonce authentication documented by the Funding and Affiliate guides.
    /// The signed path includes the encoded query; the nonce is not in the body.
    pub(super) async fn request_header_nonce(
        &self,
        method: HttpMethod,
        path: String,
        query: Vec<(String, String)>,
        body: Option<serde_json::Value>,
        otp: Option<&str>,
        headers: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let (api_key, api_secret) = self.spot_credentials()?;
        let nonce = super::signing::next_nonce()?.to_string();
        let encoded = encode_params(&query);
        let path = if encoded.is_empty() {
            path
        } else {
            format!("{path}?{encoded}")
        };
        let body = body
            .map(|value| serde_json::to_string(&value))
            .transpose()
            .map_err(|e| DcexError::InvalidInput(e.to_string()))?;
        let signature = spot_signature(&path, &nonce, body.as_deref().unwrap_or(""), api_secret)?;
        let mut request = HttpRequest::new(method, &self.spot_base_url, path)
            .header("API-Key", api_key)
            .header("API-Sign", signature)
            .header("API-Nonce", nonce);
        if let Some(otp) = otp {
            request = request.header("API-OTP", otp);
        }
        request.headers.extend(headers);
        if let Some(body) = body {
            request = request.header("Content-Type", "application/json");
            request.body = RequestBody::Raw(body.into_bytes());
        }
        let response = self.transport.execute(request).await?;
        let data = validate_response(&response)?;
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }
    pub fn new(
        spot_api_key: Option<String>,
        spot_api_secret: Option<String>,
        futures_api_key: Option<String>,
        futures_api_secret: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        Self::with_base_urls(
            spot_api_key,
            spot_api_secret,
            futures_api_key,
            futures_api_secret,
            timeout,
            SPOT_BASE_URL.to_string(),
            FUTURES_BASE_URL.to_string(),
        )
    }

    pub fn public(timeout: Duration) -> Result<Self> {
        Self::new(None, None, None, None, timeout)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_base_urls(
        spot_api_key: Option<String>,
        spot_api_secret: Option<String>,
        futures_api_key: Option<String>,
        futures_api_secret: Option<String>,
        timeout: Duration,
        spot_base_url: String,
        futures_base_url: String,
    ) -> Result<Self> {
        Ok(Self {
            transport: AsyncHttpClient::new(timeout)?,
            spot_base_url,
            futures_base_url,
            spot_api_key,
            spot_api_secret,
            futures_api_key,
            futures_api_secret,
            product_table: None,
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
        auth: KrakenAuth,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        json_body: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<ValidatedResponse> {
        let response = self
            .request_raw(method, auth, path, params, json_body, signed)
            .await?;
        let data = validate_response(&response)?;
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    /// Signed request that also carries documented non-auth headers, such as `x-account-id`.
    pub(super) async fn request_with_headers(
        &self,
        method: HttpMethod,
        auth: KrakenAuth,
        path: String,
        params: Vec<(String, String)>,
        json_body: Option<Vec<u8>>,
        headers: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let nonce = super::signing::next_nonce()?.to_string();
        let mut request =
            self.build_request(method, auth, path, params, json_body, true, &nonce)?;
        request.headers.extend(headers);
        let response = self.transport.execute(request).await?;
        let data = validate_response(&response)?;
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }

    pub async fn request_raw(
        &self,
        method: HttpMethod,
        auth: KrakenAuth,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        json_body: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let nonce = super::signing::next_nonce()?.to_string();
        let request = self.build_request(method, auth, path, params, json_body, signed, &nonce)?;
        self.transport.execute(request).await
    }

    pub fn request_raw_blocking(
        &self,
        method: HttpMethod,
        auth: KrakenAuth,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        json_body: Option<Vec<u8>>,
        signed: bool,
    ) -> Result<HttpResponse> {
        let client = self.clone();
        let path = path.into();
        block_on(async move {
            client
                .request_raw(method, auth, path, params, json_body, signed)
                .await
        })
    }

    pub(super) async fn private_get(
        &self,
        auth: KrakenAuth,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.request(HttpMethod::Get, auth, path, params, None, true)
            .await
    }

    pub(super) async fn private_post(
        &self,
        auth: KrakenAuth,
        path: &str,
        params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        self.request(HttpMethod::Post, auth, path, params, None, true)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn build_request(
        &self,
        method: HttpMethod,
        auth: KrakenAuth,
        path: impl Into<String>,
        params: Vec<(String, String)>,
        json_body: Option<Vec<u8>>,
        signed: bool,
        nonce: &str,
    ) -> Result<HttpRequest> {
        if !matches!(
            method,
            HttpMethod::Get | HttpMethod::Post | HttpMethod::Put | HttpMethod::Delete
        ) {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Kraken HTTP method: {}",
                http_method_name(method)
            )));
        }

        let path = path.into();
        let encoded_query = encode_params(&params);
        let base_url = match auth {
            KrakenAuth::Futures => &self.futures_base_url,
            KrakenAuth::Spot => &self.spot_base_url,
        };
        let mut request = HttpRequest::new(method, base_url, &path).header(
            "Accept",
            if path == "/api/history/v3/accountlogcsv" {
                "text/csv"
            } else {
                "application/json"
            },
        );

        if !signed {
            if !encoded_query.is_empty() {
                request.path = format!("{path}?{encoded_query}");
            }
            if matches!(method, HttpMethod::Post | HttpMethod::Put)
                && let Some(json_body) = json_body
            {
                request
                    .headers
                    .insert("Content-Type".to_string(), "application/json".to_string());
                request.body = RequestBody::Raw(json_body);
            }
            return Ok(request);
        }

        request.headers.insert(
            "Content-Type".to_string(),
            "application/x-www-form-urlencoded".to_string(),
        );
        match auth {
            KrakenAuth::Spot => {
                if method != HttpMethod::Post {
                    return Err(DcexError::InvalidInput(
                        "Signed Kraken spot requests must use POST.".to_string(),
                    ));
                }
                let (api_key, api_secret) = self.spot_credentials()?;
                // account_id selects a wallet as a query parameter; like the official SDK, the
                // signed path is the request URI including that query.
                let (query, params): (Vec<_>, Vec<_>) =
                    params.into_iter().partition(|(key, _)| key == "account_id");
                if query.iter().any(|(_, value)| value.trim().is_empty()) {
                    return Err(DcexError::InvalidInput(
                        "Kraken account_id must not be empty".into(),
                    ));
                }
                let path = if query.is_empty() {
                    path
                } else {
                    format!("{path}?{}", encode_params(&query))
                };
                request.path.clone_from(&path);
                if let Some(json_body) = json_body {
                    if !params.is_empty() {
                        return Err(DcexError::InvalidInput(
                            "Kraken JSON requests cannot also contain form parameters".into(),
                        ));
                    }
                    let mut payload: serde_json::Value = serde_json::from_slice(&json_body)
                        .map_err(|error| DcexError::InvalidInput(error.to_string()))?;
                    let object = payload.as_object_mut().ok_or_else(|| {
                        DcexError::InvalidInput("Kraken JSON body must be an object".into())
                    })?;
                    let number = nonce
                        .parse::<u64>()
                        .map_err(|error| DcexError::InvalidInput(error.to_string()))?;
                    // The Pay API documents its JSON nonce as a string; the other JSON routes
                    // document an integer.
                    let nonce_value = if path.starts_with("/0/private/Pay/") {
                        serde_json::Value::from(nonce)
                    } else {
                        number.into()
                    };
                    object.insert("nonce".into(), nonce_value);
                    let encoded = serde_json::to_string(&payload)
                        .map_err(|error| DcexError::Decode(error.to_string()))?;
                    request.headers.insert("API-Key".into(), api_key.into());
                    request.headers.insert(
                        "API-Sign".into(),
                        spot_signature(&path, nonce, &encoded, api_secret)?,
                    );
                    request
                        .headers
                        .insert("Content-Type".into(), "application/json".into());
                    request.body = RequestBody::Raw(encoded.into_bytes());
                    return Ok(request);
                }
                let mut payload = vec![("nonce".to_string(), nonce.to_string())];
                payload.extend(params);
                let encoded_payload = encode_params(&payload);
                let signature = spot_signature(&path, nonce, &encoded_payload, api_secret)?;
                request
                    .headers
                    .insert("API-Key".to_string(), api_key.to_string());
                request.headers.insert("API-Sign".to_string(), signature);
                request.body = RequestBody::Raw(encoded_payload.into_bytes());
            }
            KrakenAuth::Futures => {
                let (api_key, api_secret) = self.futures_credentials()?;
                let signature = futures_signature(&path, &encoded_query, nonce, api_secret)?;
                request
                    .headers
                    .insert("APIKey".to_string(), api_key.to_string());
                request.headers.insert("Authent".to_string(), signature);
                request
                    .headers
                    .insert("Nonce".to_string(), nonce.to_string());
                if matches!(
                    method,
                    HttpMethod::Get | HttpMethod::Delete | HttpMethod::Put
                ) {
                    if !encoded_query.is_empty() {
                        request.path = format!("{path}?{encoded_query}");
                    }
                } else if !encoded_query.is_empty() {
                    request.body = RequestBody::Raw(encoded_query.into_bytes());
                }
            }
        }
        Ok(request)
    }

    pub(super) fn spot_credentials(&self) -> Result<(&str, &str)> {
        match (&self.spot_api_key, &self.spot_api_secret) {
            (Some(api_key), Some(api_secret)) => Ok((api_key, api_secret)),
            _ => Err(DcexError::InvalidInput(
                "Signed Kraken spot requests require spot_api_key and spot_api_secret.".to_string(),
            )),
        }
    }

    pub(super) fn futures_credentials(&self) -> Result<(&str, &str)> {
        match (&self.futures_api_key, &self.futures_api_secret) {
            (Some(api_key), Some(api_secret)) => Ok((api_key, api_secret)),
            _ => Err(DcexError::InvalidInput(
                "Signed Kraken futures requests require futures_api_key and futures_api_secret."
                    .to_string(),
            )),
        }
    }

    pub(super) fn exchange_symbol(
        &self,
        product_symbol: &str,
        futures_prefix: &str,
    ) -> Result<String> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            let row = table.resolve_symbol_in("kraken", product_symbol, |row| {
                if futures_prefix.is_empty() {
                    row.product_type == "spot"
                } else {
                    matches!(row.product_type.as_str(), "swap" | "futures")
                }
            })?;
            // An official alternate pair name is already a valid wire symbol.
            if row.exchange_symbol_alias == product_symbol {
                return Ok(product_symbol.to_string());
            }
            return Ok(row.exchange_symbol.clone());
        }
        exchange_symbol_fallback(product_symbol, futures_prefix)
    }

    pub(super) fn spot_asset_class(&self, product_symbol: &str) -> Result<Option<String>> {
        if let Some(table) = crate::product_table::current(&self.product_table) {
            let row = table.resolve_symbol("kraken", product_symbol, Some("spot"), None)?;
            return Ok((row.exchange_type == "tokenized_asset").then(|| row.exchange_type.clone()));
        }
        if is_canonical_product_symbol(product_symbol)
            && product_symbol
                .split('-')
                .next()
                .is_some_and(|base| base.ends_with('x'))
        {
            return Ok(Some("tokenized_asset".to_string()));
        }
        Ok(None)
    }

    pub(super) fn push_product_symbol(
        &self,
        query: &mut Vec<(String, String)>,
        params: &KrakenParams,
        key: &str,
        futures_prefix: &str,
    ) -> Result<()> {
        if let Some(product_symbol) = params.get("product_symbol") {
            query.push((
                key.to_string(),
                self.exchange_symbol(product_symbol, futures_prefix)?,
            ));
        }
        Ok(())
    }

    pub(super) fn push_required_product_symbol(
        &self,
        query: &mut Vec<(String, String)>,
        params: &KrakenParams,
        key: &str,
        futures_prefix: &str,
    ) -> Result<()> {
        query.push((
            key.to_string(),
            self.exchange_symbol(params.required("product_symbol")?, futures_prefix)?,
        ));
        Ok(())
    }
}
