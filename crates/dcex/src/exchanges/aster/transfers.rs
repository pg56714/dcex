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

    /// One Aster Chain route, signed and sent the way the asterdex/API-demo futures-v3-demo
    /// file named beside it in `ROUTES` signs and sends it.
    struct Route {
        name: &'static str,
        method: HttpMethod,
        path: &'static str,
        /// Every accepted field, in the order the demo signs and sends them.
        fields: &'static [&'static str],
        /// The fields that may be left out; every other field is required.
        optional: &'static [&'static str],
        /// The user's main wallet signs the whole form, `nonce` and `user` included, so it is
        /// forwarded unchanged. Otherwise the API signer signs it like a futures V3 request:
        /// these fields, then `nonce`, `user` and `signer`.
        wallet_signed: bool,
    }

    const fn agent(
        name: &'static str,
        method: HttpMethod,
        path: &'static str,
        fields: &'static [&'static str],
        optional: &'static [&'static str],
    ) -> Route {
        Route {
            name,
            method,
            path,
            fields,
            optional,
            wallet_signed: false,
        }
    }

    const fn wallet(
        name: &'static str,
        path: &'static str,
        fields: &'static [&'static str],
        optional: &'static [&'static str],
    ) -> Route {
        Route {
            name,
            method: HttpMethod::Post,
            path,
            fields,
            optional,
            wallet_signed: true,
        }
    }

    const HISTORY_FIELDS: &[&str] = &[
        "clientTranId",
        "status",
        "startTime",
        "endTime",
        "page",
        "limit",
    ];
    const WALLET_TRANSFER_FIELDS: &[&str] = &["asset", "amount", "clientTranId", "kindType"];
    const PERIOD_CODES: [&str; 5] = [
        "26_WEEKS",
        "52_WEEKS",
        "104_WEEKS",
        "156_WEEKS",
        "208_WEEKS",
    ];
    const ITEM_FIELDS: [&str; 4] = ["toAddress", "asset", "amount", "transferChainId"];

    const ROUTES: [Route; 21] = [
        // 101_batchTransfer.js
        wallet(
            "create_chain_batch_transfer_signed",
            "/aster-chain/v3/batch-transfer",
            &["clientTranId", "items", "nonce", "user", "signature"],
            &[],
        ),
        // 102_batchTransferHistory.js
        agent(
            "get_chain_batch_transfer_history",
            HttpMethod::Get,
            "/aster-chain/v3/batch-transfer/history",
            HISTORY_FIELDS,
            HISTORY_FIELDS,
        ),
        // 103_chainAccountStatus.js
        agent(
            "get_chain_account_status",
            HttpMethod::Get,
            "/aster-chain/v3/account/status",
            &[],
            &[],
        ),
        // 104_chainModifyAccountStatus.js
        agent(
            "set_chain_account_status",
            HttpMethod::Post,
            "/aster-chain/v3/account/modify-status",
            &["status"],
            &[],
        ),
        // 105_chainTransfer.js
        wallet(
            "create_chain_transfer_signed",
            "/aster-chain/v3/transfer",
            &[
                "asset",
                "amount",
                "toAddress",
                "clientTranId",
                "nonce",
                "user",
                "signature",
            ],
            &["clientTranId"],
        ),
        // 106_stakingAccountStatus.js, 107_myStaking.js and 108_claimableRewards.js
        agent(
            "get_chain_staking_account_status",
            HttpMethod::Get,
            "/aster-chain/v3/staking/stakeAccountStatus",
            &[],
            &[],
        ),
        agent(
            "get_chain_my_staking",
            HttpMethod::Get,
            "/aster-chain/v3/staking/myStaking",
            &[],
            &[],
        ),
        agent(
            "get_chain_claimable_rewards",
            HttpMethod::Get,
            "/aster-chain/v3/staking/claimableRewards",
            &[],
            &[],
        ),
        // 109_stakingCreate.js to 112_stakingClaimRewards.js
        wallet(
            "create_chain_staking_signed",
            "/aster-chain/v3/staking/create",
            &[
                "validatorAddress",
                "stakeAmount",
                "periodCode",
                "nonce",
                "user",
                "signature",
            ],
            &[],
        ),
        wallet(
            "deposit_chain_stake_signed",
            "/aster-chain/v3/staking/deposit",
            &[
                "validatorAddress",
                "stakeAmount",
                "nonce",
                "user",
                "signature",
            ],
            &[],
        ),
        wallet(
            "update_chain_staking_lock_period_signed",
            "/aster-chain/v3/staking/updateLockPeriod",
            &["periodCode", "nonce", "user", "signature"],
            &[],
        ),
        wallet(
            "claim_chain_staking_rewards_signed",
            "/aster-chain/v3/staking/claimRewards",
            &["requestedAmount", "nonce", "user", "signature"],
            &[],
        ),
        // 114_userDepositAddress.js
        agent(
            "get_chain_spot_deposit_address",
            HttpMethod::Get,
            "/aster-chain/v3/spot/user-deposit-address",
            &["network"],
            &["network"],
        ),
        // 115_perpWithdrawEvm.js and 116_perpWithdrawSolana.js: Aster rejects the API signer
        // for perp withdrawals, so the main wallet signs the request as well as userSignature.
        wallet(
            "withdraw_chain_perp_signed",
            "/aster-chain/v3/perp/user-withdraw",
            &[
                "chainId",
                "asset",
                "amount",
                "fee",
                "receiver",
                "userNonce",
                "signatureType",
                "userSignature",
                "nonce",
                "user",
                "signature",
            ],
            &["signatureType"],
        ),
        wallet(
            "withdraw_chain_perp_solana_signed",
            "/aster-chain/v3/perp/user-solana-withdraw",
            &[
                "chainId",
                "asset",
                "amount",
                "fee",
                "receiver",
                "userNonce",
                "userSignature",
                "nonce",
                "user",
                "signature",
            ],
            &[],
        ),
        // 117_perpWithdrawInfo.js and 118_perpDepositWithdrawHistory.js
        agent(
            "get_chain_perp_withdraw_info",
            HttpMethod::Get,
            "/aster-chain/v3/perp/user-withdraw-info",
            &[],
            &[],
        ),
        agent(
            "get_chain_perp_deposit_withdraw_history",
            HttpMethod::Get,
            "/aster-chain/v3/perp/deposit-withdraw-history",
            &["chainId"],
            &["chainId"],
        ),
        // 119_perpWalletTransfer.js and 122_spotWalletTransfer.js: the parameter tables name
        // the main wallet, but the demos sign with the API signer, which they say Aster requires.
        agent(
            "transfer_chain_perp_wallet",
            HttpMethod::Post,
            "/aster-chain/v3/perp/wallet/transfer",
            WALLET_TRANSFER_FIELDS,
            &[],
        ),
        agent(
            "transfer_chain_spot_wallet",
            HttpMethod::Post,
            "/aster-chain/v3/spot/wallet/transfer",
            WALLET_TRANSFER_FIELDS,
            &[],
        ),
        // 120_spotWithdrawEvm.js and 121_spotWithdrawSolana.js: the caller's userSignature
        // authorizes the withdrawal, and the API signer needs withdraw permission.
        agent(
            "withdraw_chain_spot_signed",
            HttpMethod::Post,
            "/aster-chain/v3/spot/user-withdraw",
            &[
                "chainId",
                "signatureChainId",
                "asset",
                "amount",
                "fee",
                "receiver",
                "userNonce",
                "signatureType",
                "userSignature",
            ],
            &["signatureChainId", "signatureType"],
        ),
        agent(
            "withdraw_chain_spot_solana_signed",
            HttpMethod::Post,
            "/aster-chain/v3/spot/user-solana-withdraw",
            &[
                "chainId",
                "asset",
                "amount",
                "fee",
                "receiver",
                "userNonce",
                "userSignature",
            ],
            &[],
        ),
    ];

    impl AsterClient {
        /// Aster Chain account, staking, transfer and withdrawal routes on the Chain host.
        pub(in crate::exchanges::aster) async fn chain_private_request(
            &self,
            name: &str,
            p: &AsterParams,
        ) -> Result<Option<ValidatedResponse>> {
            let Some(route) = ROUTES.iter().find(|route| route.name == name) else {
                return Ok(None);
            };
            p.ensure_allowed(route.fields, &[])?;
            for field in route.fields {
                if !route.optional.contains(field) {
                    p.required(field)?;
                }
            }
            validate(name, p)?;
            if route.wallet_signed {
                validate_wallet_authorization(p)?;
            }
            let params = route
                .fields
                .iter()
                .filter_map(|key| {
                    p.get(key)
                        .map(|value| ((*key).to_string(), value.to_string()))
                })
                .collect();
            // Agent routes are signed in build_request; wallet-signed forms already are.
            self.request(
                route.method,
                AsterMarket::Futures,
                route.path,
                params,
                !route.wallet_signed,
            )
            .await
            .map(Some)
        }
    }

    /// Route-specific checks; `chain_private_request` has already required every field that is
    /// not optional.
    fn validate(name: &str, p: &AsterParams) -> Result<()> {
        match name {
            "create_chain_batch_transfer_signed" => {
                if !(20..=64).contains(&p.required("clientTranId")?.chars().count()) {
                    return Err(invalid("clientTranId requires 20 to 64 characters"));
                }
                validate_items(p.required("items")?)
            }
            "get_chain_batch_transfer_history" => {
                p.optional_one_of("status", &["I", "P", "S", "F", "M"])?;
                p.optional_u64_range("page", 1, u64::MAX)?;
                p.optional_u64_range("limit", 1, 100)?;
                p.ensure_max_time_span("startTime", "endTime", 31 * 24 * 60 * 60 * 1000)
            }
            "set_chain_account_status" => p.optional_one_of("status", &["PUBLIC", "PRIVATE"]),
            "create_chain_transfer_signed" => {
                positive_amount(p, "amount")?;
                evm_address(p, "toAddress")
            }
            "create_chain_staking_signed" | "deposit_chain_stake_signed" => {
                evm_address(p, "validatorAddress")?;
                positive_amount(p, "stakeAmount")?;
                p.optional_one_of("periodCode", &PERIOD_CODES)
            }
            "update_chain_staking_lock_period_signed" => {
                p.optional_one_of("periodCode", &PERIOD_CODES)
            }
            "claim_chain_staking_rewards_signed" => positive_amount(p, "requestedAmount"),
            "withdraw_chain_perp_signed" | "withdraw_chain_spot_signed" => {
                validate_withdrawal(p, false)
            }
            "withdraw_chain_perp_solana_signed" | "withdraw_chain_spot_solana_signed" => {
                validate_withdrawal(p, true)
            }
            "get_chain_perp_deposit_withdraw_history" => {
                p.optional_u64_range("chainId", 1, u64::MAX)
            }
            "transfer_chain_perp_wallet" | "transfer_chain_spot_wallet" => {
                positive_amount(p, "amount")?;
                p.optional_one_of("kindType", &["SPOT_FUTURE", "FUTURE_SPOT"])
            }
            _ => Ok(()),
        }
    }

    /// The main wallet's EIP-712 authorization of a form dcex forwards unchanged.
    fn validate_wallet_authorization(p: &AsterParams) -> Result<()> {
        p.required_u64_range("nonce", 1, u64::MAX)?;
        evm_address(p, "user")?;
        if !p
            .required("signature")?
            .strip_prefix("0x")
            .is_some_and(|hex| hex.len() == 130 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(invalid(
                "signature requires a 65-byte 0x-prefixed EIP-712 signature",
            ));
        }
        Ok(())
    }

    /// The withdrawal fields the user's wallet signs into `userSignature`.
    fn validate_withdrawal(p: &AsterParams, solana: bool) -> Result<()> {
        p.required_u64_range("chainId", 1, u64::MAX)?;
        positive_amount(p, "amount")?;
        p.optional_non_negative_decimal("fee")?;
        if !p.required("userNonce")?.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid("userNonce requires an unsigned integer"));
        }
        if solana {
            // Aster's Solana demos send chainId 101 and a Base58 Ed25519 userSignature.
            p.optional_one_of("chainId", &["101"])?;
            if !is_base58(p.required("receiver")?, 32) {
                return Err(invalid("receiver requires a Base58 Solana address"));
            }
            if !is_base58(p.required("userSignature")?, 64) {
                return Err(invalid("userSignature requires a Base58 Ed25519 signature"));
            }
        } else {
            evm_address(p, "receiver")?;
            p.optional_one_of("signatureType", &["EOA", "SafeWallet"])?;
            p.optional_u64_range("signatureChainId", 1, u64::MAX)?;
        }
        Ok(())
    }

    fn positive_amount(p: &AsterParams, key: &str) -> Result<()> {
        if p.get(key)
            .is_some_and(|value| !crate::common::is_positive_plain_decimal(value))
        {
            return Err(invalid(&format!(
                "{key} requires a positive plain decimal string"
            )));
        }
        Ok(())
    }

    fn evm_address(p: &AsterParams, key: &str) -> Result<()> {
        if p.get(key).is_some_and(|value| !is_evm_address(value)) {
            return Err(invalid(&format!("{key} requires an EVM wallet address")));
        }
        Ok(())
    }

    fn is_base58(value: &str, len: usize) -> bool {
        bs58::decode(value)
            .into_vec()
            .is_ok_and(|bytes| bytes.len() == len)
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
