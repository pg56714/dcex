//! MEXC Broker API (https://www.mexc.com/api-docs/broker/endpoints/).
//!
//! The routes and field types are in `schemas/broker.json` and go through the shared field
//! schema transport. The pages label POST/DELETE business fields "Body Request Parameter";
//! like the other spot-v3 POST/DELETE routes they are sent in the signed query.
use crate::Result;
use crate::exchanges::mexc::params::{
    MexcParams, invalid, validate_client_tran_id, validate_enum, validate_u64_range,
};

/// Broker Enum Values page: fromAccountType and toAccountType.
const ACCOUNT_TYPES: &[&str] = &["SPOT", "FUTURES"];

/// Broker Enum Values page: Permission.
const PERMISSIONS: &[&str] = &[
    "SPOT_ACCOUNT_READ",
    "SPOT_ACCOUNT_WRITE",
    "SPOT_DEAL_READ",
    "SPOT_DEAL_WRITE",
    "CONTRACT_ACCOUNT_READ",
    "CONTRACT_ACCOUNT_WRITE",
    "CONTRACT_DEAL_READ",
    "CONTRACT_DEAL_WRITE",
    "SPOT_WITHDRAW_READ",
    "SPOT_WITHDRAW_WRITE",
    "SPOT_TRANSFER_READ",
    "SPOT_TRANSFER_WRITE",
    "SPOT_DEPOSIT_READ",
    "SPOT_DEPOSIT_WRITE",
];

/// Create an APIKey for a Sub-account: "Support up to 20 addresses".
const MAX_IP_ADDRESSES: usize = 20;

/// The documented value rules of the Broker pages, checked before anything is sent.
pub(super) fn validate_broker_fields(name: &str, p: &MexcParams) -> Result<()> {
    validate_u64_range(p, "page", 1, u64::MAX)?;
    validate_u64_range(p, "pageSize", 1, u64::MAX)?;
    let max_limit = match name {
        "get_broker_sub_accounts" => 200,
        "get_broker_universal_transfer_history" => 500,
        // The deposit history pages give defaults (20 and 100) but no maximum.
        _ => u64::MAX,
    };
    validate_u64_range(p, "limit", 1, max_limit)?;
    // Deposit status: 1 (SMALL) to 12 (COMPLETED).
    validate_u64_range(p, "status", 1, 12)?;
    if let (Some(Ok(start)), Some(Ok(end))) = (
        p.get("startTime").map(str::parse::<u64>),
        p.get("endTime").map(str::parse::<u64>),
    ) && start > end
    {
        return Err(invalid("startTime must not be after endTime"));
    }
    validate_enum(p, "fromAccountType", ACCOUNT_TYPES)?;
    validate_enum(p, "toAccountType", ACCOUNT_TYPES)?;
    validate_client_tran_id(p)?;
    if let Some(permissions) = p.get("permissions") {
        for permission in permissions.split(',') {
            if !PERMISSIONS.contains(&permission) {
                return Err(invalid(format!(
                    "permissions takes comma-separated Broker permissions; got {permission:?}"
                )));
            }
        }
    }
    if let Some(ip) = p.get("ip") {
        let addresses: Vec<&str> = ip.split(',').collect();
        if addresses.iter().any(|address| address.trim().is_empty()) {
            return Err(invalid(
                "ip takes comma-separated addresses without empty items",
            ));
        }
        if addresses.len() > MAX_IP_ADDRESSES {
            return Err(invalid(format!(
                "ip takes at most {MAX_IP_ADDRESSES} addresses"
            )));
        }
    }
    // The password is an MD5 digest; the message never repeats the value.
    if let Some(password) = p.get("password")
        && !(password.len() == 32 && password.chars().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(invalid(
            "password must be the 32-digit hexadecimal MD5 digest of the password",
        ));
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
            create_broker_sub_account(sub_account => "subAccount", note => "note"),
            get_broker_sub_accounts(),
            get_broker_sub_account_status(sub_account => "subAccount"),
            create_broker_sub_account_api_key(sub_account => "subAccount", permissions => "permissions", note => "note"),
            get_broker_sub_account_api_keys(sub_account => "subAccount"),
            delete_broker_sub_account_api_key(sub_account => "subAccount", api_key => "apiKey"),
            create_broker_sub_account_deposit_address(coin => "coin", network => "network"),
            get_broker_sub_account_deposit_address(coin => "coin"),
            get_broker_sub_account_deposit_history(),
            get_broker_all_sub_account_deposit_history(),
            enable_broker_sub_account_futures(sub_account => "subAccount"),
            get_broker_rebate_history(),
        ];
    }
}
