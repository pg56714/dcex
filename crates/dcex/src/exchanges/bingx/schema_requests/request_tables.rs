//! Request tables from the official BingX documentation.
use crate::exchanges::bingx::{BingxClient, params::BingxParams};
use crate::{Result, exchange::ValidatedResponse, http::HttpMethod};
use serde::Deserialize;
use serde_json::Value;
use std::sync::OnceLock;

use crate::exchanges::schema::Field;
#[derive(Deserialize)]
struct Endpoint {
    name: String,
    method: String,
    path: String,
    signed: bool,
    scoped: bool,
    fields: Vec<Field>,
}
use crate::exchanges::bingx::params::{self, invalid};
impl BingxClient {
    pub(in crate::exchanges::bingx) async fn catalog_request(
        &self,
        name: &str,
        p: &BingxParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        match crate::exchanges::schema::fund_domain(name) {
            Some(crate::exchanges::schema::FundDomain::Withdrawals) => {
                self.withdrawals_catalog_request(name, p, public).await
            }
            Some(crate::exchanges::schema::FundDomain::Transfers) => {
                self.transfers_catalog_request(name, p, public).await
            }
            None => self.catalog_request_transport(name, p, public).await,
        }
    }

    pub(in crate::exchanges::bingx) async fn catalog_request_transport(
        &self,
        name: &str,
        p: &BingxParams,
        public: bool,
    ) -> Result<Option<ValidatedResponse>> {
        static ENDPOINTS: OnceLock<Vec<Endpoint>> = OnceLock::new();
        let endpoints = ENDPOINTS.get_or_init(load_schemas);
        let Some(e) = endpoints
            .iter()
            .find(|e| e.name == name && e.signed != public)
        else {
            return Ok(None);
        };
        let mut allowed: Vec<&str> = e.fields.iter().map(|f| f.name.as_str()).collect();
        if e.scoped {
            allowed.push("all_symbols");
            let symbol = p.get("symbol").is_some_and(|s| !s.trim().is_empty());
            let all = p.get("all_symbols") == Some("true");
            if symbol == all {
                return Err(invalid("provide a symbol or all_symbols=true exclusively"));
            }
        }
        p.ensure_allowed(&allowed)?;
        for f in &e.fields {
            let Some(value) = p.get(&f.name) else {
                if f.required {
                    return Err(invalid(format!("{} is required", f.name)));
                }
                continue;
            };
            if value.trim().is_empty() {
                return Err(invalid(format!("{} cannot be empty", f.name)));
            }
            f.encode(value)?;
        }
        documented_ranges(name, p)?;
        let method = match e.method.as_str() {
            "GET" => HttpMethod::Get,
            "POST" => HttpMethod::Post,
            "DELETE" => HttpMethod::Delete,
            _ => return Err(invalid("unsupported method")),
        };
        let fields: Vec<&str> = e.fields.iter().map(|f| f.name.as_str()).collect();
        if e.path.starts_with("/api/lindorm/") {
            let mut body = serde_json::Map::new();
            for field in &e.fields {
                if matches!(field.name.as_str(), "access_token" | "proxy_user") {
                    continue;
                }
                if let Some(value) = p.get(&field.name) {
                    body.insert(
                        field.name.clone(),
                        if field.kind == "int" {
                            value
                                .parse::<i64>()
                                .map(Value::from)
                                .map_err(|_| invalid("invalid integer"))?
                        } else {
                            Value::from(value)
                        },
                    );
                }
            }
            return self
                .lindorm_request(
                    &e.path,
                    Value::Object(body),
                    vec![
                        ("access_token".into(), p.required("access_token")?.into()),
                        ("proxy_user".into(), p.required("proxy_user")?.into()),
                    ],
                )
                .await
                .map(Some);
        }
        self.request(
            method,
            e.path.clone(),
            p.only(&fields),
            e.signed,
            vec![],
            None,
        )
        .await
        .map(Some)
    }
}

/// Paging and time rules each catalog route's own docs state. The schema routes' shared limits
/// do not apply here: Wealth's dual-currency asset list pages from 0, and the copy trading and
/// market data routes give recvWindow no range.
fn documented_ranges(name: &str, p: &BingxParams) -> Result<()> {
    // (lowest pageIndex where documented, largest pageSize)
    let paging = match name {
        "get_agent_v2_reward_commission_data_list"
        | "get_agent_v1_reward_third_commission_data_list"
        | "get_agent_v1_asset_deposit_detail_list"
        | "get_agent_v1_reward_channel_commission_list"
        | "get_activity_v1_get_public_activity_list"
        | "get_activity_v1_get_activity_list"
        | "get_copy_trading_v1_p_futures_profit_detail"
        | "get_copy_trading_v1_spot_profit_detail"
        | "get_copy_trading_v1_spot_history_order" => Some((Some(1), 100)),
        "get_agent_v1_account_invite_account_list" => Some((Some(1), 200)),
        "get_agent_v1_asset_partner_data" | "get_agent_v1_commission_data_list_referral_code" => {
            Some((None, 200))
        }
        "post_wealth_v1_product_dual_currency_invest_asset_list" => Some((Some(0), 20)),
        _ => None,
    };
    let number = |key: &str| {
        p.get(key)
            .map(|value| {
                value
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| invalid(format!("{key} must be a non-negative integer")))
            })
            .transpose()
    };
    if let Some((first_page, max_size)) = paging {
        if let (Some(first), Some(index)) = (first_page, number("pageIndex")?)
            && index < first
        {
            return Err(invalid(format!("pageIndex starts at {first}")));
        }
        if number("pageSize")?.is_some_and(|size| !(1..=max_size).contains(&size)) {
            return Err(invalid(format!("pageSize must be 1..{max_size}")));
        }
    }
    let (start, end) = (number("startTime")?, number("endTime")?);
    match name {
        // Millisecond window of at most 30 days.
        "get_agent_v1_account_invite_account_list" => {
            if let (Some(start), Some(end)) = (start, end)
                && (end < start || end - start > 30 * 86_400_000)
            {
                return Err(invalid(
                    "startTime..endTime must be ordered and at most 30 days",
                ));
            }
        }
        "get_agent_v1_reward_channel_commission_list" => {
            if let (Some(start), Some(end)) = (start, end)
                && end < start
            {
                return Err(invalid("endTime must not be before startTime"));
            }
        }
        // Swap account docs: profitStatus PROFIT or LOSS, recvWindow at most 60000 ms.
        "get_swap_v1_user_position_share_templates" => {
            params::validate_enum(p, "profitStatus", &["PROFIT", "LOSS"])?;
            params::validate_u64_range(p, "recvWindow", 1, 60_000)?;
        }
        "get_swap_v1_user_position_share_data" => params::validate_position_share(p)?,
        _ => {}
    }
    Ok(())
}

fn load_schemas() -> Vec<Endpoint> {
    [
        include_str!("../schemas/affiliate.json"),
        include_str!("../schemas/market.json"),
        include_str!("../schemas/copy_trading.json"),
        include_str!("../schemas/earn.json"),
        include_str!("../schemas/deposits.json"),
        include_str!("../schemas/announcements.json"),
        include_str!("../schemas/account.json"),
    ]
    .into_iter()
    .flat_map(|raw| serde_json::from_str::<Vec<Endpoint>>(raw).expect("checked endpoint schemas"))
    .collect()
}
