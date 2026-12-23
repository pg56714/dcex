//! Rules for order groups, shared by REST `AddGroup` and WebSocket v2 `add_group`
//! (https://docs.kraken.com/exchange/guides/general/group-orders).
use serde_json::{Value, json};

use super::client::{KrakenAuth, KrakenClient};
use super::params::{KrakenParams, invalid};
use super::trading_controls::{array, validate_batch_order};
use crate::Result;
use crate::exchange::ValidatedResponse;
use crate::http::HttpMethod;

/// One order of a group, reduced to the values the group rules compare.
pub(super) struct Leg<'a> {
    pub kind: &'a str,
    pub side: &'a str,
    pub symbol: Option<&'a str>,
    pub quantity: Option<f64>,
    pub margin: bool,
    pub post_only: bool,
    /// Expiry of a good-till-date order.
    pub expiry: Option<&'a str>,
    pub client_id: Option<&'a str>,
}

/// Checks the group shape, the role of each order and the values every order must share.
pub(super) fn validate_group(
    group_type: &str,
    primary: Option<&Leg>,
    orders: &[Leg],
) -> std::result::Result<(), String> {
    let count = match group_type {
        "oto" => 1,
        "oco" | "bracket" => 2,
        _ => return Err("group_type must be oco, oto or bracket".into()),
    };
    if orders.len() != count {
        return Err(format!("orders must hold exactly {count} for {group_type}"));
    }
    if primary.is_some() == (group_type == "oco") {
        return Err(
            "primary_order is required for oto and bracket and not accepted for oco".into(),
        );
    }
    if primary.is_some_and(|leg| leg.kind.starts_with("trailing-stop")) {
        return Err("primary_order cannot be a trailing stop".into());
    }
    if orders
        .iter()
        .any(|leg| matches!(leg.kind, "market" | "iceberg"))
    {
        return Err("market and iceberg are only accepted for primary_order".into());
    }
    if orders.iter().any(|leg| leg.post_only) {
        return Err("post-only is only accepted for primary_order".into());
    }
    let takes_profit =
        |leg: &&Leg| matches!(leg.kind, "limit" | "take-profit" | "take-profit-limit");
    if group_type == "bracket" && orders.iter().filter(takes_profit).count() != 1 {
        return Err("bracket orders need one profit-taking and one loss-limiting order".into());
    }
    let first = &orders[0];
    if orders.iter().any(|leg| leg.side != first.side) {
        return Err("entries in orders must have the same side".into());
    }
    if primary.is_some_and(|leg| leg.side == first.side) {
        return Err("entries in orders must have the opposite side to primary_order".into());
    }
    let mut expiry = None;
    let mut client_ids = std::collections::HashSet::new();
    for leg in primary.into_iter().chain(orders) {
        if leg.kind == "settle-position" {
            return Err("settle-position is not accepted in a group".into());
        }
        if leg.symbol != first.symbol {
            return Err("every order in a group must use the same symbol".into());
        }
        if leg.quantity != first.quantity {
            return Err("every order in a group must use the same quantity".into());
        }
        if leg.margin != first.margin {
            return Err("a group cannot mix margin and spot orders".into());
        }
        if let Some(time) = leg.expiry
            && *expiry.get_or_insert(time) != time
        {
            return Err("every GTD order in a group must use the same expiry time".into());
        }
        if leg.client_id.is_some_and(|id| !client_ids.insert(id)) {
            return Err("cl_ord_id must be unique within a group".into());
        }
    }
    Ok(())
}

const ORDER_FIELDS: &[&str] = &[
    "ordertype",
    "type",
    "volume",
    "price",
    "price2",
    "trigger",
    "displayvol",
    "cl_ord_id",
    "leverage",
    "reduce_only",
    "oflags",
    "timeinforce",
    "expiretm",
];

fn rest_leg(order: &Value) -> Result<Leg<'_>> {
    let object = order
        .as_object()
        .ok_or_else(|| invalid("group order must be an object"))?;
    if let Some(key) = object.keys().find(|k| !ORDER_FIELDS.contains(&k.as_str())) {
        return Err(invalid(format!("unsupported group order field: {key}")));
    }
    if let Some(key) = object
        .iter()
        .find(|(key, value)| *key != "reduce_only" && value.as_str().is_none_or(str::is_empty))
        .map(|(key, _)| key)
    {
        return Err(invalid(format!("{key} must be a nonempty string")));
    }
    validate_batch_order(order)?;
    let text = |key: &str| order[key].as_str();
    let kind = text("ordertype").unwrap_or_default();
    let quantity = text("volume").and_then(|v| v.parse::<f64>().ok());
    if quantity.is_none_or(|v| v <= 0.0) {
        return Err(invalid("volume must be positive"));
    }
    if !kind.starts_with("trailing-stop")
        && ["price", "price2"].iter().any(|key| {
            text(key).is_some_and(|v| v.starts_with(['+', '-', '#']) || v.ends_with('%'))
        })
    {
        return Err(invalid(
            "relative prices in a group are only accepted on trailing stops",
        ));
    }
    if text("trigger").is_some_and(|v| !["last", "index"].contains(&v)) {
        return Err(invalid("trigger must be last or index"));
    }
    let time_in_force = text("timeinforce").unwrap_or("GTC");
    if !["GTC", "GTD", "FOK"].contains(&time_in_force) {
        return Err(invalid("timeinforce must be GTC, GTD or FOK in a group"));
    }
    if time_in_force == "FOK" && kind != "limit" {
        return Err(invalid("FOK requires a limit order"));
    }
    let flags: Vec<_> = text("oflags").map_or_else(Vec::new, |v| v.split(',').collect());
    if flags.iter().any(|v| !["post", "fcib", "fciq"].contains(v)) {
        return Err(invalid("oflags in a group must be post, fcib or fciq"));
    }
    if flags.contains(&"fcib") && flags.contains(&"fciq") {
        return Err(invalid("fcib and fciq are mutually exclusive"));
    }
    let post_only = flags.contains(&"post");
    if post_only && kind != "limit" {
        return Err(invalid("post requires a limit order"));
    }
    Ok(Leg {
        kind,
        side: text("type").unwrap_or_default(),
        symbol: None,
        quantity,
        margin: text("leverage").is_some(),
        post_only,
        expiry: (time_in_force == "GTD").then(|| text("expiretm")).flatten(),
        client_id: text("cl_ord_id"),
    })
}

impl KrakenClient {
    pub(super) async fn group_request(
        &self,
        name: &str,
        params: &KrakenParams,
    ) -> Result<Option<ValidatedResponse>> {
        let (path, body) = match name {
            "place_spot_group_order" => {
                params.ensure_allowed(&[
                    "product_symbol",
                    "group_type",
                    "orders",
                    "primary_order",
                    "deadline",
                    "asset_class",
                ])?;
                ("/0/private/AddGroup", self.group_body(params)?)
            }
            "cancel_spot_group_order" => {
                params.ensure_allowed(&["group_id"])?;
                let id = params.required("group_id")?;
                if id.trim().is_empty() {
                    return Err(invalid("group_id cannot be empty"));
                }
                ("/0/private/CancelGroup", json!({"group_id": id}))
            }
            _ => return Ok(None),
        };
        self.request(
            HttpMethod::Post,
            KrakenAuth::Spot,
            path,
            vec![],
            Some(body.to_string().into_bytes()),
            true,
        )
        .await
        .map(Some)
    }

    fn group_body(&self, params: &KrakenParams) -> Result<Value> {
        let group_type = params.required("group_type")?;
        let mut orders = array(params, "orders")?;
        let mut primary: Option<Value> = params
            .get("primary_order")
            .map(serde_json::from_str)
            .transpose()
            .map_err(|_| invalid("primary_order must be a JSON object"))?;
        {
            let entry = primary.as_ref().map(rest_leg).transpose()?;
            let legs = orders.iter().map(rest_leg).collect::<Result<Vec<_>>>()?;
            validate_group(group_type, entry.as_ref(), &legs).map_err(invalid)?;
        }
        let product_symbol = params.required("product_symbol")?;
        let pair = self.exchange_symbol(product_symbol, "")?;
        let asset_class = match params.get("asset_class") {
            Some("tokenized_asset") => Some("tokenized_asset".to_string()),
            Some(_) => return Err(invalid("unsupported asset_class")),
            None => self.spot_asset_class(product_symbol)?,
        };
        // Kraken takes the pair on every order and requires the same one throughout.
        for order in primary.iter_mut().chain(&mut orders) {
            order["pair"] = pair.clone().into();
            if let Some(asset_class) = &asset_class {
                order["asset_class"] = asset_class.clone().into();
            }
        }
        let mut body = json!({"group_type": group_type, "orders": orders});
        if let Some(primary) = primary {
            body["primary_order"] = primary;
        }
        if let Some(deadline) = params.get("deadline") {
            if deadline.is_empty() {
                return Err(invalid("deadline cannot be empty"));
            }
            body["deadline"] = deadline.into();
        }
        Ok(body)
    }
}

mod wrappers {
    use crate::exchanges::kraken::KrakenClient;
    crate::exchanges::impl_exchange_method_wrappers! {
        @extend; KrakenClient;
        public [];
        private [
            /// Places an `oco`, `oto` or `bracket` group. `orders` is a JSON array of orders in
            /// `AddOrder` fields without `pair`; add `.param("primary_order", ..)` with the
            /// entry order for `oto` and `bracket`.
            place_spot_group_order(product_symbol => "product_symbol", group_type => "group_type", orders => "orders"),
            cancel_spot_group_order(group_id => "group_id")
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(group_type: &str, primary: Option<Value>, orders: Value) -> Result<()> {
        let primary = primary.as_ref().map(rest_leg).transpose()?;
        let orders = orders.as_array().unwrap();
        let orders = orders.iter().map(rest_leg).collect::<Result<Vec<_>>>()?;
        validate_group(group_type, primary.as_ref(), &orders).map_err(invalid)
    }

    fn order(kind: &str, side: &str, extra: Value) -> Value {
        let mut order = json!({"ordertype": kind, "type": side, "volume": "1"});
        if kind != "market" {
            order["price"] = "100".into();
        }
        for (key, value) in extra.as_object().unwrap() {
            order[key] = value.clone();
        }
        order
    }

    #[track_caller]
    fn rejects(group_type: &str, primary: Option<Value>, orders: Value, reason: &str) {
        let error = check(group_type, primary, orders).unwrap_err().to_string();
        assert!(error.contains(reason), "expected {reason:?}, got {error:?}");
    }

    #[test]
    fn documented_groups_pass() {
        let limit = |side| order("limit", side, json!({}));
        let stop = |side| order("stop-loss", side, json!({}));
        check("oco", None, json!([limit("sell"), stop("sell")])).unwrap();
        for kind in ["market", "limit", "stop-loss", "take-profit"] {
            check(
                "oto",
                Some(order(kind, "buy", json!({}))),
                json!([stop("sell")]),
            )
            .unwrap();
        }
        let iceberg = order("iceberg", "buy", json!({"displayvol": "0.5"}));
        check("oto", Some(iceberg), json!([stop("sell")])).unwrap();
        let trailing = order("trailing-stop", "sell", json!({"price": "+5%"}));
        let entry = order("limit", "buy", json!({"oflags": "post,fciq"}));
        check("bracket", Some(entry), json!([trailing, limit("sell")])).unwrap();
        let gtd = json!({"timeinforce": "GTD", "expiretm": "1800000000"});
        check(
            "oco",
            None,
            json!([
                order("limit", "buy", gtd.clone()),
                order("stop-loss", "buy", gtd)
            ]),
        )
        .unwrap();
    }

    #[test]
    fn group_shape_and_roles() {
        let limit = |side| order("limit", side, json!({}));
        let stop = |side| order("stop-loss", side, json!({}));
        rejects("otoco", None, json!([limit("buy")]), "group_type must be");
        rejects("oco", None, json!([limit("buy")]), "exactly 2 for oco");
        rejects(
            "oto",
            Some(limit("buy")),
            json!([stop("sell"), limit("sell")]),
            "exactly 1 for oto",
        );
        rejects(
            "oto",
            None,
            json!([stop("sell")]),
            "primary_order is required",
        );
        rejects(
            "oco",
            Some(limit("buy")),
            json!([limit("sell"), stop("sell")]),
            "not accepted for oco",
        );
        rejects(
            "oto",
            Some(order("trailing-stop", "buy", json!({"price": "+5%"}))),
            json!([stop("sell")]),
            "cannot be a trailing stop",
        );
        rejects(
            "oto",
            Some(limit("buy")),
            json!([order("market", "sell", json!({}))]),
            "only accepted for primary_order",
        );
        rejects(
            "oto",
            Some(limit("buy")),
            json!([order("limit", "sell", json!({"oflags": "post"}))]),
            "post-only is only accepted",
        );
        for exits in [
            json!([limit("sell"), order("take-profit", "sell", json!({}))]),
            json!([stop("sell"), stop("sell")]),
        ] {
            rejects("bracket", Some(limit("buy")), exits, "one profit-taking");
        }
        rejects(
            "oco",
            None,
            json!([limit("buy"), stop("sell")]),
            "same side",
        );
        rejects(
            "oto",
            Some(limit("buy")),
            json!([stop("buy")]),
            "opposite side",
        );
        rejects(
            "oto",
            Some(order("settle-position", "buy", json!({}))),
            json!([stop("sell")]),
            "settle-position is not accepted",
        );
    }

    #[test]
    fn values_shared_by_the_whole_group() {
        let limit = |extra| order("limit", "sell", extra);
        let stop = |extra| order("stop-loss", "sell", extra);
        for (a, b, reason) in [
            (json!({}), json!({"volume": "2"}), "same quantity"),
            (json!({}), json!({"leverage": "2"}), "mix margin and spot"),
            (
                json!({"cl_ord_id": "a"}),
                json!({"cl_ord_id": "a"}),
                "cl_ord_id must be unique",
            ),
            (
                json!({"timeinforce": "GTD", "expiretm": "1"}),
                json!({"timeinforce": "GTD", "expiretm": "2"}),
                "same expiry time",
            ),
        ] {
            rejects("oco", None, json!([limit(a), stop(b)]), reason);
        }
        // Equal amounts written differently are the same quantity.
        check(
            "oco",
            None,
            json!([limit(json!({"volume": "1.0"})), stop(json!({}))]),
        )
        .unwrap();
    }

    #[test]
    fn order_fields_a_group_does_not_take() {
        for (bad, reason) in [
            (json!({"userref": 1}), "unsupported group order field"),
            (json!({"starttm": "+5"}), "unsupported group order field"),
            (
                json!({"stptype": "cancel-both"}),
                "unsupported group order field",
            ),
            (json!({"pair": "XBTUSD"}), "unsupported group order field"),
            (json!({"price": "+5%"}), "relative prices"),
            (json!({"price": 100}), "price must be a nonempty string"),
            (
                json!({"volume": "0", "reduce_only": true}),
                "volume must be positive",
            ),
            (json!({"trigger": "mark"}), "trigger must be"),
            (json!({"timeinforce": "IOC"}), "timeinforce must be"),
            (json!({"oflags": "viqc"}), "oflags in a group"),
            (json!({"oflags": "fcib,fciq"}), "mutually exclusive"),
        ] {
            let orders = json!([
                order("limit", "sell", bad),
                order("stop-loss", "sell", json!({}))
            ]);
            rejects("oco", None, orders, reason);
        }
        for extra in [json!({"timeinforce": "FOK"}), json!({"oflags": "post"})] {
            let orders = json!([
                order("stop-loss", "sell", extra),
                order("limit", "sell", json!({}))
            ]);
            rejects("oco", None, orders, "requires a limit order");
        }
    }
}
