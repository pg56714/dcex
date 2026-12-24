use super::helpers::*;

#[tokio::test]
async fn unknown_dispatch_names_are_rejected_without_network() {
    let client = BybitClient::public(5_000, false, Duration::from_secs(1)).expect("client");
    let error = client
        .public_request("get_not_a_bybit_endpoint", Vec::new())
        .await
        .expect_err("public");
    assert!(
        error
            .to_string()
            .contains("unsupported Bybit public method")
    );
    let error = client
        .private_request("get_not_a_bybit_endpoint", Vec::new())
        .await
        .expect_err("private");
    assert!(
        error
            .to_string()
            .contains("unsupported Bybit private method")
    );
}

#[tokio::test]
async fn strategies_reject_inconsistent_fields_before_network() {
    let client = client("http://127.0.0.1:9".to_string());
    const TWAP: &[(&str, &str)] = &[
        ("category", "UTA_USDT"),
        ("product_symbol", "BTC-USDT-SWAP"),
        ("side", "Buy"),
        ("strategyType", "twap"),
        ("size", "1"),
        ("duration", "600"),
    ];
    let pov_params = r#"{"mode":"TradedVolume","participationRate":"5","referenceWindow":"60"}"#;
    let pov: Vec<(&str, &str)> = vec![
        ("category", "UTA_USDT"),
        ("symbol", "BTCUSDT"),
        ("side", "Buy"),
        ("strategyType", "pov"),
        ("size", "1"),
        ("povParams", pov_params),
    ];
    let with = |base: &[(&'static str, &'static str)], extra: &[(&'static str, &'static str)]| {
        let mut params: Vec<(&str, &str)> = base
            .iter()
            .filter(|(key, _)| extra.iter().all(|(other, _)| other != key))
            .copied()
            .collect();
        params.extend(extra.iter().filter(|(_, value)| !value.is_empty()));
        params
    };
    let pov_with = |extra: &[(&'static str, &'static str)]| {
        let mut params: Vec<(&str, &str)> = pov
            .iter()
            .filter(|(key, _)| extra.iter().all(|(other, _)| other != key))
            .copied()
            .collect();
        params.extend(extra.iter().filter(|(_, value)| !value.is_empty()));
        params
    };
    type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);
    let cases: Vec<Case> = vec![
        (
            "create_strategy",
            with(TWAP, &[("symbol", "BTCUSDT")]),
            "provide only one symbol parameter",
        ),
        (
            "create_strategy",
            with(
                TWAP,
                &[
                    ("product_symbol", ""),
                    ("category", ""),
                    ("symbol", "BTCUSDT"),
                ],
            ),
            "category is required for native symbols",
        ),
        (
            "create_strategy",
            with(TWAP, &[("category", "UTA_SPOT")]),
            "category does not match",
        ),
        (
            "create_strategy",
            with(
                TWAP,
                &[("product_symbol", "BTC-EUR-SWAP"), ("category", "")],
            ),
            "unsupported strategy product symbol/category",
        ),
        (
            "create_strategy",
            with(TWAP, &[("maker_only", "true"), ("postOnly", "1")]),
            "mutually exclusive",
        ),
        (
            "create_strategy",
            with(TWAP, &[("maker_only", "yes")]),
            "maker_only must be boolean",
        ),
        (
            "create_strategy",
            with(TWAP, &[("chaseDistance", "1"), ("chasePercentE4", "1")]),
            "chaseDistance and chasePercentE4 are mutually exclusive",
        ),
        (
            "create_strategy",
            with(TWAP, &[("subSize", "1"), ("orderCount", "2")]),
            "subSize, subPositionValue and orderCount are mutually exclusive",
        ),
        (
            "create_strategy",
            with(TWAP, &[("positionValue", "10")]),
            "provide exactly one of size or positionValue",
        ),
        (
            "create_strategy",
            with(TWAP, &[("limitPrice", "0")]),
            "limitPrice must be positive",
        ),
        (
            "create_strategy",
            with(TWAP, &[("leverageType", "1")]),
            "leverageType is only supported for UTA_SPOT",
        ),
        (
            "create_strategy",
            with(TWAP, &[("duration", "610")]),
            "TWAP duration must be divisible",
        ),
        (
            "create_strategy",
            with(
                TWAP,
                &[("strategyType", "chaseOrder"), ("chasePercentE4", "900")],
            ),
            "chasePercentE4 must be 0..=500",
        ),
        (
            "create_strategy",
            with(TWAP, &[("strategyType", "iceberg"), ("duration", "")]),
            "iceberg requires subSize, subPositionValue or orderCount",
        ),
        (
            "create_strategy",
            with(
                TWAP,
                &[
                    ("strategyType", "iceberg"),
                    ("duration", ""),
                    ("orderCount", "300"),
                ],
            ),
            "orderCount must be 1..=200",
        ),
        (
            "create_strategy",
            pov_with(&[("interval", "x")]),
            "invalid interval",
        ),
        (
            "create_strategy",
            pov_with(&[("interval", "2")]),
            "POV interval must be 0 or 5..=3600",
        ),
        (
            "create_strategy",
            pov_with(&[("size", "")]),
            "POV requires a size, value, duration or one-time stop condition",
        ),
        (
            "create_strategy",
            pov_with(&[("povParams", "[]")]),
            "povParams must be an object",
        ),
        (
            "create_strategy",
            pov_with(&[(
                "povParams",
                r#"{"mode":"TradedVolume","participationRate":"5","x":1}"#,
            )]),
            "unsupported povParams field",
        ),
        (
            "create_strategy",
            pov_with(&[(
                "povParams",
                r#"{"mode":"TradedVolume","participationRate":5}"#,
            )]),
            "participationRate must be a decimal string",
        ),
        (
            "create_strategy",
            pov_with(&[(
                "povParams",
                r#"{"mode":"TradedVolume","participationRate":"5.25"}"#,
            )]),
            "at most one decimal",
        ),
        (
            "create_strategy",
            pov_with(&[(
                "povParams",
                r#"{"mode":"TradedVolume","participationRate":"5","referenceWindow":"30"}"#,
            )]),
            "referenceWindow must be a string integer",
        ),
        (
            "create_strategy",
            pov_with(&[(
                "povParams",
                r#"{"mode":"SameSideLiquidity","participationRate":"5","depthReference":11}"#,
            )]),
            "depthReference must be an integer from 1 to 10",
        ),
        (
            "create_strategy",
            pov_with(&[("povParams", r#"{"mode":"Volume","participationRate":"5"}"#)]),
            "unsupported POV mode",
        ),
        (
            "create_strategy",
            pov_with(&[("limitPrice", "1")]),
            "unsupported strategy parameter: limitPrice",
        ),
        (
            "create_strategy",
            with(TWAP, &[("side", " ")]),
            "strategy parameters must not be empty",
        ),
        (
            "get_strategy_list",
            vec![("strategyType", "grid")],
            "unsupported strategyType",
        ),
        (
            "get_strategy_list",
            vec![("category", "UTA_OPTION")],
            "unsupported category",
        ),
        (
            "get_strategy_orders",
            vec![("strategyId", "s1"), ("status", "1")],
            "unsupported status",
        ),
        (
            "get_strategy_list",
            vec![("beginTimeE0", "5"), ("endTimeE0", "4")],
            "beginTimeE0 must not exceed endTimeE0",
        ),
    ];
    for (method, params, expected) in cases {
        let params = params
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let error = client
            .private_request(method, params)
            .await
            .expect_err(expected)
            .to_string();
        assert!(error.contains(expected), "{method} {expected}: {error}");
    }
}

/// Answers every request with a Bybit success envelope (or `time_body` for the server
/// time endpoint) and records each request.
fn recording_server(
    time_body: &'static str,
) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = seen.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut request = Vec::new();
            let mut buffer = [0u8; 8192];
            while let Ok(size) = stream.read(&mut buffer) {
                if size == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..size]);
                let text = String::from_utf8_lossy(&request);
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            let text = String::from_utf8_lossy(&request).into_owned();
            let body = if text.starts_with("GET /v5/market/time") {
                time_body
            } else {
                r#"{"retCode":0,"retMsg":"OK","result":{}}"#
            };
            log.lock().unwrap().push(text);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    (url, seen)
}

fn market(
    product_symbol: &str,
    exchange_symbol: &str,
    exchange_type: &str,
    product_type: &str,
    quote: &str,
) -> crate::product_table::MarketInfo {
    crate::product_table::MarketInfo {
        exchange: "bybit".into(),
        exchange_symbol: exchange_symbol.into(),
        product_symbol: product_symbol.into(),
        product_type: product_type.into(),
        exchange_type: exchange_type.into(),
        quote_currency: quote.into(),
        base_currency: "BTC".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn loaded_tables_map_strategy_and_batch_symbols_to_native_markets() {
    let (url, seen) = recording_server("{}");
    let client = client(url).with_product_table(crate::product_table::ProductTable::new(vec![
        market("BTC-USDT-SPOT", "BTCUSDT", "spot", "spot", "USDT"),
        market("BTC-USDT-SWAP", "BTCUSDT", "linear", "swap", "USDT"),
        market("BTC-USDC-SWAP", "BTCPERP", "linear", "swap", "USDC"),
        market("BTC-USD-SWAP", "BTCUSD", "inverse", "swap", "USD"),
        market(
            "BTC-USD-260327-FUTURES",
            "BTCUSDH26",
            "inverse",
            "futures",
            "USD",
        ),
        market(
            "BTC-USDT-260327-FUTURES",
            "BTC-27MAR26",
            "linear",
            "futures",
            "USDT",
        ),
        market(
            "BTC-USDT-260327-C-1-OPTION",
            "BTC-27MAR26-1-C",
            "option",
            "option",
            "USDT",
        ),
    ]));
    for (product_symbol, native, category) in [
        ("BTC-USDT-SPOT", "BTCUSDT", "UTA_SPOT"),
        ("BTC-USDT-SWAP", "BTCUSDT", "UTA_USDT"),
        ("BTC-USDC-SWAP", "BTCPERP", "UTA_USDC"),
        ("BTC-USD-SWAP", "BTCUSD", "UTA_INVERSE"),
        ("BTC-USD-260327-FUTURES", "BTCUSDH26", "UTA_INVERSE_FUTURE"),
        ("BTC-USDT-260327-FUTURES", "BTC-27MAR26", "UTA_USDT_FUTURE"),
    ] {
        let params = [
            ("product_symbol", product_symbol),
            ("side", "Buy"),
            ("strategyType", "twap"),
            ("size", "1"),
            ("duration", "600"),
        ]
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
        client
            .private_request("create_strategy", params)
            .await
            .expect(product_symbol);
        let request = seen.lock().unwrap().pop().unwrap();
        let body: serde_json::Value =
            serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(body["symbol"], native, "{product_symbol}");
        assert_eq!(body["category"], category, "{product_symbol}");
    }
    let orders = serde_json::json!([
        {"symbol": "BTC-USDT-SWAP", "side": "Buy", "orderType": "Market", "qty": "1"},
        {"symbol": "BTCUSDT", "side": "Sell", "orderType": "Market", "qty": "1"},
    ]);
    client
        .private_request(
            "place_batch_order",
            vec![
                ("category".into(), "linear".into()),
                ("request".into(), orders.to_string()),
            ],
        )
        .await
        .expect("batch");
    let request = seen.lock().unwrap().pop().unwrap();
    let body: serde_json::Value =
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["request"][0]["symbol"], "BTCUSDT");
    assert_eq!(body["request"][1]["symbol"], "BTCUSDT");
}

#[tokio::test]
async fn signed_requests_use_the_server_clock_once_when_syncing() {
    let ahead_ms = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
        + 3_600_000)
        .to_string();
    let time_body: &'static str = Box::leak(
        format!(r#"{{"retCode":0,"retMsg":"OK","result":{{"timeSecond":"0","timeNano":"{ahead_ms}000000"}}}}"#)
            .into_boxed_str(),
    );
    let (url, seen) = recording_server(time_body);
    let client = BybitClient::with_base_url(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        5_000,
        true,
        Duration::from_secs(10),
        url,
    )
    .expect("client");
    for _ in 0..2 {
        client
            .private_request(
                "get_wallet_balance",
                vec![("accountType".into(), "UNIFIED".into())],
            )
            .await
            .expect("wallet balance");
    }
    let requests = seen.lock().unwrap().clone();
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.starts_with("GET /v5/market/time"))
            .count(),
        1,
        "{requests:?}"
    );
    let timestamp: u64 = requests
        .last()
        .unwrap()
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .strip_prefix("x-bapi-timestamp:")
                .map(|v| v.trim().to_string())
        })
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        timestamp >= ahead_ms.parse::<u64>().unwrap() - 60_000,
        "{timestamp}"
    );
}

#[tokio::test]
async fn a_failed_server_time_fetch_falls_back_to_the_local_clock_for_a_while() {
    // A time response without a time: the fetch fails, the request still goes out.
    let (url, seen) = recording_server(r#"{"retCode":10016,"retMsg":"busy","result":{}}"#);
    let client = BybitClient::with_base_url(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        5_000,
        true,
        Duration::from_secs(10),
        url,
    )
    .expect("client");
    for _ in 0..2 {
        client
            .private_request(
                "get_wallet_balance",
                vec![("accountType".into(), "UNIFIED".into())],
            )
            .await
            .expect("wallet balance");
    }
    let requests = seen.lock().unwrap().clone();
    // One attempt only: the retry waits rather than delaying every request.
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.starts_with("GET /v5/market/time"))
            .count(),
        1,
        "{requests:?}"
    );
    assert_eq!(requests.len(), 3, "{requests:?}");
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

#[tokio::test]
async fn tax_v3_reports_check_type_number_and_window_before_sending() {
    let client = client("http://127.0.0.1:9".to_string());
    let report =
        |kind: &'static str, number: &'static str, start: &'static str, end: &'static str| {
            [
                ("type", kind),
                ("number", number),
                ("startTime", start),
                ("endTime", end),
            ]
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect::<Vec<_>>()
        };
    for (params, expected) in [
        (
            report("TRADE", "2", "1669261057", "1669261057"),
            "endTime must be later",
        ),
        // 2022-11-01 to 2023-01-01 is 61 days.
        (
            report("TRADE", "2", "1667260800", "1672531200"),
            "at most 60 days",
        ),
        (
            report("TRADE", "2", "1667264621000", "1669261057000"),
            "UNIX seconds",
        ),
        (
            report("ALL", "1", "1667264621", "1669261057"),
            "type must be TRADE",
        ),
        (
            report("EARN", "9", "1667264621", "1669261057"),
            "number must be 1 to 8",
        ),
    ] {
        let error = client
            .private_request("create_tax_report", params)
            .await
            .expect_err(expected);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_))
                && error.to_string().contains(expected),
            "{expected}: {error}"
        );
    }
}

#[tokio::test]
async fn shared_limit_and_time_rules_cover_hand_written_and_body_routes() {
    // Hand-written GET methods and the JSON-body catalog routes reject what the schema routes
    // reject, before any network call.
    let client = client("http://127.0.0.1:9".to_string());
    let zero_limit = [("limit", "0")];
    let reversed = [("startTime", "2000000000000"), ("endTime", "1000000000000")];
    // A `public ` prefix sends the case through public_request.
    for (name, params) in [
        ("public get_kline", &zero_limit[..]),
        ("get_transaction_log", &zero_limit),
        ("get_order_history", &reversed),
        ("get_alpha_lp_order_list", &zero_limit),
        ("get_card_reward_points_records", &reversed),
    ] {
        let params: Vec<(String, String)> = params
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let result = match name.strip_prefix("public ") {
            Some(public) => client.public_request(public, params).await,
            None => client.private_request(name, params).await,
        };
        let error = result.expect_err(name);
        let message = error.to_string();
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_))
                && (message.contains("limit") || message.contains("startTime")),
            "{name}: {message}"
        );
    }
}

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

/// The official Post Ad example: a fixed-rate ad sends an empty premium.
const P2P_AD: &[(&str, &str)] = &[
    ("tokenId", "USDT"),
    ("currencyId", "EUR"),
    ("side", "0"),
    ("priceType", "0"),
    ("premium", ""),
    ("price", "0.92"),
    ("minAmount", "20"),
    ("maxAmount", "45000"),
    ("paymentIds", r#"["7110"]"#),
    ("remark", "test"),
    (
        "tradingPreferenceSet",
        r#"{"isKyc":"1","nationalLimit":""}"#,
    ),
    ("quantity", "20000"),
    ("paymentPeriod", "15"),
    ("itemType", "ORIGIN"),
];

#[tokio::test]
async fn universal_transfers_send_member_ids_as_numbers() {
    let (address, handle) = single_shot_server();
    let client = client(format!("http://{address}"));
    let mut params = vec![
        ("coin", "USDT"),
        ("amount", "1"),
        ("fromMemberId", "592334"),
        ("toMemberId", "592335"),
        ("fromAccountType", "FUND"),
        ("toAccountType", "UNIFIED"),
    ];
    client
        .private_request("create_universal_transfer", owned(&params))
        .await
        .expect("transfer");
    let request = handle.join().expect("server");
    let body: serde_json::Value =
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["fromMemberId"], 592_334);
    assert_eq!(body["toMemberId"], 592_335);
    assert_eq!(body["amount"], "1");
    params[2].1 = "main";
    let error = client
        .private_request("create_universal_transfer", owned(&params))
        .await
        .expect_err("member ids are numeric");
    assert!(error.to_string().contains("fromMemberId"), "{error}");
}

#[tokio::test]
async fn p2p_fixed_rate_ads_send_the_official_empty_premium() {
    let (address, handle) = single_shot_server();
    let client = client(format!("http://{address}"));
    client
        .private_request("create_p2p_ad", owned(P2P_AD))
        .await
        .expect("fixed-rate ad");
    let request = handle.join().expect("server");
    assert!(request.starts_with("POST /v5/p2p/item/create HTTP/1.1\r\n"));
    let body: serde_json::Value =
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["premium"], "");
    assert_eq!(body["paymentIds"], serde_json::json!(["7110"]));
    assert_eq!(
        body["tradingPreferenceSet"],
        serde_json::json!({"isKyc": "1", "nationalLimit": ""})
    );
}

/// A method, its parameters, and the error it must raise before sending.
type RejectedCase<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);

#[tokio::test]
async fn p2p_requests_check_documented_values_before_sending() {
    let client = client("http://127.0.0.1:9".to_string());
    let ad = |changes: &[(&'static str, &'static str)]| {
        let mut pairs = P2P_AD.to_vec();
        for (key, value) in changes {
            pairs.retain(|(candidate, _)| candidate != key);
            if !value.is_empty() || *key == "premium" {
                pairs.push((key, value));
            }
        }
        pairs
    };
    let long_remark = "r".repeat(901);
    let long_message = "m".repeat(1001);
    let six_ids = r#"["1","2","3","4","5","6"]"#;
    let cases: Vec<RejectedCase<'_>> = vec![
        (
            "create_p2p_ad",
            ad(&[("priceType", "1")]),
            "premium is required for a variable-rate ad",
        ),
        (
            "create_p2p_ad",
            ad(&[("priceType", "2")]),
            "priceType must be 0",
        ),
        (
            "create_p2p_ad",
            ad(&[("paymentIds", six_ids)]),
            "at most 5 payment",
        ),
        (
            "create_p2p_ad",
            ad(&[("side", "2")]),
            "side must be 0 (buy) or 1",
        ),
        (
            "create_p2p_ad",
            ad(&[("itemType", "BLOCK")]),
            "itemType must be",
        ),
        (
            "create_p2p_ad",
            P2P_AD
                .iter()
                .copied()
                .filter(|(key, _)| *key != "premium")
                .collect(),
            "premium: required parameter is missing",
        ),
        (
            "create_p2p_ad",
            ad(&[("remark", "x")])
                .into_iter()
                .map(|(key, value)| {
                    (
                        key,
                        if key == "remark" {
                            long_remark.as_str()
                        } else {
                            value
                        },
                    )
                })
                .collect(),
            "remark may be at most 900",
        ),
        (
            "update_p2p_ad",
            vec![
                ("id", "1898988222063644672"),
                ("priceType", "0"),
                ("premium", ""),
                ("price", "0.914"),
                ("minAmount", "25"),
                ("maxAmount", "5000"),
                ("remark", ""),
                ("tradingPreferenceSet", "{}"),
                ("paymentIds", r#"["-1"]"#),
                ("actionType", "DELETE"),
                ("quantity", "1000"),
                ("paymentPeriod", "15"),
            ],
            "actionType must be MODIFY or ACTIVE",
        ),
        (
            "get_p2p_my_ads",
            vec![("size", "31")],
            "size must be 1 to 30",
        ),
        ("get_p2p_my_ads", vec![("status", "3")], "status must be 1"),
        (
            "get_p2p_ads",
            vec![
                ("tokenId", "USDT"),
                ("currencyId", "EUR"),
                ("side", "0"),
                ("size", "301"),
            ],
            "size must be 1 to 300",
        ),
        (
            "get_p2p_orders",
            vec![("page", "1"), ("size", "31")],
            "size must be 1 to 30",
        ),
        (
            "get_p2p_pending_orders",
            vec![("page", "1"), ("size", "3"), ("side", "2")],
            "side must be 0 (buy) or 1",
        ),
        (
            "get_p2p_chat_sessions",
            vec![("lastId", "0"), ("size", "10"), ("readStatus", "3")],
            "readStatus must be 0",
        ),
        (
            "get_p2p_chat_sessions",
            vec![
                ("lastId", "0"),
                ("size", "10"),
                ("readStatus", "2"),
                ("type", "GROUPS"),
            ],
            "type must be GROUP or SINGLE",
        ),
        (
            "get_p2p_chat_messages",
            vec![("lastId", "0"), ("limit", "31"), ("sessionId", "s")],
            "limit must be 1 to 30",
        ),
        (
            "send_p2p_chat_message",
            vec![
                ("message", "hi"),
                ("contentType", "gif"),
                ("sessionId", "s"),
                ("orderId", "1"),
            ],
            "contentType must be str, pic, pdf or video",
        ),
        (
            "send_p2p_chat_message",
            vec![
                ("message", long_message.as_str()),
                ("contentType", "str"),
                ("sessionId", "s"),
                ("orderId", "1"),
            ],
            "at most 1000 characters",
        ),
        (
            "review_p2p_seller_cancel_request",
            vec![("orderId", "1"), ("examineResult", "MAYBE")],
            "examineResult must be PASS or REJECT",
        ),
        (
            "review_p2p_seller_cancel_request",
            vec![
                ("orderId", "1"),
                ("examineResult", "REJECT"),
                ("rejectReason", "buyerRefuseOrderCancelReason_others"),
            ],
            "rejectProofs is required to reject",
        ),
        (
            "get_p2p_order_detail",
            vec![("orderId", " ")],
            "required parameter is empty",
        ),
    ];
    for (name, params, expected) in cases {
        let error = client
            .private_request(name, owned(&params))
            .await
            .expect_err(expected);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_))
                && error.to_string().contains(expected),
            "{name} {expected}: {error}"
        );
    }
}

#[tokio::test]
async fn p2p_chat_messages_accept_the_upload_page_spelling() {
    // The Send Chat Message table lists lowercase types; Upload Chat File says PIC.
    let (address, handle) = single_shot_server();
    let client = client(format!("http://{address}"));
    client
        .private_request(
            "send_p2p_chat_message",
            owned(&[
                ("message", "/fiat/p2p/oss/showObj/otc/9001/a.png"),
                ("contentType", "PIC"),
                ("sessionId", "aes_encrypted_session_id"),
                ("orderId", "1900004704665923584"),
            ]),
        )
        .await
        .expect("PIC message");
    let request = handle.join().expect("server");
    assert!(request.starts_with("POST /v5/p2p/chat/message/send_v1 HTTP/1.1\r\n"));
}

#[tokio::test]
async fn p2p_chat_files_are_signed_multipart_uploads() {
    let (address, handle) = single_shot_server();
    let client = client(format!("http://{address}"));
    client
        .upload_p2p_chat_file("grub.png", b"PNG-bytes")
        .await
        .expect("upload");
    let request = handle.join().expect("server");
    let (head, body) = request.split_once("\r\n\r\n").expect("head and body");
    assert!(head.starts_with("POST /v5/p2p/oss/upload_file HTTP/1.1\r\n"));
    let header = |name: &str| {
        head.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    };
    assert_eq!(
        header("content-type").as_deref(),
        Some("multipart/form-data; boundary=boundary-for-file")
    );
    assert_eq!(
        body,
        "--boundary-for-file\r\nContent-Disposition: form-data; name=\"upload_file\"; \
         filename=\"grub.png\"\r\nContent-Type: image/png\r\n\r\nPNG-bytes\r\n\
         --boundary-for-file--\r\n"
    );
    // pybit's _auth_binary: timestamp, API key and receive window, then the body bytes.
    let timestamp = header("x-bapi-timestamp").expect("timestamp");
    let signed = format!("{timestamp}api-key5000{body}");
    assert_eq!(
        header("x-bapi-sign"),
        Some(crate::crypto::hmac_sha256_hex(b"api-secret", signed.as_bytes()).expect("hmac"))
    );
    assert_eq!(header("x-bapi-recv-window").as_deref(), Some("5000"));
}

#[test]
fn p2p_errors_in_ret_code_are_errors() {
    let response = |body: &str| crate::http::HttpResponse {
        status: 200,
        headers: std::collections::BTreeMap::new(),
        body: body.as_bytes().to_vec(),
    };
    let error = super::super::signing::validate_response(&response(
        r#"{"ret_code":10001,"ret_msg":"params error","result":null}"#,
    ))
    .expect_err("ret_code error");
    assert!(
        error
            .to_string()
            .contains("Bybit API Error: [10001] params error"),
        "{error}"
    );
    let data = super::super::signing::validate_response(&response(
        r#"{"result":{"type":"IMAGE","url":"/fiat/a.png"},"ret_code":0,"ret_msg":"成功"}"#,
    ))
    .expect("ret_code success");
    assert_eq!(data["result"]["url"], "/fiat/a.png");
}

#[tokio::test]
async fn a_refused_timestamp_is_followed_by_a_new_server_time() {
    use crate::ws::test_peer::http_sequence;

    let time = |ahead_ms: u64| {
        let now = crate::exchange::unix_timestamp_ms().expect("time") + ahead_ms;
        format!(r#"{{"retCode":0,"retMsg":"OK","result":{{}},"time":{now}}}"#)
    };
    let ok = r#"{"retCode":0,"retMsg":"OK","result":{}}"#;
    let (url, calls) = http_sequence(vec![
        time(0),
        r#"{"retCode":10002,"retMsg":"invalid request, please check your server timestamp"}"#
            .into(),
        time(60_000),
        ok.into(),
        ok.into(),
    ]);
    let client = BybitClient::with_base_url(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        5_000,
        true,
        Duration::from_secs(5),
        url,
    )
    .expect("client");
    let balance = || {
        client.private_request(
            "get_wallet_balance",
            vec![("accountType".into(), "UNIFIED".into())],
        )
    };
    balance().await.expect_err("refused");
    balance().await.expect("balance");
    balance().await.expect("balance");

    let calls = calls.join().expect("server");
    let timed: Vec<_> = calls
        .iter()
        .map(|call| call.target.starts_with("/v5/market/time"))
        .collect();
    assert_eq!(timed, [true, false, true, false, false]);
    let timestamp = |index: usize| -> u64 {
        calls[index]
            .header("X-BAPI-TIMESTAMP")
            .and_then(|value| value.parse().ok())
            .expect("timestamp")
    };
    assert!(timestamp(3) - timestamp(1) >= 59_000);
}

#[test]
fn generated_transfer_ids_are_random_uuids() {
    let new_id = || crate::exchanges::bybit::params::generate_transfer_id().expect("id");
    let ids: std::collections::HashSet<_> = (0..1000).map(|_| new_id()).collect();
    assert_eq!(ids.len(), 1000);
    for id in &ids {
        let parts: Vec<_> = id.split('-').collect();
        assert_eq!(
            parts.iter().map(|part| part.len()).collect::<Vec<_>>(),
            [8, 4, 4, 4, 12]
        );
        assert!(parts[2].starts_with('4'), "{id}");
        assert!(parts[3].starts_with(['8', '9', 'a', 'b']), "{id}");
    }
    // Two programs that start together must not agree on the first characters either.
    let starts: std::collections::HashSet<_> = ids.iter().map(|id| &id[..8]).collect();
    assert!(starts.len() > 990, "{}", starts.len());
}
