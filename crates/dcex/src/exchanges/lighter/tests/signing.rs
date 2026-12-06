use super::helpers::*;

#[test]
fn account_orders_uses_client_indexes_and_auth_header() {
    let (base_url, handle) = recording_server();
    let client = LighterClient::with_base_url_and_credentials(
        Duration::from_secs(10),
        base_url,
        Some(12),
        None,
        None,
    )
    .expect("client");
    block_on(async move {
        client
            .private_request(
                "get_account_orders",
                vec![
                    ("client_order_indexes".into(), "123,456".into()),
                    ("authorization".into(), "test-token".into()),
                ],
            )
            .await
    })
    .expect("request");
    let line = handle.join().expect("server").expect("request line");
    assert!(line.starts_with("GET /api/v1/accountOrders?"), "{line}");
    assert!(line.contains("account_index=12"), "{line}");
    assert!(line.contains("client_order_indexes=123%2C456"), "{line}");
}

#[test]
fn auth_token_uses_configured_private_key() {
    let client = LighterClient::with_base_url_and_credentials(
        Duration::from_secs(10),
        "https://mainnet.zklighter.elliot.ai".to_string(),
        Some(12),
        Some(3),
        Some("01".to_string() + &"00".repeat(39)),
    )
    .expect("client");

    let token = client
        .create_auth_token_with_deadline_and_api_key_index(600, 3)
        .expect("auth token");
    let parts = token.split(':').collect::<Vec<_>>();

    assert_eq!(parts.len(), 4);
    assert_eq!(parts[1], "12");
    assert_eq!(parts[2], "3");
    assert_eq!(bytes::decode_hex_len(parts[3]), Some(80));
}

#[test]
fn custom_url_does_not_guess_a_signing_chain() {
    let client =
        LighterClient::with_base_url(Duration::from_secs(10), "http://localhost:8000".to_string())
            .expect("client");

    assert_eq!(client.network(), None);
    assert_eq!(client.chain_id(), None);
    assert!(client.signing_chain_id().is_err());
}

#[test]
fn custom_url_accepts_an_explicit_signing_chain() {
    let client = LighterClient::with_base_url_credentials_and_chain_id(
        Duration::from_secs(10),
        "http://localhost:8000".to_string(),
        466_324,
        None,
        None,
        None,
    )
    .expect("client");

    assert_eq!(client.network(), None);
    assert_eq!(client.chain_id(), Some(466_324));
}

// secp256k1 API key, its eth-keys compressed public key, and an L1 wallet's eth-account
// personal_sign of the ECDSA key change message below (wallet 0x63FaC9...D377).
const ECDSA_KEY: &str = "4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318";
const ECDSA_PUBLIC_KEY: &str = "024e3b81af9c2234cad09d679ce6035ed1392347ce64ce405f5dcd36228a25de6e";
const L1_SIGNATURE: &str = "0x55f080e9101c73686448068327cb56d1f36f98d74fc4da8222f3a4e6dd8e8dd1\
                            75956631eb8676b472ae352fa167b503182157e2db7f9f728dafb470332f81831c";
const EXPIRED_AT: u64 = 1_767_281_495_040;

fn key_client(private_key: &str) -> LighterClient {
    LighterClient::with_base_url_and_credentials(
        Duration::from_secs(10),
        "https://mainnet.zklighter.elliot.ai".to_string(),
        Some(12),
        Some(3),
        Some(format!("0x{private_key}")),
    )
    .expect("client")
}

fn sign_key_change(
    client: &LighterClient,
    new_pubkey: &str,
    expired_at: Option<u64>,
) -> crate::Result<LighterSignedTransaction> {
    let mut params = vec![
        ("new_pubkey".to_string(), new_pubkey.to_string()),
        ("l1_signature".to_string(), L1_SIGNATURE.to_string()),
        ("nonce".to_string(), "7".to_string()),
    ];
    if let Some(expired_at) = expired_at {
        params.push(("expired_at".to_string(), expired_at.to_string()));
    }
    let client = client.clone();
    block_on(async move { client.sign_change_api_key_signed(params).await })
}

fn signature_bytes(info: &serde_json::Value) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(info["Sig"].as_str().expect("Sig"))
        .expect("base64")
}

#[test]
fn ecdsa_api_keys_sign_auth_tokens_and_match_their_compressed_key() {
    let client = key_client(ECDSA_KEY);
    let token = client
        .create_auth_token_with_deadline_and_api_key_index(600, 3)
        .expect("auth token");
    let parts = token.split(':').collect::<Vec<_>>();
    assert_eq!((parts.len(), parts[1], parts[2]), (4, "12", "3"));
    assert_eq!(bytes::decode_hex_len(parts[3]), Some(64));

    let remote = |public_key: &str| serde_json::json!({"api_keys": [{"api_key_index": 3, "public_key": public_key}]});
    assert_eq!(
        client
            .check_client_data(&remote(&format!("0x{ECDSA_PUBLIC_KEY}")))
            .expect("check"),
        None
    );
    assert!(
        client
            .check_client_data(&remote(&"00".repeat(33)))
            .expect("check")
            .is_some()
    );
    for key in ["01".repeat(31), "00".repeat(32)] {
        let error = LighterClient::with_base_url_and_credentials(
            Duration::from_secs(10),
            "https://mainnet.zklighter.elliot.ai".to_string(),
            Some(12),
            Some(3),
            Some(key),
        )
        .err()
        .expect("rejected key");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
}

#[test]
fn ecdsa_key_change_is_type_54_signed_by_the_new_key() {
    let client = key_client(ECDSA_KEY);
    assert_eq!(
        client
            .change_api_key_message(ECDSA_PUBLIC_KEY, 7, None, Some(EXPIRED_AT))
            .expect("message"),
        format!(
            "Register Lighter Account\n\npubkey: 0x{ECDSA_PUBLIC_KEY}\nnonce: 0x0000000000000007\n\
             account index: 0x000000000000000c\napi key index: 0x0000000000000003\n\
             expired at: 0x0000019b7a2f8c00\nchainId: 0x0000000000000130"
        )
    );

    let signed = sign_key_change(&client, ECDSA_PUBLIC_KEY, Some(EXPIRED_AT)).expect("signed");
    assert_eq!(signed.tx_type, 54);
    let info: serde_json::Value = serde_json::from_str(&signed.tx_info).expect("tx_info");
    let public_key = hex::decode(ECDSA_PUBLIC_KEY).expect("hex");
    assert_eq!(info["PubKey"], serde_json::json!(public_key));
    assert_eq!(info["L1Sig"], L1_SIGNATURE);
    assert_eq!(
        (
            &info["AccountIndex"],
            &info["ApiKeyIndex"],
            &info["Nonce"],
            &info["ExpiredAt"],
            &info["L2TxAttributes"],
        ),
        (
            &serde_json::json!(12),
            &serde_json::json!(3),
            &serde_json::json!(7),
            &serde_json::json!(EXPIRED_AT),
            &serde_json::Value::Null,
        )
    );
    // lighter-go L2ChangeECDSAPubKeyTxInfo.Hash: chain, type, nonce, expiry, account, key, then
    // x as big-endian u32 limbs from its last four bytes, and the y parity.
    let values: [i128; 15] = [
        304,
        54,
        7,
        EXPIRED_AT as i128,
        12,
        3,
        0x8a25_de6e,
        0x5dcd_3622,
        0x64ce_405f,
        0x3923_47ce,
        0xe603_5ed1,
        0xd09d_679c,
        0x9c22_34ca,
        0x4e3b_81af,
        0,
    ];
    let hash = crate::lighter::transaction_hash(&values, &[]);
    assert_eq!(signed.tx_hash, hex::encode(hash));
    let key: [u8; 32] = hex::decode(ECDSA_KEY)
        .expect("hex")
        .try_into()
        .expect("32 bytes");
    assert_eq!(
        signature_bytes(&info),
        crate::ethereum::personal_sign(&hash, &key)
            .expect("signature")
            .to_vec()
    );
}

#[test]
fn key_changes_need_the_installed_key_and_its_scheme() {
    let ecdsa = key_client(ECDSA_KEY);
    let schnorr = key_client(&format!("01{}", "00".repeat(39)));
    let generator = format!("04{}", "00".repeat(39));
    let other_ecdsa = "03fff97bd5755eeea420453a14355235d382f6472f8568a18b2f057a1460297556";
    for (client, new_pubkey, expired_at, message) in [
        (&ecdsa, ECDSA_PUBLIC_KEY.to_string(), None, "expired_at"),
        (
            &ecdsa,
            other_ecdsa.to_string(),
            Some(EXPIRED_AT),
            "signed by the new key",
        ),
        (
            &ecdsa,
            format!("02{}05", "00".repeat(31)),
            Some(EXPIRED_AT),
            "compressed secp256k1 point",
        ),
        (
            &ecdsa,
            generator.clone(),
            None,
            "Schnorr key change with a 40-byte",
        ),
        (
            &schnorr,
            ECDSA_PUBLIC_KEY.to_string(),
            Some(EXPIRED_AT),
            "ECDSA key change with a 32-byte",
        ),
        (
            &schnorr,
            format!("01{}", "00".repeat(39)),
            None,
            "signed by the new key",
        ),
        (
            &ecdsa,
            "00".repeat(34),
            None,
            "33-byte compressed ECDSA key",
        ),
    ] {
        let error = sign_key_change(client, &new_pubkey, expired_at).expect_err(message);
        assert!(error.to_string().contains(message), "{message}: {error}");
    }

    // The zero keys revoke an API key and need no signature by the key they install.
    let revoke = sign_key_change(&ecdsa, &format!("02{}", "00".repeat(32)), Some(EXPIRED_AT))
        .expect("ECDSA revoke");
    assert_eq!(revoke.tx_type, 54);
    let revoke = sign_key_change(&schnorr, &"00".repeat(40), None).expect("Schnorr revoke");
    assert_eq!(revoke.tx_type, 8);

    // Type 8 sends PubKey as 40 byte values, as lighter-go 2d0bde55 does, and an 80-byte Sig.
    let signed = sign_key_change(&schnorr, &generator, None).expect("Schnorr key change");
    assert_eq!(signed.tx_type, 8);
    let info: serde_json::Value = serde_json::from_str(&signed.tx_info).expect("tx_info");
    assert_eq!(
        info["PubKey"],
        serde_json::json!(hex::decode(&generator).expect("hex"))
    );
    assert_eq!(signature_bytes(&info).len(), 80);
    assert_eq!(
        schnorr
            .change_api_key_message(&generator, 7, Some(3), Some(EXPIRED_AT))
            .expect("message"),
        format!(
            "Register Lighter Account\n\npubkey: 0x{generator}\nnonce: 0x0000000000000007\n\
             account index: 0x000000000000000c\napi key index: 0x0000000000000003\n\
             Only sign this message for a trusted client!"
        )
    );
    assert!(
        ecdsa
            .change_api_key_message(ECDSA_PUBLIC_KEY, 7, Some(3), None)
            .is_err()
    );
}
