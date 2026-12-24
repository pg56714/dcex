//! Arcus perpetuals and Spot RFQ HTTP clients.

pub use spot::ArcusSpotClient;

use std::time::Duration;

use ed25519_dalek::SigningKey;

use super::endpoints::{MAINNET_URL, TESTNET_URL};
use crate::exchange::ValidatedResponse;
use crate::http::{AsyncHttpClient, HttpRequest};
use crate::{DcexError, Result};

#[derive(Clone)]
pub struct ArcusClient {
    pub(super) product_table: Option<crate::product_table::SharedProductTable>,
    pub(super) transport: AsyncHttpClient,
    pub(super) base_url: String,
    pub(super) address: Option<String>,
    pub(super) account_index: u8,
    pub(super) signing_key: Option<SigningKey>,
    pub(super) api_key: Option<String>,
    /// Market metadata (id, tick/step sizes, order limits) shared by clones.
    pub(super) markets: MarketCache,
    /// The WebSocket `session_id` that signatures bind; set only while signing a frame
    /// for a session-mode connection, never for REST.
    pub(super) ws_session: Option<String>,
}

pub(super) type MarketCache = std::sync::Arc<
    std::sync::Mutex<Option<(std::time::Instant, std::sync::Arc<Vec<serde_json::Value>>)>>,
>;

impl ArcusClient {
    pub(crate) const INPUT_EXCHANGE: &'static str = "arcus";

    pub fn new(
        api_key: Option<String>,
        api_secret: Option<String>,
        address: Option<String>,
        account_index: u8,
        testnet: bool,
        timeout: Duration,
    ) -> Result<Self> {
        if account_index > 9 {
            return Err(DcexError::InvalidInput(
                "Arcus account_index must be 0–9".into(),
            ));
        }
        let signing_key = api_secret
            .as_deref()
            .map(|secret| {
                let bytes = hex::decode(secret.trim_start_matches("0x"))
                    .map_err(|_| DcexError::InvalidInput("invalid Arcus API secret hex".into()))?;
                let bytes: [u8; 32] = bytes.try_into().map_err(|_| {
                    DcexError::InvalidInput("Arcus API secret must be 32 bytes".into())
                })?;
                Ok(SigningKey::from_bytes(&bytes))
            })
            .transpose()?;
        let derived_key = signing_key
            .as_ref()
            .map(|key| hex::encode(key.verifying_key().to_bytes()));
        if let (Some(configured), Some(derived)) = (&api_key, &derived_key)
            && !configured.eq_ignore_ascii_case(derived)
        {
            return Err(DcexError::InvalidInput(
                "Arcus API key does not match signing key".into(),
            ));
        }
        let api_key = derived_key.or(api_key);
        let address = address
            .map(|address| {
                let address = address.to_ascii_lowercase();
                if address.len() == 42
                    && address.starts_with("0x")
                    && address[2..].bytes().all(|byte| byte.is_ascii_hexdigit())
                {
                    Ok(address)
                } else {
                    Err(DcexError::InvalidInput(
                        "invalid Arcus wallet address".into(),
                    ))
                }
            })
            .transpose()?;
        Ok(Self {
            product_table: None,
            transport: AsyncHttpClient::new(timeout)?,
            base_url: if testnet { TESTNET_URL } else { MAINNET_URL }.into(),
            address,
            account_index,
            signing_key,
            api_key,
            markets: MarketCache::default(),
            ws_session: None,
        })
    }

    pub fn public(timeout: Duration) -> Result<Self> {
        Self::new(None, None, None, 0, false, timeout)
    }

    pub fn with_product_table(
        mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) -> Self {
        self.set_product_table(table);
        self
    }

    pub fn set_product_table(
        &mut self,
        table: impl Into<crate::product_table::SharedProductTable>,
    ) {
        self.product_table = Some(table.into());
    }

    pub(super) fn exchange_symbol(&self, symbol: &str) -> Result<String> {
        // Arcus takes a numeric market ID wherever it takes a display name.
        let market_id = !symbol.is_empty() && symbol.bytes().all(|byte| byte.is_ascii_digit());
        if let Some(table) =
            crate::product_table::current(&self.product_table).filter(|_| !market_id)
        {
            return Ok(table
                .resolve_symbol("arcus", symbol, Some("swap"), None)?
                .exchange_symbol
                .clone());
        }
        Ok(symbol.to_string())
    }

    pub fn with_base_url(mut self, base_url: String) -> Result<Self> {
        let url = url::Url::parse(&base_url)
            .map_err(|_| DcexError::InvalidInput("invalid Arcus base URL".into()))?;
        if !matches!(url.scheme(), "https" | "http") {
            return Err(DcexError::InvalidInput(
                "Arcus base URL must use HTTP(S)".into(),
            ));
        }
        self.base_url = base_url;
        Ok(self)
    }

    pub(super) async fn execute(&self, request: HttpRequest) -> Result<ValidatedResponse> {
        let response = self.transport.execute(request).await?;
        response.ensure_success("Arcus")?;
        let data = response.json()?;
        Ok(ValidatedResponse {
            status: response.status,
            headers: response.headers,
            data,
        })
    }
}

pub(super) mod spot {
    //! Arcus spot RFQ router. Trade signing uses an EVM wallet, not the perps API key.

    use std::collections::BTreeMap;
    use std::time::Duration;

    use serde_json::Value;

    use crate::exchange::ValidatedResponse;
    use crate::http::{AsyncHttpClient, HttpMethod, HttpRequest};
    use crate::{DcexError, Result};

    const MAINNET_URL: &str = "https://router.spot.arcus.xyz";
    const TESTNET_URL: &str = "https://router.spot.testnet.arcus.xyz";
    /// The options router; Arcus runs it on mainnet only.
    const OPTIONS_URL: &str = "https://router.options.arcus.xyz";
    /// Liquidity venues the router quotes, submits and reports.
    const VENUES: &[&str] = &["zerox", "bebop", "arcus", "rialto", "lifi"];

    #[derive(Clone)]
    pub struct ArcusSpotClient {
        pub(in crate::exchanges::arcus) transport: AsyncHttpClient,
        base_url: String,
        options_url: Option<String>,
        pub(in crate::exchanges::arcus) chain_id: u64,
        api_key: Option<String>,
        pub(in crate::exchanges::arcus) rpc_url: String,
        /// Set once the RPC endpoint has reported the selected chain ID.
        pub(in crate::exchanges::arcus) rpc_chain_verified:
            std::sync::Arc<std::sync::atomic::AtomicBool>,
        pub(in crate::exchanges::arcus) wallet_address: Option<String>,
    }

    impl ArcusSpotClient {
        pub(crate) const INPUT_EXCHANGE: &'static str = "arcus";

        pub fn new(api_key: Option<String>, testnet: bool, timeout: Duration) -> Result<Self> {
            Ok(Self {
                transport: AsyncHttpClient::new(timeout)?,
                base_url: if testnet { TESTNET_URL } else { MAINNET_URL }.into(),
                options_url: (!testnet).then(|| OPTIONS_URL.into()),
                chain_id: if testnet { 46630 } else { 4663 },
                api_key,
                rpc_url: if testnet {
                    "https://rpc.testnet.chain.robinhood.com"
                } else {
                    "https://rpc.mainnet.chain.robinhood.com"
                }
                .into(),
                rpc_chain_verified: Default::default(),
                wallet_address: None,
            })
        }

        pub fn with_rpc_url(mut self, rpc_url: String) -> Result<Self> {
            let url = url::Url::parse(&rpc_url)
                .map_err(|_| DcexError::InvalidInput("invalid Arcus wallet RPC URL".into()))?;
            if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
                return Err(DcexError::InvalidInput(
                    "Arcus wallet RPC URL must use HTTP(S)".into(),
                ));
            }
            self.rpc_url = rpc_url;
            self.rpc_chain_verified = Default::default();
            Ok(self)
        }

        pub fn with_wallet_address(mut self, address: String) -> Result<Self> {
            validate_address(&address)?;
            self.wallet_address = Some(address);
            Ok(self)
        }

        /// Send every router request, options included, to `base_url`.
        pub fn with_base_url(mut self, base_url: String) -> Result<Self> {
            let url = url::Url::parse(&base_url)
                .map_err(|_| DcexError::InvalidInput("invalid Arcus spot router URL".into()))?;
            if !matches!(url.scheme(), "https" | "http") {
                return Err(DcexError::InvalidInput(
                    "Arcus spot router URL must use HTTP(S)".into(),
                ));
            }
            self.base_url = base_url
                .trim_end_matches('/')
                .trim_end_matches("/v1")
                .into();
            self.options_url = Some(self.base_url.clone());
            Ok(self)
        }

        pub fn chain_id(&self) -> u64 {
            self.chain_id
        }

        /// Assemble the `/v1/submit` body from one venue's firm quote (an entry of the quote
        /// response's `all`) and a signature produced by the caller's EVM wallet.
        pub fn build_signed_quote(
            &self,
            quote: Value,
            taker: &str,
            signature: &str,
            permits: Option<Value>,
            route_tag: Option<&str>,
        ) -> Result<Value> {
            self.build_signed_quote_with_fee(quote, taker, signature, permits, route_tag, None)
        }

        pub fn build_signed_quote_with_fee(
            &self,
            quote: Value,
            taker: &str,
            signature: &str,
            permits: Option<Value>,
            route_tag: Option<&str>,
            builder_fee_bps: Option<u16>,
        ) -> Result<Value> {
            validate_address(taker)?;
            validate_signature(signature)?;
            let quote = quote.as_object().ok_or_else(|| {
                DcexError::InvalidInput("Arcus spot firm quote must be a JSON object".into())
            })?;
            let venue = venue(quote.get("venue"))?;
            let typed_data = quote.get("toSign").cloned().ok_or_else(|| {
                DcexError::InvalidInput("Arcus spot firm quote toSign is required".into())
            })?;
            validate_typed_data(venue, &typed_data, self.chain_id)?;

            let mut body = serde_json::Map::new();
            body.insert("venue".into(), Value::String(venue.into()));
            body.insert("chainId".into(), Value::from(self.chain_id));
            body.insert("taker".into(), Value::String(taker.into()));
            body.insert("typedData".into(), typed_data);
            body.insert("signature".into(), Value::String(signature.into()));
            // Venue payloads the router requires echoed back unchanged.
            for (key, value) in [
                (
                    "execution",
                    quote.get("zerox").and_then(|v| v.get("execution")),
                ),
                ("tx", quote.get("tx")),
                ("raw", quote.get("raw")),
            ] {
                if venue_payload(venue).contains(&key) {
                    let value = value.cloned().ok_or_else(|| {
                        DcexError::InvalidInput(format!(
                            "Arcus spot {venue} firm quote has no {key}"
                        ))
                    })?;
                    body.insert(key.into(), value);
                }
            }
            if let Some(permits) = permits {
                if !permits.is_array() {
                    return Err(DcexError::InvalidInput(
                        "Arcus spot permits must be a JSON array".into(),
                    ));
                }
                body.insert("permits".into(), permits);
            }
            if let Some(route_tag) = route_tag {
                if route_tag.trim().is_empty() {
                    return Err(DcexError::InvalidInput(
                        "Arcus spot routeTag must not be empty".into(),
                    ));
                }
                body.insert("routeTag".into(), Value::String(route_tag.into()));
            }
            if let Some(bps) = builder_fee_bps {
                self.validate_builder_fee(bps)?;
                if venue != "arcus" {
                    return Err(DcexError::InvalidInput(
                        "Arcus spot builderFeeBps applies to the arcus venue only".into(),
                    ));
                }
                body.insert("builderFeeBps".into(), Value::from(bps));
            }
            Ok(Value::Object(body))
        }

        pub async fn public_request(
            &self,
            method_name: &str,
            params: Vec<(String, String)>,
        ) -> Result<ValidatedResponse> {
            crate::exchanges::input_contracts::pairs("arcus", method_name, &params)?;
            if matches!(
                method_name,
                "get_native_balance"
                    | "get_token_balance"
                    | "get_allowance"
                    | "get_balances"
                    | "get_transaction_receipt"
                    | "get_block_number"
                    | "get_trade_history"
            ) {
                return self.wallet_request(method_name, params).await;
            }
            self.router_request(method_name, params).await
        }

        pub(in crate::exchanges::arcus) async fn router_request(
            &self,
            method_name: &str,
            params: Vec<(String, String)>,
        ) -> Result<ValidatedResponse> {
            let values: BTreeMap<_, _> = params.into_iter().collect();
            let (path, query) = match method_name {
                "health" => {
                    ensure_allowed(&values, &[])?;
                    ("/health", Vec::new())
                }
                "get_tokens" => {
                    ensure_allowed(&values, &[])?;
                    ("/v1/tokens", Vec::new())
                }
                "get_deployment" => {
                    ensure_allowed(&values, &[])?;
                    ("/v1/deployment", Vec::new())
                }
                "get_options_book" | "get_option_price" | "get_option_quote"
                | "get_option_status" => {
                    let (path, query) = self.options_query(method_name, values)?;
                    let mut request =
                        HttpRequest::new(HttpMethod::Get, self.options_base_url()?, path);
                    request.query = query;
                    return self.execute(request).await;
                }
                "get_price" | "get_quote" => {
                    let firm = method_name == "get_quote";
                    validate_rfq(self, &values, firm, false)?;
                    (
                        if firm { "/v1/quote" } else { "/v1/price" },
                        self.query(values)?,
                    )
                }
                "get_status" => {
                    validate_status(&values)?;
                    ("/v1/status", self.query(values)?)
                }
                _ => {
                    return Err(DcexError::InvalidInput(format!(
                        "unknown Arcus spot public method: {method_name}"
                    )));
                }
            };
            let mut request = HttpRequest::new(HttpMethod::Get, &self.base_url, path);
            request.query = query;
            self.execute(request).await
        }

        fn options_query(
            &self,
            method_name: &str,
            values: BTreeMap<String, String>,
        ) -> Result<(&'static str, Vec<(String, String)>)> {
            match method_name {
                "get_options_book" => {
                    ensure_allowed(&values, &["underlying", "expiry", "strike"])?;
                    validate_underlying(required(&values, "underlying")?)?;
                    if let Some(expiry) = values.get("expiry") {
                        validate_expiry(expiry)?;
                    }
                    if let Some(strike) = values.get("strike")
                        && !crate::common::is_positive_plain_decimal(strike)
                    {
                        return Err(DcexError::InvalidInput(
                            "Arcus option strike must be a positive decimal".into(),
                        ));
                    }
                    Ok(("/v1/options/book", values.into_iter().collect()))
                }
                "get_option_status" => {
                    validate_status(&values)?;
                    Ok(("/v1/status", self.query(values)?))
                }
                _ => {
                    let firm = method_name == "get_option_quote";
                    validate_rfq(self, &values, firm, true)?;
                    Ok((
                        if firm { "/v1/quote" } else { "/v1/price" },
                        self.query(values)?,
                    ))
                }
            }
        }

        fn options_base_url(&self) -> Result<&str> {
            self.options_url.as_deref().ok_or_else(|| {
                DcexError::InvalidInput("Arcus options are available on mainnet only".into())
            })
        }

        /// Submit a wallet-signed quote; the router broadcasts it and pays the gas.
        pub async fn submit_signed_quote(&self, signed_quote: Value) -> Result<ValidatedResponse> {
            self.validate_signed_quote(&signed_quote)?;
            let request =
                HttpRequest::new(HttpMethod::Post, &self.base_url, "/v1/submit").json(signed_quote);
            self.execute(request).await
        }

        /// Submit a wallet-signed option quote on the options router (mainnet only).
        ///
        /// Buying a series that does not exist on-chain yet needs its terms in `instrument`:
        /// underlying, oracle, kind, strike, startTime, expiry and mintCutoff.
        pub async fn submit_signed_option_quote(
            &self,
            signed_quote: Value,
        ) -> Result<ValidatedResponse> {
            self.validate_signed_quote(&signed_quote)?;
            if let Some(instrument) = signed_quote.get("instrument") {
                validate_instrument(instrument)?;
            }
            let request =
                HttpRequest::new(HttpMethod::Post, self.options_base_url()?, "/v1/submit")
                    .json(signed_quote);
            self.execute(request).await
        }

        /// Relay a wallet-signed gasless deposit from the wallet to a perpetual account.
        pub async fn submit_signed_deposit(&self, deposit: Value) -> Result<ValidatedResponse> {
            validate_deposit(&deposit, self.chain_id)?;
            let request =
                HttpRequest::new(HttpMethod::Post, &self.base_url, "/v1/deposit").json(deposit);
            self.execute(request).await
        }

        fn validate_signed_quote(&self, signed_quote: &Value) -> Result<()> {
            let object = signed_quote.as_object().ok_or_else(|| {
                DcexError::InvalidInput("Arcus spot signed quote must be a JSON object".into())
            })?;
            let venue = venue(object.get("venue"))?;
            validate_chain(object.get("chainId"), self.chain_id)?;
            let taker = object.get("taker").and_then(Value::as_str).ok_or_else(|| {
                DcexError::InvalidInput("Arcus spot signed quote taker is required".into())
            })?;
            validate_address(taker)?;
            let signature = object
                .get("signature")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    DcexError::InvalidInput("Arcus spot wallet signature is required".into())
                })?;
            validate_signature(signature)?;
            let typed_data = object.get("typedData").ok_or_else(|| {
                DcexError::InvalidInput("Arcus spot typedData is required".into())
            })?;
            validate_typed_data(venue, typed_data, self.chain_id)?;
            for key in venue_payload(venue) {
                if !object.get(*key).is_some_and(Value::is_object) {
                    return Err(DcexError::InvalidInput(format!(
                        "Arcus spot {venue} signed quote requires the quote's {key} object"
                    )));
                }
            }
            if object
                .get("permits")
                .is_some_and(|permits| !permits.is_array())
            {
                return Err(DcexError::InvalidInput(
                    "Arcus spot permits must be a JSON array".into(),
                ));
            }
            if let Some(token) = object.get("buyToken") {
                validate_address(token.as_str().unwrap_or_default())?;
            }
            if let Some(fee) = object.get("builderFeeBps") {
                let bps = fee
                    .as_u64()
                    .and_then(|value| u16::try_from(value).ok())
                    .ok_or_else(|| {
                        DcexError::InvalidInput("invalid Arcus spot builderFeeBps".into())
                    })?;
                self.validate_builder_fee(bps)?;
            }
            Ok(())
        }

        fn query(&self, mut values: BTreeMap<String, String>) -> Result<Vec<(String, String)>> {
            if let Some(chain_id) = values.get("chainId") {
                if chain_id.parse::<u64>().ok() != Some(self.chain_id) {
                    return Err(DcexError::InvalidInput(
                        "Arcus spot chainId does not match selected network".into(),
                    ));
                }
            } else {
                values.insert("chainId".into(), self.chain_id.to_string());
            }
            Ok(values.into_iter().collect())
        }

        fn validate_builder_fee(&self, bps: u16) -> Result<()> {
            if bps > 10_000 {
                return Err(DcexError::InvalidInput(
                    "Arcus spot builderFeeBps must be at most 10000".into(),
                ));
            }
            if bps > 0 && self.api_key.is_none() {
                return Err(DcexError::InvalidInput(
                    "Arcus spot builderFeeBps requires a router API key".into(),
                ));
            }
            Ok(())
        }

        async fn execute(&self, mut request: HttpRequest) -> Result<ValidatedResponse> {
            if let Some(api_key) = &self.api_key {
                request = request.header("X-Api-Key", api_key);
            }
            let response = self.transport.execute(request).await?;
            response.ensure_success("Arcus")?;
            let data = response.json()?;
            Ok(ValidatedResponse {
                status: response.status,
                headers: response.headers,
                data,
            })
        }
    }

    pub(in crate::exchanges::arcus) fn ensure_allowed(
        values: &BTreeMap<String, String>,
        allowed: &[&str],
    ) -> Result<()> {
        if let Some(key) = values.keys().find(|key| !allowed.contains(&key.as_str())) {
            return Err(DcexError::InvalidInput(format!(
                "unknown Arcus spot parameter: {key}"
            )));
        }
        Ok(())
    }

    pub(in crate::exchanges::arcus) fn required<'a>(
        values: &'a BTreeMap<String, String>,
        key: &str,
    ) -> Result<&'a str> {
        values
            .get(key)
            .map(String::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| DcexError::InvalidInput(format!("Arcus spot {key} is required")))
    }

    fn validate_address(value: &str) -> Result<()> {
        validate_hex(value, 20)
    }

    fn validate_hex(value: &str, bytes: usize) -> Result<()> {
        if value.len() != bytes * 2 + 2
            || !value.starts_with("0x")
            || !value[2..].bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err(DcexError::InvalidInput(format!(
                "Arcus spot expected a {bytes}-byte 0x-prefixed hex value"
            )));
        }
        Ok(())
    }

    /// A 65-byte ECDSA or 64-byte compact signature; smart accounts may return longer ones.
    fn validate_signature(value: &str) -> Result<()> {
        let digits = value.strip_prefix("0x").unwrap_or_default();
        if digits.len() < 128
            || !digits.len().is_multiple_of(2)
            || !digits.bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err(DcexError::InvalidInput(
                "Arcus spot signature must be 0x-prefixed hex of at least 64 bytes".into(),
            ));
        }
        Ok(())
    }

    fn venue(value: Option<&Value>) -> Result<&str> {
        value
            .and_then(Value::as_str)
            .filter(|venue| VENUES.contains(venue))
            .ok_or_else(|| {
                DcexError::InvalidInput(format!(
                    "Arcus spot quote venue must be one of {}",
                    VENUES.join(", ")
                ))
            })
    }

    /// The quote objects a venue's submit body must echo.
    fn venue_payload(venue: &str) -> &'static [&'static str] {
        match venue {
            "zerox" => &["execution"],
            "bebop" | "rialto" => &["tx"],
            "lifi" => &["tx", "raw"],
            _ => &[],
        }
    }

    fn validate_chain(value: Option<&Value>, chain_id: u64) -> Result<()> {
        if value.is_some_and(|value| value.as_u64() != Some(chain_id)) {
            return Err(DcexError::InvalidInput(
                "Arcus spot chainId does not match selected network".into(),
            ));
        }
        Ok(())
    }

    fn validate_status(values: &BTreeMap<String, String>) -> Result<()> {
        ensure_allowed(values, &["venue", "id", "chainId"])?;
        if !VENUES.contains(&required(values, "venue")?) {
            return Err(DcexError::InvalidInput(format!(
                "Arcus spot status venue must be one of {}",
                VENUES.join(", ")
            )));
        }
        validate_hex(required(values, "id")?, 32)
    }

    const RFQ_FIELDS: &[&str] = &[
        "chainId",
        "sellToken",
        "buyToken",
        "sellAmount",
        "allowWrapped",
        "smartWallet",
        "sourceInclude",
        "sourceExclude",
        "builderFeeBps",
    ];
    const OPTION_FIELDS: &[&str] = &[
        "optionUnderlying",
        "optionOracle",
        "optionKind",
        "optionStrike",
        "optionStartTime",
        "optionExpiry",
    ];

    /// Checks a `/v1/price` or (when `firm`) `/v1/quote` query of the spot or options router.
    fn validate_rfq(
        client: &ArcusSpotClient,
        values: &BTreeMap<String, String>,
        firm: bool,
        option: bool,
    ) -> Result<()> {
        let mut allowed = RFQ_FIELDS.to_vec();
        if firm {
            allowed.extend(["taker", "slippageBps"]);
        }
        if option {
            allowed.push("buyAmount");
            allowed.extend(OPTION_FIELDS);
        }
        ensure_allowed(values, &allowed)?;
        let sell = required(values, "sellToken")?;
        let buy = required(values, "buyToken")?;
        validate_address(sell)?;
        validate_address(buy)?;
        if sell.eq_ignore_ascii_case(buy) {
            return Err(DcexError::InvalidInput(
                "Arcus spot sellToken and buyToken must differ".into(),
            ));
        }
        if option {
            if values.contains_key("sellAmount") == values.contains_key("buyAmount") {
                return Err(DcexError::InvalidInput(
                    "Arcus option quotes require exactly one of sellAmount or buyAmount".into(),
                ));
            }
            if let Some(amount) = values.get("buyAmount") {
                validate_positive_atoms("buyAmount", amount)?;
            }
            validate_underlying(required(values, "optionUnderlying")?)?;
            validate_address(required(values, "optionOracle")?)?;
            validate_kind(required(values, "optionKind")?)?;
            validate_strike(required(values, "optionStrike")?)?;
            if required(values, "optionStartTime")?.parse::<u64>().is_err() {
                return Err(DcexError::InvalidInput(
                    "Arcus optionStartTime must be Unix seconds".into(),
                ));
            }
            validate_expiry(required(values, "optionExpiry")?)?;
        }
        if !option || values.contains_key("sellAmount") {
            validate_positive_atoms("sellAmount", required(values, "sellAmount")?)?;
        }
        if let Some(fee) = values.get("builderFeeBps") {
            let bps = fee
                .parse::<u16>()
                .map_err(|_| DcexError::InvalidInput("invalid Arcus spot builderFeeBps".into()))?;
            client.validate_builder_fee(bps)?;
        }
        if firm {
            validate_address(required(values, "taker")?)?;
            if let Some(slippage) = values.get("slippageBps") {
                let bps = slippage.parse::<u16>().map_err(|_| {
                    DcexError::InvalidInput("invalid Arcus spot slippageBps".into())
                })?;
                if bps > 10_000 {
                    return Err(DcexError::InvalidInput(
                        "Arcus spot slippageBps must be at most 10000".into(),
                    ));
                }
            }
        }
        if values
            .get("allowWrapped")
            .is_some_and(|v| v != "true" && v != "false")
        {
            return Err(DcexError::InvalidInput(
                "Arcus spot allowWrapped must be true or false".into(),
            ));
        }
        if let Some(wallet) = values.get("smartWallet") {
            validate_address(wallet)?;
        }
        for key in ["sourceInclude", "sourceExclude"] {
            if values
                .get(key)
                .is_some_and(|list| list.split(',').any(|venue| !VENUES.contains(&venue)))
            {
                return Err(DcexError::InvalidInput(format!(
                    "Arcus spot {key} must be a comma-separated list of {}",
                    VENUES.join(", ")
                )));
            }
        }
        Ok(())
    }

    fn validate_underlying(value: &str) -> Result<()> {
        if value.is_empty() || value.len() > 32 {
            return Err(DcexError::InvalidInput(
                "Arcus option underlying must be 1 to 32 characters".into(),
            ));
        }
        Ok(())
    }

    fn validate_kind(value: &str) -> Result<()> {
        if !matches!(value, "call" | "put") {
            return Err(DcexError::InvalidInput(
                "Arcus option kind must be call or put".into(),
            ));
        }
        Ok(())
    }

    /// A canonical decimal: no leading or trailing zeros and at most 18 decimal places.
    fn validate_strike(value: &str) -> Result<()> {
        let (whole, fraction) = match value.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (value, None),
        };
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        if !digits(whole)
            || (whole.len() > 1 && whole.starts_with('0'))
            || fraction.is_some_and(|f| !digits(f) || f.len() > 18 || f.ends_with('0'))
        {
            return Err(DcexError::InvalidInput(
                "Arcus option strike must be a canonical decimal such as 205 or 192.5".into(),
            ));
        }
        Ok(())
    }

    /// Unix seconds; a millisecond timestamp is rejected.
    fn validate_expiry(value: &str) -> Result<()> {
        if !value
            .parse::<u64>()
            .is_ok_and(|expiry| (1..100_000_000_000).contains(&expiry))
        {
            return Err(DcexError::InvalidInput(
                "Arcus option expiry must be Unix seconds".into(),
            ));
        }
        Ok(())
    }

    fn validate_instrument(instrument: &Value) -> Result<()> {
        let text = |key: &str| {
            instrument[key].as_str().ok_or_else(|| {
                DcexError::InvalidInput(format!("Arcus option instrument requires {key}"))
            })
        };
        validate_underlying(text("underlying")?)?;
        validate_address(text("oracle")?)?;
        validate_kind(text("kind")?)?;
        validate_strike(text("strike")?)?;
        for key in ["startTime", "expiry", "mintCutoff"] {
            if instrument[key].as_u64().is_none() {
                return Err(DcexError::InvalidInput(format!(
                    "Arcus option instrument {key} must be integer Unix seconds"
                )));
            }
        }
        Ok(())
    }

    fn validate_deposit(deposit: &Value, chain_id: u64) -> Result<()> {
        const FIELDS: &[&str] = &[
            "chainId",
            "owner",
            "accountIndex",
            "token",
            "amount",
            "destination",
            "anyoneCanExecuteCancel",
            "permitNonce",
            "deadline",
            "signature",
            "permit",
        ];
        let object = deposit.as_object().ok_or_else(|| {
            DcexError::InvalidInput("Arcus signed deposit must be a JSON object".into())
        })?;
        if let Some(key) = object.keys().find(|key| !FIELDS.contains(&key.as_str())) {
            return Err(DcexError::InvalidInput(format!(
                "unknown Arcus signed deposit field: {key}"
            )));
        }
        let text = |object: &Value, key: &str| {
            object[key].as_str().map(str::to_string).ok_or_else(|| {
                DcexError::InvalidInput(format!("Arcus signed deposit requires the string {key}"))
            })
        };
        let digits = |object: &Value, key: &str| {
            let value = text(object, key)?;
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(DcexError::InvalidInput(format!(
                    "Arcus signed deposit {key} must be a base-10 integer string"
                )));
            }
            Ok(())
        };
        validate_chain(object.get("chainId"), chain_id)?;
        validate_address(&text(deposit, "owner")?)?;
        validate_address(&text(deposit, "token")?)?;
        validate_positive_atoms("amount", &text(deposit, "amount")?)?;
        digits(deposit, "permitNonce")?;
        digits(deposit, "deadline")?;
        validate_signature(&text(deposit, "signature")?)?;
        if !deposit["accountIndex"]
            .as_u64()
            .is_some_and(|index| index <= u64::from(u16::MAX))
        {
            return Err(DcexError::InvalidInput(
                "Arcus signed deposit accountIndex must be an integer from 0 to 65535".into(),
            ));
        }
        let destination = &deposit["destination"];
        if !matches!(
            destination.as_str(),
            Some("bridgeVault" | "paxosDepositProxy")
        ) && !matches!(destination.as_u64(), Some(0 | 1))
        {
            return Err(DcexError::InvalidInput(
                "Arcus signed deposit destination must be bridgeVault (0) or paxosDepositProxy (1)"
                    .into(),
            ));
        }
        if !deposit["anyoneCanExecuteCancel"].is_boolean() {
            return Err(DcexError::InvalidInput(
                "Arcus signed deposit anyoneCanExecuteCancel must be boolean".into(),
            ));
        }
        if let Some(permit) = object.get("permit") {
            digits(permit, "value")?;
            digits(permit, "deadline")?;
            validate_signature(&text(permit, "signature")?)?;
        }
        Ok(())
    }

    fn validate_positive_atoms(name: &str, value: &str) -> Result<()> {
        if value.is_empty()
            || value.starts_with('0')
            || !value.bytes().all(|c| c.is_ascii_digit())
            || value.parse::<u128>().is_err()
        {
            return Err(DcexError::InvalidInput(format!(
                "Arcus spot {name} must be a positive integer in token atoms"
            )));
        }
        Ok(())
    }

    /// Arcus quotes sign a Permit2 witness transfer; other venues choose their own type.
    fn validate_typed_data(venue: &str, typed_data: &Value, chain_id: u64) -> Result<()> {
        if !typed_data.is_object()
            || typed_data["domain"]["chainId"].as_u64() != Some(chain_id)
            || (venue == "arcus"
                && typed_data["primaryType"].as_str() != Some("PermitWitnessTransferFrom"))
        {
            return Err(DcexError::InvalidInput(
                "Arcus spot typedData must match the selected network and PermitWitnessTransferFrom"
                    .into(),
            ));
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn validates_spot_addresses_and_atomic_amounts() {
            assert!(validate_address(&format!("0x{}", "ab".repeat(20))).is_ok());
            assert!(validate_address("BTC-USD").is_err());
            assert!(validate_positive_atoms("sellAmount", "1000000").is_ok());
            assert!(validate_positive_atoms("sellAmount", "0").is_err());
            assert!(validate_positive_atoms("sellAmount", "1.5").is_err());
        }

        #[test]
        fn builds_arcus_submit_body_from_external_wallet_signature() {
            let client = ArcusSpotClient::new(None, false, Duration::from_secs(1)).expect("client");
            let taker = format!("0x{}", "11".repeat(20));
            let signature = format!("0x{}", "22".repeat(65));
            let body = client
                .build_signed_quote(
                    serde_json::json!({
                        "venue": "arcus",
                        "toSign": {
                            "domain": {"chainId": 4663},
                            "primaryType": "PermitWitnessTransferFrom"
                        }
                    }),
                    &taker,
                    &signature,
                    Some(serde_json::json!([{"token": "permit"}])),
                    Some("strategy-a"),
                )
                .expect("signed quote");

            assert_eq!(body["chainId"], 4663);
            assert_eq!(body["taker"], taker);
            assert_eq!(body["signature"], signature);
            assert_eq!(body["permits"][0]["token"], "permit");
            assert_eq!(body["routeTag"], "strategy-a");
        }

        #[test]
        fn builder_fee_requires_separate_router_key() {
            let quote = serde_json::json!({
                "venue": "arcus",
                "toSign": {
                    "domain": {"chainId": 4663},
                    "primaryType": "PermitWitnessTransferFrom"
                }
            });
            let taker = format!("0x{}", "11".repeat(20));
            let signature = format!("0x{}", "22".repeat(65));
            let public = ArcusSpotClient::new(None, false, Duration::from_secs(1)).unwrap();
            assert!(
                public
                    .build_signed_quote_with_fee(
                        quote.clone(),
                        &taker,
                        &signature,
                        None,
                        None,
                        Some(80),
                    )
                    .is_err()
            );
            let partner =
                ArcusSpotClient::new(Some("router-key".into()), false, Duration::from_secs(1))
                    .unwrap();
            let body = partner
                .build_signed_quote_with_fee(quote, &taker, &signature, None, None, Some(80))
                .unwrap();
            assert_eq!(body["builderFeeBps"], 80);
        }
        fn typed_data() -> Value {
            serde_json::json!({"domain": {"chainId": 4663}, "primaryType": "PermitWitnessTransferFrom"})
        }

        #[test]
        fn malformed_firm_quotes_are_not_signed() {
            let client = ArcusSpotClient::new(None, false, Duration::from_secs(1)).unwrap();
            let taker = format!("0x{}", "11".repeat(20));
            let signature = format!("0x{}", "22".repeat(65));
            let quote = serde_json::json!({"venue": "arcus", "toSign": typed_data()});
            for (quote, permits, route_tag, fee, expected) in [
                (
                    serde_json::json!([]),
                    None,
                    None,
                    None,
                    "firm quote must be a JSON object",
                ),
                (
                    serde_json::json!({"venue": "other"}),
                    None,
                    None,
                    None,
                    "quote venue must be one of",
                ),
                (
                    serde_json::json!({"venue": "arcus"}),
                    None,
                    None,
                    None,
                    "firm quote toSign is required",
                ),
                (
                    quote.clone(),
                    Some(serde_json::json!({})),
                    None,
                    None,
                    "permits must be a JSON array",
                ),
                (
                    quote.clone(),
                    None,
                    Some(" "),
                    None,
                    "routeTag must not be empty",
                ),
                (
                    quote.clone(),
                    None,
                    None,
                    Some(10_001),
                    "builderFeeBps must be at most 10000",
                ),
            ] {
                let error = client
                    .build_signed_quote_with_fee(quote, &taker, &signature, permits, route_tag, fee)
                    .expect_err(expected)
                    .to_string();
                assert!(error.contains(expected), "{error}");
            }
        }

        #[test]
        fn other_venues_echo_their_quote_payload() {
            let client = ArcusSpotClient::new(None, false, Duration::from_secs(1)).unwrap();
            let taker = format!("0x{}", "11".repeat(20));
            // An EIP-2098 compact signature is accepted.
            let signature = format!("0x{}", "22".repeat(64));
            let to_sign = serde_json::json!({"domain": {"chainId": 4663}, "primaryType": "Order"});
            for (venue, payload, expected) in [
                (
                    "zerox",
                    serde_json::json!({"zerox": {"execution": {"zid": "0x1"}}}),
                    serde_json::json!({"execution": {"zid": "0x1"}}),
                ),
                (
                    "rialto",
                    serde_json::json!({"tx": {"to": "0x1"}}),
                    serde_json::json!({"tx": {"to": "0x1"}}),
                ),
                (
                    "bebop",
                    serde_json::json!({"tx": {"to": "0x1"}}),
                    serde_json::json!({"tx": {"to": "0x1"}}),
                ),
                (
                    "lifi",
                    serde_json::json!({"tx": {"value": "0"}, "raw": {"id": "r"}}),
                    serde_json::json!({"tx": {"value": "0"}, "raw": {"id": "r"}}),
                ),
            ] {
                let mut quote = payload;
                quote["venue"] = venue.into();
                quote["toSign"] = to_sign.clone();
                let body = client
                    .build_signed_quote(quote.clone(), &taker, &signature, None, None)
                    .expect(venue);
                assert_eq!(body["venue"], venue);
                for (key, value) in expected.as_object().unwrap() {
                    assert_eq!(&body[key], value, "{venue}");
                    let mut incomplete = body.clone();
                    incomplete.as_object_mut().unwrap().remove(key);
                    client
                        .validate_signed_quote(&incomplete)
                        .expect_err("missing payload");
                }
                client.validate_signed_quote(&body).expect(venue);
                for key in ["tx", "zerox"] {
                    quote.as_object_mut().unwrap().remove(key);
                }
                client
                    .build_signed_quote(quote, &taker, &signature, None, None)
                    .expect_err("quote without its payload");
            }
        }

        #[test]
        fn options_need_mainnet_and_a_complete_series() {
            let testnet = ArcusSpotClient::new(None, true, Duration::from_secs(1)).unwrap();
            assert!(testnet.options_base_url().is_err());
            let client = ArcusSpotClient::new(None, false, Duration::from_secs(1)).unwrap();
            assert_eq!(client.options_base_url().unwrap(), OPTIONS_URL);
            let instrument = serde_json::json!({"underlying": "NVDA",
                "oracle": format!("0x{}", "11".repeat(20)), "kind": "call", "strike": "192.5",
                "startTime": 0, "expiry": 1_797_494_400_u64, "mintCutoff": 1_797_400_000_u64});
            validate_instrument(&instrument).unwrap();
            for (key, value) in [
                ("underlying", Value::from("")),
                ("oracle", Value::from("0x1")),
                ("kind", Value::from("straddle")),
                ("strike", Value::from("192.50")),
                ("strike", Value::from("0192")),
                ("expiry", Value::from("1797494400")),
                ("mintCutoff", Value::Null),
            ] {
                let mut wrong = instrument.clone();
                wrong[key] = value;
                assert!(validate_instrument(&wrong).is_err(), "{wrong}");
            }
        }

        #[test]
        fn signed_deposits_are_checked_before_sending() {
            let hex = |byte: &str, size: usize| format!("0x{}", byte.repeat(size));
            let deposit = serde_json::json!({"owner": hex("11", 20), "accountIndex": 0,
                "token": hex("22", 20), "amount": "1000000", "destination": "paxosDepositProxy",
                "anyoneCanExecuteCancel": false, "permitNonce": "7", "deadline": "1797494400",
                "signature": hex("33", 65),
                "permit": {"value": "1000000", "deadline": "1797494400",
                           "signature": hex("44", 65)}});
            validate_deposit(&deposit, 4663).unwrap();
            for (key, value) in [
                ("chainId", Value::from(1)),
                ("owner", Value::from("0x1")),
                ("accountIndex", Value::from(65_536)),
                ("amount", Value::from("0")),
                ("destination", Value::from("vault")),
                ("destination", Value::from(2)),
                ("anyoneCanExecuteCancel", Value::Null),
                ("permitNonce", Value::from(7)),
                ("signature", Value::from("0x33")),
                ("permit", serde_json::json!({"value": "1"})),
                ("memo", Value::from("x")),
            ] {
                let mut wrong = deposit.clone();
                wrong[key] = value;
                assert!(validate_deposit(&wrong, 4663).is_err(), "{wrong}");
            }
        }

        #[test]
        fn signed_quotes_and_router_queries_are_validated_before_sending() {
            let client = ArcusSpotClient::new(None, false, Duration::from_secs(1))
                .unwrap()
                .with_base_url("http://127.0.0.1:9".into())
                .unwrap();
            assert_eq!(client.chain_id(), 4663);
            let taker = format!("0x{}", "11".repeat(20));
            let signature = format!("0x{}", "22".repeat(65));
            let signed = |changes: Value| {
                let mut body = serde_json::json!({"venue": "arcus", "chainId": 4663, "taker": taker,
                    "signature": signature, "typedData": typed_data()});
                for (key, value) in changes.as_object().unwrap() {
                    if value.is_null() {
                        body.as_object_mut().unwrap().remove(key);
                    } else {
                        body[key] = value.clone();
                    }
                }
                body
            };
            for (body, expected) in [
                (
                    serde_json::json!("quote"),
                    "signed quote must be a JSON object",
                ),
                (
                    signed(serde_json::json!({"venue": "other"})),
                    "quote venue must be one of",
                ),
                (
                    signed(serde_json::json!({"chainId": 1})),
                    "chainId does not match",
                ),
                (
                    signed(serde_json::json!({"taker": null})),
                    "signed quote taker is required",
                ),
                (
                    signed(serde_json::json!({"signature": null})),
                    "wallet signature is required",
                ),
                (
                    signed(serde_json::json!({"typedData": null})),
                    "typedData is required",
                ),
                (
                    signed(serde_json::json!({"permits": "p"})),
                    "permits must be a JSON array",
                ),
                (
                    signed(serde_json::json!({"builderFeeBps": -1})),
                    "invalid Arcus spot builderFeeBps",
                ),
                (
                    signed(serde_json::json!({"builderFeeBps": 5})),
                    "requires a router API key",
                ),
            ] {
                let error = {
                    let client = client.clone();
                    crate::http::block_on(async move { client.submit_signed_quote(body).await })
                }
                .expect_err(expected)
                .to_string();
                assert!(error.contains(expected), "{error}");
            }

            let token_a = format!("0x{}", "aa".repeat(20));
            let token_b = format!("0x{}", "bb".repeat(20));
            let quote = |extra: &[(&str, &str)]| {
                let mut params = vec![
                    ("sellToken".to_string(), token_a.clone()),
                    ("buyToken".to_string(), token_b.clone()),
                    ("sellAmount".to_string(), "100".to_string()),
                    ("taker".to_string(), taker.clone()),
                ];
                params.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
                params
            };
            for (method, params, expected) in [
                (
                    "get_quote",
                    quote(&[("builderFeeBps", "70000")]),
                    "invalid Arcus spot builderFeeBps",
                ),
                (
                    "get_quote",
                    quote(&[("slippageBps", "70000")]),
                    "invalid Arcus spot slippageBps",
                ),
                (
                    "get_quote",
                    quote(&[("slippageBps", "10001")]),
                    "slippageBps must be at most 10000",
                ),
                (
                    "get_quote",
                    quote(&[("allowWrapped", "yes")]),
                    "allowWrapped must be true or false",
                ),
                (
                    "get_quote",
                    quote(&[("chainId", "1")]),
                    "chainId does not match selected network",
                ),
                (
                    "get_status",
                    vec![
                        ("venue".into(), "uniswap".into()),
                        ("id".into(), "0x1".into()),
                    ],
                    "status venue must be one of",
                ),
                ("get_routes", vec![], "unknown Arcus spot public method"),
                (
                    "health",
                    vec![("verbose".into(), "1".into())],
                    "unknown Arcus spot parameter: verbose",
                ),
            ] {
                let error = {
                    let client = client.clone();
                    crate::http::block_on(
                        async move { client.public_request(method, params).await },
                    )
                }
                .expect_err(expected)
                .to_string();
                assert!(error.contains(expected), "{method}: {error}");
            }
        }
    }
}
