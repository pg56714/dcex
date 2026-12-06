use super::helpers::*;

#[test]
fn spot_cancel_replace_uses_official_path_and_required_fields() {
    let (url, server) = recording_server();
    let client = BingxClient::with_base_url(
        Some("api-key".into()),
        Some("secret".into()),
        Duration::from_secs(10),
        url,
    )
    .expect("client");
    block_on(async move {
        client
            .private_request(
                "replace_spot_order",
                vec![
                    ("product_symbol".into(), "BTC-USDT-SPOT".into()),
                    ("cancelOrderId".into(), "123".into()),
                    ("cancelReplaceMode".into(), "STOP_ON_FAILURE".into()),
                    ("side".into(), "BUY".into()),
                    ("type".into(), "LIMIT".into()),
                    ("quantity".into(), "0.1".into()),
                    ("price".into(), "50000".into()),
                ],
            )
            .await
    })
    .expect("replace");
    let line = server.join().expect("server");
    assert!(
        line.starts_with("POST /openApi/spot/v1/trade/order/cancelReplace?"),
        "{line}"
    );
    assert!(line.contains("cancelOrderId=123"), "{line}");
    assert!(line.contains("cancelReplaceMode=STOP_ON_FAILURE"), "{line}");
    assert!(line.contains("symbol=BTC-USDT"), "{line}");
}

#[test]
fn spot_cancel_all_after_validates_timeout_and_uses_signed_route() {
    let (url, server) = recording_server();
    let client = BingxClient::with_base_url(
        Some("api-key".into()),
        Some("secret".into()),
        Duration::from_secs(10),
        url,
    )
    .expect("client");
    block_on(async move {
        client
            .private_request(
                "set_spot_cancel_all_after",
                vec![
                    ("type".into(), "ACTIVATE".into()),
                    ("timeOut".into(), "30".into()),
                ],
            )
            .await
    })
    .expect("activate");
    let line = server.join().expect("server");
    assert!(
        line.starts_with("POST /openApi/spot/v1/trade/cancelAllAfter?"),
        "{line}"
    );
    assert!(line.contains("type=ACTIVATE"), "{line}");
    assert!(line.contains("timeOut=30"), "{line}");
    assert!(line.contains("signature="), "{line}");

    let client = BingxClient::public(Duration::from_secs(10)).expect("client");
    assert!(
        block_on(async move {
            client
                .private_request(
                    "set_spot_cancel_all_after",
                    vec![
                        ("type".into(), "ACTIVATE".into()),
                        ("timeOut".into(), "9".into()),
                    ],
                )
                .await
        })
        .is_err()
    );
}

#[test]
fn coin_swap_rest_rejects_spot_product_symbol_before_request() {
    let client = BingxClient::with_base_url(
        None,
        None,
        Duration::from_secs(10),
        "http://127.0.0.1:9".into(),
    )
    .expect("client");
    let error = block_on(async move {
        client
            .public_request(
                "get_coin_swap_ticker",
                vec![("product_symbol".into(), "BTC-USD-SPOT".into())],
            )
            .await
    })
    .expect_err("Spot symbol on Coin-M");
    assert!(error.to_string().contains("Spot"), "{error}");
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(key, value)| ((*key).into(), (*value).into()))
        .collect()
}

#[test]
fn position_share_routes_check_documented_fields_before_sending() {
    let client = BingxClient::with_base_url(
        Some("api-key".into()),
        Some("secret".into()),
        Duration::from_secs(10),
        "http://127.0.0.1:9".into(),
    )
    .expect("client");
    let long = "t".repeat(65);
    let templates = "get_swap_v1_user_position_share_templates";
    let data = "get_swap_v1_user_position_share_data";
    for (name, params, field) in [
        (templates, pairs(&[("profitStatus", "WIN")]), "profitStatus"),
        (templates, pairs(&[("recvWindow", "60001")]), "recvWindow"),
        (data, pairs(&[("positionId", "7")]), "symbol"),
        (
            data,
            pairs(&[("symbol", "BTC-USDT"), ("positionId", "0")]),
            "positionId",
        ),
        (
            data,
            pairs(&[("symbol", "BTC-USDT"), ("positionId", "-5")]),
            "positionId",
        ),
        (
            data,
            pairs(&[("symbol", "BTC-USDT"), ("positionId", "+5")]),
            "positionId",
        ),
        (
            data,
            pairs(&[
                ("symbol", "BTC-USDT"),
                ("positionId", "7"),
                ("templateId", "a b"),
            ]),
            "templateId",
        ),
        (
            data,
            pairs(&[
                ("symbol", "BTC-USDT"),
                ("positionId", "7"),
                ("templateId", &long),
            ]),
            "templateId",
        ),
        (
            data,
            pairs(&[
                ("symbol", "BTC-USDT"),
                ("positionId", "7"),
                ("recvWindow", "60001"),
            ]),
            "recvWindow",
        ),
    ] {
        let client = client.clone();
        let error =
            block_on(async move { client.private_request(name, params).await }).expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)) && error.to_string().contains(field),
            "{name}: {error}"
        );
    }
}

#[test]
fn position_share_routes_accept_the_documented_limits() {
    for (name, params, expected) in [
        (
            "get_swap_v1_user_position_share_templates",
            pairs(&[("profitStatus", "LOSS"), ("recvWindow", "60000")]),
            &[
                "GET /openApi/swap/v1/user/positionShareTemplates?",
                "profitStatus=LOSS",
                "recvWindow=60000",
            ][..],
        ),
        (
            "get_swap_v1_user_position_share_data",
            pairs(&[
                ("symbol", "BTC-USDC"),
                ("positionId", "2122713668259942402"),
                ("templateId", &"Ab_9-".repeat(12)),
                ("recvWindow", "60000"),
            ]),
            &[
                "GET /openApi/swap/v1/user/positionShareData?",
                "symbol=BTC-USDC",
                "positionId=2122713668259942402",
                "templateId=Ab_9-Ab_9-",
                "recvWindow=60000",
            ][..],
        ),
    ] {
        let (url, server) = recording_server();
        let client = BingxClient::with_base_url(
            Some("api-key".into()),
            Some("secret".into()),
            Duration::from_secs(10),
            url,
        )
        .expect("client");
        block_on(async move { client.private_request(name, params).await }).expect(name);
        let line = server.join().expect("server");
        assert!(line.starts_with(expected[0]), "{line}");
        for part in &expected[1..] {
            assert!(line.contains(part), "{line}");
        }
        assert!(line.contains("signature="), "{line}");
    }
}

#[test]
fn spot_historical_routes_take_up_to_1000_records() {
    for name in ["get_spot_historical_kline", "get_spot_historical_trades"] {
        let mut params = pairs(&[("product_symbol", "BTC-USDT-SPOT"), ("limit", "1000")]);
        if name == "get_spot_historical_kline" {
            params.push(("interval".into(), "1m".into()));
        }
        let (url, server) = recording_server();
        let client =
            BingxClient::with_base_url(None, None, Duration::from_secs(10), url).expect("client");
        let accepted = params.clone();
        let sender = client.clone();
        block_on(async move { sender.public_request(name, accepted).await }).expect(name);
        let line = server.join().expect("server");
        assert!(line.contains("limit=1000"), "{line}");

        for (key, value) in &mut params {
            if key == "limit" {
                *value = "1001".into();
            }
        }
        let error =
            block_on(async move { client.public_request(name, params).await }).expect_err(name);
        assert!(error.to_string().contains("limit"), "{name}: {error}");
    }
}

/// Answer one request with `body`, returning the request line.
fn serve_once(
    content_type: &'static str,
    body: &'static [u8],
) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("timeout");
        let mut bytes = [0u8; 4096];
        let size = stream.read(&mut bytes).expect("request");
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes()).expect("head");
        stream.write_all(body).expect("body");
        String::from_utf8_lossy(&bytes[..size])
            .lines()
            .next()
            .expect("request line")
            .to_string()
    });
    (url, handle)
}

fn share_image(url: String, params: Vec<(String, String)>) -> crate::Result<Vec<u8>> {
    let client = BingxClient::with_base_url(
        Some("api-key".into()),
        Some("secret".into()),
        Duration::from_secs(10),
        url,
    )
    .expect("client");
    block_on(async move { client.get_swap_position_share_image(params).await })
}

#[test]
fn position_share_image_returns_png_bytes_and_rejects_other_answers() {
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    let (url, server) = serve_once("image/png", PNG);
    let image = share_image(
        url,
        pairs(&[
            ("symbol", "BTC-USDT"),
            ("positionId", "2122713668259942402"),
            ("showPnlRate", "false"),
        ]),
    )
    .expect("image");
    assert_eq!(image, PNG);
    let line = server.join().expect("server");
    assert!(
        line.starts_with("GET /openApi/swap/v1/user/positionShareImage?"),
        "{line}"
    );
    for part in [
        "symbol=BTC-USDT",
        "positionId=2122713668259942402",
        "showPnlRate=false",
        "signature=",
    ] {
        assert!(line.contains(part), "{line}");
    }

    let required = pairs(&[("symbol", "BTC-USDT"), ("positionId", "7")]);
    for (content_type, body, message) in [
        (
            "application/json",
            &b"{\"code\":100413,\"msg\":\"position not found\"}"[..],
            "position not found",
        ),
        (
            "application/json",
            &b"{\"code\":0,\"data\":{}}"[..],
            "JSON instead of a PNG",
        ),
        ("image/png", &b"GIF89a"[..], "not a PNG"),
    ] {
        let (url, server) = serve_once(content_type, body);
        let error = share_image(url, required.clone()).expect_err(message);
        assert!(error.to_string().contains(message), "{error}");
        server.join().expect("server");
    }
}

#[test]
fn position_share_image_checks_fields_before_sending() {
    for (extra, field) in [
        (("showVipInfo", "yes"), "showVipInfo"),
        (("positionId", "0"), "positionId"),
        (("recvWindow", "60001"), "recvWindow"),
        (("timestamp", "1"), "timestamp"),
    ] {
        let mut params = pairs(&[("symbol", "BTC-USDT")]);
        if extra.0 != "positionId" {
            params.push(("positionId".into(), "7".into()));
        }
        params.push((extra.0.into(), extra.1.into()));
        let error = share_image("http://127.0.0.1:9".into(), params).expect_err(field);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)) && error.to_string().contains(field),
            "{error}"
        );
    }
    let error = share_image("http://127.0.0.1:9".into(), pairs(&[("positionId", "7")]))
        .expect_err("symbol");
    assert!(error.to_string().contains("symbol"), "{error}");
}
