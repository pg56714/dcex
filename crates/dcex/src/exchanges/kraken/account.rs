pub(in crate::exchanges::kraken) use crate::Result;
pub(in crate::exchanges::kraken) use crate::exchange::ValidatedResponse;

pub(in crate::exchanges::kraken) use super::client::{KrakenAuth, KrakenClient};
pub(in crate::exchanges::kraken) use super::endpoints::*;
pub(in crate::exchanges::kraken) use super::params::{
    KrakenParams, push_optional, require_cursor_mode,
};

impl KrakenClient {
    pub(super) async fn account_private_request(
        &self,
        method_name: &str,
        params: &KrakenParams,
    ) -> Result<Option<ValidatedResponse>> {
        let result = match method_name {
            "get_spot_account_balance" => {
                const FIELDS: &[&str] = &["rebase_multiplier", "account_id", "assetVersion"];
                params.ensure_allowed(FIELDS)?;
                // Change log 2026-12-01: assetVersion=1 keys balances by display names.
                if params
                    .get("assetVersion")
                    .is_some_and(|version| version != "1")
                {
                    return Err(super::params::invalid("assetVersion must be 1"));
                }
                self.private_post(KrakenAuth::Spot, SPOT_BALANCE, params.only(FIELDS))
                    .await
            }
            "get_spot_trade_balance" => {
                params.ensure_allowed(&["asset", "rebase_multiplier", "account_id"])?;
                self.private_post(
                    KrakenAuth::Spot,
                    SPOT_TRADE_BALANCE,
                    params.only(&["asset", "rebase_multiplier", "account_id"]),
                )
                .await
            }
            "get_spot_open_positions" => {
                params.ensure_allowed(&[
                    "txid",
                    "docalcs",
                    "consolidation",
                    "rebase_multiplier",
                    "account_id",
                ])?;
                self.private_post(
                    KrakenAuth::Spot,
                    SPOT_OPEN_POSITIONS,
                    params.only(&[
                        "txid",
                        "docalcs",
                        "consolidation",
                        "rebase_multiplier",
                        "account_id",
                    ]),
                )
                .await
            }
            "get_spot_ledgers" => {
                const FIELDS: &[&str] = &[
                    "asset",
                    "aclass",
                    "start",
                    "end",
                    "ofs",
                    "without_count",
                    "with_cursor",
                    "cursor",
                    "rebase_multiplier",
                    "account_id",
                ];
                params.ensure_allowed(&[FIELDS, &["type", "refids", "quote"]].concat())?;
                require_cursor_mode(params)?;
                if let Some(body) = ledgers_json_body(params)? {
                    return self
                        .request(
                            crate::http::HttpMethod::Post,
                            KrakenAuth::Spot,
                            SPOT_LEDGERS,
                            params.only(&["account_id"]),
                            Some(body.to_string().into_bytes()),
                            true,
                        )
                        .await
                        .map(Some);
                }
                let mut query = params.only(FIELDS);
                push_optional(&mut query, "type", params.get("type"));
                self.private_post(KrakenAuth::Spot, SPOT_LEDGERS, query)
                    .await
            }
            "get_spot_trade_volume" => {
                params.ensure_allowed(&[
                    "pair",
                    "fee_schedule",
                    "rebase_multiplier",
                    "fee-info",
                ])?;
                let mut query = params.only(&["pair", "fee_schedule", "rebase_multiplier"]);
                push_optional(&mut query, "fee-info", params.get("fee-info"));
                self.private_post(KrakenAuth::Spot, SPOT_TRADE_VOLUME, query)
                    .await
            }
            "wallet_transfer_to_futures" => {
                self.dispatch_wallet_transfer_to_futures(method_name, params)
                    .await
            }
            "get_futures_accounts" => {
                params.ensure_allowed(&[])?;
                self.private_get(KrakenAuth::Futures, FUTURES_ACCOUNTS, Vec::new())
                    .await
            }
            "get_futures_open_positions" => {
                params.ensure_allowed(&[])?;
                self.private_get(KrakenAuth::Futures, FUTURES_OPEN_POSITIONS, Vec::new())
                    .await
            }
            "get_futures_fills" => {
                params.ensure_allowed(&["lastFillTime"])?;
                self.private_get(
                    KrakenAuth::Futures,
                    FUTURES_FILLS,
                    params.only(&["lastFillTime"]),
                )
                .await
            }
            "futures_wallet_transfer" => {
                self.dispatch_futures_wallet_transfer(method_name, params)
                    .await
            }
            "withdraw_futures_to_spot_wallet" => {
                self.dispatch_withdraw_futures_to_spot_wallet(method_name, params)
                    .await
            }
            _ => return Ok(None),
        };

        Ok(Some(result?))
    }
}

/// `refids`, `quote` and the list form of `asset` are JSON values, so a request with any of
/// them sends every parameter in a JSON body instead of a form.
fn ledgers_json_body(params: &KrakenParams) -> Result<Option<serde_json::Value>> {
    use super::params::invalid;
    use serde_json::{Value, json};
    let asset_list = params.get("asset").is_some_and(|v| v.starts_with('['));
    if !asset_list && params.get("refids").is_none() && params.get("quote").is_none() {
        return Ok(None);
    }
    let text = json!({"type": "string", "minLength": 1});
    let shapes = json!({
        "asset": {"type": "array", "minItems": 1, "items": {
            "type": "object", "required": ["asset", "aclass"], "additionalProperties": false,
            "properties": {"asset": text, "aclass": text},
        }},
        "refids": {"type": "array", "maxItems": 10, "items": {
            "type": "object", "required": ["type", "id"], "additionalProperties": false,
            "properties": {
                "type": {"type": "string", "enum": ["trade", "flexline"]},
                "id": {"type": "string", "minLength": 1, "maxLength": 100},
            },
        }},
        "quote": {
            "type": "object", "required": ["asset", "aclass"], "additionalProperties": false,
            "properties": {"asset": text, "aclass": {"type": "string", "enum": ["currency"]}},
        },
    });
    let mut body = json!({});
    for key in [
        "asset",
        "aclass",
        "type",
        "start",
        "end",
        "ofs",
        "without_count",
        "with_cursor",
        "cursor",
        "rebase_multiplier",
        "refids",
        "quote",
    ] {
        let Some(raw) = params.get(key) else {
            continue;
        };
        body[key] = match key {
            "refids" | "quote" => parse_shape(raw, &shapes[key], key)?,
            "asset" if asset_list => parse_shape(raw, &shapes[key], key)?,
            // A bound is a Unix timestamp or a ledger ID.
            "start" | "end" => raw
                .parse::<i64>()
                .map_or_else(|_| Value::from(raw), Value::from),
            "ofs" => raw
                .parse::<u64>()
                .map_err(|_| invalid("ofs must be a nonnegative integer"))?
                .into(),
            "without_count" | "with_cursor" => raw
                .parse::<bool>()
                .map_err(|_| invalid(format!("{key} must be true or false")))?
                .into(),
            _ => raw.into(),
        };
    }
    Ok(Some(body))
}

fn parse_shape(raw: &str, shape: &serde_json::Value, key: &str) -> Result<serde_json::Value> {
    let value = serde_json::from_str(raw)
        .map_err(|_| super::params::invalid(format!("{key} must be valid JSON")))?;
    crate::exchanges::schema::validate(&value, shape, key)?;
    Ok(value)
}

pub(in crate::exchanges::kraken) fn push_lowercase(
    query: &mut Vec<(String, String)>,
    key: &str,
    value: Option<&str>,
) {
    if let Some(value) = value {
        query.push((key.to_string(), value.to_lowercase()));
    }
}
