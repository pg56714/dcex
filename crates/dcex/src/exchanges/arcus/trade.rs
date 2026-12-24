pub(in crate::exchanges::arcus) use std::collections::BTreeMap;

pub(in crate::exchanges::arcus) use ed25519_dalek::Signer;
pub(in crate::exchanges::arcus) use serde_json::{Value, json};

pub(in crate::exchanges::arcus) use super::client::ArcusClient;
pub(in crate::exchanges::arcus) use super::params::{
    compare_decimals, decimal_parts, decimal_product_below, exact_units, required,
};
pub(in crate::exchanges::arcus) use super::signing::{legacy_signing_message, timestamp_ns};
pub(in crate::exchanges::arcus) use crate::http::{HttpMethod, HttpRequest, RequestBody};
pub(in crate::exchanges::arcus) use crate::{DcexError, Result};

/// Fields the signed placeOrder payload is built from; anything else is rejected, not dropped.
/// `tpsl_type` and `stop_price` make the order a trigger (TP/SL) order.
pub(in crate::exchanges::arcus) const PLACE_ORDER_KEYS: &[&str] = &[
    "product_symbol",
    "side",
    "price",
    "quantity",
    "order_type",
    "time_in_force",
    "good_til_time",
    "reduce_only",
    "client_order_id",
    "tpsl_type",
    "stop_price",
    "min_size",
];

/// How a signed order is sent; the TP/SL and sizing rules differ between the two.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::exchanges::arcus) enum OrderLeg {
    /// A standalone placeOrder, modifyOrder or cancelOrder.
    Single,
    /// An element of a batch request.
    Batch,
    /// A `positionTpsl` batch leg: quantity zero, resized to the open position at trigger.
    PositionTpsl,
}
/// Fields of a signed cancelOrder: exactly one of order_id or client_order_id.
pub(in crate::exchanges::arcus) const CANCEL_ORDER_KEYS: &[&str] = &[
    "product_symbol",
    "order_id",
    "client_order_id",
    "valid_until",
];
/// Fields the signed modifyOrder payload is built from.
pub(in crate::exchanges::arcus) const MODIFY_ORDER_KEYS: &[&str] = &[
    "product_symbol",
    "side",
    "price",
    "quantity",
    "time_in_force",
    "good_til_time",
    "reduce_only",
    "client_order_id",
    "order_id",
];

impl ArcusClient {
    /// Builds a signed WebSocket trading frame using the same validation and signing as REST.
    /// May fetch market metadata, but never submits the trading request.
    pub async fn sign_websocket_request(
        &self,
        id: u64,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<Value> {
        let request = self.build_private_request(method_name, params).await?;
        let RequestBody::Json(mut payload) = request.body else {
            return Err(DcexError::Decode(
                "Arcus signed request must have a JSON body".into(),
            ));
        };
        // REST carries address in the URL; the WebSocket payload carries it in the body.
        payload["address"] = json!(
            self.address
                .as_deref()
                .ok_or_else(|| DcexError::InvalidInput("Arcus address is required".into()))?
        );
        Ok(json!({"type":"post","id":id,"request":{
            "type":request.path.trim_start_matches("/v1/"),"payload":payload,
            "apiKey":request.headers["X-API-Key"],"timestamp":request.headers["X-Timestamp"],"signature":request.headers["X-Signature"]
        }}))
    }

    /// `sign_websocket_request` for a session-mode connection (`?session=1`): the signature
    /// also binds the `session_id` from that connection's `connected` greeting.
    ///
    /// The session ID never appears in the frame. It changes on every reconnect, so sign with
    /// the current connection's value.
    pub async fn sign_websocket_session_request(
        &self,
        id: u64,
        method_name: &str,
        params: Vec<(String, String)>,
        session_id: &str,
    ) -> Result<Value> {
        if session_id.len() != 32
            || !session_id
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
            || session_id.bytes().all(|byte| byte == b'0')
        {
            return Err(DcexError::InvalidInput(
                "Arcus session_id must be the 32 lowercase hex characters of the connected greeting"
                    .into(),
            ));
        }
        let mut client = self.clone();
        client.ws_session = Some(session_id.to_string());
        client.sign_websocket_request(id, method_name, params).await
    }

    pub(in crate::exchanges::arcus) async fn build_private_request(
        &self,
        method_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<HttpRequest> {
        let allowed: &[&str] = match method_name {
            "place_order" => PLACE_ORDER_KEYS,
            "modify_order" => MODIFY_ORDER_KEYS,
            "cancel_order" => CANCEL_ORDER_KEYS,
            _ => &[],
        };
        if !allowed.is_empty()
            && let Some((key, _)) = params
                .iter()
                .find(|(key, _)| !allowed.contains(&key.as_str()))
        {
            return Err(DcexError::InvalidInput(format!(
                "unsupported Arcus {method_name} parameter: {key}"
            )));
        }
        if matches!(
            method_name,
            "cancel_all_orders"
                | "set_leverage"
                | "schedule_cancel"
                | "disarm_scheduled_cancel"
                | "adjust_isolated_margin"
                | "settle_loan"
        ) {
            return self.legacy_private_request(method_name, params).await;
        }
        if matches!(
            method_name,
            "batch_place_orders" | "batch_cancel_orders" | "batch_modify_orders"
        ) {
            return self.batch_order_request(method_name, params).await;
        }
        let address = self.address.as_deref().ok_or_else(|| {
            DcexError::InvalidInput("Arcus wallet address is required for trading".into())
        })?;
        let timestamp = timestamp_ns()?;
        let values: BTreeMap<_, _> = params.into_iter().collect();
        let (path, body, signature) = self
            .signed_order_payload(method_name, &values, timestamp, OrderLeg::Single)
            .await?;
        let mut request = HttpRequest::new(HttpMethod::Post, &self.base_url, path)
            .query("address", address)
            .json(body);
        request
            .headers
            .insert("X-API-Key".into(), self.api_key.clone().unwrap_or_default());
        request
            .headers
            .insert("X-Timestamp".into(), timestamp.to_string());
        request.headers.insert("X-Signature".into(), signature);
        Ok(request)
    }

    pub(in crate::exchanges::arcus) async fn signed_order_payload(
        &self,
        method_name: &str,
        values: &BTreeMap<String, String>,
        timestamp: u64,
        leg: OrderLeg,
    ) -> Result<(&'static str, Value, String)> {
        let position_tpsl = leg == OrderLeg::PositionTpsl;
        let address = self.address.as_deref().ok_or_else(|| {
            DcexError::InvalidInput("Arcus wallet address is required for trading".into())
        })?;
        let key = self.signing_key.as_ref().ok_or_else(|| {
            DcexError::InvalidInput("Arcus API signing key is required for trading".into())
        })?;
        let market = required(values, "product_symbol")?;
        let market_info = self.market_info(market).await?;
        let market_id = market_info["marketId"]
            .as_u64()
            .ok_or_else(|| DcexError::Decode("Arcus marketId is missing".into()))?;
        let mut canonical = BTreeMap::new();
        canonical.insert("ad", json!(address.to_ascii_lowercase()));
        canonical.insert("ai", json!(self.account_index));
        canonical.insert("ct", json!(timestamp));
        canonical.insert("m", json!(market_id));
        canonical.insert("v", json!(1));
        if let Some(session_id) = &self.ws_session {
            canonical.insert("sid", json!(session_id));
        }
        let (path, body) = match method_name {
            "place_order" | "modify_order" => {
                let is_modify = method_name == "modify_order";
                let tpsl = values.get("tpsl_type").map(String::as_str);
                if tpsl.is_some_and(|kind| !["STOP_LOSS", "TAKE_PROFIT"].contains(&kind)) {
                    return Err(DcexError::InvalidInput("invalid Arcus tpsl_type".into()));
                }
                if values.contains_key("stop_price") != tpsl.is_some() {
                    return Err(DcexError::InvalidInput(
                        "Arcus tpsl_type and stop_price must be supplied together".into(),
                    ));
                }
                let side = required(values, "side")?.to_ascii_uppercase();
                let side_number = match side.as_str() {
                    "BUY" => 0,
                    "SELL" => 1,
                    _ => {
                        return Err(DcexError::InvalidInput(
                            "Arcus side must be BUY or SELL".into(),
                        ));
                    }
                };
                let order_type = values
                    .get("order_type")
                    .map(String::as_str)
                    .unwrap_or("LIMIT")
                    .to_ascii_uppercase();
                if !matches!(order_type.as_str(), "LIMIT" | "MARKET") {
                    return Err(DcexError::InvalidInput(
                        "Arcus supports LIMIT or MARKET orders".into(),
                    ));
                }
                let time_in_force = if is_modify {
                    required(values, "time_in_force")?
                } else {
                    values
                        .get("time_in_force")
                        .map(String::as_str)
                        .unwrap_or("GTT")
                }
                .to_ascii_uppercase();
                let tif = match time_in_force.as_str() {
                    "GTT" => 0,
                    "FOK" => 1,
                    "IOC" => 2,
                    "ALO" => 3,
                    _ => {
                        return Err(DcexError::InvalidInput(
                            "unsupported Arcus time in force".into(),
                        ));
                    }
                };
                if !is_modify && order_type == "MARKET" && tif != 2 {
                    return Err(DcexError::InvalidInput(
                        "Arcus MARKET orders require IOC".into(),
                    ));
                }
                let reduce_only = match values.get("reduce_only").map(String::as_str) {
                    None if is_modify => {
                        return Err(DcexError::InvalidInput(
                            "Arcus modify_order requires reduce_only".into(),
                        ));
                    }
                    None | Some("false") => false,
                    Some("true") => true,
                    _ => {
                        return Err(DcexError::InvalidInput(
                            "Arcus reduce_only must be true or false".into(),
                        ));
                    }
                };
                if let Some(kind) = tpsl {
                    // A standalone STOP_LOSS may open a position; every other TPSL reduces one.
                    if !reduce_only && (leg != OrderLeg::Single || kind == "TAKE_PROFIT") {
                        return Err(DcexError::InvalidInput(
                            "Arcus TAKE_PROFIT orders and batch TPSL legs require reduce_only=true"
                                .into(),
                        ));
                    }
                    if order_type == "LIMIT" && tif != 0 {
                        return Err(DcexError::InvalidInput(
                            "Arcus TPSL LIMIT orders must be GTT".into(),
                        ));
                    }
                }
                let price = required(values, "price")?;
                let quantity = required(values, "quantity")?;
                let tick = market_info["tickSize"]
                    .as_str()
                    .ok_or_else(|| DcexError::Decode("Arcus tickSize is missing".into()))?;
                let step = market_info["stepSize"]
                    .as_str()
                    .ok_or_else(|| DcexError::Decode("Arcus stepSize is missing".into()))?;
                let price_ticks = exact_units(price, tick)?;
                let quantity_quantums = if position_tpsl {
                    if compare_decimals(quantity, "0")? != 0 {
                        return Err(DcexError::InvalidInput(
                            "Arcus positionTpsl requires quantity zero".into(),
                        ));
                    }
                    0
                } else {
                    exact_units(quantity, step)?
                };
                if let Some(min_size) = market_info["minOrderSize"].as_str()
                    && !position_tpsl
                    && compare_decimals(quantity, min_size)? < 0
                {
                    return Err(DcexError::InvalidInput(
                        "Arcus quantity is below minOrderSize".into(),
                    ));
                }
                if let Some(max_size) = market_info["maxOrderSize"].as_str()
                    && compare_decimals(quantity, max_size)? > 0
                {
                    return Err(DcexError::InvalidInput(
                        "Arcus quantity exceeds maxOrderSize".into(),
                    ));
                }
                // The minimum notional applies to position-opening orders, a STOP_LOSS with
                // reduce_only false included; reduce-only orders and TPSL legs are exempt.
                if let Some(min_notional) = market_info["minOrderNotional"].as_str()
                    && !reduce_only
                    && decimal_product_below(price, quantity, min_notional)?
                {
                    return Err(DcexError::InvalidInput(
                        "Arcus order is below minOrderNotional".into(),
                    ));
                }
                let good_til_time = if is_modify {
                    Some(required(values, "good_til_time")?)
                } else {
                    values.get("good_til_time").map(String::as_str)
                }
                .map(|value| {
                    value
                        .parse::<u64>()
                        .map_err(|_| DcexError::InvalidInput("invalid good_til_time".into()))
                })
                .transpose()?
                .unwrap_or(timestamp / 1_000 + 40 * 86_400 * 1_000_000);
                if good_til_time < timestamp / 1_000 + 31 * 86_400 * 1_000_000 {
                    return Err(DcexError::InvalidInput(
                        "Arcus good_til_time must be at least one month ahead".into(),
                    ));
                }
                let good_til_ns = good_til_time.checked_mul(1_000).ok_or_else(|| {
                    DcexError::InvalidInput("Arcus good_til_time overflow".into())
                })?;
                canonical.insert("g", json!(good_til_ns));
                canonical.insert(
                    "op",
                    json!(if is_modify {
                        3
                    } else if tpsl.is_some() {
                        4
                    } else {
                        1
                    }),
                );
                canonical.insert("p", json!(price_ticks));
                canonical.insert("q", json!(quantity_quantums));
                canonical.insert("r", json!(u8::from(reduce_only)));
                canonical.insert("s", json!(side_number));
                canonical.insert("t", json!(tif));
                let mut body = if is_modify {
                    json!({
                        "address": address, "accountIndex": self.account_index, "marketId": market_id,
                        "side": side, "quantity": quantity, "price": price,
                        "timeInForce": time_in_force, "goodTilTime": good_til_time.to_string(),
                        "clientTime": timestamp.to_string(), "reduceOnly": reduce_only,
                    })
                } else {
                    json!({
                        "address": address, "accountIndex": self.account_index, "marketId": market_id,
                        "orderSide": side, "orderType": order_type, "quantity": quantity,
                        "price": price, "timeInForce": time_in_force,
                        "goodTilTime": good_til_time.to_string(), "timestamp": timestamp,
                        "reduceOnly": reduce_only,
                    })
                };
                if let Some(kind) = tpsl {
                    let stop = required(values, "stop_price")?;
                    exact_units(stop, tick)?;
                    body["tpslType"] = json!(kind);
                    body["stopPrice"] = json!(stop);
                }
                // placeOrder schema: minSize, the minimum fill size in base-asset units. It is
                // a body field only; the signed ordersign payload does not cover it.
                if let Some(min_size) = values.get("min_size") {
                    if is_modify || !crate::common::is_positive_plain_decimal(min_size) {
                        return Err(DcexError::InvalidInput(
                            "Arcus min_size must be a positive decimal on a placed order".into(),
                        ));
                    }
                    body["minSize"] = json!(min_size);
                }
                if let Some(client_id) = values.get("client_order_id") {
                    validate_client_id(client_id)?;
                    canonical.insert("c", json!(client_id));
                    body["clientId"] = json!(client_id);
                }
                if is_modify {
                    let order_id = values.get("order_id");
                    let client_id = values.get("client_order_id");
                    if order_id.is_some() == client_id.is_some() {
                        return Err(DcexError::InvalidInput(
                            "Arcus modify_order requires exactly one of order_id or client_order_id".into(),
                        ));
                    }
                    if let Some(order_id) = order_id {
                        if order_id.is_empty() {
                            return Err(DcexError::InvalidInput("Arcus order_id is empty".into()));
                        }
                        canonical.insert("id", json!(order_id));
                        body["orderId"] = json!(order_id);
                    }
                    ("/v1/modifyOrder", body)
                } else {
                    ("/v1/placeOrder", body)
                }
            }
            "cancel_order" => {
                // Exactly one identifier: the server id signs as `id`, a client id as `c`.
                let (kind, value) = match (values.get("order_id"), values.get("client_order_id")) {
                    (Some(order_id), None) => {
                        canonical.insert("id", json!(order_id));
                        ("orderId", order_id)
                    }
                    (None, Some(client_id)) => {
                        validate_client_id(client_id)?;
                        canonical.insert("c", json!(client_id));
                        ("clientId", client_id)
                    }
                    _ => {
                        return Err(DcexError::InvalidInput(
                                "Arcus cancel_order requires exactly one of order_id or client_order_id"
                                    .into(),
                            ));
                    }
                };
                canonical.insert("op", json!(2));
                let mut body = json!({
                    "address": address, "accountIndex": self.account_index,
                    "marketId": market_id, "kind": kind, kind: value,
                    "timestamp": timestamp,
                });
                if let Some(valid_until) = values.get("valid_until") {
                    let millis = valid_until.parse::<u64>().map_err(|_| {
                        DcexError::InvalidInput("invalid Arcus valid_until epoch ms".into())
                    })?;
                    body["validUntil"] = json!(millis);
                }
                ("/v1/cancelOrder", body)
            }
            _ => {
                return Err(DcexError::InvalidInput(format!(
                    "unknown Arcus private method: {method_name}"
                )));
            }
        };
        let message =
            serde_json::to_vec(&canonical).map_err(|error| DcexError::Decode(error.to_string()))?;
        let signature = hex::encode(key.sign(&message).to_bytes());
        Ok((path, body, signature))
    }
}

/// A client order id is 1 to 36 characters of `[A-Za-z0-9_-]`.
fn validate_client_id(client_id: &str) -> Result<()> {
    if client_id.is_empty()
        || client_id.len() > 36
        || !client_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(DcexError::InvalidInput(
            "invalid Arcus client_order_id".into(),
        ));
    }
    Ok(())
}
