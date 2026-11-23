use super::helpers::*;

#[test]
fn eip712_signature_matches_python_vector() {
    let message = "symbol=BTCUSDT&side=BUY&type=MARKET&quantity=0.001\
&nonce=1700000000000000&signer=0x19e7e376e7c213b7e7e7e46cc70a5dd086daff2a";
    assert_eq!(
        sign_message(message, &[0x11; 32]).expect("signature"),
        "0x3ca64e9c82501b8f15cd31348beaaf1aa6636cbba5fb2bc8d1bccf8ee2ffd310\
1a3724dfa8fd2f36de42d3a641b95599d0d4dee5ffb9010eb33b44784d3f60191c"
    );
}

#[test]
fn signed_futures_request_includes_user_before_signer() {
    let client = AsterClient::new(
        Some("0x0000000000000000000000000000000000000001".to_string()),
        Some("0x19e7e376e7c213b7e7e7e46cc70a5dd086daff2a".to_string()),
        Some(format!("0x{}", "11".repeat(32))),
        Duration::from_secs(1),
    )
    .expect("client");
    let nonce = client.reserve_nonce().unwrap();
    let request = client
        .build_request(
            HttpMethod::Get,
            AsterMarket::Futures,
            "/fapi/v3/balance",
            Vec::new(),
            true,
            Some(nonce),
        )
        .expect("request");

    assert_eq!(
        request.headers.get("Accept").map(String::as_str),
        Some("application/json")
    );
    assert!(request.path.contains(&format!("nonce={nonce}")));
    assert!(
        request
            .path
            .contains("user=0x0000000000000000000000000000000000000001")
    );
    assert!(
        request
            .path
            .contains("signer=0x19e7e376e7c213b7e7e7e46cc70a5dd086daff2a")
    );
    assert!(request.path.contains("signature=0x"));
}

#[test]
fn an_html_error_page_reports_its_http_status() {
    let error =
        super::super::client::validate_response(&crate::http::html_error_page(502)).unwrap_err();
    assert!(
        matches!(error, crate::DcexError::HttpStatus { status: 502, .. }),
        "{error}"
    );
}

const CHAIN_USER: &str = "0x0000000000000000000000000000000000000001";
const CHAIN_SIGNER: &str = "0x19e7e376e7c213b7e7e7e46cc70a5dd086daff2a";

fn chain_client() -> AsterClient {
    AsterClient::new(
        Some(CHAIN_USER.to_string()),
        Some(CHAIN_SIGNER.to_string()),
        Some(format!("0x{}", "11".repeat(32))),
        Duration::from_secs(1),
    )
    .expect("client")
    .with_auxiliary_base_urls(
        "https://chain.example".to_string(),
        "https://announcements.example".to_string(),
    )
    .expect("hosts")
}

#[test]
fn chain_batch_transfer_history_is_signed_on_the_chain_host_like_futures_v3() {
    // 102_batchTransferHistory.js signs params, nonce, user and signer with the API signer.
    let client = chain_client();
    let nonce = client.reserve_nonce().unwrap();
    let request = client
        .build_request(
            HttpMethod::Get,
            AsterMarket::Futures,
            "/aster-chain/v3/batch-transfer/history",
            vec![
                ("page".to_string(), "1".to_string()),
                ("limit".to_string(), "20".to_string()),
            ],
            true,
            Some(nonce),
        )
        .expect("request");
    let message = format!("page=1&limit=20&nonce={nonce}&user={CHAIN_USER}&signer={CHAIN_SIGNER}");
    let signature = sign_message(&message, &[0x11; 32]).expect("signature");
    assert_eq!(request.base_url, "https://chain.example");
    assert_eq!(
        request.path,
        format!("/aster-chain/v3/batch-transfer/history?{message}&signature={signature}")
    );
}

#[test]
fn chain_batch_transfer_forwards_the_wallet_signed_form_unchanged() {
    // 101_batchTransfer.js: the main wallet signs clientTranId, items, nonce and user.
    let client = chain_client();
    let items = r#"[{"toAddress":"0x0000000000000000000000000000000000000002","asset":"USDT","amount":"1.5"}]"#;
    let params = vec![
        (
            "clientTranId".to_string(),
            "batch-20261026-000000001".to_string(),
        ),
        ("items".to_string(), items.to_string()),
        ("nonce".to_string(), "1761000000000000".to_string()),
        ("user".to_string(), CHAIN_USER.to_string()),
        ("signature".to_string(), format!("0x{}", "ab".repeat(65))),
    ];
    let request = client
        .build_request(
            HttpMethod::Post,
            AsterMarket::Futures,
            "/aster-chain/v3/batch-transfer",
            params.clone(),
            false,
            None,
        )
        .expect("request");
    assert_eq!(request.base_url, "https://chain.example");
    let crate::http::RequestBody::Raw(body) = &request.body else {
        panic!("expected a form body");
    };
    let sent: Vec<(String, String)> = url::form_urlencoded::parse(body).into_owned().collect();
    assert_eq!(sent, params);
}
