use super::helpers::*;

#[test]
fn signature_matches_python_vector() {
    let client = OkxClient::new(
        Some("test_api_key_0000".to_string()),
        Some("test_api_secret_0000".to_string()),
        Some("passphrase".to_string()),
        "0".to_string(),
        Duration::from_secs(1),
    )
    .expect("client");
    let request = client
        .build_request(
            HttpMethod::Get,
            "/api/v5/account/balance",
            Vec::new(),
            None,
            true,
            "1700000000",
        )
        .expect("request");

    assert_eq!(
        request.headers.get("OK-ACCESS-SIGN").map(String::as_str),
        Some("Ls74ct2P5Xi0SXq7smDS5O2D8cy4VmItOq3VDxnTQYE=")
    );
}

fn okx_response(body: &str) -> crate::http::HttpResponse {
    crate::http::HttpResponse {
        status: 200,
        headers: std::collections::BTreeMap::new(),
        body: body.as_bytes().to_vec(),
    }
}

#[test]
fn partial_batch_success_keeps_every_item_result() {
    let body = r#"{"code":"2","msg":"","data":[
        {"clOrdId":"a","ordId":"111","tag":"","sCode":"0","sMsg":"Order placed"},
        {"clOrdId":"b","ordId":"","tag":"","sCode":"51008","sMsg":"Insufficient balance"}]}"#;
    let error = super::super::signing::validate_response(&okx_response(body))
        .expect_err("a partially successful batch is an error");
    assert_eq!(
        error.to_string(),
        "OKX API Error: [51008] Insufficient balance (1 of 2 batch items failed) (HTTP 200)"
    );
    let crate::DcexError::ExchangeResponse { status, data, .. } = error else {
        panic!("expected the item results to be kept: {error:?}");
    };
    assert_eq!(status, 200);
    let items = data.as_array().expect("item results");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["ordId"], "111");
    assert_eq!(items[1]["sCode"], "51008");
}

#[test]
fn failed_request_reports_the_first_failed_item() {
    let body = r#"{"code":"1","msg":"All operations failed","data":[
        {"clOrdId":"a","ordId":"","sCode":"51008","sMsg":"Insufficient balance"}]}"#;
    let error = super::super::signing::validate_response(&okx_response(body))
        .expect_err("a failed order is an error");
    assert_eq!(
        error.to_string(),
        "OKX API Error: [51008] Insufficient balance (HTTP 200)"
    );
    assert!(
        matches!(error, crate::DcexError::HttpStatus { status: 200, .. }),
        "{error:?}"
    );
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
