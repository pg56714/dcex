use super::helpers::*;

#[test]
fn spot_signature_matches_python_protocol() {
    let request = client()
        .build_request(
            HttpMethod::Get,
            MexcApi::Spot,
            "/api/v3/order",
            vec![("symbol".to_string(), "BTCUSDT".to_string())],
            None,
            true,
            1_700_000_000_000,
        )
        .expect("request");

    assert_eq!(
        request.query,
        vec![
            ("symbol".to_string(), "BTCUSDT".to_string()),
            ("timestamp".to_string(), "1700000000000".to_string()),
            (
                "signature".to_string(),
                "6244d11c958f45ac56733152cb3cb1831d23a2b3709b3a88b8b42a072aceb410".to_string(),
            ),
        ]
    );
}

#[test]
fn contract_signature_uses_exact_json_body() {
    let request = client()
        .build_request(
            HttpMethod::Post,
            MexcApi::Contract,
            "/api/v1/private/order/cancel",
            Vec::new(),
            Some(br#"[{"orderId":"1"},{"orderId":"2"}]"#.to_vec()),
            true,
            1_700_000_000_000,
        )
        .expect("request");

    assert_eq!(
        request.headers.get("Signature").map(String::as_str),
        Some("5767f5e6ba9a1f7bf0e35db1de5ecf52d00218b3f2bc2939b4d5ed5758bb0944")
    );
    assert_eq!(
        request.body,
        RequestBody::Raw(br#"[{"orderId":"1"},{"orderId":"2"}]"#.to_vec())
    );
}

#[tokio::test]
async fn signed_spot_request_uses_synchronized_server_time() {
    const SERVER_TIME: u64 = 1_700_000_000_000;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        for body in [
            format!(r#"{{"serverTime":{SERVER_TIME}}}"#),
            "{}".to_string(),
        ] {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buffer = [0u8; 4096];
            let size = stream.read(&mut buffer).expect("read");
            requests.push(String::from_utf8_lossy(&buffer[..size]).into_owned());
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("write");
        }
        requests
    });
    let base_url = format!("http://{address}");
    let client = MexcClient::with_base_urls(
        Some("api-key".to_string()),
        Some("secret".to_string()),
        Duration::from_secs(10),
        base_url.clone(),
        base_url,
    )
    .expect("client");

    client
        .request_raw(
            HttpMethod::Get,
            MexcApi::Spot,
            "/api/v3/openOrders",
            Vec::new(),
            None,
            true,
        )
        .await
        .expect("request");

    let requests = handle.join().expect("server");
    assert!(requests[0].starts_with("GET /api/v3/time HTTP/1.1"));
    let timestamp = requests[1]
        .split_whitespace()
        .nth(1)
        .and_then(|path| path.split("timestamp=").nth(1))
        .and_then(|query| query.split('&').next())
        .and_then(|value| value.parse::<u64>().ok())
        .expect("timestamp");
    assert!(timestamp >= SERVER_TIME);
    assert!(timestamp - SERVER_TIME < 1_000);
}

#[tokio::test]
async fn concurrent_first_signed_requests_share_one_time_sync() {
    const CALLS: usize = 6;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    let handle = thread::spawn(move || {
        let mut time_syncs = 0;
        // One sync, then the calls: a sync per call would run out of connections.
        for _ in 0..=CALLS {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buffer = [0u8; 4096];
            let size = stream.read(&mut buffer).expect("read");
            let body = if buffer[..size].starts_with(b"GET /api/v3/time ") {
                time_syncs += 1;
                r#"{"serverTime":1700000000000}"#
            } else {
                "{}"
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("write");
        }
        time_syncs
    });
    let base_url = format!("http://{address}");
    let client = MexcClient::with_base_urls(
        Some("api-key".to_string()),
        Some("secret".to_string()),
        Duration::from_secs(10),
        base_url.clone(),
        base_url,
    )
    .expect("client");

    let calls = (0..CALLS).map(|_| {
        client.request_raw(
            HttpMethod::Get,
            MexcApi::Spot,
            "/api/v3/openOrders",
            Vec::new(),
            None,
            true,
        )
    });
    for result in futures_util::future::join_all(calls).await {
        result.expect("request");
    }

    assert_eq!(handle.join().expect("server"), 1);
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
