//! API key restrictions: the L1 `personal_sign` message and the signed form request.

use std::collections::BTreeMap;
use std::net::IpAddr;

use serde_json::Value;

use super::client::{LighterClient, LighterContentType};
use super::params::LighterParams;
use crate::exchange::ValidatedResponse;
use crate::http::HttpMethod;
use crate::{DcexError, Result};

const PATH: &str = "/api/v1/setApiKeyRestrictions";
const MAX_ENTRIES: usize = 16;
const MAX_VALIDITY_SECONDS: u64 = 180 * 86_400;

fn invalid(message: impl Into<String>) -> DcexError {
    DcexError::InvalidInput(message.into())
}

/// `0x` and 16 lowercase hex digits, as the signing message spells every number.
fn hex16(value: u64) -> String {
    format!("0x{value:016x}")
}

/// The key's public key as the message spells it: lowercase hex without `0x`, 33 bytes for an
/// ECDSA key or 40 bytes for a Schnorr key.
fn normalized_public_key(public_key: &str) -> Result<String> {
    let digits = public_key
        .strip_prefix("0x")
        .or_else(|| public_key.strip_prefix("0X"))
        .unwrap_or(public_key);
    if !matches!(digits.len(), 66 | 80) || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid(
            "Lighter public_key must be the key's 33-byte ECDSA or 40-byte Schnorr public key in hex",
        ));
    }
    Ok(digits.to_ascii_lowercase())
}

/// A JSON array string of at most 16 entries, kept byte for byte since it is signed as sent.
fn array<'a>(value: &'a str, name: &str) -> Result<(Vec<Value>, &'a str)> {
    let items: Vec<Value> = serde_json::from_str(value)
        .map_err(|_| invalid(format!("Lighter {name} must be a JSON array string")))?;
    if items.len() > MAX_ENTRIES {
        return Err(invalid(format!(
            "Lighter {name} takes at most {MAX_ENTRIES} entries"
        )));
    }
    Ok((items, value))
}

fn validate_lists(market_ids: &str, series: &str, allowed_ips: &str) -> Result<()> {
    let (markets, _) = array(market_ids, "market_ids")?;
    if markets.iter().any(|id| id.as_u64().is_none()) {
        return Err(invalid("Lighter market_ids must be non-negative integers"));
    }
    let (series, _) = array(series, "series")?;
    for entry in &series {
        let object = entry
            .as_object()
            .filter(|object| object.len() == 2)
            .ok_or_else(|| invalid("Lighter series entries take creator_account_index and tag"))?;
        let tag_ok = object["tag"]
            .as_str()
            .is_some_and(|tag| (1..=100).contains(&tag.chars().count()));
        if object
            .get("creator_account_index")
            .and_then(Value::as_u64)
            .is_none()
            || !tag_ok
        {
            return Err(invalid(
                "Lighter series entries need an integer creator_account_index and a 1-100 character tag",
            ));
        }
    }
    let (addresses, _) = array(allowed_ips, "allowed_ips")?;
    if addresses.iter().any(|address| {
        address
            .as_str()
            .is_none_or(|ip| ip.parse::<IpAddr>().is_err())
    }) {
        return Err(invalid(
            "Lighter allowed_ips takes single IPv4 or IPv6 addresses, not CIDR ranges",
        ));
    }
    Ok(())
}

impl LighterClient {
    /// The message the account's L1 wallet signs with `personal_sign` to set an API key's
    /// restrictions. `market_ids`, `series` and `allowed_ips` must be the exact JSON array
    /// strings the request sends; an omitted series or IP list is signed as `[]`. Uses the
    /// configured account index unless one is given, and the client's L2 chain ID.
    #[allow(clippy::too_many_arguments)]
    pub fn api_key_restrictions_message(
        &self,
        account_index: Option<u64>,
        api_key_index: u64,
        public_key: &str,
        market_ids: &str,
        series: Option<&str>,
        allowed_ips: Option<&str>,
        valid_until: u64,
        timestamp: u64,
    ) -> Result<String> {
        let account = self.private_account_index(account_index)?;
        let series = series.unwrap_or("[]");
        let allowed_ips = allowed_ips.unwrap_or("[]");
        validate_lists(market_ids, series, allowed_ips)?;
        Ok([
            "Set API Key Restrictions".to_string(),
            String::new(),
            format!("account index: {}", hex16(account)),
            format!("api key index: {}", hex16(api_key_index)),
            format!("pubkey: 0x{}", normalized_public_key(public_key)?),
            format!("market ids: {market_ids}"),
            format!("series: {series}"),
            format!("allowed ips: {allowed_ips}"),
            format!("valid until: {}", hex16(valid_until)),
            format!("timestamp: {}", hex16(timestamp)),
            format!("chainId: {}", hex16(self.signing_chain_id()?)),
            "Only sign this message for a trusted client!".to_string(),
        ]
        .join("\n"))
    }

    /// `POST /api/v1/setApiKeyRestrictions`: replaces every restriction on one key. The L1
    /// signature authenticates it, so no auth token is sent.
    pub(super) async fn api_key_restrictions_request(
        &self,
        params: &LighterParams,
    ) -> Result<ValidatedResponse> {
        const FIELDS: &[&str] = &[
            "account_index",
            "api_key_index",
            "public_key",
            "market_ids",
            "series",
            "allowed_ips",
            "valid_until",
            "timestamp",
            "signature",
        ];
        params.ensure_allowed(FIELDS)?;
        for key in FIELDS {
            if params.get(key).is_some() {
                params.required(key)?;
            }
        }
        let account = self.private_account_index(params.optional_u64("account_index")?)?;
        let api_key_index = params.required_u64_range("api_key_index", 0, 254)?;
        let public_key = normalized_public_key(params.required("public_key")?)?;
        let market_ids = params.required("market_ids")?;
        validate_lists(
            market_ids,
            params.get("series").unwrap_or("[]"),
            params.get("allowed_ips").unwrap_or("[]"),
        )?;
        let valid_until = params.required_u64_range("valid_until", 0, u64::MAX)?;
        let timestamp = params.required_u64_range("timestamp", 0, u64::MAX)?;
        if valid_until != 0 {
            let now = crate::exchange::unix_timestamp_ms()? / 1_000;
            if valid_until <= now || valid_until > now + MAX_VALIDITY_SECONDS {
                return Err(invalid(
                    "Lighter valid_until must be 0 or in the future and at most 180 days ahead",
                ));
            }
        }
        let signature = params.required("signature")?;
        let digits = signature
            .strip_prefix("0x")
            .ok_or_else(|| invalid("Lighter signature must be 0x-prefixed"))?;
        let bytes = hex::decode(digits).map_err(|_| invalid("invalid Lighter L1 signature hex"))?;
        if bytes.len() != 65 || !matches!(bytes[64], 0 | 1 | 27 | 28) {
            return Err(invalid(
                "L1 signature must be a recoverable 65-byte Ethereum signature",
            ));
        }
        let mut form = vec![
            ("account_index".to_string(), account.to_string()),
            ("api_key_index".to_string(), api_key_index.to_string()),
            ("public_key".to_string(), public_key),
            ("market_ids".to_string(), market_ids.to_string()),
        ];
        for key in ["series", "allowed_ips"] {
            if let Some(value) = params.get(key) {
                form.push((key.to_string(), value.to_string()));
            }
        }
        form.extend([
            ("valid_until".to_string(), valid_until.to_string()),
            ("timestamp".to_string(), timestamp.to_string()),
            ("signature".to_string(), signature.to_string()),
        ]);
        self.path_request(
            HttpMethod::Post,
            PATH,
            Vec::new(),
            form,
            BTreeMap::new(),
            LighterContentType::Form,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn client() -> LighterClient {
        LighterClient::with_base_url_and_credentials(
            Duration::from_secs(10),
            "https://mainnet.zklighter.elliot.ai".to_string(),
            Some(123),
            None,
            None,
        )
        .expect("client")
    }

    #[test]
    fn restriction_message_follows_the_documented_template() {
        let key = format!("0x{}", "AB".repeat(40));
        let message = client()
            .api_key_restrictions_message(
                None,
                3,
                &key,
                "[0,1]",
                None,
                Some(r#"["203.0.113.7"]"#),
                1_800_000_000,
                1_700_000_000,
            )
            .expect("message");
        assert_eq!(
            message,
            format!(
                "Set API Key Restrictions\n\naccount index: 0x000000000000007b\n\
                 api key index: 0x0000000000000003\npubkey: 0x{}\nmarket ids: [0,1]\n\
                 series: []\nallowed ips: [\"203.0.113.7\"]\nvalid until: 0x000000006b49d200\n\
                 timestamp: 0x000000006553f100\nchainId: 0x0000000000000130\n\
                 Only sign this message for a trusted client!",
                "ab".repeat(40)
            )
        );
    }

    #[test]
    fn restriction_messages_take_ecdsa_and_schnorr_public_keys() {
        let message =
            |key: &str| client().api_key_restrictions_message(None, 3, key, "[]", None, None, 0, 1);
        let ecdsa = format!("0x02{}", "CD".repeat(32));
        assert!(
            message(&ecdsa)
                .expect("ECDSA key")
                .contains(&format!("\npubkey: 0x02{}\n", "cd".repeat(32)))
        );
        for key in [
            "ab".repeat(32),
            "ab".repeat(41),
            format!("02{}zz", "ab".repeat(31)),
        ] {
            assert!(message(&key).is_err(), "{key}");
        }
    }

    #[test]
    fn restriction_lists_are_checked() {
        for (markets, series, ips) in [
            ("[0,1", "[]", "[]"),
            ("[-1]", "[]", "[]"),
            (&*format!("[{}]", vec!["0"; 17].join(",")), "[]", "[]"),
            ("[]", r#"[{"creator_account_index":3}]"#, "[]"),
            ("[]", r#"[{"creator_account_index":3,"tag":""}]"#, "[]"),
            ("[]", "[]", r#"["203.0.113.0/24"]"#),
        ] {
            assert!(
                validate_lists(markets, series, ips).is_err(),
                "{markets} {series} {ips}"
            );
        }
        validate_lists(
            "[]",
            r#"[{"creator_account_index":3,"tag":"btc-updown-5m"}]"#,
            r#"["2001:db8::1"]"#,
        )
        .expect("valid lists");
    }
}
