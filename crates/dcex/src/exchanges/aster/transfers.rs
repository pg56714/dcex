//! Fund movement and batch request implementations.

mod client_operations {
    use crate::exchange::ValidatedResponse;
    use crate::exchanges::aster::client::*;

    use crate::exchanges::aster::signing::{encode_params, sign_message};
    use crate::http::HttpMethod;

    use crate::{DcexError, Result};

    impl AsterClient {
        /// Transfers within one master/sub-account family using the approved agent.
        /// Not verified live: the official V3 parameter table specifies `signer`, but
        /// its generic signing template also includes `user`. This implementation
        /// follows the endpoint table pending an authoritative signed example.
        /// https://github.com/asterdex/api-docs/blob/master/V3(Recommended)/EN/aster-finance-futures-api-v3.md
        pub(in crate::exchanges::aster) async fn sub_account_transfer(
            &self,
            params: &crate::exchanges::aster::params::AsterParams,
        ) -> Result<ValidatedResponse> {
            let signer = self.signer_address.as_deref().ok_or_else(|| {
                DcexError::InvalidInput(
                    "Aster sub-account transfers require an approved signer.".into(),
                )
            })?;
            let key = self.private_key.as_ref().ok_or_else(|| {
                DcexError::InvalidInput(
                    "Aster sub-account transfers require the signer private key.".into(),
                )
            })?;
            let mut pairs = params.only(&["toAccountAddress", "asset", "amount", "kindType"]);
            pairs.push(("nonce".into(), self.next_nonce()?.to_string()));
            pairs.push(("signer".into(), signer.into()));
            pairs.extend(params.only(&["fromAccountAddress"]));
            let signature = sign_message(&encode_params(&pairs), key)?;
            pairs.push(("signature".into(), signature));
            // Already signed in this endpoint's specified field order.
            self.request(
                HttpMethod::Post,
                AsterMarket::Futures,
                "/fapi/v3/subAccountTransfer",
                pairs,
                false,
            )
            .await
        }
    }
}

mod wrappers {
    use crate::exchanges::aster::AsterClient;
    crate::exchanges::impl_exchange_method_wrappers! {
     @extend; AsterClient;
     public [

     ];
     private [
    transfer_sub_account(
                to_account_address => "toAccountAddress",
                asset => "asset",
                amount => "amount",
                kind_type => "kindType"
            ),
    transfer_spot_futures(
                amount => "amount",
                asset => "asset",
                client_tran_id => "clientTranId",
                kind_type => "kindType"
            ),
    create_prediction_asset_wallet_transfer(
                amount => "amount",
                asset => "asset",
                client_tran_id => "clientTranId",
                kind_type => "kindType"
            )
     ];
    }
}

mod fund_dispatch {
    use crate::Result;
    use crate::exchange::ValidatedResponse;
    use crate::http::HttpMethod;

    use super::super::client::{AsterClient, AsterMarket};
    use super::super::endpoints::*;
    use super::super::params::AsterParams;

    impl AsterClient {
        pub(in crate::exchanges::aster) async fn dispatch_transfer_spot_futures(
            &self,
            params: &AsterParams,
        ) -> Result<ValidatedResponse> {
            let market = params.get("market").unwrap_or("spot").to_ascii_lowercase();
            let (market, path) = match market.as_str() {
                "spot" => (AsterMarket::Spot, SPOT_TRANSFER),
                "futures" => (AsterMarket::Futures, FUTURES_TRANSFER),
                _ => unreachable!("validated Aster transfer market"),
            };
            self.signed(
                HttpMethod::Post,
                market,
                path,
                params.only(&["amount", "asset", "clientTranId", "kindType"]),
            )
            .await
        }
    }
}

impl super::client::AsterClient {
    pub(in crate::exchanges::aster) async fn transfers_prediction_dispatch(
        &self,
        name: &str,
        p: &super::params::AsterParams,
        public: bool,
    ) -> crate::Result<Option<crate::exchange::ValidatedResponse>> {
        self.prediction_dispatch_transport(name, p, public).await
    }
}

mod chain_dispatch {
    use std::collections::HashSet;

    use serde_json::Value;

    use crate::exchange::ValidatedResponse;
    use crate::exchanges::aster::params::{AsterParams, invalid};
    use crate::exchanges::aster::{AsterClient, AsterMarket};
    use crate::http::HttpMethod;
    use crate::{DcexError, Result};

    const BATCH_TRANSFER: &str = "/aster-chain/v3/batch-transfer";
    const BATCH_TRANSFER_HISTORY: &str = "/aster-chain/v3/batch-transfer/history";
    const HISTORY_FIELDS: [&str; 6] = [
        "clientTranId",
        "status",
        "startTime",
        "endTime",
        "page",
        "limit",
    ];
    // The order Aster's batch-transfer demo signs and sends.
    const BATCH_FIELDS: [&str; 5] = ["clientTranId", "items", "nonce", "user", "signature"];
    const ITEM_FIELDS: [&str; 4] = ["toAddress", "asset", "amount", "transferChainId"];

    impl AsterClient {
        /// Aster Chain batch transfers, following asterdex/API-demo futures-v3-demo
        /// 101_batchTransfer.js and 102_batchTransferHistory.js.
        pub(in crate::exchanges::aster) async fn chain_private_request(
            &self,
            name: &str,
            p: &AsterParams,
        ) -> Result<Option<ValidatedResponse>> {
            match name {
                // Signed by the API signer with the futures V3 contract (user, signer, nonce).
                "get_chain_batch_transfer_history" => {
                    p.ensure_allowed(&HISTORY_FIELDS, &[])?;
                    p.optional_one_of("status", &["I", "P", "S", "F", "M"])?;
                    p.optional_u64_range("page", 1, u64::MAX)?;
                    p.optional_u64_range("limit", 1, 100)?;
                    p.ensure_max_time_span("startTime", "endTime", 31 * 24 * 60 * 60 * 1000)?;
                    self.request(
                        HttpMethod::Get,
                        AsterMarket::Futures,
                        BATCH_TRANSFER_HISTORY,
                        p.only(&HISTORY_FIELDS),
                        true,
                    )
                    .await
                    .map(Some)
                }
                // Signed by the user's main wallet, so it is forwarded without agent auth.
                "create_chain_batch_transfer_signed" => {
                    p.ensure_allowed(&BATCH_FIELDS, &[])?;
                    let client_tran_id = p.required("clientTranId")?;
                    if !(20..=64).contains(&client_tran_id.chars().count()) {
                        return Err(invalid("clientTranId requires 20 to 64 characters"));
                    }
                    validate_items(p.required("items")?)?;
                    p.required_u64_range("nonce", 1, u64::MAX)?;
                    if !is_evm_address(p.required("user")?) {
                        return Err(invalid("user requires an EVM wallet address"));
                    }
                    let signature = p.required("signature")?;
                    if !signature.strip_prefix("0x").is_some_and(|hex| {
                        hex.len() == 130 && hex.bytes().all(|b| b.is_ascii_hexdigit())
                    }) {
                        return Err(invalid(
                            "signature requires a 65-byte 0x-prefixed EIP-712 signature",
                        ));
                    }
                    let params = BATCH_FIELDS
                        .iter()
                        .map(|key| Ok(((*key).to_string(), p.required(key)?.to_string())))
                        .collect::<Result<Vec<_>>>()?;
                    self.request(
                        HttpMethod::Post,
                        AsterMarket::Futures,
                        BATCH_TRANSFER,
                        params,
                        false,
                    )
                    .await
                    .map(Some)
                }
                _ => Ok(None),
            }
        }
    }

    fn is_evm_address(value: &str) -> bool {
        value
            .strip_prefix("0x")
            .is_some_and(|hex| hex.len() == 40 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    fn validate_items(raw: &str) -> Result<()> {
        let items: Vec<Value> = serde_json::from_str(raw)
            .map_err(|_| invalid("items requires a JSON array of transfer objects"))?;
        if items.is_empty() || items.len() > 10 {
            return Err(invalid("items requires 1 to 10 transfers"));
        }
        let mut seen = HashSet::new();
        for item in &items {
            let object = item
                .as_object()
                .ok_or_else(|| invalid("each transfer item must be an object"))?;
            if let Some(key) = object
                .keys()
                .find(|key| !ITEM_FIELDS.contains(&key.as_str()))
            {
                return Err(DcexError::InvalidInput(format!(
                    "unsupported Aster transfer item field: {key}"
                )));
            }
            let text = |key: &str| {
                object
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            };
            let address = text("toAddress").ok_or_else(|| invalid("toAddress is required"))?;
            if !is_evm_address(address) {
                return Err(invalid("toAddress requires an EVM wallet address"));
            }
            let asset = text("asset").ok_or_else(|| invalid("asset is required"))?;
            let amount = object
                .get("amount")
                .ok_or_else(|| invalid("amount is required"))?
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid("amount requires a positive decimal string"))?;
            if !crate::common::is_positive_plain_decimal(amount)
                || amount
                    .split_once('.')
                    .is_some_and(|(_, fraction)| fraction.len() > 8)
            {
                return Err(invalid(
                    "amount requires a positive decimal string with at most 8 decimal places",
                ));
            }
            if object
                .get("transferChainId")
                .is_some_and(|value| !value.is_u64())
            {
                return Err(invalid("transferChainId requires an unsigned integer"));
            }
            if !seen.insert((address.to_ascii_lowercase(), asset.to_ascii_uppercase())) {
                return Err(invalid(
                    "each toAddress and asset pair may appear only once",
                ));
            }
        }
        Ok(())
    }
}
