//! Unified WebSocket order entry for Derivatives: each method's parameters as its official
//! Unified page lists them. Fields marked "Not available for derivatives", deprecated aliases
//! and `token` (the client adds it) are rejected before sending. Where pages disagree, each
//! method follows its own page: `add_order` takes `gtc` or `ioc`, while `batch_add` orders
//! also take `gtd` with `expire_time`.

use serde_json::{Map, Value};

use super::unified::invalid;
use crate::Result;

const ORDER_TYPES: &[&str] = &[
    "limit",
    "market",
    "stop-loss",
    "stop-loss-limit",
    "take-profit",
    "take-profit-limit",
    "trailing-stop",
    "trailing-stop-limit",
];
/// The secondary close order of a one-triggers-other `conditional`.
const CONDITIONAL_TYPES: &[&str] = &[
    "limit",
    "stop-loss",
    "stop-loss-limit",
    "take-profit",
    "take-profit-limit",
    "trailing-stop",
    "trailing-stop-limit",
];
/// Order types that carry a limit price.
const LIMIT_TYPES: &[&str] = &[
    "limit",
    "stop-loss-limit",
    "take-profit-limit",
    "trailing-stop-limit",
];
const ADD_ORDER: &[&str] = &[
    "order_type",
    "side",
    "order_qty",
    "symbol",
    "limit_price",
    "limit_price_type",
    "triggers",
    "time_in_force",
    "post_only",
    "reduce_only",
    "deadline",
    "cl_ord_id",
    "conditional",
    "stp_type",
    "validate",
    "broker",
];
const BATCH_ORDER: &[&str] = &[
    "order_type",
    "side",
    "order_qty",
    "limit_price",
    "limit_price_type",
    "triggers",
    "time_in_force",
    "expire_time",
    "post_only",
    "reduce_only",
    "cl_ord_id",
    "stp_type",
    "broker",
];

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Single,
    Batch,
}

pub(super) fn validate(method: &str, params: &Value) -> Result<()> {
    let object = params
        .as_object()
        .ok_or_else(|| invalid("params must be a JSON object"))?;
    if object
        .get("asset_class")
        .is_some_and(|value| value != "derivatives")
    {
        return Err(invalid("asset_class must be derivatives"));
    }
    let fields: &[&str] = match method {
        "add_order" => ADD_ORDER,
        "amend_order" => &[
            "order_id",
            "cl_ord_id",
            "order_qty",
            "limit_price",
            "limit_price_type",
            "post_only",
            "trigger_price",
            "trigger_price_type",
            "deadline",
            "symbol",
        ],
        "cancel_order" => &["order_id", "cl_ord_id"],
        "cancel_all" => &[],
        "cancel_all_orders_after" => &["timeout"],
        "batch_add" => &["symbol", "orders", "deadline", "validate"],
        "batch_cancel" => &["orders", "cl_ord_id"],
        "set_preference" => &["leverage_mode"],
        _ => {
            return Err(invalid(&format!(
                "unsupported order-entry method: {method}"
            )));
        }
    };
    if let Some(key) = object
        .keys()
        .find(|key| *key != "asset_class" && !fields.contains(&key.as_str()))
    {
        return Err(unsupported(key));
    }
    match method {
        "add_order" => order(object, Order::Single),
        "amend_order" => amend(object),
        "cancel_order" => {
            exactly_one(object, &["order_id", "cl_ord_id"])?;
            identifiers(object, "order_id", true)?;
            identifiers(object, "cl_ord_id", false)?;
            Ok(())
        }
        "cancel_all_orders_after" => {
            if object
                .get("timeout")
                .and_then(Value::as_u64)
                .is_none_or(|timeout| timeout > 86_400)
            {
                return Err(invalid("timeout must be an integer from 0 to 86400"));
            }
            Ok(())
        }
        "batch_add" => batch_add(object),
        "batch_cancel" => {
            let count =
                identifiers(object, "orders", true)? + identifiers(object, "cl_ord_id", false)?;
            if !(2..=50).contains(&count) {
                return Err(invalid("batch_cancel takes 2 to 50 identifiers in total"));
            }
            Ok(())
        }
        "set_preference" => preference(object),
        _ => Ok(()),
    }
}

fn order(object: &Map<String, Value>, kind: Order) -> Result<()> {
    let order_type =
        choice(object, "order_type", ORDER_TYPES)?.ok_or_else(|| required("order_type"))?;
    choice(object, "side", &["buy", "sell"])?.ok_or_else(|| required("side"))?;
    if kind == Order::Single {
        text(object, "symbol")?.ok_or_else(|| required("symbol"))?;
    }
    positive(object, "order_qty")?.ok_or_else(|| required("order_qty"))?;
    let limited = LIMIT_TYPES.contains(&order_type);
    match number(object, "limit_price")? {
        None if limited => {
            return Err(invalid(&format!("{order_type} requires limit_price")));
        }
        Some(_) if !limited => {
            return Err(invalid(&format!("{order_type} does not take limit_price")));
        }
        // A trailing-stop-limit price is an offset from the trigger price; 0 is the trigger.
        Some(price) if order_type != "trailing-stop-limit" && price <= 0.0 => {
            return Err(invalid("limit_price must be positive"));
        }
        _ => {}
    }
    if object.contains_key("limit_price_type") {
        if order_type != "trailing-stop-limit" {
            return Err(invalid(
                "limit_price_type applies only to trailing-stop-limit orders",
            ));
        }
        choice(object, "limit_price_type", &["static"])?;
    }
    let triggered = !matches!(order_type, "limit" | "market");
    match object.get("triggers") {
        None if triggered => {
            return Err(invalid(&format!("{order_type} requires triggers")));
        }
        Some(_) if !triggered => {
            return Err(invalid("triggers apply only to triggered order types"));
        }
        Some(triggers) => self::triggers(triggers)?,
        None => {}
    }
    let time_in_force = if kind == Order::Batch {
        choice(object, "time_in_force", &["gtc", "ioc", "gtd"])?
    } else {
        choice(object, "time_in_force", &["gtc", "ioc"])?
    };
    if kind == Order::Batch {
        match (time_in_force == Some("gtd"), text(object, "expire_time")?) {
            (true, None) => return Err(invalid("time_in_force gtd requires expire_time")),
            (false, Some(_)) => return Err(invalid("expire_time requires time_in_force gtd")),
            _ => {}
        }
    }
    if flag(object, "post_only")? == Some(true) && (!limited || time_in_force == Some("ioc")) {
        return Err(invalid(
            "post_only requires a limit-priced order that is not ioc",
        ));
    }
    flag(object, "reduce_only")?;
    flag(object, "validate")?;
    text(object, "deadline")?;
    if let Some(id) = text(object, "cl_ord_id")?
        && !(long_uuid(id) || (kind == Order::Batch && short_uuid(id)))
    {
        return Err(invalid(if kind == Order::Batch {
            "cl_ord_id must be a UUID, with or without dashes, for derivatives"
        } else {
            "cl_ord_id must be a dashed UUID for derivatives"
        }));
    }
    choice(object, "stp_type", &["cancel_newest"])?;
    if let Some(broker) = text(object, "broker")?
        && broker_iiban(broker).is_none()
    {
        return Err(invalid(
            "broker must be an IIBAN of four groups of four A-Z or 0-9 characters",
        ));
    }
    if let Some(conditional) = object.get("conditional") {
        self::conditional(conditional)?;
    }
    Ok(())
}

fn triggers(value: &Value) -> Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("triggers must be a JSON object"))?;
    allowed(object, &["reference", "price", "price_type"])?;
    choice(object, "reference", &["index", "last"])?;
    choice(object, "price_type", &["static"])?;
    positive(object, "price")?.ok_or_else(|| required("triggers.price"))?;
    Ok(())
}

fn conditional(value: &Value) -> Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("conditional must be a JSON object"))?;
    allowed(
        object,
        &[
            "order_type",
            "limit_price",
            "limit_price_type",
            "trigger_price",
            "trigger_price_type",
        ],
    )?;
    choice(object, "order_type", CONDITIONAL_TYPES)?;
    number(object, "limit_price")?;
    positive(object, "trigger_price")?;
    choice(object, "limit_price_type", &["static"])?;
    choice(object, "trigger_price_type", &["static"])?;
    Ok(())
}

fn amend(object: &Map<String, Value>) -> Result<()> {
    exactly_one(object, &["order_id", "cl_ord_id"])?;
    if let Some(id) = text(object, "order_id")?
        && !long_uuid(id)
    {
        return Err(invalid("derivatives order_id must be a UUID"));
    }
    text(object, "cl_ord_id")?;
    positive(object, "order_qty")?;
    let limit_price = number(object, "limit_price")?;
    positive(object, "trigger_price")?;
    choice(object, "limit_price_type", &["static"])?;
    choice(object, "trigger_price_type", &["static"])?;
    if flag(object, "post_only")?.is_some() && limit_price.is_none() {
        return Err(invalid("post_only applies only to a limit_price amend"));
    }
    text(object, "deadline")?;
    text(object, "symbol")?;
    if !["order_qty", "limit_price", "trigger_price"]
        .iter()
        .any(|key| object.contains_key(*key))
    {
        return Err(invalid(
            "amend_order requires a new order_qty, limit_price or trigger_price",
        ));
    }
    Ok(())
}

fn batch_add(object: &Map<String, Value>) -> Result<()> {
    text(object, "symbol")?.ok_or_else(|| required("symbol"))?;
    text(object, "deadline")?;
    flag(object, "validate")?;
    let orders = object
        .get("orders")
        .and_then(Value::as_array)
        .filter(|orders| (2..=15).contains(&orders.len()))
        .ok_or_else(|| invalid("batch_add takes 2 to 15 orders"))?;
    let mut batch_broker = None;
    for order in orders {
        let order = order
            .as_object()
            .ok_or_else(|| invalid("each batch order must be a JSON object"))?;
        if order.contains_key("conditional") {
            return Err(invalid(
                "batch orders cannot carry conditional close orders",
            ));
        }
        if ["symbol", "deadline", "validate"]
            .iter()
            .any(|key| order.contains_key(*key))
        {
            return Err(invalid(
                "symbol, deadline and validate apply to the whole batch, not one order",
            ));
        }
        allowed(order, BATCH_ORDER)?;
        self::order(order, Order::Batch)?;
        // Kraken attributes a batch to one broker, written with or without the spaces.
        if let Some(broker) = text(order, "broker")?.and_then(broker_iiban) {
            if batch_broker.as_ref().is_some_and(|first| *first != broker) {
                return Err(invalid(
                    "every batch order that sets broker must use the same one",
                ));
            }
            batch_broker = Some(broker);
        }
    }
    Ok(())
}

fn preference(object: &Map<String, Value>) -> Result<()> {
    let mode = object
        .get("leverage_mode")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid("set_preference requires a leverage_mode object"))?;
    allowed(mode, &["symbol", "max_leverage"])?;
    text(mode, "symbol")?.ok_or_else(|| required("leverage_mode.symbol"))?;
    match mode.get("max_leverage") {
        Some(Value::Null) => Ok(()),
        Some(value) if value.as_f64().is_some_and(|v| v.is_finite() && v > 0.0) => Ok(()),
        Some(_) => Err(invalid(
            "max_leverage must be a positive JSON number, or null for cross margin",
        )),
        None => Err(invalid(
            "max_leverage is required; send null to restore cross margin",
        )),
    }
}

/// Count a nonempty identifier array; derivatives order ids are dashed UUIDs.
fn identifiers(object: &Map<String, Value>, key: &str, order_ids: bool) -> Result<usize> {
    let Some(value) = object.get(key) else {
        return Ok(0);
    };
    let values = value
        .as_array()
        .filter(|values| !values.is_empty())
        .ok_or_else(|| invalid(&format!("{key} must be a nonempty array")))?;
    for value in values {
        let id = value
            .as_str()
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| invalid(&format!("{key} entries must be nonempty strings")))?;
        if order_ids && !long_uuid(id) {
            return Err(invalid("derivatives order ids must be UUIDs"));
        }
    }
    Ok(values.len())
}

fn allowed(object: &Map<String, Value>, keys: &[&str]) -> Result<()> {
    match object.keys().find(|key| !keys.contains(&key.as_str())) {
        Some(key) => Err(unsupported(key)),
        None => Ok(()),
    }
}

fn exactly_one(object: &Map<String, Value>, keys: &[&str]) -> Result<()> {
    if keys.iter().filter(|key| object.contains_key(**key)).count() != 1 {
        return Err(invalid(&format!(
            "provide exactly one of {}",
            keys.join(", ")
        )));
    }
    Ok(())
}

fn text<'a>(object: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    object
        .get(key)
        .map(|value| {
            value
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid(&format!("{key} must be a nonempty string")))
        })
        .transpose()
}

fn choice<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    values: &[&str],
) -> Result<Option<&'a str>> {
    object
        .get(key)
        .map(|value| {
            value
                .as_str()
                .filter(|value| values.contains(value))
                .ok_or_else(|| invalid(&format!("{key} must be one of {}", values.join(", "))))
        })
        .transpose()
}

fn number(object: &Map<String, Value>, key: &str) -> Result<Option<f64>> {
    object
        .get(key)
        .map(|value| {
            value
                .as_f64()
                .filter(|value| value.is_finite())
                .ok_or_else(|| invalid(&format!("{key} must be a JSON number")))
        })
        .transpose()
}

fn positive(object: &Map<String, Value>, key: &str) -> Result<Option<f64>> {
    match number(object, key)? {
        Some(value) if value <= 0.0 => Err(invalid(&format!("{key} must be positive"))),
        value => Ok(value),
    }
}

fn flag(object: &Map<String, Value>, key: &str) -> Result<Option<bool>> {
    object
        .get(key)
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| invalid(&format!("{key} must be a JSON boolean")))
        })
        .transpose()
}

fn long_uuid(id: &str) -> bool {
    let groups = id.split('-').collect::<Vec<_>>();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
            group.len() == length && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn short_uuid(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// A broker IIBAN, written `AA16N84GV574COOQ` or `AA16 N84G V574 COOQ`, without its spaces.
fn broker_iiban(value: &str) -> Option<String> {
    let groups = value.split(' ').collect::<Vec<_>>();
    let compact = match groups.len() {
        1 => value.to_string(),
        4 if groups.iter().all(|group| group.len() == 4) => groups.concat(),
        _ => return None,
    };
    (compact.len() == 16
        && compact
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()))
    .then_some(compact)
}

fn required(key: &str) -> crate::DcexError {
    invalid(&format!("{key} is required"))
}

fn unsupported(key: &str) -> crate::DcexError {
    invalid(&format!(
        "{key} is not a derivatives parameter of this request"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn limit() -> Value {
        json!({
            "order_type": "limit", "side": "buy", "order_qty": 1.2,
            "symbol": "PF_XBTUSD", "limit_price": 26500.4,
        })
    }

    fn with(mut order: Value, key: &str, value: Value) -> Value {
        order[key] = value;
        order
    }

    fn batch(orders: Vec<Value>) -> Value {
        json!({"symbol": "PF_XBTUSD", "orders": orders})
    }

    fn batch_order() -> Value {
        json!({"order_type": "limit", "side": "buy", "order_qty": 1, "limit_price": 100})
    }

    #[test]
    fn accepts_the_documented_derivatives_requests() {
        for (method, params) in [
            ("add_order", limit()),
            (
                "add_order",
                with(
                    limit(),
                    "cl_ord_id",
                    json!("6d1b345e-2821-40e2-ad83-4ecb18a06876"),
                ),
            ),
            (
                "add_order",
                json!({
                    "asset_class": "derivatives", "order_type": "stop-loss", "side": "sell",
                    "order_qty": 100, "symbol": "PF_XBTUSD",
                    "triggers": {"reference": "last", "price": 29000.0, "price_type": "static"},
                }),
            ),
            (
                "add_order",
                json!({
                    "order_type": "trailing-stop-limit", "side": "sell", "order_qty": 1,
                    "symbol": "PF_XBTUSD", "limit_price": 0, "limit_price_type": "static",
                    "triggers": {"price": 50},
                }),
            ),
            (
                "add_order",
                with(
                    limit(),
                    "conditional",
                    json!({"order_type": "stop-loss-limit", "trigger_price": 28410, "limit_price": 28400}),
                ),
            ),
            (
                "add_order",
                with(limit(), "broker", json!("AA16 N84G V574 COOQ")),
            ),
            (
                "amend_order",
                json!({"cl_ord_id": "2c6be801-1f53-4f79-a0bb-4ea1c95dfae9", "limit_price": 490795, "order_qty": 1.2}),
            ),
            (
                "amend_order",
                json!({
                    "order_id": "e66851e7-8721-50ed-bf43-5e6a2ddff423", "limit_price": 61031.3,
                    "deadline": "2024-07-21T09:53:59.050Z", "post_only": true,
                }),
            ),
            (
                "cancel_order",
                json!({"order_id": ["eed6e140-fbb2-5c60-8041-ef395844b692"]}),
            ),
            ("cancel_order", json!({"cl_ord_id": ["client-1"]})),
            ("cancel_all", json!({})),
            ("cancel_all_orders_after", json!({"timeout": 0})),
            ("cancel_all_orders_after", json!({"timeout": 86400})),
            (
                "batch_add",
                json!({
                    "symbol": "PF_XBTUSD", "deadline": "2022-06-13T08:09:10.123456Z", "validate": false,
                    "orders": [
                        with(batch_order(), "cl_ord_id", json!("6d1b345e-2821-40e2-ad83-4ecb18a06876")),
                        with(batch_order(), "cl_ord_id", json!("da8e4ad59b78481c93e589746b0cf91f")),
                    ],
                }),
            ),
            (
                "batch_add",
                batch(vec![
                    with(
                        with(batch_order(), "time_in_force", json!("gtd")),
                        "expire_time",
                        json!("2022-12-25T09:30:59Z"),
                    ),
                    with(batch_order(), "broker", json!("AA16N84GV574COOQ")),
                ]),
            ),
            (
                "batch_cancel",
                json!({
                    "orders": ["11111111-1111-4111-8111-111111111111"],
                    "cl_ord_id": ["client-2"],
                }),
            ),
            (
                "set_preference",
                json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": 5}}),
            ),
            (
                "set_preference",
                json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": null}}),
            ),
        ] {
            validate(method, &params).unwrap_or_else(|error| panic!("{method} {params}: {error}"));
        }
    }

    #[test]
    fn rejects_requests_kraken_refuses_for_derivatives() {
        let uuid = "11111111-1111-4111-8111-111111111111";
        for (method, params) in [
            ("edit_order", json!({})),
            ("add_order", json!([])),
            ("add_order", with(limit(), "asset_class", json!("spot"))),
            ("add_order", with(limit(), "token", json!("t"))),
            // Fields marked "Not available for derivatives" and deprecated aliases.
            ("add_order", with(limit(), "margin", json!(true))),
            ("add_order", with(limit(), "order_userref", json!(1))),
            ("add_order", with(limit(), "display_qty", json!(1))),
            (
                "add_order",
                with(limit(), "expire_time", json!("2022-12-25T09:30:59Z")),
            ),
            ("add_order", with(limit(), "stop_price", json!(1))),
            ("add_order", with(limit(), "time_in_force", json!("gtd"))),
            (
                "add_order",
                with(limit(), "stp_type", json!("cancel_oldest")),
            ),
            ("add_order", with(limit(), "cl_ord_id", json!("free-text"))),
            (
                "add_order",
                with(
                    limit(),
                    "cl_ord_id",
                    json!("da8e4ad59b78481c93e589746b0cf91f"),
                ),
            ),
            (
                "add_order",
                with(limit(), "broker", json!("AA16-N84G-V574-COOQ")),
            ),
            ("add_order", with(limit(), "order_type", json!("iceberg"))),
            ("add_order", with(limit(), "order_qty", json!("1.2"))),
            ("add_order", with(limit(), "order_qty", json!(0))),
            ("add_order", with(limit(), "limit_price", json!(0))),
            ("add_order", with(limit(), "post_only", json!("true"))),
            (
                "add_order",
                with(
                    with(limit(), "post_only", json!(true)),
                    "time_in_force",
                    json!("ioc"),
                ),
            ),
            ("add_order", with(limit(), "triggers", json!({"price": 1}))),
            (
                "add_order",
                with(limit(), "limit_price_type", json!("static")),
            ),
            (
                "add_order",
                json!({"order_type": "market", "side": "buy", "order_qty": 1, "symbol": "PF_XBTUSD", "limit_price": 1}),
            ),
            (
                "add_order",
                json!({"order_type": "stop-loss", "side": "buy", "order_qty": 1, "symbol": "PF_XBTUSD"}),
            ),
            (
                "add_order",
                json!({
                    "order_type": "stop-loss", "side": "buy", "order_qty": 1, "symbol": "PF_XBTUSD",
                    "triggers": {"price": 5, "price_type": "pct"},
                }),
            ),
            (
                "add_order",
                with(limit(), "conditional", json!({"order_type": "market"})),
            ),
            (
                "add_order",
                json!({"order_type": "limit", "side": "buy", "order_qty": 1, "limit_price": 1}),
            ),
            (
                "amend_order",
                json!({"order_id": "OABC-123", "order_qty": 1}),
            ),
            (
                "amend_order",
                json!({"order_id": uuid, "cl_ord_id": "c", "order_qty": 1}),
            ),
            ("amend_order", json!({"order_id": uuid})),
            ("amend_order", json!({"order_id": uuid, "display_qty": 1})),
            (
                "amend_order",
                json!({"order_id": uuid, "order_qty": 1, "post_only": true}),
            ),
            (
                "amend_order",
                json!({"order_id": uuid, "limit_price": 1, "limit_price_type": "pct"}),
            ),
            ("cancel_order", json!({"order_id": ["OABC-123"]})),
            ("cancel_order", json!({"order_userref": [1]})),
            (
                "cancel_order",
                json!({"order_id": [uuid], "cl_ord_id": ["c"]}),
            ),
            ("cancel_order", json!({"order_id": []})),
            ("cancel_all", json!({"symbol": "PF_XBTUSD"})),
            ("cancel_all_orders_after", json!({"timeout": 86401})),
            ("cancel_all_orders_after", json!({"timeout": -1})),
            ("cancel_all_orders_after", json!({"timeout": "60"})),
            ("cancel_all_orders_after", json!({})),
            ("batch_add", batch(vec![batch_order()])),
            ("batch_add", batch(vec![batch_order(); 16])),
            (
                "batch_add",
                json!({"orders": [batch_order(), batch_order()]}),
            ),
            (
                "batch_add",
                batch(vec![
                    batch_order(),
                    with(batch_order(), "symbol", json!("PF_XBTUSD")),
                ]),
            ),
            (
                "batch_add",
                batch(vec![
                    batch_order(),
                    with(batch_order(), "conditional", json!({"order_type": "limit"})),
                ]),
            ),
            (
                "batch_add",
                batch(vec![
                    batch_order(),
                    with(batch_order(), "time_in_force", json!("gtd")),
                ]),
            ),
            (
                "batch_add",
                batch(vec![
                    batch_order(),
                    with(batch_order(), "expire_time", json!("2022-12-25T09:30:59Z")),
                ]),
            ),
            (
                "batch_add",
                batch(vec![
                    batch_order(),
                    with(batch_order(), "order_userref", json!(1)),
                ]),
            ),
            (
                "batch_add",
                batch(vec![
                    with(batch_order(), "broker", json!("AA16N84GV574COOQ")),
                    with(batch_order(), "broker", json!("BB16N84GV574COOQ")),
                ]),
            ),
            ("batch_cancel", json!({"orders": [uuid]})),
            ("batch_cancel", json!({"orders": [uuid, "OABC-123"]})),
            ("batch_cancel", json!({"cl_ord_id": vec!["c"; 51]})),
            ("set_preference", json!({})),
            (
                "set_preference",
                json!({"leverage_mode": {"symbol": "PF_XBTUSD"}}),
            ),
            (
                "set_preference",
                json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": "5"}}),
            ),
            (
                "set_preference",
                json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": 0}}),
            ),
            (
                "set_preference",
                json!({"leverage_mode": {"max_leverage": 5}}),
            ),
        ] {
            assert!(validate(method, &params).is_err(), "{method}: {params}");
        }
    }

    #[test]
    fn grouped_and_compact_broker_ids_are_the_same_broker() {
        assert_eq!(
            broker_iiban("AA16 N84G V574 COOQ").unwrap(),
            broker_iiban("AA16N84GV574COOQ").unwrap()
        );
        for invalid in [
            "aa16n84gv574cooq",
            "AA16 N84GV574COOQ",
            "AA16N84GV574COO",
            "",
        ] {
            assert!(broker_iiban(invalid).is_none(), "{invalid}");
        }
        validate(
            "batch_add",
            &batch(vec![
                with(batch_order(), "broker", json!("AA16 N84G V574 COOQ")),
                with(batch_order(), "broker", json!("AA16N84GV574COOQ")),
            ]),
        )
        .unwrap();
    }
}
