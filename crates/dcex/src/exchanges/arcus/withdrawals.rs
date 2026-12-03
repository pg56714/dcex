//! Fund movement and batch request implementations.

use super::ArcusClient;
use crate::Result;

use crate::exchanges::arcus::params::invalid;
use serde_json::{Value, json};
use std::collections::BTreeMap;
impl ArcusClient {
    pub(super) fn validate_withdrawal(&self, value: &Value, signed: bool) -> Result<()> {
        let amount = value["amount"].as_str().expect("validated string");
        if !amount.bytes().all(|b| b.is_ascii_digit())
            || !amount.parse::<i64>().is_ok_and(|n| n > 0)
        {
            return Err(invalid(
                "withdrawal amount must be a positive int64 quantum string",
            ));
        }
        if let Some(asset) = value.get("spotAssetId")
            && asset.as_u64().is_none_or(|n| n > u16::MAX as u64)
        {
            return Err(invalid("spotAssetId must be uint16"));
        }
        if signed {
            let configured = self
                .address
                .as_deref()
                .ok_or_else(|| invalid("configure the API key's master address"))?;
            let address = value["ethereumAddress"]
                .as_str()
                .expect("validated address");
            if !address.eq_ignore_ascii_case(configured)
                || value
                    .get("accountIndex")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    != self.account_index as u64
            {
                return Err(invalid(
                    "API withdrawal must match the configured address and account index",
                ));
            }
        } else {
            for key in ["r", "s"] {
                let raw = value["signature"][key]
                    .as_str()
                    .expect("validated signature");
                let digits = raw.strip_prefix("0x").unwrap_or(raw);
                if digits.bytes().all(|b| b == b'0') {
                    return Err(invalid("signature r/s must be nonzero"));
                }
            }
        }

        Ok(())
    }
}
pub(super) fn withdrawal_message(value: &Value, timestamp: u64) -> Result<Vec<u8>> {
    let mut typed = BTreeMap::from([
        (
            "ad",
            json!(
                value["ethereumAddress"]
                    .as_str()
                    .expect("address")
                    .to_ascii_lowercase()
            ),
        ),
        (
            "ai",
            json!(
                value
                    .get("accountIndex")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            ),
        ),
        ("ct", json!(timestamp)),
        ("n", value["nonce"].clone()),
        ("op", json!(5)),
        (
            "q",
            json!(
                value["amount"]
                    .as_str()
                    .expect("amount")
                    .parse::<i64>()
                    .expect("validated")
            ),
        ),
        ("v", json!(1)),
    ]);
    // WithdrawV1: `sa` binds a spot collateral asset (spotAssetId > 0); a USDG withdrawal
    // (spotAssetId omitted or 0) must not carry the key at all.
    if let Some(asset) = value
        .get("spotAssetId")
        .and_then(Value::as_u64)
        .filter(|asset| *asset > 0)
    {
        typed.insert("sa", json!(asset));
    }
    serde_json::to_vec(&typed).map_err(invalid)
}

impl super::client::ArcusClient {
    pub(in crate::exchanges::arcus) async fn withdrawals_field_schema_request(
        &self,
        name: &str,
        params: Vec<(String, String)>,
    ) -> crate::Result<crate::exchange::ValidatedResponse> {
        self.field_schema_request_transport(name, params).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withdrawal_payload_matches_the_documented_examples() {
        // Both payloads are copied from the docs' "Signing the request (API-key mode)".
        let usdg = json!({"ethereumAddress": "0x1111111111111111111111111111111111111111",
                          "accountIndex": 0, "amount": "2000000000000", "nonce": "1718644999000"});
        assert_eq!(
            String::from_utf8(withdrawal_message(&usdg, 1_718_644_999_000_000_000).unwrap())
                .unwrap(),
            r#"{"ad":"0x1111111111111111111111111111111111111111","ai":0,"ct":1718644999000000000,"n":"1718644999000","op":5,"q":2000000000000,"v":1}"#
        );
        let mut spot = usdg.clone();
        spot["spotAssetId"] = json!(1);
        assert_eq!(
            String::from_utf8(withdrawal_message(&spot, 1_718_644_999_000_000_000).unwrap())
                .unwrap(),
            r#"{"ad":"0x1111111111111111111111111111111111111111","ai":0,"ct":1718644999000000000,"n":"1718644999000","op":5,"q":2000000000000,"sa":1,"v":1}"#
        );
        spot["spotAssetId"] = json!(0);
        assert!(
            !String::from_utf8(withdrawal_message(&spot, 1).unwrap())
                .unwrap()
                .contains("\"sa\"")
        );
    }
}
