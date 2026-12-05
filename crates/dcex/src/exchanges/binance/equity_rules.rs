//! Documented request rules of the Hong Kong stock routes (`/sapi/v1/equity-hk/`) and the US
//! stock option routes (`/sapi/v1/equity/option/`).
use super::params::{PublicParams, invalid};
use crate::Result;
use crate::exchanges::input_contracts::decimal_order;
use std::cmp::Ordering;

pub(super) fn validate(path: &str, p: &PublicParams) -> Result<()> {
    if let Some(route) = path.strip_prefix("/sapi/v1/equity-hk/") {
        hong_kong(route, p)?;
    } else if let Some(route) = path.strip_prefix("/sapi/v1/equity/option/") {
        stock_option(route, p)?;
    }
    Ok(())
}

fn stock_option(route: &str, p: &PublicParams) -> Result<()> {
    match route {
        "market/contracts" => {
            if p.get("expirationDate").is_some_and(|date| !is_date(date)) {
                return Err(invalid("expirationDate must be YYYY-MM-DD"));
            }
        }
        "order/place" => {
            if let (Some(side), Some(intent)) = (p.get("side"), p.get("positionIntent"))
                && !intent
                    .strip_prefix(side)
                    .is_some_and(|rest| rest.starts_with('_'))
            {
                return Err(invalid("positionIntent must match side"));
            }
            if p.get("price")
                .is_some_and(|price| decimal_order(price, "0.01") == Ordering::Less)
            {
                return Err(invalid("price must be at least 0.01"));
            }
            whole(p, "quantity", "contracts")?;
            client_order_id(p, 32, 36)?;
        }
        "exercise/submit" => {
            whole(p, "quantity", "contracts")?;
            client_order_id(p, 32, 36)?;
        }
        "order/detail" => either(p, "orderId", "clientOrderId")?,
        "exercise/detail" => either(p, "tranId", "clientOrderId")?,
        _ => {}
    }
    Ok(())
}

/// `YYYY-MM-DD`, the only date form the option contract list takes.
fn is_date(value: &str) -> bool {
    value.len() == 10
        && value.bytes().enumerate().all(|(index, byte)| {
            if index == 4 || index == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
}

fn hong_kong(route: &str, p: &PublicParams) -> Result<()> {
    match route {
        "market/quote" => {
            if p.get("symbol")
                .is_some_and(|symbols| symbols.split(',').count() > 100)
            {
                return Err(invalid("symbol takes at most 100 comma-separated tickers"));
            }
        }
        // Preview takes the parameters and combination rules of placing an order.
        "order/place" | "order/preview" => {
            hong_kong_order(p)?;
            for key in ["price", "stopPrice"] {
                two_decimals(p, key)?;
            }
            whole(p, "quantity", "shares")?;
            client_order_id(p, 1, 20)?;
        }
        "order/max-quantity" => two_decimals(p, "price")?,
        "order/detail" => either(p, "orderId", "clientOrderId")?,
        "tokenized/mint" => whole(p, "underlyingAssetAmount", "shares")?,
        "tokenized/redeem" => whole(p, "tokenizedAssetAmount", "shares")?,
        "tokenized/convert-status" => exactly_one(p, "clientOrderId", "tranId")?,
        _ => {}
    }
    Ok(())
}

/// The order type decides which prices and sessions a Hong Kong order takes, and a stop-limit
/// BUY rests at or above its trigger while a SELL rests at or below it.
fn hong_kong_order(p: &PublicParams) -> Result<()> {
    let order_type = p.get("orderType").unwrap_or_default();
    let stop = matches!(order_type, "STOP_LOSS_LIMIT" | "TAKE_PROFIT_LIMIT");
    if order_type == "MARKET" {
        if p.get("price").is_some() {
            return Err(invalid("MARKET orders do not take price"));
        }
        if p.get("timeInForce") == Some("GTC") {
            return Err(invalid("MARKET orders cannot be GTC"));
        }
    } else if p.get("price").is_none() {
        return Err(invalid(format!("{order_type} orders require price")));
    }
    if stop && p.get("stopPrice").is_none() {
        return Err(invalid(format!("{order_type} orders require stopPrice")));
    }
    if !stop && p.get("stopPrice").is_some() {
        return Err(invalid(format!(
            "{order_type} orders do not take stopPrice"
        )));
    }
    if order_type != "LIMIT" && p.get("tradingSession").is_some() {
        return Err(invalid("only LIMIT orders take tradingSession"));
    }
    if let (Some(price), Some(stop_price)) = (p.get("price"), p.get("stopPrice")) {
        match (p.get("side"), decimal_order(price, stop_price)) {
            (Some("BUY"), Ordering::Less) => {
                return Err(invalid("a BUY stop-limit price must be at least stopPrice"));
            }
            (Some("SELL"), Ordering::Greater) => {
                return Err(invalid("a SELL stop-limit price must be at most stopPrice"));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Prices take at most 2 significant decimals.
fn two_decimals(p: &PublicParams, key: &str) -> Result<()> {
    if p.get(key)
        .and_then(|value| value.split_once('.'))
        .is_some_and(|(_, fraction)| fraction.trim_end_matches('0').len() > 2)
    {
        return Err(invalid(format!("{key} takes at most 2 decimals")));
    }
    Ok(())
}

/// `key` counts whole `unit`s: any fractional part must be zero.
fn whole(p: &PublicParams, key: &str, unit: &str) -> Result<()> {
    if p.get(key)
        .and_then(|value| value.split_once('.'))
        .is_some_and(|(_, fraction)| fraction.bytes().any(|b| b != b'0'))
    {
        return Err(invalid(format!("{key} must be a whole number of {unit}")));
    }
    Ok(())
}

/// At least one of `first` and `second` is required.
fn either(p: &PublicParams, first: &str, second: &str) -> Result<()> {
    if p.get(first).is_none() && p.get(second).is_none() {
        return Err(invalid(format!("{first} or {second} is required")));
    }
    Ok(())
}

/// Exactly one of `first` and `second` is required.
fn exactly_one(p: &PublicParams, first: &str, second: &str) -> Result<()> {
    if p.get(first).is_some() == p.get(second).is_some() {
        return Err(invalid(format!("send exactly one of {first} and {second}")));
    }
    Ok(())
}

/// clientOrderId takes `shortest..=longest` letters, digits, `-` and `_`.
fn client_order_id(p: &PublicParams, shortest: usize, longest: usize) -> Result<()> {
    if p.get("clientOrderId").is_some_and(|id| {
        !(shortest..=longest).contains(&id.len())
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }) {
        return Err(invalid(format!(
            "clientOrderId takes {shortest} to {longest} letters, digits, '-' and '_'"
        )));
    }
    Ok(())
}
