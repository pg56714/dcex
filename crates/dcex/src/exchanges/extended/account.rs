use crate::exchange::ValidatedResponse;
use crate::{DcexError, Result};
use serde_json::Value;

use super::client::ExtendedClient;
use super::endpoints::*;
use super::params::ExtendedParams;

impl ExtendedClient {
    pub(super) async fn account_private_request(
        &self,
        method_name: &str,
        params: &ExtendedParams,
    ) -> Result<Option<ValidatedResponse>> {
        let response = match method_name {
            "create_withdrawal_signed" => self.create_withdrawal_signed_request(params).await,
            "get_affiliate_data" | "get_referral_status" | "get_referral_links" => {
                params.ensure_allowed(&[], &[])?;
                let path = match method_name {
                    "get_affiliate_data" => REFERRAL_AFFILIATE,
                    "get_referral_status" => REFERRAL_STATUS,
                    _ => REFERRAL_LINKS,
                };
                self.private_get(path, Vec::new()).await
            }
            "get_referral_dashboard" => {
                params.ensure_allowed(&["period"], &[])?;
                params.required_one_of("period", REFERRAL_PERIODS)?;
                self.private_get(REFERRAL_DASHBOARD, params.only(&["period"]))
                    .await
            }
            "export_referral_rebates_by_period"
            | "export_referral_rebates_by_user"
            | "export_referral_rebates_by_subaffiliate"
            | "export_referral_rebates_by_link" => {
                self.export_referral_rebates(method_name, params).await
            }
            "use_referral_code" => {
                params.ensure_allowed(&["code"], &[])?;
                let body = serde_json::json!({"code": params.required("code")?});
                self.private_post_value(REFERRAL_USE, body, Vec::new())
                    .await
            }
            "create_referral_code" | "update_referral_code" => {
                // Create requires id and isDefault and takes label and hiddenAtUi; update
                // requires id, isDefault and hiddenAtUi.
                let create = method_name == "create_referral_code";
                let allowed: &[&str] = if create {
                    &["id", "isDefault", "label", "hiddenAtUi"]
                } else {
                    &["id", "isDefault", "hiddenAtUi"]
                };
                params.ensure_allowed(allowed, &[])?;
                let mut body = serde_json::Map::new();
                body.insert("id".into(), Value::String(params.required("id")?.into()));
                if let Some(label) = params.get("label") {
                    body.insert("label".into(), Value::String(label.into()));
                }
                for key in ["isDefault", "hiddenAtUi"] {
                    let raw = if create && key == "hiddenAtUi" {
                        params.get(key)
                    } else {
                        Some(params.required(key)?)
                    };
                    if let Some(raw) = raw {
                        body.insert(
                            key.into(),
                            Value::Bool(raw.parse::<bool>().map_err(|_| {
                                DcexError::InvalidInput(format!("{key} must be a boolean"))
                            })?),
                        );
                    }
                }
                if create {
                    self.private_post_value(REFERRALS, Value::Object(body), Vec::new())
                        .await
                } else {
                    self.private_put_value(REFERRALS, Value::Object(body)).await
                }
            }
            "get_account_details" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(ACCOUNT_INFO, Vec::new()).await
            }
            "get_sub_accounts" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(ACCOUNTS, Vec::new()).await
            }
            "get_balance" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(BALANCE, Vec::new()).await
            }
            "get_asset_operations" => {
                params.ensure_allowed(
                    &[
                        "accountId",
                        "id",
                        "type",
                        "status",
                        "startTime",
                        "endTime",
                        "cursor",
                        "limit",
                    ],
                    &["accountId", "type", "status"],
                )?;
                params.repeated_one_of(
                    "type",
                    &[
                        "DEPOSIT",
                        "CLAIM",
                        "TRANSFER",
                        "WITHDRAWAL",
                        "VAULT_DEPOSIT",
                        "VAULT_WITHDRAWAL",
                        "VAULT_SHARES_LIQUIDATION",
                        "BUILDER_REBATE",
                    ],
                )?;
                params.repeated_one_of(
                    "status",
                    &["CREATED", "IN_PROGRESS", "COMPLETED", "REJECTED"],
                )?;
                params.repeated_u64_range("accountId", 1, u64::MAX)?;
                params.optional_u64_range("startTime", 0, u64::MAX)?;
                params.optional_u64_range("endTime", 0, u64::MAX)?;
                params.ensure_time_order("startTime", "endTime")?;
                params.optional_u64_range("cursor", 0, u64::MAX)?;
                params.optional_u64_range("limit", 1, u64::MAX)?;
                self.private_get(
                    ASSET_OPERATIONS,
                    params.only(&[
                        "accountId",
                        "id",
                        "type",
                        "status",
                        "startTime",
                        "endTime",
                        "cursor",
                        "limit",
                    ]),
                )
                .await
            }
            "submit_internal_transfer" => self.dispatch_submit_internal_transfer(params).await,
            "get_account_health" => {
                params.ensure_allowed(&["accountId"], &["accountId"])?;
                params.repeated_u64_range("accountId", 1, u64::MAX)?;
                if params.only(&["accountId"]).is_empty() {
                    return Err(crate::DcexError::InvalidInput(
                        "Extended accountId is required for account health".into(),
                    ));
                }
                self.private_get(ACCOUNT_HEALTH, params.only(&["accountId"]))
                    .await
            }
            "get_spot_balances" => {
                params.ensure_allowed(&["accountId"], &["accountId"])?;
                params.repeated_u64_range("accountId", 1, u64::MAX)?;
                self.private_get(SPOT_BALANCES, params.only(&["accountId"]))
                    .await
            }
            "get_positions" => {
                params.ensure_allowed(&["market", "side"], &["market"])?;
                params.optional_one_of("side", &["LONG", "SHORT"])?;
                self.private_get(POSITIONS, params.only(&["market", "side"]))
                    .await
            }
            "get_positions_history" => {
                validate_history_params(params, &["market", "side", "cursor", "limit"])?;
                params.optional_one_of("side", &["LONG", "SHORT"])?;
                self.private_get(
                    POSITIONS_HISTORY,
                    params.only(&["market", "side", "cursor", "limit"]),
                )
                .await
            }
            "get_trades_history" => {
                validate_history_params(
                    params,
                    &["market", "type", "side", "endTime", "cursor", "limit"],
                )?;
                params.optional_u64_range("endTime", 0, u64::MAX)?;
                params.optional_one_of("type", &["TRADE", "LIQUIDATION", "DELEVERAGE"])?;
                params.optional_one_of("side", &["BUY", "SELL"])?;
                self.private_get(
                    FILLS,
                    params.only(&["market", "type", "side", "endTime", "cursor", "limit"]),
                )
                .await
            }
            "get_funding_payments" => {
                validate_history_params(
                    params,
                    &["market", "side", "startTime", "cursor", "limit"],
                )?;
                params.optional_one_of("side", &["LONG", "SHORT"])?;
                params.optional_u64_range("startTime", 0, u64::MAX)?;
                self.private_get(
                    FUNDING_PAYMENTS,
                    params.only(&["market", "side", "startTime", "cursor", "limit"]),
                )
                .await
            }
            "get_leverage" => {
                params.ensure_allowed(&["market"], &["market"])?;
                self.private_get(LEVERAGE, params.only(&["market"])).await
            }
            "update_leverage" => {
                params.ensure_allowed(&["market", "leverage"], &[])?;
                params.required_positive_decimal("leverage")?;
                let body = serde_json::json!({
                    "market": params.required("market")?,
                    "leverage": params.required("leverage")?,
                });
                self.private_patch_value(LEVERAGE, body, Vec::new()).await
            }
            "get_fees" => {
                params.ensure_allowed(&["market", "builderId"], &["market"])?;
                params.optional_u64_range("builderId", 1, u64::MAX)?;
                self.private_get(FEES, params.only(&["market", "builderId"]))
                    .await
            }
            "get_rebates" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(REBATES, Vec::new()).await
            }
            "get_builder_dashboard" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(BUILDER_DASHBOARD, Vec::new()).await
            }
            "get_builder_trades" => {
                params.ensure_allowed(&["cursor", "limit"], &[])?;
                params.optional_u64_range("cursor", 0, u64::MAX)?;
                // Extended caps larger limits at 1000 instead of rejecting them.
                params.optional_u64_range("limit", 1, u64::MAX)?;
                self.private_get(BUILDER_TRADES, params.only(&["cursor", "limit"]))
                    .await
            }
            "get_bridge_config" => {
                params.ensure_allowed(&[], &[])?;
                self.private_get(BRIDGE_CONFIG, Vec::new()).await
            }
            "commit_bridge_quote" => self.commit_bridge_quote_request(params).await,
            "get_bridge_quote" => {
                params.ensure_allowed(
                    &["chainIn", "chainOut", "amount", "asset", "operation"],
                    &[],
                )?;
                params.optional_one_of("operation", &["DEPOSIT", "WITHDRAWAL"])?;
                params.required_positive_decimal("amount")?;
                let mut query = vec![
                    (
                        "chainIn".to_string(),
                        params.required("chainIn")?.to_string(),
                    ),
                    (
                        "chainOut".to_string(),
                        params.required("chainOut")?.to_string(),
                    ),
                    ("amount".to_string(), params.required("amount")?.to_string()),
                ];
                query.extend(params.only(&["asset", "operation"]));
                self.private_get(BRIDGE_QUOTE, query).await
            }
            _ => return Ok(None),
        }?;
        Ok(Some(response))
    }

    /// Referral rebate CSV exports, returned as a JSON string; `links` and `subaffiliates`
    /// repeat the key for each value.
    async fn export_referral_rebates(
        &self,
        method_name: &str,
        params: &ExtendedParams,
    ) -> Result<ValidatedResponse> {
        let (path, allowed): (&str, &[&str]) = match method_name {
            "export_referral_rebates_by_period" => (
                REFERRAL_REBATES_PERIOD_CSV,
                &["period", "granularity", "links", "subaffiliates"],
            ),
            "export_referral_rebates_by_user" => (
                REFERRAL_REBATES_USER_CSV,
                &["period", "links", "subaffiliates"],
            ),
            "export_referral_rebates_by_subaffiliate" => (
                REFERRAL_REBATES_SUBAFFILIATE_CSV,
                &["period", "subaffiliates"],
            ),
            _ => (REFERRAL_REBATES_LINK_CSV, &["period", "links"]),
        };
        params.ensure_allowed(allowed, &["links", "subaffiliates"])?;
        params.required_one_of("period", REFERRAL_PERIODS)?;
        if allowed.contains(&"granularity") {
            params.required_one_of("granularity", REFERRAL_GRANULARITIES)?;
        }
        params.repeated_u64_range("subaffiliates", 0, u64::MAX)?;
        // Extended answers 400 when the period and user exports get both filters.
        if params.get("links").is_some() && params.get("subaffiliates").is_some() {
            return Err(DcexError::InvalidInput(
                "Extended referral rebate exports take links or subaffiliates, not both".into(),
            ));
        }
        self.private_get_csv(path, params.only(allowed)).await
    }
}

fn validate_history_params(params: &ExtendedParams, allowed: &[&str]) -> Result<()> {
    params.ensure_allowed(allowed, &["market"])?;
    params.optional_u64_range("cursor", 0, u64::MAX)?;
    params.optional_u64_range("limit", 1, u64::MAX)
}
