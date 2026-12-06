//! Account settings use transaction types 41/42 from the official lighter-go SDK.
use super::*;

impl LighterClient {
    pub(super) async fn sign_account_config_from_params(
        &self,
        params: &LighterParams,
        asset: bool,
    ) -> Result<LighterSignedTransaction> {
        let fields: &[&str] = if asset {
            &[
                "asset_index",
                "asset_margin_mode",
                "skip_nonce",
                "nonce",
                "api_key_index",
                "price_protection",
            ]
        } else {
            &[
                "account_trading_mode",
                "skip_nonce",
                "nonce",
                "api_key_index",
                "price_protection",
            ]
        };
        params.ensure_allowed(fields)?;
        params.optional_bool("price_protection")?;
        let asset_index = if asset {
            Some(params.required_u64_range("asset_index", 1, 62)?)
        } else {
            None
        };
        let mode = params.required_u64_range(
            if asset {
                "asset_margin_mode"
            } else {
                "account_trading_mode"
            },
            0,
            1,
        )?;
        let attrs = attributes(
            0,
            0,
            0,
            params.optional_u64("skip_nonce")?.unwrap_or(0),
            255,
            0,
            0,
        )?;
        let api_key_index = self.signing_api_key_index(params)?;
        let account = self.private_account_index(None)?;
        let chain = self.signing_chain_id()?;
        let nonce = self
            .next_nonce(validate_nonce(params)?, Some(api_key_index))
            .await?;
        let expiry = expiry_ms()?;
        let tx_type = if asset { 42 } else { 41 };
        let mut values = vec![
            chain as i128,
            tx_type as i128,
            nonce as i128,
            expiry as i128,
            account as i128,
            api_key_index as i128,
        ];
        let mut payload = json!({"AccountIndex":account,"ApiKeyIndex":api_key_index,"Nonce":nonce,"ExpiredAt":expiry});
        if let Some(index) = asset_index {
            values.push(index as i128);
            payload["AssetIndex"] = index.into();
            payload["AssetMarginMode"] = mode.into();
        } else {
            payload["AccountTradingMode"] = mode.into();
        }
        values.push(mode as i128);
        self.sign_tx(tx_type, values, payload, attrs, api_key_index)
    }
}

/// Latest `ExpiredAt` lighter-go accepts (`MaxTimestamp`, 2^48 - 1 milliseconds).
const MAX_TIMESTAMP_MS: u64 = (1 << 48) - 1;

/// A checked API key change: type 8 installs a 40-byte Schnorr key and type 54 (lighter-go
/// 2d0bde55) a 33-byte compressed secp256k1 key.
struct KeyChange {
    tx_type: u64,
    public_key: Vec<u8>,
    elements: Vec<u64>,
    expired_at: Option<u64>,
    l1_signature: String,
}

/// A new API public key in hex: its key change tx type (8 for a 40-byte Schnorr key, 54 for a
/// 33-byte compressed secp256k1 key), bytes, hash elements, and whether it is the zero key that
/// revokes the API key.
fn new_public_key(key: &str) -> Result<(u64, Vec<u8>, Vec<u64>, bool)> {
    let public_key = hex::decode(key.strip_prefix("0x").unwrap_or(key))
        .map_err(|_| DcexError::InvalidInput("invalid Lighter public key hex".into()))?;
    match public_key.len() {
        40 => {
            let limbs = public_key
                .as_chunks::<8>()
                .0
                .iter()
                .map(|bytes| u64::from_le_bytes(*bytes))
                .collect::<Vec<_>>();
            if limbs.iter().any(|limb| *limb >= 0xffff_ffff_0000_0001) {
                return Err(DcexError::InvalidInput(
                    "Lighter public key must contain five canonical Goldilocks elements".into(),
                ));
            }
            let revoke = limbs.iter().all(|limb| *limb == 0);
            Ok((8, public_key, limbs, revoke))
        }
        33 => {
            let key: [u8; 33] = public_key.as_slice().try_into().expect("33 bytes");
            let elements = crate::lighter::ecdsa_public_key_elements(&key)?;
            let revoke = crate::lighter::is_zero_ecdsa_public_key(&key);
            Ok((54, public_key, elements.to_vec(), revoke))
        }
        _ => Err(DcexError::InvalidInput(
            "Lighter new_pubkey must be a 33-byte compressed ECDSA key or a 40-byte Schnorr key"
                .into(),
        )),
    }
}

impl LighterClient {
    fn key_change(&self, params: &LighterParams, api_key: u64) -> Result<KeyChange> {
        let (tx_type, public_key, elements, revoke) =
            new_public_key(params.required("new_pubkey")?)?;
        // lighter-go signs type 8 with a Schnorr key and type 54 with an ECDSA key, and a key
        // change that does not revoke the key must be signed by the key it installs.
        let private_key = self.private_key(api_key)?;
        let (scheme, length) = if tx_type == 54 {
            ("ECDSA", 32)
        } else {
            ("Schnorr", 40)
        };
        if private_key.len() != length {
            return Err(DcexError::InvalidInput(format!(
                "Lighter signs a {scheme} key change with a {length}-byte {scheme} API private \
                 key; api_key_index {api_key} has a {}-byte key",
                private_key.len()
            )));
        }
        if !revoke && crate::lighter::api_public_key(private_key)? != public_key {
            return Err(DcexError::InvalidInput(format!(
                "Lighter key changes are signed by the new key: configure the private key of \
                 new_pubkey for api_key_index {api_key}"
            )));
        }
        let signature = params.required("l1_signature")?;
        let digits = signature.strip_prefix("0x").unwrap_or(signature);
        let bytes = hex::decode(digits)
            .map_err(|_| DcexError::InvalidInput("invalid L1 signature hex".into()))?;
        if bytes.len() != 65 || !matches!(bytes[64], 0 | 1 | 27 | 28) {
            return Err(DcexError::InvalidInput(
                "L1 signature must be a recoverable 65-byte Ethereum signature".into(),
            ));
        }
        params.required_u64("nonce")?;
        // The ECDSA L1 message includes the expiry, so it must be the one the wallet signed.
        let expired_at = if tx_type == 54 {
            Some(params.required_u64_range("expired_at", 0, MAX_TIMESTAMP_MS)?)
        } else {
            params.optional_u64_range("expired_at", 0, MAX_TIMESTAMP_MS)?
        };
        Ok(KeyChange {
            tx_type,
            public_key,
            elements,
            expired_at,
            l1_signature: format!("0x{digits}"),
        })
    }

    pub(super) async fn sign_account_admin_from_params(
        &self,
        params: &LighterParams,
        key_change: bool,
    ) -> Result<LighterSignedTransaction> {
        let fields: &[&str] = if key_change {
            &[
                "new_pubkey",
                "l1_signature",
                "nonce",
                "expired_at",
                "api_key_index",
                "skip_nonce",
                "price_protection",
            ]
        } else {
            &["nonce", "api_key_index", "skip_nonce", "price_protection"]
        };
        params.ensure_allowed(fields)?;
        params.optional_bool("price_protection")?;
        let account = self.private_account_index(None)?;
        if !key_change && account > (1 << 47) - 1 {
            return Err(DcexError::InvalidInput(
                "Lighter subaccounts must be created by a master account".into(),
            ));
        }
        let api_key = self.signing_api_key_index(params)?;
        let change = if key_change {
            Some(self.key_change(params, api_key)?)
        } else {
            None
        };
        let attrs = attributes(
            0,
            0,
            0,
            params.optional_u64("skip_nonce")?.unwrap_or(0),
            255,
            0,
            0,
        )?;
        let nonce = self
            .next_nonce(validate_nonce(params)?, Some(api_key))
            .await?;
        let expiry = match change.as_ref().and_then(|change| change.expired_at) {
            Some(expired_at) => expired_at,
            None => expiry_ms()?,
        };
        let tx_type = change.as_ref().map_or(9, |change| change.tx_type);
        let mut values = vec![
            self.signing_chain_id()? as i128,
            tx_type as i128,
            nonce as i128,
            expiry as i128,
            account as i128,
            api_key as i128,
        ];
        let mut payload =
            json!({"AccountIndex":account,"ApiKeyIndex":api_key,"Nonce":nonce,"ExpiredAt":expiry});
        if let Some(change) = change {
            values.extend(change.elements.into_iter().map(i128::from));
            // lighter-go 2d0bde55 sends PubKey of both key types as an array of byte values.
            payload["PubKey"] = change.public_key.into();
            payload["L1Sig"] = change.l1_signature.into();
        }
        self.sign_tx(tx_type, values, payload, attrs, api_key)
    }

    /// The message the account's L1 wallet signs with `personal_sign` to install `new_pubkey`
    /// on `api_key_index` (the configured index when `None`) of the configured account
    /// (lighter-go `GetL1SignatureBody`). A 33-byte ECDSA key's message also holds
    /// `expired_at` (milliseconds) and the chain ID, so the key change must send the same
    /// `expired_at`; a 40-byte Schnorr key's message has neither and ignores `expired_at`.
    pub fn change_api_key_message(
        &self,
        new_pubkey: &str,
        nonce: u64,
        api_key_index: Option<u64>,
        expired_at: Option<u64>,
    ) -> Result<String> {
        let (tx_type, public_key, _, _) = new_public_key(new_pubkey)?;
        let api_key_index = self.private_api_key_index(api_key_index)?;
        if api_key_index > 254 {
            return Err(DcexError::InvalidInput(
                "Lighter api_key_index must be between 0 and 254".into(),
            ));
        }
        let account = self.private_account_index(None)?;
        let hex16 = |value: u64| format!("0x{value:016x}");
        let head = format!(
            "Register Lighter Account\n\npubkey: 0x{}\nnonce: {}\naccount index: {}\n\
             api key index: {}",
            hex::encode(&public_key),
            hex16(nonce),
            hex16(account),
            hex16(api_key_index),
        );
        if tx_type == 8 {
            return Ok(format!(
                "{head}\nOnly sign this message for a trusted client!"
            ));
        }
        let expired_at = expired_at
            .filter(|expired_at| *expired_at <= MAX_TIMESTAMP_MS)
            .ok_or_else(|| {
                DcexError::InvalidInput(
                    "Lighter ECDSA key changes need expired_at in milliseconds, at most 2^48 - 1"
                        .into(),
                )
            })?;
        Ok(format!(
            "{head}\nexpired at: {}\nchainId: {}",
            hex16(expired_at),
            hex16(self.signing_chain_id()?),
        ))
    }
}
