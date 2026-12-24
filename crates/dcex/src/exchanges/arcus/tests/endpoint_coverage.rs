//! Offline route coverage for every Arcus REST dispatch name.
//!
//! Each case drives one dispatch name through the Perps `public_request` /
//! `private_request` or the Spot router against a local recording server and
//! asserts the HTTP method, path and key query/body fields match the official
//! Arcus API reference (<https://docs.arcus.xyz/api-reference/introduction>).

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};

use super::super::client::{ArcusClient, ArcusSpotClient};
use crate::http::block_on;

const MARKETS: &str = r#"{"markets":[{"marketId":7,"marketDisplayName":"BTC-USD","tickSize":"0.1","stepSize":"0.001","minOrderSize":"0.001","maxOrderSize":"100","minOrderNotional":"1"}]}"#;
const ACK: &str = r#"{"status":"ACK"}"#;
const ADDRESS: &str = "0x4444444444444444444444444444444444444444";
const TOKEN_A: &str = "0x1111111111111111111111111111111111111111";
const TOKEN_B: &str = "0x2222222222222222222222222222222222222222";

fn read_request(stream: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        let size = stream.read(&mut buffer).unwrap_or(0);
        if size == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..size]);
        let text = String::from_utf8_lossy(&data);
        if let Some(header_end) = text.find("\r\n\r\n") {
            let content_length = text[..header_end]
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())
                        .flatten()
                })
                .unwrap_or(0);
            if data.len() >= header_end + 4 + content_length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

/// Records every request; `GET /v1/markets` gets market metadata, others ACK.
fn multi_request_server() -> (String, Arc<AtomicBool>, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let address = listener.local_addr().expect("address");
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut requests = Vec::new();
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_nonblocking(false).expect("blocking stream");
                    stream
                        .set_read_timeout(Some(Duration::from_secs(10)))
                        .expect("read timeout");
                    let request = read_request(&mut stream);
                    let body = if request.starts_with("GET /v1/markets ") {
                        MARKETS
                    } else {
                        ACK
                    };
                    requests.push(request);
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                         Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(response.as_bytes());
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    if stop_flag.load(Ordering::SeqCst) || Instant::now() >= deadline {
                        return requests;
                    }
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) => panic!("accept failed: {error}"),
            }
        }
    });
    (format!("http://{address}"), stop, handle)
}

fn perps_client(base_url: &str) -> ArcusClient {
    let key = SigningKey::from_bytes(&[5u8; 32]);
    ArcusClient::new(
        Some(hex::encode(key.verifying_key().to_bytes())),
        Some(hex::encode(key.to_bytes())),
        Some(ADDRESS.to_string()),
        0,
        true,
        Duration::from_secs(10),
    )
    .expect("client")
    .with_base_url(base_url.to_string())
    .expect("base URL")
}

#[derive(Clone, Copy)]
enum Kind {
    Public,
    Private,
    Spot,
}

fn pairs(params: &[(&str, &str)]) -> Vec<(String, String)> {
    params
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

fn run(
    kind: Kind,
    name: &'static str,
    params: Vec<(String, String)>,
) -> (Result<Value, String>, Vec<String>) {
    let (base_url, stop, handle) = multi_request_server();
    let result = match kind {
        Kind::Public | Kind::Private => {
            let client = perps_client(&base_url);
            block_on(async move {
                match kind {
                    Kind::Public => client.public_request(name, params).await,
                    _ => client.private_request(name, params).await,
                }
            })
        }
        Kind::Spot => {
            let client = ArcusSpotClient::new(None, true, Duration::from_secs(10))
                .expect("spot client")
                .with_base_url(base_url.clone())
                .expect("spot base URL");
            block_on(async move { client.public_request(name, params).await })
        }
    };
    stop.store(true, Ordering::SeqCst);
    let requests = handle.join().expect("server thread");
    (
        result
            .map(|response| response.data)
            .map_err(|error| error.to_string()),
        requests,
    )
}

fn line(request: &str) -> &str {
    request.lines().next().unwrap_or_default()
}

fn body(request: &str) -> Value {
    serde_json::from_str(request.split_once("\r\n\r\n").map_or("", |(_, body)| body))
        .expect("JSON body")
}

fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    let head = request
        .split_once("\r\n\r\n")
        .map_or(request, |(head, _)| head);
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then_some(value.trim())
    })
}

/// (dispatch name, params, exact expected request line target)
#[allow(clippy::type_complexity)]
const PUBLIC_CASES: &[(&str, &[(&str, &str)], &str)] = &[
    (
        "get_leaderboard",
        &[("window", "30d"), ("sortBy", "pnl"), ("limit", "10")],
        "/v1/leaderboard?limit=10&sortBy=pnl&window=30d",
    ),
    ("get_service_info", &[], "/"),
    ("health", &[], "/health"),
    ("get_time", &[], "/v1/time"),
    ("get_markets", &[], "/v1/markets"),
    (
        "get_market_fee_schedules",
        &[("market", "BTC-USD")],
        "/v1/markets/feeSchedules?market=BTC-USD",
    ),
    (
        "get_corporate_actions",
        &[("limit", "10"), ("cursor", "c-1")],
        "/v1/corporateActions?cursor=c-1&limit=10",
    ),
    (
        "get_market_corporate_actions",
        &[("market", "7")],
        "/v1/corporateActions/7",
    ),
    ("get_lending_attributes", &[], "/v1/lendingAttributes"),
    (
        "get_spot_assets",
        &[("spotAsset", "SPY-USD-SPOT")],
        "/v1/spotAssets?spotAsset=SPY-USD-SPOT",
    ),
    (
        "get_spot_positions",
        &[("address", ADDRESS), ("accountIndex", "1")],
        "/v1/spotPositions?accountIndex=1&address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_spot_fills",
        &[
            ("address", ADDRESS),
            ("from", "1785801600123456"),
            ("limit", "10"),
        ],
        "/v1/spotFills?address=0x4444444444444444444444444444444444444444&from=1785801600123456&limit=10",
    ),
    (
        "get_interest_payments",
        &[("address", ADDRESS), ("to", "1785805200000000")],
        "/v1/interest?address=0x4444444444444444444444444444444444444444&to=1785805200000000",
    ),
    ("get_fee_tiers", &[], "/v1/feetiers"),
    ("get_commission_rates", &[], "/v1/commissionrates"),
    ("get_bbo", &[("market", "BTC-USD")], "/v1/bbo/BTC-USD"),
    (
        "get_l2_orderbook",
        &[("market", "BTC-USD"), ("nLevels", "5")],
        "/v1/l2OrderBook/BTC-USD?nLevels=5",
    ),
    ("get_mid_prices", &[], "/v1/mids"),
    ("get_live_prices", &[], "/v1/prices"),
    (
        "get_trades",
        &[("market", "BTC-USD"), ("limit", "10")],
        "/v1/trades?limit=10&market=BTC-USD",
    ),
    (
        "get_trade",
        &[("trade_id", "123"), ("market", "BTC-USD")],
        "/v1/trade/123?market=BTC-USD",
    ),
    (
        "get_candles",
        &[
            ("market", "BTC-USD"),
            ("timeframe", "1m"),
            ("to", "1700000000000000"),
        ],
        "/v1/candles?market=BTC-USD&timeframe=1m&to=1700000000000000",
    ),
    (
        // A ticker with a perpetual twin still goes out unchanged.
        "get_spot_candles",
        &[
            ("market", "AAPL"),
            ("timeframe", "5m"),
            ("to", "1776600000"),
            ("countback", "300"),
        ],
        "/v1/api-meta/candles?countback=300&market=AAPL&timeframe=5m&to=1776600000",
    ),
    (
        "get_account",
        &[("address", ADDRESS), ("accountIndex", "0")],
        "/v1/account?accountIndex=0&address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_account_stats",
        &[("address", ADDRESS)],
        "/v1/account/stats?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_positions",
        &[("address", ADDRESS)],
        "/v1/positions?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_leverages",
        &[("address", ADDRESS)],
        "/v1/leverages?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_open_orders",
        &[("address", ADDRESS)],
        "/v1/openOrders?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_order_history",
        &[("address", ADDRESS)],
        "/v1/orders?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_order_status",
        &[("order_id", "abc-1")],
        "/v1/order/abc-1",
    ),
    (
        "get_fills",
        &[("address", ADDRESS)],
        "/v1/fills?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_fill",
        &[("trade_id", "123"), ("address", ADDRESS)],
        "/v1/fill/123?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_transfer_updates",
        &[("address", ADDRESS)],
        "/v1/accountTransferUpdates?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_funding",
        &[("address", ADDRESS)],
        "/v1/funding?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_funding_rates",
        &[("market", "BTC-USD")],
        "/v1/fundingRates?market=BTC-USD",
    ),
    (
        "get_portfolio_history",
        &[("address", ADDRESS)],
        "/v1/portfolio?address=0x4444444444444444444444444444444444444444",
    ),
    (
        "get_rate_limit",
        &[("address", ADDRESS)],
        "/v1/rateLimit?address=0x4444444444444444444444444444444444444444",
    ),
];

#[test]
fn perps_read_routes_match_official_paths() {
    let mut failures = Vec::new();
    for (name, params, target) in PUBLIC_CASES {
        let (result, requests) = run(Kind::Public, name, pairs(params));
        let lines: Vec<&str> = requests.iter().map(|request| line(request)).collect();
        let expected = format!("GET {target} HTTP/1.1");
        match (&result, requests.as_slice()) {
            (Ok(_), [request]) if line(request) == expected => {
                if *name == "get_commission_rates" {
                    assert!(header(request, "x-api-key").is_none());
                    assert!(header(request, "x-signature").is_none());
                } else if header(request, "x-api-key").is_none() {
                    failures.push(format!("{name}: missing X-API-Key"));
                }
            }
            _ => failures.push(format!(
                "{name}: expected `{expected}`, got {result:?} / {lines:?}"
            )),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn assert_signed_post(request: &str, path: &str) -> Value {
    assert!(
        line(request).starts_with(&format!("POST {path}?address={ADDRESS} ")),
        "{}",
        line(request)
    );
    assert!(header(request, "x-api-key").is_some_and(|value| value.len() == 64));
    assert!(header(request, "x-timestamp").is_some_and(|value| value.parse::<u64>().is_ok()));
    assert!(header(request, "x-signature").is_some_and(|value| value.len() == 128));
    let sent = body(request);
    if let Some(orders) = sent["orders"].as_array() {
        assert!(!orders.is_empty());
        for order in orders {
            assert_eq!(order["address"], ADDRESS);
            assert_eq!(order["accountIndex"], 0);
        }
    } else {
        assert_eq!(sent["address"], ADDRESS);
        assert_eq!(sent["accountIndex"], 0);
    }
    sent
}

#[test]
fn place_order_resolves_market_then_posts_signed_body() {
    let (result, requests) = run(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "sell"),
            ("price", "50000.5"),
            ("quantity", "0.002"),
            ("time_in_force", "ALO"),
            ("reduce_only", "true"),
            ("client_order_id", "cid_1"),
        ]),
    );
    result.expect("place order");
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(line(&requests[0]), "GET /v1/markets HTTP/1.1");
    let sent = assert_signed_post(&requests[1], "/v1/placeOrder");
    assert_eq!(sent["marketId"], 7);
    assert_eq!(sent["orderSide"], "SELL");
    assert_eq!(sent["orderType"], "LIMIT");
    assert_eq!(sent["timeInForce"], "ALO");
    assert_eq!(sent["reduceOnly"], true);
    assert_eq!(sent["clientId"], "cid_1");
    assert_eq!(sent["price"], "50000.5");
    assert_eq!(sent["quantity"], "0.002");
}

#[test]
fn cancel_order_posts_order_id_kind() {
    let (result, requests) = run(
        Kind::Private,
        "cancel_order",
        pairs(&[("product_symbol", "BTC-USD"), ("order_id", "ord-9")]),
    );
    result.expect("cancel order");
    assert_eq!(requests.len(), 2, "{requests:?}");
    let sent = assert_signed_post(&requests[1], "/v1/cancelOrder");
    assert_eq!(sent["kind"], "orderId");
    assert_eq!(sent["orderId"], "ord-9");
    assert_eq!(sent["marketId"], 7);
}

#[test]
fn cancel_all_and_set_leverage_use_legacy_signed_routes() {
    let (result, requests) = run(Kind::Private, "cancel_all_orders", Vec::new());
    result.expect("cancel all");
    let [request] = requests.as_slice() else {
        panic!("account-wide cancel-all must not look up markets: {requests:?}");
    };
    let sent = assert_signed_post(request, "/v1/cancelAllOrders");
    assert!(sent.get("marketId").is_none());

    let (result, requests) = run(
        Kind::Private,
        "cancel_all_orders",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("valid_until", "1900000000000"),
        ]),
    );
    result.expect("market cancel all");
    let sent = assert_signed_post(requests.last().expect("post"), "/v1/cancelAllOrders");
    assert_eq!(sent["marketId"], 7);
    assert_eq!(sent["validUntil"], 1_900_000_000_000u64);

    let (result, requests) = run(
        Kind::Private,
        "set_leverage",
        pairs(&[
            ("product_symbol", "BTC-USD-SWAP"),
            ("leverage", "10"),
            ("isolated", "true"),
        ]),
    );
    result.expect("set leverage");
    let sent = assert_signed_post(requests.last().expect("post"), "/v1/setLeverage");
    assert_eq!(sent["marketId"], 7);
    assert_eq!(sent["leverage"], 10);
    assert_eq!(sent["isolated"], true);
}

#[test]
fn batch_place_and_modify_sign_every_item() {
    let good_til = (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_micros() as u64
        + 40 * 86_400 * 1_000_000)
        .to_string();
    let orders = json!([
        {"product_symbol": "BTC-USD", "side": "BUY", "price": "100", "quantity": "0.01"},
        {"product_symbol": "BTC-USD", "side": "SELL", "price": "200", "quantity": "0.01", "reduce_only": true}
    ]);
    let (result, requests) = run(
        Kind::Private,
        "batch_place_orders",
        vec![("orders".to_string(), orders.to_string())],
    );
    result.expect("batch place");
    let sent = body(requests.last().expect("post"));
    assert!(
        line(requests.last().unwrap())
            .starts_with(&format!("POST /v1/batchPlaceOrders?address={ADDRESS} "))
    );
    let items = sent["orders"].as_array().expect("orders");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["orderSide"], "BUY");
    assert_eq!(items[1]["reduceOnly"], true);
    assert!(items.iter().all(|item| {
        item["signature"]
            .as_str()
            .is_some_and(|value| value.len() == 128)
    }));
    // `na` is the documented name of a plain batch and is sent as given.
    let (result, requests) = run(
        Kind::Private,
        "batch_place_orders",
        vec![
            ("orders".to_string(), orders.to_string()),
            ("grouping".to_string(), "na".to_string()),
        ],
    );
    result.expect("plain batch named na");
    assert_eq!(body(requests.last().expect("post"))["grouping"], "na");

    let modifies = json!([{
        "product_symbol": "BTC-USD", "side": "BUY", "price": "101", "quantity": "0.02",
        "good_til_time": good_til, "time_in_force": "GTT", "reduce_only": false, "order_id": "o-1"
    }]);
    let (result, requests) = run(
        Kind::Private,
        "batch_modify_orders",
        vec![("modifies".to_string(), modifies.to_string())],
    );
    result.expect("batch modify");
    let request = requests.last().expect("post");
    assert!(line(request).starts_with(&format!("POST /v1/batchModifyOrders?address={ADDRESS} ")));
    let sent = body(request);
    assert_eq!(sent["modifies"][0]["orderId"], "o-1");
    assert_eq!(sent["modifies"][0]["side"], "BUY");
}

#[test]
fn internal_transfer_posts_wallet_signed_body_without_api_headers() {
    let transfer = json!({
        "ethereumAddress": ADDRESS,
        "fromAccountIndex": 0,
        "toAccountIndex": 1,
        "amount": "1000000",
        "nonce": "1718644999000",
        "signature": {"r": format!("0x{}", "ab".repeat(32)), "s": format!("0x{}", "cd".repeat(32)), "v": "0x1b"}
    });
    let (result, requests) = run(
        Kind::Private,
        "submit_internal_transfer",
        vec![("signed_transfer_json".to_string(), transfer.to_string())],
    );
    result.expect("transfer");
    let [request] = requests.as_slice() else {
        panic!("expected one request, got {requests:?}");
    };
    assert_eq!(line(request), "POST /v1/transfer HTTP/1.1");
    assert!(header(request, "x-signature").is_none());
    assert_eq!(body(request), transfer);
}

#[test]
fn key_signed_transfer_signs_the_transfer_payload() {
    let params = |from: &str, to: &str, amount: &str| {
        pairs(&[
            ("ethereumAddress", ADDRESS),
            ("fromAccountIndex", from),
            ("toAccountIndex", to),
            ("amount", amount),
            ("nonce", "1718644999000"),
        ])
    };
    let (result, requests) = run(
        Kind::Private,
        "transfer_between_subaccounts",
        params("0", "1", "100000000000"),
    );
    result.expect("key-signed transfer");
    let [request] = requests.as_slice() else {
        panic!("expected one request, got {requests:?}");
    };
    assert_eq!(line(request), "POST /v1/transfer HTTP/1.1");
    let sent = body(request);
    assert_eq!(
        sent,
        json!({"ethereumAddress": ADDRESS, "fromAccountIndex": 0, "toAccountIndex": 1,
               "amount": "100000000000", "nonce": "1718644999000"})
    );
    let timestamp: u64 = header(request, "x-timestamp").unwrap().parse().unwrap();
    let canonical = format!(
        r#"{{"ad":"{ADDRESS}","af":0,"at":1,"ct":{timestamp},"n":"1718644999000","op":6,"q":100000000000,"v":1}}"#
    );
    let signature = ed25519_dalek::Signature::from_slice(
        &hex::decode(header(request, "x-signature").unwrap()).unwrap(),
    )
    .unwrap();
    let key = SigningKey::from_bytes(&[5; 32]).verifying_key();
    assert_eq!(
        header(request, "x-api-key"),
        Some(hex::encode(key.to_bytes()).as_str())
    );
    key.verify_strict(canonical.as_bytes(), &signature)
        .expect("TransferV1 signature");
    // The same index, a zero amount or another wallet never reaches the wire.
    for params in [
        params("1", "1", "100"),
        params("0", "1", "0"),
        params("0", "10", "100"),
        params("0", "1", "1.5"),
        params("0", "1", "20000000000000001"),
    ] {
        assert_rejected_offline(Kind::Private, "transfer_between_subaccounts", params);
    }
    let mut other = params("0", "1", "100");
    other[0].1 = format!("0x{}", "55".repeat(20));
    assert_rejected_offline(Kind::Private, "transfer_between_subaccounts", other);
}

fn option_series(amount: &str) -> Vec<(String, String)> {
    pairs(&[
        ("sellToken", TOKEN_A),
        ("buyToken", TOKEN_B),
        (amount, "1000"),
        ("optionUnderlying", "NVDA"),
        ("optionOracle", ADDRESS),
        ("optionKind", "call"),
        ("optionStrike", "192.5"),
        ("optionStartTime", "0"),
        ("optionExpiry", "1797494400"),
    ])
}

#[test]
fn invalid_router_queries_are_rejected_offline() {
    let rfq = pairs(&[
        ("sellToken", TOKEN_A),
        ("buyToken", TOKEN_B),
        ("sellAmount", "1000"),
    ]);
    for (key, value) in [
        ("allowWrapped", "yes"),
        ("smartWallet", "0x1"),
        ("sourceInclude", "arcus,uniswap"),
        ("sourceExclude", ""),
        ("buyAmount", "1"),
        ("taker", ADDRESS),
    ] {
        let params = [rfq.clone(), pairs(&[(key, value)])].concat();
        assert_rejected_offline(Kind::Spot, "get_price", params);
    }
    let series = option_series("sellAmount");
    assert_rejected_offline(
        Kind::Spot,
        "get_option_price",
        [series.clone(), pairs(&[("buyAmount", "1")])].concat(),
    );
    for (key, value) in [
        ("sellAmount", None),
        ("optionUnderlying", None),
        ("optionOracle", Some("0x1")),
        ("optionKind", Some("CALL")),
        ("optionStrike", Some("192.50")),
        ("optionStartTime", Some("now")),
        ("optionExpiry", Some("1797494400000")),
    ] {
        let mut params = series.clone();
        params.retain(|(name, _)| name != key);
        params.extend(value.map(|value| (key.to_string(), value.to_string())));
        assert_rejected_offline(Kind::Spot, "get_option_price", params);
    }
    for params in [
        pairs(&[]),
        pairs(&[("underlying", "")]),
        pairs(&[("underlying", "NVDA"), ("expiry", "0")]),
        pairs(&[("underlying", "NVDA"), ("strike", "-1")]),
    ] {
        assert_rejected_offline(Kind::Spot, "get_options_book", params);
    }
}

#[test]
fn spot_candles_need_a_start_or_a_count_in_unix_seconds() {
    let base = [
        ("market", "AAPL"),
        ("timeframe", "5m"),
        ("to", "1776600000"),
    ];
    assert_rejected_offline(Kind::Public, "get_spot_candles", pairs(&base));
    for (key, value) in [
        ("from", "1776600000000"),
        ("countback", "0"),
        ("countback", "1501"),
    ] {
        let params = [pairs(&base), pairs(&[(key, value)])].concat();
        assert_rejected_offline(Kind::Public, "get_spot_candles", params);
    }
}

#[test]
fn spot_router_routes_match_official_paths() {
    #[allow(clippy::type_complexity)]
    let cases: &[(&str, Vec<(String, String)>, &str)] = &[
        ("health", Vec::new(), "/health"),
        ("get_tokens", Vec::new(), "/v1/tokens"),
        ("get_deployment", Vec::new(), "/v1/deployment"),
        (
            "get_options_book",
            pairs(&[
                ("underlying", "NVDA"),
                ("expiry", "1797494400"),
                ("strike", "205"),
            ]),
            "/v1/options/book",
        ),
        ("get_option_price", option_series("sellAmount"), "/v1/price"),
        (
            "get_option_quote",
            [
                option_series("buyAmount"),
                pairs(&[("taker", ADDRESS), ("slippageBps", "50")]),
            ]
            .concat(),
            "/v1/quote",
        ),
        (
            "get_option_status",
            vec![
                ("venue".into(), "arcus".into()),
                ("id".into(), format!("0x{}", "11".repeat(32))),
            ],
            "/v1/status",
        ),
        (
            "get_price",
            pairs(&[
                ("sellToken", TOKEN_A),
                ("buyToken", TOKEN_B),
                ("sellAmount", "1000"),
            ]),
            "/v1/price",
        ),
        (
            "get_quote",
            pairs(&[
                ("sellToken", TOKEN_A),
                ("buyToken", TOKEN_B),
                ("sellAmount", "1000"),
                ("taker", ADDRESS),
                ("slippageBps", "50"),
            ]),
            "/v1/quote",
        ),
    ];
    for (name, params, path) in cases {
        let (result, requests) = run(Kind::Spot, name, params.clone());
        result.unwrap_or_else(|error| panic!("{name}: {error}"));
        let [request] = requests.as_slice() else {
            panic!("{name}: expected one request, got {requests:?}");
        };
        let target = line(request).split(' ').nth(1).unwrap_or_default();
        assert_eq!(target.split('?').next(), Some(*path), "{name}");
        assert!(line(request).starts_with("GET "), "{name}");
        for (key, value) in params {
            assert!(
                target.contains(&format!("{key}={value}")),
                "{name}: {key} missing from {target}"
            );
        }
    }
}

fn assert_rejected_offline(kind: Kind, name: &'static str, params: Vec<(String, String)>) {
    let (result, requests) = run(kind, name, params.clone());
    assert!(result.is_err(), "{name} should be rejected: {params:?}");
    assert!(
        requests
            .iter()
            .all(|request| line(request).starts_with("GET /v1/markets ")),
        "{name} sent a non-lookup request before validation: {requests:?}"
    );
}

#[test]
fn unsafe_orders_are_rejected_before_any_state_changing_request() {
    // MARKET orders must be IOC.
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("order_type", "MARKET"),
            ("price", "100"),
            ("quantity", "0.01"),
        ]),
    );
    // Price must align with tickSize and quantity with stepSize.
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100.05"),
            ("quantity", "0.01"),
        ]),
    );
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100"),
            ("quantity", "0.0015"),
        ]),
    );
    // Orders above maxOrderSize or below minOrderNotional are rejected.
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100"),
            ("quantity", "101"),
        ]),
    );
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "0.1"),
            ("quantity", "0.001"),
        ]),
    );
    // Undocumented keys are rejected instead of being silently dropped from the signed body.
    for (name, key) in [
        ("place_order", "post_only"),
        ("place_order", "stp_mode"),
        ("modify_order", "order_type"),
    ] {
        let mut params = pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100"),
            ("quantity", "0.01"),
            (key, "true"),
        ]);
        if name == "modify_order" {
            params.extend(pairs(&[
                ("order_id", "1"),
                ("time_in_force", "GTT"),
                ("reduce_only", "false"),
                ("good_til_time", "99999999999999999"),
            ]));
        }
        assert_rejected_offline(Kind::Private, name, params);
    }
    // Modify must identify exactly one order.
    assert_rejected_offline(
        Kind::Private,
        "modify_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100"),
            ("quantity", "0.01"),
            ("time_in_force", "GTT"),
            ("reduce_only", "false"),
            ("good_til_time", "99999999999999999"),
        ]),
    );
    // Leverage bounds, dead-man switch window and batch limits.
    assert_rejected_offline(
        Kind::Private,
        "set_leverage",
        pairs(&[("product_symbol", "BTC-USD"), ("leverage", "0")]),
    );
    assert_rejected_offline(Kind::Private, "schedule_cancel", pairs(&[("time", "1")]));
    assert_rejected_offline(
        Kind::Private,
        "batch_place_orders",
        pairs(&[("orders", "[]")]),
    );
    // Transfers between the same account index are rejected.
    assert_rejected_offline(
        Kind::Private,
        "submit_internal_transfer",
        vec![(
            "signed_transfer_json".to_string(),
            json!({"ethereumAddress": ADDRESS, "fromAccountIndex": 1, "toAccountIndex": 1})
                .to_string(),
        )],
    );
    // Path identifiers cannot inject additional segments.
    assert_rejected_offline(
        Kind::Public,
        "get_order_status",
        pairs(&[("order_id", "../x")]),
    );
    assert_rejected_offline(Kind::Public, "get_bbo", pairs(&[("market", "BTC/USD")]));
    // Spot router validates addresses and distinct tokens.
    assert_rejected_offline(
        Kind::Spot,
        "get_price",
        pairs(&[
            ("sellToken", TOKEN_A),
            ("buyToken", TOKEN_A),
            ("sellAmount", "1"),
        ]),
    );
    // Withdrawals are intentionally unsupported.
    assert_rejected_offline(Kind::Private, "withdraw", Vec::new());
    assert_rejected_offline(Kind::Public, "get_unknown", Vec::new());
}

#[test]
fn tpsl_groupings_sign_each_leg_with_the_documented_operation() {
    for grouping in ["partialTpsl", "positionTpsl", "entryTpsl"] {
        let quantity = if grouping == "positionTpsl" {
            "0"
        } else {
            "0.01"
        };
        let mut orders = vec![
            json!({"product_symbol":"BTC-USD","side":"SELL","price":"100","quantity":quantity,"tpsl_type":"TAKE_PROFIT","stop_price":"110","reduce_only":true}),
            json!({"product_symbol":"BTC-USD","side":"SELL","price":"100","quantity":quantity,"tpsl_type":"STOP_LOSS","stop_price":"90","reduce_only":true}),
        ];
        if grouping == "entryTpsl" {
            orders.insert(
                0,
                json!({"product_symbol":"BTC-USD","side":"BUY","price":"100","quantity":"0.01"}),
            );
        }
        let (result, requests) = run(
            Kind::Private,
            "batch_place_orders",
            vec![
                ("orders".into(), serde_json::to_string(&orders).unwrap()),
                ("grouping".into(), grouping.into()),
            ],
        );
        result.expect(grouping);
        let sent = assert_signed_post(requests.last().unwrap(), "/v1/batchPlaceOrders");
        assert_eq!(sent["grouping"], grouping);
        let key = SigningKey::from_bytes(&[5; 32]).verifying_key();
        for (index, order) in sent["orders"].as_array().unwrap().iter().enumerate() {
            let entry = grouping == "entryTpsl" && index == 0;
            let canonical = json!({"ad":ADDRESS,"ai":0,"ct":order["timestamp"],
                "g":order["goodTilTime"].as_str().unwrap().parse::<u64>().unwrap()*1000,
                "m":7,"op":if entry {1} else {4},"p":1000,
                "q":if grouping == "positionTpsl" {0} else {10},
                "r":if entry {0} else {1},"s":if entry {0} else {1},"t":0,"v":1});
            let signature = ed25519_dalek::Signature::from_slice(
                &hex::decode(order["signature"].as_str().unwrap()).unwrap(),
            )
            .unwrap();
            key.verify_strict(&serde_json::to_vec(&canonical).unwrap(), &signature)
                .expect("typed signature");
            if !entry {
                assert_eq!(order["quantity"], quantity);
                assert!(order["stopPrice"].is_string());
            }
        }
    }
}

#[test]
fn single_tpsl_orders_sign_the_trigger_operation() {
    // A standalone STOP_LOSS may open a position (reduce_only false); it signs op 4.
    let (result, requests) = run(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "SELL"),
            ("price", "100"),
            ("quantity", "0.01"),
            ("tpsl_type", "STOP_LOSS"),
            ("stop_price", "90"),
        ]),
    );
    result.expect("standalone stop loss");
    let request = requests.last().unwrap();
    let sent = assert_signed_post(request, "/v1/placeOrder");
    assert_eq!(sent["tpslType"], "STOP_LOSS");
    assert_eq!(sent["stopPrice"], "90");
    assert_eq!(sent["reduceOnly"], false);
    let canonical = json!({"ad":ADDRESS,"ai":0,"ct":sent["timestamp"],
        "g":sent["goodTilTime"].as_str().unwrap().parse::<u64>().unwrap()*1000,
        "m":7,"op":4,"p":1000,"q":10,"r":0,"s":1,"t":0,"v":1});
    let signature = ed25519_dalek::Signature::from_slice(
        &hex::decode(header(request, "x-signature").unwrap()).unwrap(),
    )
    .unwrap();
    SigningKey::from_bytes(&[5; 32])
        .verifying_key()
        .verify_strict(&serde_json::to_vec(&canonical).unwrap(), &signature)
        .expect("trigger signature");
    // Reduce-only orders, TPSLs included, are exempt from minOrderNotional.
    for extra in [
        [("reduce_only", "true"), ("order_type", "LIMIT")],
        [("tpsl_type", "TAKE_PROFIT"), ("reduce_only", "true")],
    ] {
        let mut params = vec![
            ("product_symbol", "BTC-USD"),
            ("side", "SELL"),
            ("price", "100"),
            ("quantity", "0.001"),
        ];
        params.extend(extra);
        if extra[0].0 == "tpsl_type" {
            params.push(("stop_price", "110"));
        }
        let (result, requests) = run(Kind::Private, "place_order", pairs(&params));
        result.expect("reduce-only order below minOrderNotional");
        assert_signed_post(requests.last().unwrap(), "/v1/placeOrder");
    }
    // A STOP_LOSS that opens a position is held to the floor like any opening order.
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD"),
            ("side", "SELL"),
            ("price", "100"),
            ("quantity", "0.001"),
            ("tpsl_type", "STOP_LOSS"),
            ("stop_price", "90"),
        ]),
    );
}

#[test]
fn invalid_tpsl_groups_never_submit_orders() {
    let single = |extra: &[(&str, &str)]| {
        let mut params = vec![
            ("product_symbol", "BTC-USD"),
            ("side", "SELL"),
            ("price", "100"),
            ("quantity", "0.01"),
            ("stop_price", "110"),
        ];
        params.extend_from_slice(extra);
        pairs(&params)
    };
    // TAKE_PROFIT must reduce only, and a TPSL LIMIT order must be GTT.
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        single(&[("tpsl_type", "TAKE_PROFIT")]),
    );
    assert_rejected_offline(
        Kind::Private,
        "place_order",
        single(&[
            ("tpsl_type", "TAKE_PROFIT"),
            ("reduce_only", "true"),
            ("time_in_force", "IOC"),
        ]),
    );
    let leg = json!({"product_symbol":"BTC-USD","side":"SELL","price":"100","quantity":"0.01","tpsl_type":"STOP_LOSS","stop_price":"90","reduce_only":true});
    // A plain batch, grouping omitted or `na`, carries no TPSL legs.
    assert_rejected_offline(
        Kind::Private,
        "batch_place_orders",
        vec![
            ("orders".into(), json!([leg.clone()]).to_string()),
            ("grouping".into(), "na".into()),
        ],
    );
    for (group, orders) in [
        ("positionTpsl", json!([leg.clone()])),
        ("partialTpsl", json!([leg.clone(), leg.clone()])),
        ("entryTpsl", json!([leg.clone()])),
        ("orderTpsl", json!([leg])),
    ] {
        assert_rejected_offline(
            Kind::Private,
            "batch_place_orders",
            vec![
                ("orders".into(), orders.to_string()),
                ("grouping".into(), group.into()),
            ],
        );
    }
}

#[test]
fn wallet_key_administration_preserves_scope_and_caller_signature() {
    let signed = serde_json::json!({"address":format!("0x{}","44".repeat(20)),"publicKey":"33".repeat(32),"apiWalletName":"trade","accountIndex":255,"nonce":"nonce1","signature":{"r":"11".repeat(32),"s":"22".repeat(32),"v":"1b"}});
    for (name, path) in [
        ("create_api_key_signed", "/v1/createApiKey"),
        ("revoke_api_key_signed", "/v1/revokeApiKey"),
    ] {
        let (result, requests) = run(
            Kind::Private,
            name,
            vec![("body".into(), signed.to_string())],
        );
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(requests.len(), 1);
        assert_eq!(line(&requests[0]), format!("POST {path} HTTP/1.1"));
        assert_eq!(body(&requests[0]), signed);
        assert!(header(&requests[0], "x-api-key").is_none());
        assert!(header(&requests[0], "x-signature").is_none());
    }
    let (result, requests) = run(Kind::Public, "get_api_keys", vec![]);
    assert!(result.is_ok(), "{result:?}");
    assert!(!line(&requests[0]).contains("accountIndex"));
    assert!(header(&requests[0], "x-api-key").is_none());
    let (result, requests) = run(
        Kind::Public,
        "get_api_keys",
        pairs(&[("accountIndex", "255")]),
    );
    assert!(result.is_err());
    assert!(requests.is_empty());
}

#[test]
fn documented_paging_filters_min_size_and_spot_withdrawals_reach_the_wire() {
    // Change log: GET /v1/apiKeys pages with limit (1..=1000) and from/to in epoch ms.
    let (result, requests) = run(
        Kind::Public,
        "get_api_keys",
        pairs(&[
            ("limit", "50"),
            ("from", "1700000000000"),
            ("to", "1700000100000"),
        ]),
    );
    assert!(result.is_ok(), "{result:?}");
    let first = line(&requests[0]);
    for part in ["limit=50", "from=1700000000000", "to=1700000100000"] {
        assert!(first.contains(part), "{first}");
    }
    for (key, value) in [("limit", "0"), ("from", "-1"), ("verbose", "1")] {
        let (result, requests) = run(Kind::Public, "get_api_keys", pairs(&[(key, value)]));
        assert!(requests.is_empty(), "{key}");
        let message = result.expect_err(key);
        assert!(message.contains(key), "{message}");
    }
    // GET /v1/affiliate/referees: `parent` pages one referee's downline.
    let parent = "0x5555555555555555555555555555555555555555";
    let (result, requests) = run(
        Kind::Private,
        "get_referees",
        pairs(&[("address", ADDRESS), ("parent", parent)]),
    );
    assert!(result.is_ok(), "{result:?}");
    assert!(line(&requests[0]).contains(&format!("parent={parent}")));
    // placeOrder schema: minSize is a body field outside the signed payload.
    let (result, requests) = run(
        Kind::Private,
        "place_order",
        pairs(&[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "buy"),
            ("price", "50000.5"),
            ("quantity", "0.002"),
            ("min_size", "0.001"),
        ]),
    );
    result.expect("place order");
    let sent = assert_signed_post(&requests[1], "/v1/placeOrder");
    assert_eq!(sent["minSize"], "0.001");
    // POST /v1/withdraw (API-key mode): spotAssetId > 0 adds `sa` to the WithdrawV1 payload.
    let (result, requests) = run(
        Kind::Private,
        "create_withdrawal",
        pairs(&[
            ("ethereumAddress", ADDRESS),
            ("amount", "70000000"),
            ("nonce", "1718644999000"),
            ("spotAssetId", "1"),
        ]),
    );
    assert!(result.is_ok(), "{result:?}");
    let [request] = requests.as_slice() else {
        panic!("expected one request, got {requests:?}");
    };
    assert_eq!(line(request), "POST /v1/withdraw HTTP/1.1");
    assert_eq!(body(request)["spotAssetId"], 1);
    let timestamp: u64 = header(request, "x-timestamp").unwrap().parse().unwrap();
    let canonical = format!(
        r#"{{"ad":"{ADDRESS}","ai":0,"ct":{timestamp},"n":"1718644999000","op":5,"q":70000000,"sa":1,"v":1}}"#
    );
    let signature = ed25519_dalek::Signature::from_slice(
        &hex::decode(header(request, "x-signature").unwrap()).unwrap(),
    )
    .unwrap();
    SigningKey::from_bytes(&[5; 32])
        .verifying_key()
        .verify_strict(canonical.as_bytes(), &signature)
        .expect("WithdrawV1 spot signature");
}

#[tokio::test]
async fn every_typed_wrapper_reaches_dispatch() {
    // The typed Rust methods must reach the same dispatch Python calls by name.
    let url = crate::exchanges::wrapper_dispatch::instant_server();
    let client = perps_client(&url);
    crate::exchanges::wrapper_dispatch::assert_dispatch(
        "arcus",
        "ArcusClient",
        |name, public, params| {
            let client = &client;
            async move {
                if public {
                    client.public_request(name, params).await
                } else {
                    client.private_request(name, params).await
                }
            }
        },
    )
    .await;
}

#[tokio::test]
async fn every_typed_spot_wrapper_reaches_dispatch() {
    // The typed Rust methods must reach the same dispatch Python calls by name.
    let url = crate::exchanges::wrapper_dispatch::instant_server();
    let client = ArcusSpotClient::new(Some("spot-key".into()), true, Duration::from_secs(10))
        .expect("client")
        .with_base_url(url.clone())
        .expect("base URL");
    crate::exchanges::wrapper_dispatch::assert_dispatch(
        "arcus",
        "ArcusSpotClient",
        |name, public, params| {
            let client = &client;
            async move {
                if public {
                    client.public_request(name, params).await
                } else {
                    client.private_request(name, params).await
                }
            }
        },
    )
    .await;
}

#[tokio::test]
async fn every_typed_request_reaches_dispatch() {
    // Hand-written typed requests (outside the wrapper macro) must reach dispatch too.
    use crate::exchanges::wrapper_dispatch::note_typed_call as note;
    let url = crate::exchanges::wrapper_dispatch::instant_server();
    let client = ArcusSpotClient::new(Some("spot-key".into()), true, Duration::from_secs(10))
        .expect("client")
        .with_base_url(url.clone())
        .expect("base URL");
    let (mut called, mut failures) = (Vec::new(), Vec::new());
    note(
        &mut called,
        &mut failures,
        "get_status",
        client.get_status("1").send().await,
    );
    note(
        &mut called,
        &mut failures,
        "get_option_status",
        client.get_option_status("1").send().await,
    );
    crate::exchanges::wrapper_dispatch::assert_typed_requests("arcus", called, failures);
}

#[test]
fn scheduled_cancel_and_isolated_margin_use_legacy_signed_routes() {
    let now_us = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_micros() as u64
    };
    let deadline = (now_us() + 60_000_000).to_string();
    let (result, requests) = run(
        Kind::Private,
        "schedule_cancel",
        pairs(&[("product_symbol", "BTC-USD"), ("time", &deadline)]),
    );
    result.expect("schedule cancel");
    let sent = assert_signed_post(requests.last().expect("post"), "/v1/scheduleCancel");
    assert_eq!(sent["marketId"], 7);
    assert_eq!(sent["time"].to_string(), deadline);

    let (result, requests) = run(Kind::Private, "disarm_scheduled_cancel", Vec::new());
    result.expect("disarm");
    let sent = assert_signed_post(requests.last().expect("post"), "/v1/scheduleCancel");
    assert!(sent.get("time").is_none());

    let (result, requests) = run(
        Kind::Private,
        "adjust_isolated_margin",
        pairs(&[("product_symbol", "BTC-USD"), ("amount", "-12.5")]),
    );
    result.expect("adjust margin");
    let sent = assert_signed_post(requests.last().expect("post"), "/v1/adjustIsolatedMargin");
    assert_eq!(sent["marketId"], 7);

    let settle = |asset: &str, quantity: &str, price: &str| {
        pairs(&[
            ("spotAssetId", asset),
            ("maxQuantity", quantity),
            ("minPrice", price),
        ])
    };
    let (result, requests) = run(Kind::Private, "settle_loan", settle("1", "2.5", "498.75"));
    result.expect("settle loan");
    assert_eq!(requests.len(), 1);
    let sent = assert_signed_post(&requests[0], "/v1/settleLoan");
    assert_eq!(sent["spotAssetId"], 1);
    assert_eq!(sent["maxQuantity"], "2.5");
    assert_eq!(sent["minPrice"], "498.75");

    let too_soon = (now_us() + 1_000_000).to_string();
    for (name, params, reason) in [
        (
            "schedule_cancel",
            pairs(&[("time", &too_soon)]),
            "5 seconds to 5 minutes",
        ),
        (
            "schedule_cancel",
            pairs(&[("time", "1")]),
            "must be in the future",
        ),
        (
            "schedule_cancel",
            pairs(&[("time", "soon")]),
            "invalid Arcus deadline",
        ),
        (
            "schedule_cancel",
            pairs(&[("time", &deadline), ("side", "BUY")]),
            "unknown Arcus schedule_cancel parameter",
        ),
        (
            "disarm_scheduled_cancel",
            pairs(&[("time", &deadline)]),
            "must omit time",
        ),
        (
            "adjust_isolated_margin",
            pairs(&[("product_symbol", "BTC-USD"), ("amount", "0")]),
            "must be nonzero",
        ),
        (
            "adjust_isolated_margin",
            pairs(&[("amount", "1"), ("side", "BUY")]),
            "unknown Arcus adjust_isolated_margin parameter",
        ),
        (
            "settle_loan",
            settle("0", "2.5", "498.75"),
            "spotAssetId must be a positive integer",
        ),
        (
            "settle_loan",
            settle("1", "0", "498.75"),
            "maxQuantity must be positive",
        ),
        (
            "settle_loan",
            settle("1", "2.5", "0.0"),
            "minPrice must be positive",
        ),
        ("settle_loan", settle("1", "-1", "498.75"), "maxQuantity"),
        (
            "settle_loan",
            pairs(&[("spotAssetId", "1"), ("maxQuantity", "1")]),
            "minPrice",
        ),
        (
            "settle_loan",
            pairs(&[("spotAssetId", "1"), ("side", "BUY")]),
            "unknown Arcus settle_loan parameter",
        ),
        (
            "cancel_all_orders",
            pairs(&[("side", "BUY")]),
            "unknown Arcus cancel_all_orders parameter",
        ),
        (
            "cancel_all_orders",
            pairs(&[("valid_until", "later")]),
            "invalid Arcus valid_until",
        ),
    ] {
        let (result, requests) = run(Kind::Private, name, params);
        let error = result.expect_err(name);
        assert!(
            error.contains(reason),
            "{name}: expected {reason:?}, got {error:?}"
        );
        assert!(
            requests
                .iter()
                .all(|request| line(request).starts_with("GET /v1/markets ")),
            "{name} posted before validation: {requests:?}"
        );
    }
}

fn with_field(item: &Value, key: &str, value: Value) -> Value {
    let mut item = item.clone();
    item[key] = value;
    item
}

#[test]
fn order_fields_are_validated_before_signing() {
    let order = |extra: &[(&str, &str)]| {
        let mut values: BTreeMap<&str, &str> = [
            ("product_symbol", "BTC-USD"),
            ("side", "BUY"),
            ("price", "100"),
            ("quantity", "0.01"),
        ]
        .into();
        values.extend(extra.iter().copied());
        pairs(&values.into_iter().collect::<Vec<_>>())
    };
    let now_us = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros() as u64;
    let good_til = (now_us + 40 * 86_400 * 1_000_000).to_string();
    let modify = |extra: &[(&str, &str)]| {
        let mut params = vec![
            ("time_in_force", "GTT"),
            ("reduce_only", "false"),
            ("good_til_time", good_til.as_str()),
        ];
        params.extend_from_slice(extra);
        order(&params)
    };
    // A batch carries TP/SL legs only under a TPSL grouping.
    let leg = |extra: Value| {
        let mut leg = json!({"product_symbol":"BTC-USD","side":"SELL","price":"100",
            "quantity":"0.01","tpsl_type":"STOP_LOSS","stop_price":"90","reduce_only":true});
        for (key, value) in extra.as_object().unwrap() {
            if value.is_null() {
                leg.as_object_mut().unwrap().remove(key);
            } else {
                leg[key] = value.clone();
            }
        }
        vec![
            ("orders".to_string(), json!([leg]).to_string()),
            ("grouping".to_string(), "partialTpsl".to_string()),
        ]
    };
    let batch = |field: &str, item: Value| vec![(field.to_string(), json!([item]).to_string())];
    let entry = json!({"product_symbol":"BTC-USD","side":"BUY","price":"100","quantity":"0.01"});
    for (name, params, reason) in [
        (
            "batch_place_orders",
            batch("orders", with_field(&entry, "post_only", json!(true))),
            "unsupported Arcus orders field: post_only",
        ),
        (
            "batch_modify_orders",
            batch("modifies", with_field(&entry, "order_type", json!("LIMIT"))),
            "unsupported Arcus modifies field: order_type",
        ),
        (
            "batch_cancel_orders",
            batch(
                "cancels",
                json!({"product_symbol":"BTC-USD","order_id":"1","side":"BUY"}),
            ),
            "unsupported Arcus cancels field: side",
        ),
        (
            "batch_place_orders",
            leg(json!({"tpsl_type": "TRAILING"})),
            "invalid Arcus tpsl_type",
        ),
        (
            "batch_place_orders",
            leg(json!({"stop_price": null})),
            "must be supplied together",
        ),
        (
            "batch_place_orders",
            leg(json!({"reduce_only": false})),
            "TPSL legs require reduce_only=true",
        ),
        (
            "place_order",
            order(&[("side", "HOLD")]),
            "side must be BUY or SELL",
        ),
        (
            "place_order",
            order(&[("order_type", "STOP")]),
            "supports LIMIT or MARKET orders",
        ),
        (
            "place_order",
            order(&[("order_type", "MARKET")]),
            "MARKET orders require IOC",
        ),
        (
            "place_order",
            order(&[("time_in_force", "DAY")]),
            "unsupported Arcus time in force",
        ),
        (
            "place_order",
            order(&[("quantity", "0.0001")]),
            "multiple of market tick/step",
        ),
        (
            "place_order",
            order(&[("quantity", "200")]),
            "exceeds maxOrderSize",
        ),
        (
            "place_order",
            order(&[("price", "0.1")]),
            "below minOrderNotional",
        ),
        (
            "place_order",
            order(&[("good_til_time", "soon")]),
            "invalid good_til_time",
        ),
        (
            "place_order",
            order(&[("good_til_time", "1")]),
            "at least one month ahead",
        ),
        (
            "place_order",
            order(&[("reduce_only", "maybe")]),
            "reduce_only must be true or false",
        ),
        (
            "place_order",
            order(&[("client_order_id", "not hex!")]),
            "invalid Arcus client_order_id",
        ),
        (
            "modify_order",
            modify(&[("order_type", "LIMIT"), ("order_id", "1")]),
            "unsupported Arcus modify_order parameter: order_type",
        ),
        (
            "modify_order",
            order(&[
                ("time_in_force", "GTT"),
                ("good_til_time", &good_til),
                ("order_id", "1"),
            ]),
            "modify_order requires reduce_only",
        ),
        (
            "modify_order",
            modify(&[]),
            "exactly one of order_id or client_order_id",
        ),
        (
            "modify_order",
            modify(&[("order_id", "")]),
            "order_id is empty",
        ),
    ] {
        let (result, requests) = run(Kind::Private, name, params);
        let error = result.expect_err(reason);
        assert!(
            error.contains(reason),
            "{name}: expected {reason:?}, got {error:?}"
        );
        assert!(
            requests.iter().all(|request| !request.starts_with("POST")),
            "{name} posted before validation: {requests:?}"
        );
    }
}

#[test]
fn transfers_and_preferences_reject_malformed_fields_before_sending() {
    let transfer = |changes: Value| {
        let mut body = json!({
            "ethereumAddress": ADDRESS, "fromAccountIndex": 0, "toAccountIndex": 1,
            "amount": "1000000", "nonce": "1",
            "signature": {"r": format!("0x{}", "ab".repeat(32)), "s": format!("0x{}", "cd".repeat(32)), "v": "0x1b"}
        });
        for (key, value) in changes.as_object().unwrap() {
            body[key] = value.clone();
        }
        vec![("signed_transfer_json".to_string(), body.to_string())]
    };
    let other = format!("0x{}", "55".repeat(20));
    let long_nonce = "1".repeat(65);
    type Case<'a> = (Kind, &'a str, Vec<(String, String)>, &'a str);
    let cases: Vec<Case> = vec![
        (
            Kind::Private,
            "submit_internal_transfer",
            pairs(&[("memo", "x")]),
            "unknown Arcus internal transfer parameter",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            pairs(&[("signed_transfer_json", "{")]),
            "invalid transfer JSON",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"ethereumAddress": null})),
            "transfer ethereumAddress is required",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"ethereumAddress": "0x12"})),
            "invalid transfer ethereumAddress",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"ethereumAddress": other})),
            "does not match configured wallet",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"amount": "1.5"})),
            "must be decimal quote quantums",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"amount": "0"})),
            "must be positive quote quantums",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"nonce": long_nonce})),
            "nonce must be 1..=64 characters",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"memo": "x"})),
            "unsupported Arcus transfer field: memo",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"signature": {"r": "0x0", "s": "0x2", "v": "0x1b"}})),
            "invalid transfer signature r",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"signature": {"r": "0x1", "s": "1".repeat(65), "v": "0x1b"}})),
            "invalid transfer signature s",
        ),
        (
            Kind::Private,
            "submit_internal_transfer",
            transfer(json!({"signature": {"r": "0x1", "s": "0x2", "v": "0x123456789"}})),
            "invalid transfer signature v",
        ),
    ];
    for (kind, name, params, reason) in cases {
        let (result, requests) = run(kind, name, params);
        let error = result.expect_err(reason);
        assert!(
            error.contains(reason),
            "{name}: expected {reason:?}, got {error:?}"
        );
        assert!(requests.is_empty(), "{name} sent {requests:?}");
    }
}
