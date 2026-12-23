pub(in crate::exchanges::bitget) use serde_json::Value;

pub(in crate::exchanges::bitget) use crate::Result;
pub(in crate::exchanges::bitget) use crate::exchange::ValidatedResponse;

pub(in crate::exchanges::bitget) use super::client::BitgetClient;
pub(in crate::exchanges::bitget) use super::endpoints::*;
pub(in crate::exchanges::bitget) use super::params::BitgetParams;

impl BitgetClient {
    pub(super) async fn account_private_request(
        &self,
        method_name: &str,
        params: &BitgetParams,
    ) -> Result<Option<ValidatedResponse>> {
        let result = match method_name {
            "get_uta_account_assets" => {
                params.ensure_allowed(&[], false)?;
                self.get_private(UTA_ACCOUNT_ASSETS, Vec::new()).await
            }
            "get_reality_orderbook" => {
                params.ensure_allowed(
                    &[
                        "product_symbol",
                        "productType",
                        "marginCoin",
                        "marginMode",
                        "granularity",
                        "category",
                    ],
                    false,
                )?;
                let mut query = Vec::new();
                self.push_required_product_symbol(&mut query, params)?;
                self.get_private(REALITY_ORDERBOOK, query).await
            }
            "get_reality_fills" => {
                params.ensure_allowed(
                    &["limit", "product_symbol", "category", "productType"],
                    false,
                )?;
                if let Some(limit) = params.get("limit")
                    && !limit
                        .parse::<u16>()
                        .is_ok_and(|value| (1..=100).contains(&value))
                {
                    return Err(crate::DcexError::InvalidInput(
                        "Bitget Reality fills limit must be between 1 and 100.".to_string(),
                    ));
                }
                let mut query = params.only(&["limit"]);
                self.push_required_product_symbol(&mut query, params)?;
                self.get_private(REALITY_FILLS, query).await
            }
            "get_uta_account_info" => {
                params.ensure_allowed(&[], false)?;
                self.get_private(UTA_ACCOUNT_INFO, Vec::new()).await
            }
            "get_uta_all_fee_rates" => {
                params.ensure_allowed(
                    &["category", "symbol", "productType", "product_symbol"],
                    false,
                )?;
                params.required("category")?;
                let mut query = params.only(&["category"]);
                self.push_uta_symbol(&mut query, params)?;
                self.get_private(UTA_ALL_FEE_RATES, query).await
            }
            "get_uta_loan_data" => {
                params.ensure_allowed(&[], false)?;
                self.get_private(UTA_LOAN_DATA, Vec::new()).await
            }
            "get_uta_collateral_type" => {
                params.ensure_allowed(&[], false)?;
                self.get_private(UTA_COLLATERAL_TYPE, Vec::new()).await
            }
            "get_uta_custom_collateral_coins" => {
                params.ensure_allowed(&[], false)?;
                self.get_private(UTA_CUSTOM_COLLATERAL_COINS, Vec::new())
                    .await
            }
            "get_uta_pre_set_leverage" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "marginMode",
                        "coin",
                        "leverage",
                        "longLeverage",
                        "shortLeverage",
                        "symbol",
                        "productType",
                        "product_symbol",
                    ],
                    false,
                )?;
                params.required("category")?;
                params.required("marginMode")?;
                let mut query = params.only(&[
                    "category",
                    "coin",
                    "marginMode",
                    "leverage",
                    "longLeverage",
                    "shortLeverage",
                ]);
                self.push_uta_symbol(&mut query, params)?;
                self.get_private(UTA_PRE_SET_LEVERAGE, query).await
            }
            "set_uta_leverage" => {
                params.ensure_allowed(
                    &[
                        "category",
                        "leverage",
                        "coin",
                        "posSide",
                        "marginMode",
                        "longLeverage",
                        "shortLeverage",
                        "symbol",
                        "productType",
                        "product_symbol",
                    ],
                    false,
                )?;
                params.required("category")?;
                // Isolated hedge mode sets longLeverage and shortLeverage instead of leverage.
                if ["leverage", "longLeverage", "shortLeverage"]
                    .iter()
                    .all(|key| params.get(key).is_none())
                {
                    return Err(crate::DcexError::InvalidInput(
                        "leverage, longLeverage or shortLeverage is required".into(),
                    ));
                }
                let mut body = params.body(&[
                    "category",
                    "leverage",
                    "coin",
                    "posSide",
                    "marginMode",
                    "longLeverage",
                    "shortLeverage",
                ]);
                self.insert_uta_symbol(&mut body, params)?;
                self.post_private(UTA_SET_LEVERAGE, Value::Object(body))
                    .await
            }
            "set_uta_hold_mode" => {
                params.ensure_allowed(&["holdMode"], false)?;
                params.required("holdMode")?;
                self.post_private(UTA_SET_HOLD_MODE, Value::Object(params.body(&["holdMode"])))
                    .await
            }

            _ => return Ok(None),
        };
        Ok(Some(result?))
    }
}
