use super::helpers::*;

#[test]
fn signed_batch_uses_exact_body() {
    let client = BitgetClient::new(
        Some("test_api_key_0000".to_string()),
        Some("test_api_secret_0000".to_string()),
        Some("test-passphrase".to_string()),
        Duration::from_secs(1),
    )
    .expect("client");
    let body = br#"[{"category":"SPOT","symbol":"BTCUSDT","qty":"0.001"}]"#.to_vec();
    let request = client
        .build_request(
            HttpMethod::Post,
            "/api/v3/trade/place-batch",
            Vec::new(),
            Some(body.clone()),
            true,
            1_700_000_000_000,
        )
        .expect("request");

    assert_eq!(
        request.headers.get("ACCESS-SIGN").map(String::as_str),
        Some("R/bWef7Dwp6wughM4S1AulQN6C10+sQmcP55rWFxRoc=")
    );
    assert_eq!(request.body, RequestBody::Raw(body));
}

#[test]
fn an_html_error_page_reports_its_http_status() {
    let error =
        super::super::signing::validate_response(&crate::http::html_error_page(502)).unwrap_err();
    assert!(
        matches!(error, crate::DcexError::HttpStatus { status: 502, .. }),
        "{error}"
    );
}
