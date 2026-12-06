//! MEXC P2P API (https://www.mexc.com/api-docs/p2p/).
//!
//! The routes and field types are in `schemas/p2p.json` and go through the shared field schema
//! transport. The pages pass every parameter in the URL query string ("JSON body is not
//! supported"), as the official mexc-api-demo P2P clients do.
use crate::Result;
use crate::exchanges::mexc::params::{
    MexcParams, invalid, require_paired, validate_enum, validate_u64_range,
};
use serde_json::Value;

/// P2P Enum Values page.
const SIDES: &[&str] = &["BUY", "SELL"];
const KYC_LEVELS: &[&str] = &["NONE", "PRIMARY", "ADVANCED"];
const AD_STATUSES: &[&str] = &["CLOSE", "OPEN", "DELETED", "LOW_STOCK"];
const ORDER_DEAL_STATES: &[&str] = &[
    "NOT_PAID",
    "PAID",
    "WAIT_PROCESS",
    "PROCESSING",
    "DONE",
    "CANCEL",
    "INVALID",
    "REFUSE",
    "TIMEOUT",
];
const NOTIFY_TYPES: &[&str] = &["SMS", "MAIL", "GA"];
/// Get Chat Messages: chatMessageType and sort.
const CHAT_MESSAGE_TYPES: &[&str] = &["text", "image", "file", "video"];
const SORTS: &[&str] = &["DESC", "ASC"];

/// A comma-separated list whose items all come from `allowed`.
fn validate_list(p: &MexcParams, key: &str, allowed: &[&str]) -> Result<()> {
    if let Some(value) = p.get(key) {
        for item in value.split(',') {
            if !allowed.contains(&item) {
                return Err(invalid(format!(
                    "{key} takes comma-separated values from the P2P enum; got {item:?}"
                )));
            }
        }
    }
    Ok(())
}

/// The documented value rules of the P2P pages, checked before anything is sent.
pub(super) fn validate_p2p_fields(name: &str, p: &MexcParams) -> Result<()> {
    validate_enum(p, "side", SIDES)?;
    validate_enum(p, "kycLevel", KYC_LEVELS)?;
    if name == "get_p2p_my_ads" {
        validate_list(p, "advStatus", AD_STATUSES)?;
    } else {
        validate_enum(p, "advStatus", AD_STATUSES)?;
    }
    if name == "get_p2p_maker_orders" {
        validate_list(p, "orderDealState", ORDER_DEAL_STATES)?;
    } else {
        validate_enum(p, "orderDealState", ORDER_DEAL_STATES)?;
    }
    validate_enum(p, "notifyType", NOTIFY_TYPES)?;
    validate_enum(p, "chatMessageType", CHAT_MESSAGE_TYPES)?;
    validate_enum(p, "sort", SORTS)?;
    validate_u64_range(p, "page", 1, u64::MAX)?;
    let max_limit = match name {
        "get_p2p_my_ads" => 10,
        "get_p2p_chat_messages" => 50,
        _ => u64::MAX,
    };
    validate_u64_range(p, "limit", 1, max_limit)?;
    if let (Some(Ok(start)), Some(Ok(end))) = (
        p.get("startTime").map(str::parse::<u64>),
        p.get("endTime").map(str::parse::<u64>),
    ) && start > end
    {
        return Err(invalid("startTime must not be after endTime"));
    }
    // Scroll pages after the first continue from the previous page's last record.
    require_paired(p, "lastCreateTime", "lastId")?;
    if name == "save_p2p_ad" {
        validate_ad(p)?;
    }
    Ok(())
}

/// Create/Update Ad rules that involve several fields.
fn validate_ad(p: &MexcParams) -> Result<()> {
    validate_u64_range(p, "priceType", 0, 1)?;
    if p.get("priceType") == Some("1") && p.get("priceRatio").is_none() {
        return Err(invalid(
            "priceRatio is required when priceType is 1 (floating)",
        ));
    }
    if p.get("advNo").is_none() && p.get("initQuantity").is_none() {
        return Err(invalid("initQuantity is required when creating an ad"));
    }
    // SELL ads name receiving accounts in payMethod, BUY ads payment method types in
    // paymethodIds; the two are mutually exclusive.
    let (needed, excluded) = match p.get("side") {
        Some("SELL") => ("payMethod", "paymethodIds"),
        _ => ("paymethodIds", "payMethod"),
    };
    if p.get(needed).is_none_or(|value| value.trim().is_empty()) {
        return Err(invalid(format!("{needed} is required for this ad side")));
    }
    if p.get(excluded).is_some() {
        return Err(invalid("payMethod and paymethodIds are mutually exclusive"));
    }
    for key in ["display", "adsType", "adDisplayAreaType"] {
        validate_u64_range(p, key, 1, 2)?;
    }
    if let Some(countries) = p.get("supportKycCountry").filter(|value| !value.is_empty()) {
        let items: Vec<&str> = countries.split(',').collect();
        if items.iter().any(|item| item.trim().is_empty()) || items.len() > 10 {
            return Err(invalid(
                "supportKycCountry takes at most 10 comma-separated countries",
            ));
        }
    }
    if let Some(raw) = p.get("overVerify") {
        if p.get("side") != Some("SELL") {
            return Err(invalid("overVerify applies to SELL ads only"));
        }
        validate_over_verify(raw)?;
    }
    Ok(())
}

/// overVerify is {"types":[...]} with 1..3 distinct types 1..6; otherText goes with type 6.
fn validate_over_verify(raw: &str) -> Result<()> {
    let value: Value = serde_json::from_str(raw)
        .map_err(|_| invalid("overVerify must be a JSON object such as {\"types\":[1,3]}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| invalid("overVerify must be a JSON object"))?;
    if object
        .keys()
        .any(|key| key != "types" && key != "otherText")
    {
        return Err(invalid("overVerify takes only types and otherText"));
    }
    let items = object
        .get("types")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let types: Vec<u64> = items.iter().filter_map(Value::as_u64).collect();
    let mut unique = types.clone();
    unique.sort_unstable();
    unique.dedup();
    if types.len() != items.len()
        || !(1..=3).contains(&types.len())
        || unique.len() != types.len()
        || types.iter().any(|kind| !(1..=6).contains(kind))
    {
        return Err(invalid(
            "overVerify types takes 1 to 3 distinct values from 1 to 6",
        ));
    }
    let other = object.get("otherText");
    if types.contains(&6) {
        if !other
            .and_then(Value::as_str)
            .is_some_and(|text| !text.trim().is_empty())
        {
            return Err(invalid("overVerify otherText is required with type 6"));
        }
    } else if other.is_some() {
        return Err(invalid("overVerify otherText goes only with type 6"));
    }
    Ok(())
}

mod wrappers {
    use crate::exchanges::mexc::MexcClient;

    crate::exchanges::impl_exchange_method_wrappers! {
        @extend;
        MexcClient;
        public [];
        private [
            get_p2p_my_ads(),
            get_p2p_ads(fiat_unit => "fiatUnit", coin_id => "coinId"),
            get_p2p_maker_orders(start_time => "startTime", end_time => "endTime"),
            get_p2p_orders(),
            get_p2p_order_detail(adv_order_no => "advOrderNo"),
            get_p2p_payment_methods(),
            get_p2p_reference_price(coin_id => "coinId", fiat_unit => "fiatUnit"),
            get_p2p_ad_limits(coin_id => "coinId", fiat_unit => "fiatUnit", side => "side"),
            get_p2p_fiat_balance(),
            /// Places an order against a market ad; it executes on submit.
            create_p2p_order(adv_no => "advNo"),
            mark_p2p_order_paid(
                adv_order_no => "advOrderNo",
                user_confirm_payment_id => "userConfirmPaymentId"
            ),
            /// Releases the crypto to the buyer and completes the order; it executes on
            /// submit with no second confirmation.
            release_p2p_order_assets(adv_order_no => "advOrderNo"),
            cancel_p2p_order(adv_order_no => "advOrderNo", cancel_type => "cancelType"),
            reject_p2p_order_verification(adv_order_no => "advOrderNo"),
            /// Creates an ad, or updates the ad named by `advNo`.
            save_p2p_ad(
                pay_time_limit => "payTimeLimit",
                price => "price",
                coin_id => "coinId",
                side => "side",
                fiat_unit => "fiatUnit",
                min_single_trans_amount => "minSingleTransAmount",
                max_single_trans_amount => "maxSingleTransAmount",
                user_all_trade_count_min => "userAllTradeCountMin",
                user_all_trade_count_max => "userAllTradeCountMax"
            ),
            switch_p2p_merchant_service(open => "open"),
            adjust_p2p_ad_quantity(adv_no => "advNo", target_quantity => "targetQuantity"),
            set_p2p_ad_state(adv_no => "advNo", open => "open"),
            get_p2p_chat_conversation(order_no => "orderNo"),
            get_p2p_chat_messages(
                conversation_id => "conversationId",
                page => "page",
                limit => "limit"
            ),
            get_p2p_chat_file_url(file_id => "fileId"),
        ];
    }
}
